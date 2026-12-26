//! Block compression: textures in the layout graphics cards read directly. Colour takes an
//! eighth of the memory and normals a quarter, which pays for twice the resolution.

/// Texels on each side of a block.
pub const SIDE: usize = 4;

/// Squeezes an RGBA8 level with `encode`, which turns one block of texels into bytes.
/// Levels smaller than a block repeat their last row and column.
pub fn compress(
    texels: &[u8],
    width: usize,
    height: usize,
    encode: impl Fn(&[[u8; 3]; 16], &mut Vec<u8>) + Sync,
) -> Vec<u8> {
    let (columns, rows) = (width.div_ceil(SIDE), height.div_ceil(SIDE));
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    let share = rows.div_ceil(threads).max(8);
    std::thread::scope(|scope| {
        let encode = &encode;
        let jobs: Vec<_> = (0..rows)
            .step_by(share)
            .map(|first| {
                scope.spawn(move || {
                    let mut out = Vec::with_capacity(share * columns * 16);
                    for row in first..(first + share).min(rows) {
                        for column in 0..columns {
                            let block = std::array::from_fn(|texel| {
                                let x = (column * SIDE + texel % SIDE).min(width - 1);
                                let y = (row * SIDE + texel / SIDE).min(height - 1);
                                let at = (y * width + x) * 4;
                                [texels[at], texels[at + 1], texels[at + 2]]
                            });
                            encode(&block, &mut out);
                        }
                    }
                    out
                })
            })
            .collect();
        jobs.into_iter()
            .filter_map(|job| job.join().ok())
            .flatten()
            .collect()
    })
}

/// BC1: two colours and, for each texel, one of four steps between them.
pub fn colors(block: &[[u8; 3]; 16], out: &mut Vec<u8>) {
    let texels = block.map(|texel| texel.map(f32::from));
    let mut mean = [0.0f32; 3];
    for texel in &texels {
        for channel in 0..3 {
            mean[channel] += texel[channel] / 16.0;
        }
    }
    // The line that best follows the colours, found by repeatedly applying their covariance.
    let mut spread = [[0.0f32; 3]; 3];
    for texel in &texels {
        for a in 0..3 {
            for b in 0..3 {
                spread[a][b] += (texel[a] - mean[a]) * (texel[b] - mean[b]);
            }
        }
    }
    let mut axis = [1.0f32, 1.0, 1.0];
    for _ in 0..4 {
        let next: [f32; 3] =
            std::array::from_fn(|a| (0..3).map(|b| spread[a][b] * axis[b]).sum::<f32>());
        let size = next
            .iter()
            .fold(0.0f32, |size, value| size.max(value.abs()));
        if size < 1e-3 {
            break;
        }
        axis = next.map(|value| value / size);
    }
    let length = axis.iter().map(|value| value * value).sum::<f32>();
    let along = |texel: &[f32; 3]| {
        (0..3)
            .map(|channel| (texel[channel] - mean[channel]) * axis[channel])
            .sum::<f32>()
            / length
    };
    let places = texels.map(|texel| along(&texel));
    let low = places.iter().copied().fold(f32::INFINITY, f32::min);
    let high = places.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    // Pulled in a little: the ends are rarely hit exactly and the middle gains precision.
    let inset = (high - low) / 32.0;
    let at = |place: f32| -> [f32; 3] {
        std::array::from_fn(|channel| (mean[channel] + axis[channel] * place).clamp(0.0, 255.0))
    };
    let (mut first, mut second) = (pack(at(high - inset)), pack(at(low + inset)));
    if first < second {
        std::mem::swap(&mut first, &mut second);
    }
    let (a, b) = (unpack(first), unpack(second));
    let mut picks = 0u32;
    if first != second {
        let line: [f32; 3] = std::array::from_fn(|channel| b[channel] - a[channel]);
        let length = line.iter().map(|value| value * value).sum::<f32>();
        for (index, texel) in texels.iter().enumerate() {
            let share = (0..3)
                .map(|channel| (texel[channel] - a[channel]) * line[channel])
                .sum::<f32>()
                / length;
            let step = (share * 3.0 + 0.5).clamp(0.0, 3.0) as u32;
            // Order on the card: first, second, then the two in between.
            picks |= [0, 2, 3, 1][step as usize] << (index * 2);
        }
    }
    out.extend(first.to_le_bytes());
    out.extend(second.to_le_bytes());
    out.extend(picks.to_le_bytes());
}

