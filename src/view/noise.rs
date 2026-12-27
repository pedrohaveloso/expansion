//! Tileable value noise used by every generated texture.

/// Hash of a lattice point to `[0, 1)`.
pub fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8DA6_B343)
        ^ (y as u32).wrapping_mul(0xD816_3841)
        ^ seed.wrapping_mul(0xCB1A_B31F);
    h = (h ^ (h >> 13)).wrapping_mul(0x5BD1_E995);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    (h ^ (h >> 12)) as f32 / u32::MAX as f32
}

/// Smooth noise in `[0, 1)` that repeats every `period` cells.
pub fn value(x: f32, y: f32, period: i32, seed: u32) -> f32 {
    let (cell_x, cell_y) = (x.floor(), y.floor());
    let (tx, ty) = (x - cell_x, y - cell_y);
    let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
    let at = |dx: i32, dy: i32| {
        let px = (cell_x as i32 + dx).rem_euclid(period);
        let py = (cell_y as i32 + dy).rem_euclid(period);
        hash(px, py, seed)
    };
    let top = at(0, 0) + (at(1, 0) - at(0, 0)) * sx;
    let bottom = at(0, 1) + (at(1, 1) - at(0, 1)) * sx;
    top + (bottom - top) * sy
}

/// Repeating noise around zero, from -1 to 1, with no direction of its own: `value` shows
/// its grid when it is folded.
pub fn gradient(x: f32, y: f32, period: i32, seed: u32) -> f32 {
    let (cell_x, cell_y) = (x.floor(), y.floor());
    let (tx, ty) = (x - cell_x, y - cell_y);
    let ease = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let slope = |dx: i32, dy: i32| {
        let px = (cell_x as i32 + dx).rem_euclid(period);
        let py = (cell_y as i32 + dy).rem_euclid(period);
        let (sin, cos) = (hash(px, py, seed) * std::f32::consts::TAU).sin_cos();
        cos * (tx - dx as f32) + sin * (ty - dy as f32)
    };
    let (sx, sy) = (ease(tx), ease(ty));
    let top = slope(0, 0) + (slope(1, 0) - slope(0, 0)) * sx;
    let bottom = slope(0, 1) + (slope(1, 1) - slope(0, 1)) * sx;
    (top + (bottom - top) * sy) * std::f32::consts::SQRT_2
}

/// Fractal sum of `octaves` layers over a unit square; tileable; averages around 0.5.
pub fn fbm(u: f32, v: f32, base: i32, octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut weight, mut total) = (0.0, 0.5, 0.0);
    let mut period = base;
    for octave in 0..octaves {
        let scale = period as f32;
        sum += value(u * scale, v * scale, period, seed + octave) * weight;
        total += weight;
        weight *= 0.5;
        period *= 2;
    }
    sum / total
}

/// Hash of a 3D lattice point to `[0, 1)`.
fn hash3(x: i32, y: i32, z: i32, seed: u32) -> f32 {
    hash(
        x.wrapping_add(z.wrapping_mul(7919)),
        y.wrapping_add(z.wrapping_mul(104_729)),
        seed,
    )
}

/// Smooth 3D noise, for spheres without seams.
pub fn value3(p: [f32; 3], seed: u32) -> f32 {
    let cell = p.map(f32::floor);
    let t = [p[0] - cell[0], p[1] - cell[1], p[2] - cell[2]].map(|t| t * t * (3.0 - 2.0 * t));
    let mut sum = 0.0;
    for corner in 0..8 {
        let offset = [corner & 1, (corner >> 1) & 1, corner >> 2];
        let mut weight = 1.0;
        for axis in 0..3 {
            weight *= if offset[axis] == 1 {
                t[axis]
            } else {
                1.0 - t[axis]
            };
        }
        sum += weight
            * hash3(
                cell[0] as i32 + offset[0],
                cell[1] as i32 + offset[1],
                cell[2] as i32 + offset[2],
                seed,
            );
    }
    sum
}

pub fn fbm3(p: [f32; 3], octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut weight, mut total, mut scale) = (0.0, 0.5, 0.0, 1.0);
    for octave in 0..octaves {
        sum += value3(p.map(|c| c * scale), seed + octave) * weight;
        total += weight;
        weight *= 0.5;
        scale *= 2.03;
    }
    sum / total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_tiles_without_a_seam() {
        for step in 0..50 {
            let v = step as f32 / 50.0;
            assert!((fbm(0.0, v, 4, 5, 3) - fbm(1.0, v, 4, 5, 3)).abs() < 1e-4);
            assert!((fbm(v, 0.0, 4, 5, 3) - fbm(v, 1.0, 4, 5, 3)).abs() < 1e-4);
        }
    }
}