fn pack(color: [f32; 3]) -> u16 {
    let part = |value: f32, top: f32| (value / 255.0 * top + 0.5) as u16;
    part(color[0], 31.0) << 11 | part(color[1], 63.0) << 5 | part(color[2], 31.0)
}

fn unpack(color: u16) -> [f32; 3] {
    [
        f32::from(color >> 11) * 255.0 / 31.0,
        f32::from(color >> 5 & 63) * 255.0 / 63.0,
        f32::from(color & 31) * 255.0 / 31.0,
    ]
}

/// BC5: the first two channels on their own, each with eight steps. For normals, whose
/// third component follows from the others.
pub fn normals(block: &[[u8; 3]; 16], out: &mut Vec<u8>) {
    for channel in 0..2 {
        let values = block.map(|texel| texel[channel]);
        let low = values.iter().copied().min().unwrap_or(0);
        let high = values.iter().copied().max().unwrap_or(0);
        out.extend([high, low]);
        let mut picks = 0u64;
        if high > low {
            let range = f32::from(high - low);
            for (index, value) in values.into_iter().enumerate() {
                let step = (f32::from(high - value) / range * 7.0 + 0.5) as u64;
                let code = match step {
                    0 => 0,
                    7 => 1,
                    between => between + 1,
                };
                picks |= code << (index * 3);
            }
        }
        out.extend(&picks.to_le_bytes()[..6]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_colors(block: &[u8]) -> [[f32; 3]; 16] {
        let first = unpack(u16::from_le_bytes([block[0], block[1]]));
        let second = unpack(u16::from_le_bytes([block[2], block[3]]));
        let picks = u32::from_le_bytes([block[4], block[5], block[6], block[7]]);
        std::array::from_fn(|index| {
            let share = [0.0, 1.0, 1.0 / 3.0, 2.0 / 3.0][(picks >> (index * 2) & 3) as usize];
            std::array::from_fn(|c| first[c] + (second[c] - first[c]) * share)
        })
    }

    #[test]
    fn a_flat_block_keeps_its_colour() {
        let mut out = Vec::new();
        colors(&[[120, 90, 60]; 16], &mut out);
        assert_eq!(out.len(), 8);
        for texel in read_colors(&out) {
            for (got, wanted) in texel.into_iter().zip([120.0, 90.0, 60.0]) {
                assert!((got - wanted).abs() < 5.0, "{got} against {wanted}");
            }
        }
    }

    #[test]
    fn a_gradient_survives_with_small_errors() {
        let block =
            std::array::from_fn(|i| [40 + i as u8 * 10, 60 + i as u8 * 8, 200 - i as u8 * 6]);
        let mut out = Vec::new();
        colors(&block, &mut out);
        for (texel, wanted) in read_colors(&out).iter().zip(block) {
            for channel in 0..3 {
                assert!((texel[channel] - f32::from(wanted[channel])).abs() < 30.0);
            }
        }
    }

    #[test]
    fn normals_keep_both_channels() {
        let block = std::array::from_fn(|i| [100 + i as u8 * 3, 160 - i as u8 * 2, 255]);
        let mut out = Vec::new();
        normals(&block, &mut out);
        assert_eq!(out.len(), 16);
        for channel in 0..2 {
            let half = &out[channel * 8..][..8];
            let (high, low) = (f32::from(half[0]), f32::from(half[1]));
            let mut bits = [0u8; 8];
            bits[..6].copy_from_slice(&half[2..]);
            let bits = u64::from_le_bytes(bits);
            for (index, texel) in block.iter().enumerate() {
                let value = match bits >> (index * 3) & 7 {
                    0 => high,
                    1 => low,
                    code => high + (low - high) * (code as f32 - 1.0) / 7.0,
                };
                assert!((value - f32::from(texel[channel])).abs() < 4.0);
            }
        }
    }

    #[test]
    fn small_levels_still_fill_whole_blocks() {
        for size in [1, 2, 4, 8] {
            let texels = vec![128u8; size * size * 4];
            let blocks = size.div_ceil(4).pow(2);
            assert_eq!(compress(&texels, size, size, colors).len(), blocks * 8);
            assert_eq!(compress(&texels, size, size, normals).len(), blocks * 16);
        }
    }
}
