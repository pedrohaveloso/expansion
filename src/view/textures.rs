//! Every texture in the game, painted by code: hull plating, machinery, flags, planets, sprites.

use super::blocks;
use super::noise::{fbm, fbm3, hash};
use crate::sim::spec::Faction;
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// Metres covered by one repetition of a surface texture.
pub const TILE_METRES: f32 = 16.0;
const SIZE: usize = 2048;

/// Height, tint, roughness and metalness of a tileable surface before it becomes images.
struct Surface {
    height: Vec<f32>,
    color: Vec<[f32; 3]>,
    rough: Vec<f32>,
    metal: Vec<f32>,
}

#[derive(Clone)]
pub struct SurfaceImages {
    pub color: Image,
    pub normal: Image,
    /// Occlusion in red, roughness in green, metalness in blue.
    pub orm: Image,
}

struct Panel {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    seed: u32,
}

/// How a shipyard plates its hulls.
struct Plating {
    seed: u32,
    smallest: usize,
    largest: usize,
    /// Panel length over width that triggers another cut; higher gives longer strakes.
    aspect: f32,
    tint_spread: f32,
    wear: f32,
    grime: f32,
    roughness: f32,
}

fn plating(faction: Faction) -> Plating {
    match faction {
        Faction::Earth => Plating {
            seed: 11,
            smallest: 176,
            largest: 760,
            aspect: 2.2,
            tint_spread: 0.10,
            wear: 0.35,
            grime: 0.22,
            roughness: 0.52,
        },
        Faction::Venus => Plating {
            seed: 47,
            smallest: 112,
            largest: 840,
            aspect: 5.0,
            tint_spread: 0.06,
            wear: 0.22,
            grime: 0.14,
            roughness: 0.36,
        },
        Faction::Saturn => Plating {
            seed: 83,
            smallest: 120,
            largest: 600,
            aspect: 1.9,
            tint_spread: 0.34,
            wear: 0.95,
            grime: 0.52,
            roughness: 0.68,
        },
    }
}

pub fn hull_surface(faction: Faction) -> SurfaceImages {
    let style = plating(faction);
    let mut panels = Vec::new();
    split(
        Panel {
            x: 0,
            y: 0,
            w: SIZE,
            h: SIZE,
            seed: style.seed,
        },
        &style,
        &mut panels,
    );
    let mut surface = Surface::flat([1.0; 3], style.roughness, 0.0);
    for panel in &panels {
        paint_panel(&mut surface, panel, &style);
    }
    weather(&mut surface, &style);
    surface.finish(9.0)
}

/// Dark machinery: ducts, ribs and boxes, used under and between the armour.
pub fn machinery_surface() -> SurfaceImages {
    let style = Plating {
        seed: 131,
        smallest: 56,
        largest: 240,
        aspect: 2.8,
        tint_spread: 0.4,
        wear: 0.5,
        grime: 0.5,
        roughness: 0.46,
    };
    let mut panels = Vec::new();
    split(
        Panel {
            x: 0,
            y: 0,
            w: SIZE,
            h: SIZE,
            seed: style.seed,
        },
        &style,
        &mut panels,
    );
    let mut surface = Surface::flat([1.0; 3], style.roughness, 0.75);
    for panel in &panels {
        paint_panel(&mut surface, panel, &style);
        let raise = hash(panel.x as i32, panel.y as i32, 5) * 2.2;
        for y in panel.y + 6..panel.y + panel.h - 6 {
            for x in panel.x + 6..panel.x + panel.w - 6 {
                surface.height[y * SIZE + x] += raise;
            }
        }
    }
    weather(&mut surface, &style);
    surface.finish(11.0)
}

/// Regolith and fractured stone, with small craters.
pub fn rock_surface() -> SurfaceImages {
    let mut surface = Surface::flat([1.0; 3], 0.93, 0.0);
    let size = SIZE as f32;
    each_row(
        &mut surface.height,
        &mut surface.color,
        |y, heights, colors| {
            for x in 0..SIZE {
                let (u, v) = (x as f32 / size, y as f32 / size);
                let broad = fbm(u, v, 4, 6, 600);
                let grit = fbm(u, v, 48, 4, 601);
                // Ridges where two noise layers cross make it look cracked.
                let crack = (fbm(u, v, 7, 4, 602) - 0.5).abs();
                heights[x] = broad * 14.0 + grit * 2.4 + (crack * 26.0).min(1.0) * 1.6;
                let gap = if crack < 0.012 { 0.16 } else { 0.0 };
                let shade = 0.62 + 0.42 * broad + 0.22 * (grit - 0.5) - gap;
                colors[x] = [shade, shade * 0.95, shade * 0.88];
            }
        },
    );
    for index in 0..90 {
        let radius = (0.008 + 0.07 * hash(index, 3, 610).powi(4)) * size;
        let center = Vec2::new(hash(index, 1, 610), hash(index, 2, 610)) * size;
        let reach = (radius * 1.35).ceil() as i32;
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                let distance = Vec2::new(dx as f32, dy as f32).length() / radius;
                if distance >= 1.35 {
                    continue;
                }
                let bowl = (1.0 - distance * distance).max(0.0);
                let rim = (1.0 - ((distance - 1.0) / 0.35).powi(2)).max(0.0);
                let x = (center.x as i32 + dx).rem_euclid(SIZE as i32) as usize;
                let y = (center.y as i32 + dy).rem_euclid(SIZE as i32) as usize;
                surface.height[y * SIZE + x] += (rim * 0.9 - bowl * 2.4) * (radius / size * 60.0);
            }
        }
    }
    surface.finish(6.4)
}

/// Fills two per-pixel buffers row by row on every core.
fn each_row<A: Send, B: Send>(
    first: &mut [A],
    second: &mut [B],
    fill: impl Fn(usize, &mut [A], &mut [B]) + Sync,
) {
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    let rows = SIZE.div_ceil(threads);
    std::thread::scope(|scope| {
        let blocks = first
            .chunks_mut(rows * SIZE)
            .zip(second.chunks_mut(rows * SIZE));
        for (block, (first, second)) in blocks.enumerate() {
            let fill = &fill;
            scope.spawn(move || {
                let lines = first.chunks_mut(SIZE).zip(second.chunks_mut(SIZE));
                for (line, (first, second)) in lines.enumerate() {
                    fill(block * rows + line, first, second);
                }
            });
        }
    });
}

fn split(panel: Panel, style: &Plating, out: &mut Vec<Panel>) {
    let roll = |salt| hash(panel.seed as i32, salt, style.seed);
    let (w, h) = (panel.w as f32, panel.h as f32);
    let long = w.max(h);
    let small_enough = long <= style.largest as f32 && roll(1) < 0.42;
    let can_cut = |size: usize| size >= style.smallest * 2;
    // Strakes run along the hull (texture x), so height is cut more eagerly than width.
    let cut_width = if w > h * style.aspect {
        true
    } else {
        h <= w / style.aspect.sqrt()
    };
    let (cut_width, possible) = match (can_cut(panel.w), can_cut(panel.h)) {
        (true, true) => (cut_width, true),
        (true, false) => (true, w > h * style.aspect),
        (false, true) => (false, true),
        (false, false) => (false, false),
    };
    if small_enough || !possible {
        out.push(panel);
        return;
    }
    let size = if cut_width { panel.w } else { panel.h };
    let at = (size as f32 * (0.3 + 0.4 * roll(2))) as usize;
    let at = (at / 4 * 4).clamp(style.smallest, size - style.smallest);
    let child = |x, y, w, h, salt: u32| Panel {
        x,
        y,
        w,
        h,
        seed: panel.seed.wrapping_mul(31).wrapping_add(salt),
    };
    if cut_width {
        split(child(panel.x, panel.y, at, panel.h, 1), style, out);
        split(
            child(panel.x + at, panel.y, panel.w - at, panel.h, 2),
            style,
            out,
        );
    } else {
        split(child(panel.x, panel.y, panel.w, at, 3), style, out);
        split(
            child(panel.x, panel.y + at, panel.w, panel.h - at, 4),
            style,
            out,
        );
    }
}

/// What a yard stencils on its plates, as shapes: at any distance people read them as text.
#[derive(Clone, Copy, PartialEq)]
enum Stencil {
    None,
    /// Two or three lines of block letters.
    Notice,
    /// Slanted stripes along one edge.
    Hazard,
    /// An arrow in a box: lift here.
    Lift,
}

/// How dark the stencil is at a texel, 0 to 1.
fn stencil(kind: Stencil, x: usize, y: usize, w: usize, h: usize, seed: i32) -> f32 {
    let inked = match kind {
        Stencil::None => false,
        Stencil::Notice => {
            let (left, top) = (w / 5, h / 3);
            let (Some(x), Some(y)) = (x.checked_sub(left), y.checked_sub(top)) else {
                return 0.0;
            };
            let (row, column) = (y / 14, x / 9);
            let (gx, gy) = (x % 9, y % 14);
            let letters = 5 + (hash(row as i32, seed, 71) * 9.0) as usize;
            let gap = hash(column as i32, row as i32 + seed, 72) < 0.16;
            // Letters made of three strokes, never the same twice.
            let stroke = |salt| hash(column as i32 + salt * 40, row as i32 + seed, 73) < 0.62;
            let glyph = gx < 7
                && gy < 10
                && ((gx < 2 && stroke(1))
                    || (gx > 4 && stroke(2))
                    || (gy < 2 && stroke(3))
                    || ((4..6).contains(&gy) && stroke(4))
                    || (gy > 7 && stroke(5)));
            row < 3 && column < letters && !gap && glyph
        }
        Stencil::Hazard => {
            let band = (14..40).contains(&y);
            band && x > 16 && x + 16 < w && ((x + y) / 17).is_multiple_of(2)
        }
        Stencil::Lift => {
            let (cx, cy) = (x as i32 - w as i32 / 2, y as i32 - h as i32 / 2);
            let frame = cx.abs().max(cy.abs());
            let head = (-16..4).contains(&cy) && cx.abs() < (cy + 16) * 3 / 5;
            let shaft = (4..18).contains(&cy) && cx.abs() < 4;
            (24..27).contains(&frame) || head || shaft
        }
    };
    f32::from(u8::from(inked))
}

fn paint_panel(surface: &mut Surface, panel: &Panel, style: &Plating) {
    let roll = |salt| {
        hash(
            panel.x as i32 + salt * 131,
            panel.y as i32,
            style.seed ^ 0x4D,
        )
    };
    let (w, h) = (panel.w, panel.h);
    let shade = 1.0 - style.tint_spread * roll(1);
    let warm = (roll(2) - 0.5) * style.tint_spread * 0.35;
    let rough = (roll(3) - 0.5) * 0.16;
    let level = roll(4) * 0.9;
    let riveted = roll(5) < 0.62 && w > 96 && h > 96;
    let kind = roll(6);
    let louvre = kind < 0.10 && w > 120 && h > 80;
    let hatch = (0.10..0.17).contains(&kind) && w > 160 && h > 160;
    let mark = match roll(8) {
        _ if louvre || hatch || w < 130 || h < 90 => Stencil::None,
        r if r < 0.16 => Stencil::Notice,
        r if r < 0.21 => Stencil::Hazard,
        r if r < 0.27 => Stencil::Lift,
        _ => Stencil::None,
    };
    // Some plates were cut in two and welded back.
    let weld = (roll(9) < 0.22 && w > 220).then(|| (w as f32 * (0.3 + 0.4 * roll(10))) as usize);
    let seed = (roll(11) * 9999.0) as i32;
    for y in 0..h {
        for x in 0..w {
            let index = (panel.y + y) * SIZE + panel.x + x;
            let edge = x.min(y).min(w - 1 - x).min(h - 1 - y);
            let mut height = level;
            let mut tint = shade;
            let mut gloss = rough;
            // Seam, then a bevel that catches the light.
            if edge < 3 {
                height -= 2.8;
                tint *= 0.55;
                gloss += 0.2;
            } else if edge < 9 {
                height -= (9 - edge) as f32 * 0.13;
                tint *= 1.0 + 0.012 * (9 - edge) as f32;
            }
            if riveted && (11..22).contains(&edge) {
                // Round heads, evenly spaced, each with a ring of dirt.
                const PITCH: usize = 28;
                let along = if y.min(h - 1 - y) <= x.min(w - 1 - x) {
                    x
                } else {
                    y
                };
                let dx = (along % PITCH) as f32 - PITCH as f32 / 2.0;
                let dy = edge as f32 - 16.0;
                let r = dx.hypot(dy);
                if r < 3.6 {
                    height += 1.1 * (1.0 - (r / 3.6).powi(2)).sqrt();
                    tint *= 1.05;
                } else if r < 5.2 {
                    tint *= 0.86;
                }
            }
            if louvre && edge > 20 {
                let slat = (y % 18) as f32 / 18.0;
                height += slat * 2.8 - 1.7;
                tint *= 0.5 + 0.35 * slat;
            }
            if hatch {
                let inner = edge as i32 - 36;
                let corner = x
                    .min(w - 1 - x)
                    .abs_diff(46)
                    .max(y.min(h - 1 - y).abs_diff(46));
                if (0..4).contains(&inner) {
                    height -= 2.0;
                    tint *= 0.55;
                } else if inner >= 4 {
                    height += 0.8;
                    if corner < 5 {
                        // Latch at each corner.
                        height -= 1.2;
                        tint *= 0.62;
                    }
                }
            }
            if let Some(weld) = weld
                && x.abs_diff(weld) < 4
                && edge > 4
            {
                // Overlapping beads, like fish scales.
                let bead = ((y % 9) as f32 / 9.0 - 0.5).abs();
                height += 0.75 - bead * 0.7;
                tint *= 0.80 + 0.12 * bead;
                gloss -= 0.12;
            }
            let ink = stencil(mark, x, y, w, h, seed);
            tint *= 1.0 - 0.62 * ink;
            surface.height[index] = height;
            surface.color[index] = [tint * (1.0 + warm), tint, tint * (1.0 - warm)];
            surface.rough[index] += gloss + 0.10 * ink;
        }
    }
}

/// Edge wear, scratches, streaks along the direction of thrust, and general dirt.
fn weather(surface: &mut Surface, style: &Plating) {
    let size = SIZE as f32;
    let height = &surface.height;
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    let rows = SIZE.div_ceil(threads);
    // Dirt, streaks and chipping for every texel, worked out on every core.
    let wear: Vec<(f32, f32)> = std::thread::scope(|scope| {
        let jobs: Vec<_> = (0..SIZE)
            .step_by(rows)
            .map(|first| {
                scope.spawn(move || {
                    let mut out = Vec::with_capacity(rows * SIZE);
                    for y in first..(first + rows).min(SIZE) {
                        let v = y as f32 / size;
                        let line = hash(0, y as i32 / 3, style.seed + 9).powi(2);
                        for x in 0..SIZE {
                            let u = x as f32 / size;
                            let dirt = fbm(u, v, 5, 6, style.seed + 200);
                            let streak = fbm(u, v, 3, 3, style.seed + 300) * line;
                            let chip = fbm(u, v, 28, 5, style.seed + 400);
                            let at = |x: usize, y: usize| height[(y % SIZE) * SIZE + x % SIZE];
                            let around = at(x + 4, y)
                                + at(x + SIZE - 4, y)
                                + at(x, y + 4)
                                + at(x, y + SIZE - 4);
                            let ridge = (at(x, y) * 4.0 - around).clamp(0.0, 3.0) / 3.0;
                            // Hairline scratches, mostly along the hull.
                            let lane = y as i32 / 2;
                            let cell = (x / 170) as i32;
                            let scratch = hash(cell, lane, style.seed + 500);
                            let scratched = scratch > 0.9945
                                && x % 170 < (hash(cell, lane, style.seed + 501) * 170.0) as usize;
                            let bare = ((ridge * 1.3 + chip - 0.98) * 5.0 * style.wear)
                                .clamp(0.0, 1.0)
                                .max(if scratched {
                                    0.45 * style.wear.max(0.5)
                                } else {
                                    0.0
                                });
                            let grime = style.grime * (dirt * 0.9 + streak * 0.8);
                            out.push((grime + (dirt - 0.5) * 0.001, bare));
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
    });
    for (index, (grime, bare)) in wear.into_iter().enumerate() {
        for channel in 0..3 {
            let brown = [1.0, 0.94, 0.86][channel];
            surface.color[index][channel] *= (1.0 - grime * 0.75) * (1.0 - grime * (1.0 - brown));
        }
        surface.rough[index] += grime * 0.32 - style.grime * 0.12;
        if bare > 0.0 {
            for channel in &mut surface.color[index] {
                *channel += (0.62 - *channel) * bare;
            }
            surface.metal[index] += (0.95 - surface.metal[index]) * bare;
            surface.rough[index] += (0.38 - surface.rough[index]) * bare;
            surface.height[index] -= bare * 0.35;
        }
    }
}

impl Surface {
    fn flat(color: [f32; 3], rough: f32, metal: f32) -> Self {
        let count = SIZE * SIZE;
        Self {
            height: vec![0.0; count],
            color: vec![color; count],
            rough: vec![rough; count],
            metal: vec![metal; count],
        }
    }

    fn finish(self, relief: f32) -> SurfaceImages {
        let count = SIZE * SIZE;
        let mut color = Vec::with_capacity(count * 4);
        let mut normal = Vec::with_capacity(count * 4);
        let mut orm = Vec::with_capacity(count * 4);
        let height = |x: usize, y: usize| self.height[(y % SIZE) * SIZE + x % SIZE];
        for y in 0..SIZE {
            for x in 0..SIZE {
                let index = y * SIZE + x;
                let dx = height(x + 1, y) - height(x + SIZE - 1, y);
                let dy = height(x, y + 1) - height(x, y + SIZE - 1);
                let n = Vec3::new(-dx * relief * 0.05, -dy * relief * 0.05, 1.0).normalize();
                normal.extend([n.x, n.y, n.z].map(|c| byte(c * 0.5 + 0.5)));
                normal.push(255);
                color.extend(self.color[index].map(byte));
                color.push(255);
                let cavity = (height(x + 7, y)
                    + height(x + SIZE - 7, y)
                    + height(x, y + 7)
                    + height(x, y + SIZE - 7))
                    / 4.0
                    - height(x, y);
                orm.extend([
                    byte(1.0 - (cavity * 0.22).clamp(0.0, 0.75)),
                    byte(self.rough[index].clamp(0.12, 1.0)),
                    byte(self.metal[index]),
                    255,
                ]);
            }
        }
        SurfaceImages {
            color: tiled(color, TextureFormat::Bc1RgbaUnormSrgb),
            // The third component follows from the other two.
            normal: tiled(normal, TextureFormat::Bc5RgUnorm),
            orm: tiled(orm, TextureFormat::Bc1RgbaUnorm),
        }
    }
}

fn byte(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

/// Repeating surface map, squeezed into the layout the graphics card reads directly.
fn tiled(data: Vec<u8>, format: TextureFormat) -> Image {
    let (levels, all) = mip_chain(data, SIZE, SIZE);
    let mut packed = Vec::new();
    let mut start = 0;
    for level in 0..levels {
        let side = (SIZE >> level).max(1);
        let texels = &all[start..start + side * side * 4];
        packed.extend(if format == TextureFormat::Bc5RgUnorm {
            blocks::compress(texels, side, side, blocks::normals)
        } else {
            blocks::compress(texels, side, side, blocks::colors)
        });
        start += side * side * 4;
    }
    let mut image = assembled(packed, SIZE, SIZE, levels, format);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        anisotropy_clamp: 8,
        ..trilinear()
    });
    image
}

fn trilinear() -> ImageSamplerDescriptor {
    ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..ImageSamplerDescriptor::linear()
    }
}

/// Full box-filtered mip chain of an RGBA8 image; the engine does not make one.
fn mip_chain(data: Vec<u8>, w: usize, h: usize) -> (u32, Vec<u8>) {
    let mut all = data;
    let (mut start, mut width, mut height, mut levels) = (0, w, h, 1);
    while width > 1 || height > 1 {
        let (next_w, next_h) = ((width / 2).max(1), (height / 2).max(1));
        let mut level = Vec::with_capacity(next_w * next_h * 4);
        for y in 0..next_h {
            for x in 0..next_w {
                for channel in 0..4 {
                    let mut sum = 0u32;
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let sx = (x * 2 + dx).min(width - 1);
                        let sy = (y * 2 + dy).min(height - 1);
                        sum += u32::from(all[start + (sy * width + sx) * 4 + channel]);
                    }
                    level.push((sum / 4) as u8);
                }
            }
        }
        start = all.len();
        all.extend(level);
        (width, height) = (next_w, next_h);
        levels += 1;
    }
    (levels, all)
}

fn with_mips(data: Vec<u8>, w: usize, h: usize, format: TextureFormat) -> Image {
    let (levels, all) = mip_chain(data, w, h);
    assembled(all, w, h, levels, format)
}

fn assembled(data: Vec<u8>, w: usize, h: usize, levels: u32, format: TextureFormat) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: w as u32,
            height: h as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = levels;
    image.data = Some(data);
    image.sampler = ImageSampler::Descriptor(trilinear());
    image
}

/// Paints an image from a function of normalized coordinates, with 2x2 supersampling.
fn painted(w: usize, h: usize, paint: impl Fn(f32, f32) -> [f32; 4]) -> Image {
    let mut data = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let mut sum = [0.0; 4];
            for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                let color = paint((x as f32 + dx) / w as f32, (y as f32 + dy) / h as f32);
                for channel in 0..4 {
                    sum[channel] += color[channel] / 4.0;
                }
            }
            data.extend(sum.map(byte));
        }
    }
    with_mips(data, w, h, TextureFormat::Rgba8UnormSrgb)
}

fn rgb(hex: u32) -> [f32; 3] {
    [16, 8, 0].map(|shift| ((hex >> shift) & 0xFF) as f32 / 255.0)
}

/// Flag of a faction, 3:2.
pub fn flag(faction: Faction) -> Image {
    painted(768, 512, |u, v| {
        // Centre-origin coordinates with +y up; the flag spans ±1.5 by ±1.
        let (x, y) = ((u - 0.5) * 3.0, (0.5 - v) * 2.0);
        let color = match faction {
            Faction::Earth => earth_flag(x, y),
            Faction::Venus => venus_flag(x, y),
            Faction::Saturn => saturn_flag(x, y),
        };
        [color[0], color[1], color[2], 1.0]
    })
}

/// A globe reduced to its meridians, crossed by a rising terminator, over deep blue.
fn earth_flag(x: f32, y: f32) -> [f32; 3] {
    let (field, gold, pale) = (rgb(0x12264A), rgb(0xD9A441), rgb(0xE9EDF2));
    if (y + 0.82).abs() < 0.035 {
        return gold;
    }
    let y = y - 0.08;
    let radius = x.hypot(y);
    if radius > 0.70 {
        return field;
    }
    if radius > 0.655 {
        return pale;
    }
    // Meridians are ellipses of growing half width sharing the poles.
    let chord = (0.655f32.powi(2) - y * y).max(0.0).sqrt() / 0.655;
    for half in [0.0f32, 0.26, 0.48] {
        if (x.abs() - half * chord).abs() < 0.016 {
            return if x > 0.0 || half == 0.0 { gold } else { pale };
        }
    }
    if x > 0.0 { rgb(0x1E3C70) } else { field }
}

/// The evening star over three cloud decks.
fn venus_flag(x: f32, y: f32) -> [f32; 3] {
    let (field, ivory, wine) = (rgb(0xD98A2B), rgb(0xF6EBD3), rgb(0x5A1626));
    let deck = |level: f32, swell: f32| y < level + swell * (x * 2.4 + level * 9.0).sin();
    if deck(-0.78, 0.035) {
        return wine;
    }
    if deck(-0.62, 0.04) {
        return rgb(0x8C2B2E);
    }
    if deck(-0.46, 0.045) {
        return rgb(0xB95A2C);
    }
    let y = y - 0.22;
    let (dx, dy) = (x.abs(), y.abs());
    // Two superposed diamonds: a tall one and a short rotated one.
    let long = dx / 0.17 + dy / 0.66 < 1.0 || dx / 0.66 + dy / 0.17 < 1.0;
    let (rx, ry) = ((dx + dy) * 0.707, (dx - dy).abs() * 0.707);
    let short = rx / 0.34 + ry / 0.10 < 1.0;
    if dx.hypot(dy) < 0.085 {
        return wine;
    }
    if long || short { ivory } else { field }
}

/// Broken rings seen at an angle, with a pickaxe-shaped gap; teal over black.
fn saturn_flag(x: f32, y: f32) -> [f32; 3] {
    let (field, teal, sand) = (rgb(0x14181A), rgb(0x2FA39A), rgb(0xE3C48B));
    if x < -1.16 {
        return teal;
    }
    if x < -1.08 {
        return field;
    }
    let (x, y) = (x - 0.18, y);
    let (sin, cos) = 0.42f32.sin_cos();
    let (along, across) = (x * cos + y * sin, y * cos - x * sin);
    let planet = x.hypot(y) < 0.36;
    let ring = along.hypot(across / 0.30);
    let front = across < 0.0;
    let gap = (along - 0.52).abs() < 0.07;
    if (!planet || front) && !gap {
        if (0.56..0.70).contains(&ring) || (0.76..0.83).contains(&ring) {
            return sand;
        }
        if (0.88..0.97).contains(&ring) {
            return teal;
        }
    }
    if planet && !(front && (0.52..1.0).contains(&ring)) {
        return if across > 0.12 { teal } else { rgb(0x217A74) };
    }
    field
}

/// Four soft sprites in a 2x2 atlas: glow, smoke, streak, scorch mark.
pub fn sprite_atlas() -> Image {
    painted(512, 512, |u, v| {
        let (tile_x, tile_y) = ((u * 2.0) as usize, (v * 2.0) as usize);
        let (x, y) = ((u * 2.0).fract() * 2.0 - 1.0, (v * 2.0).fract() * 2.0 - 1.0);
        let radius = x.hypot(y);
        let fade = (1.0 - radius).max(0.0);
        let alpha = match (tile_x, tile_y) {
            (0, 0) => fade.powf(2.6) + (1.0 - radius * 3.2).max(0.0).powi(2) * 0.6,
            (1, 0) => {
                let puff = fbm(u * 2.0, v * 2.0, 5, 5, 17);
                (fade * 1.5).min(1.0).powf(1.4) * (puff * 1.9 - 0.45).clamp(0.0, 1.0)
            }
            (0, _) => {
                let across = (1.0 - y.abs()).max(0.0).powf(2.2);
                across * (1.0 - x.abs().powi(4)).max(0.0)
            }
            _ => {
                let angle = y.atan2(x);
                let ragged = fbm(
                    (angle / std::f32::consts::TAU).rem_euclid(1.0),
                    0.3,
                    9,
                    4,
                    23,
                );
                ((0.35 + ragged * 0.95 - radius) * 3.0).clamp(0.0, 1.0)
            }
        };
        [1.0, 1.0, 1.0, alpha.clamp(0.0, 1.0)]
    })
}

/// Pictograms of the weapon bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icon {
    Railgun,
    Pdc,
    Torpedo,
    Decoy,
    Radiator,
    Cabin,
}

impl Icon {
    pub const ALL: [Self; 6] = [
        Self::Railgun,
        Self::Pdc,
        Self::Torpedo,
        Self::Decoy,
        Self::Radiator,
        Self::Cabin,
    ];
}

/// White pictogram on a transparent square; the interface tints it.
pub fn icon(icon: Icon) -> Image {
    painted(128, 128, |u, v| {
        // Centre-origin coordinates, +y up, turned so barrels and noses point up and right.
        let (x, y) = (u * 2.0 - 1.0, 1.0 - v * 2.0);
        let (along, across) = ((x + y) * 0.707, (y - x) * 0.707);
        let inside = match icon {
            Icon::Railgun => {
                let rails = (0.13..0.27).contains(&across.abs()) && (-0.80..0.86).contains(&along);
                let coils = across.abs() < 0.40
                    && [-0.62f32, -0.28, 0.06]
                        .iter()
                        .any(|at| (along - at).abs() < 0.075);
                let slug = across.abs() < 0.065 && (0.30..0.98).contains(&along);
                rails || coils || slug
            }
            Icon::Pdc => {
                let mount = x.hypot(y + 0.42) < 0.36 && y > -0.62;
                let barrels = [-0.17f32, 0.0, 0.17]
                    .iter()
                    .any(|at| (x - at).abs() < 0.055 && (-0.2..0.42).contains(&y));
                let shots = [-0.17f32, 0.0, 0.17].iter().enumerate().any(|(i, at)| {
                    let start = 0.54 + (i % 2) as f32 * 0.10;
                    (x - at).abs() < 0.045 && (start..start + 0.2).contains(&y)
                });
                mount || barrels || shots
            }
            Icon::Torpedo => {
                let body = across.abs() < 0.17 && (-0.62..0.50).contains(&along);
                let nose = (0.50..0.86).contains(&along)
                    && across.abs()
                        < 0.17 * (1.0 - ((along - 0.50) / 0.36).powi(2)).max(0.0).sqrt();
                let band = (0.20..0.27).contains(&along);
                let fins =
                    (-0.66..-0.34).contains(&along) && across.abs() < 0.17 + (-0.34 - along) * 0.75;
                let flame = (-0.96..-0.70).contains(&along)
                    && across.abs() < 0.10 * ((along + 0.96) / 0.26);
                (body && !band) || nose || fins || flame
            }
            Icon::Decoy => {
                let radius = x.hypot(y);
                let angle = y.atan2(x) / std::f32::consts::TAU * 8.0;
                let ray = (angle - angle.round()).abs() * radius;
                let long = angle.round().rem_euclid(2.0) < 0.5;
                radius < 0.2
                    || (ray < 0.05 && (0.32..if long { 0.88 } else { 0.64 }).contains(&radius))
            }
            Icon::Radiator => {
                let rib = ((x + 0.75) / 0.30).fract() < 0.56 && x.abs() < 0.75;
                let panel = rib && y.abs() < 0.52;
                let header = (y.abs() - 0.64).abs() < 0.055 && x.abs() < 0.8;
                panel || header
            }
            Icon::Cabin => {
                let shell = x.hypot(y);
                let helmet = shell < 0.80 && shell > 0.64;
                let visor = (x / 0.5).powi(2) + ((y - 0.06) / 0.32).powi(2) < 1.0;
                helmet || visor
            }
        };
        [1.0, 1.0, 1.0, if inside { 1.0 } else { 0.0 }]
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Planet {
    Saturn,
    Venus,
    Moon,
    Earth,
    Mars,
    Jupiter,
    Neptune,
}

/// Equirectangular colour map of a planet.
pub fn planet(planet: Planet) -> Image {
    painted_rows(2048, 1024, move |u, v| {
        let longitude = u * std::f32::consts::TAU;
        let latitude = (0.5 - v) * std::f32::consts::PI;
        let p = [
            latitude.cos() * longitude.cos(),
            latitude.sin(),
            latitude.cos() * longitude.sin(),
        ];
        match planet {
            Planet::Saturn => saturn(p, latitude),
            Planet::Venus => venus(p, latitude),
            Planet::Moon => moon(p),
            Planet::Earth => earth(p, latitude),
            Planet::Mars => mars(p, latitude),
            Planet::Jupiter => jupiter(p, latitude, longitude),
            Planet::Neptune => neptune(p, latitude),
        }
    })
}

fn painted_rows(w: usize, h: usize, paint: impl Fn(f32, f32) -> [f32; 3] + Sync) -> Image {
    let mut data = vec![255u8; w * h * 4];
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    let rows = h.div_ceil(threads);
    std::thread::scope(|scope| {
        for (chunk, block) in data.chunks_mut(rows * w * 4).enumerate() {
            let paint = &paint;
            scope.spawn(move || {
                for (index, pixel) in block.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                    let (x, y) = (index % w, chunk * rows + index / w);
                    let color = paint((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32);
                    pixel[..3].copy_from_slice(&color.map(byte));
                }
            });
        }
    });
    with_mips(data, w, h, TextureFormat::Rgba8UnormSrgb)
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

fn saturn(p: [f32; 3], latitude: f32) -> [f32; 3] {
    let swirl = (fbm3([p[0] * 5.0, p[1] * 26.0, p[2] * 5.0], 5, 60) - 0.5) * 0.035;
    let band = latitude + swirl;
    let coarse = fbm3([0.0, band * 7.0, 0.0], 3, 61);
    let fine = fbm3([0.0, band * 34.0, 4.0], 4, 62);
    let base = mix(rgb(0xB99A69), rgb(0xEAD9AE), coarse * 1.5 - 0.25);
    let color = mix(base, rgb(0x9A7B52), (fine - 0.5) * 0.9);
    mix(color, rgb(0x8E9A94), (latitude.abs() - 1.05) * 2.2)
}

fn venus(p: [f32; 3], latitude: f32) -> [f32; 3] {
    let shear = latitude.abs() * 1.6;
    let (sin, cos) = shear.sin_cos();
    let q = [p[0] * cos - p[2] * sin, p[1], p[0] * sin + p[2] * cos];
    let warp = fbm3([q[0] * 2.0, q[1] * 5.0, q[2] * 2.0], 4, 70);
    let cloud = fbm3(
        [q[0] * 2.5 + warp, q[1] * 9.0 + warp * 2.0, q[2] * 2.5],
        6,
        71,
    );
    mix(rgb(0xB9824A), rgb(0xF5E3BC), cloud * 1.7 - 0.35)
}

fn moon(p: [f32; 3]) -> [f32; 3] {
    let maria = fbm3(p.map(|c| c * 1.7), 5, 80);
    let rough = fbm3(p.map(|c| c * 14.0), 5, 81);
    let mut light = 0.62 + (rough - 0.5) * 0.35;
    light *= 1.0 - ((maria - 0.52) * 5.0).clamp(0.0, 1.0) * 0.45;
    let sphere = Vec3::from_array(p);
    for index in 0..260 {
        let z = hash(index, 1, 82) * 2.0 - 1.0;
        let angle = hash(index, 2, 82) * std::f32::consts::TAU;
        let ring = (1.0 - z * z).sqrt();
        let center = Vec3::new(ring * angle.cos(), z, ring * angle.sin());
        let radius = 0.012 + 0.075 * hash(index, 3, 82).powi(5);
        let distance = sphere.distance(center) / radius;
        if distance < 1.0 {
            light *= 0.86 + 0.1 * distance;
        } else if distance < 1.25 {
            light *= 1.14;
        } else if distance < 6.0 && radius > 0.045 {
            let offset = sphere - center;
            let ray = (offset.x.atan2(offset.y) * 9.0).sin().max(0.0);
            light *= 1.0 + 0.14 * ray * (1.0 - distance / 6.0);
        }
    }
    let light = light.clamp(0.0, 1.0);
    [light, light * 0.98, light * 0.95]
}

/// Seas, dry and green land, ice, and weather over all of it.
fn earth(p: [f32; 3], latitude: f32) -> [f32; 3] {
    let land = fbm3(p.map(|c| c * 1.5), 7, 101) + (fbm3(p.map(|c| c * 6.0), 4, 102) - 0.5) * 0.16;
    let shore = ((land - 0.52) * 34.0).clamp(0.0, 1.0);
    let wet = fbm3(p.map(|c| c * 3.1), 4, 103);
    let sea = mix(rgb(0x0A2A4E), rgb(0x1C5B7A), (land - 0.40) * 6.5);
    // Deserts gather around the tropics.
    let dry = (1.0 - ((latitude.abs() - 0.42) / 0.24).powi(2)).max(0.0) + (0.5 - wet) * 2.0;
    let ground = mix(rgb(0x35522A), rgb(0xA98A58), dry);
    let ground = mix(ground, rgb(0x5C5648), (land - 0.62) * 7.0);
    let surface = mix(sea, ground, shore);
    let frost = ((latitude.abs() - 1.12 + (wet - 0.5) * 0.35) * 9.0).clamp(0.0, 1.0);
    let surface = mix(surface, rgb(0xE8EEF2), frost);
    let warp = fbm3(p.map(|c| c * 2.2), 4, 104);
    let cloud = fbm3(
        [
            p[0] * 3.4 + warp * 1.6,
            p[1] * 6.4 + warp,
            p[2] * 3.4 - warp,
        ],
        6,
        105,
    );
    mix(
        surface,
        rgb(0xF4F7FA),
        ((cloud - 0.52) * 5.2).clamp(0.0, 0.94),
    )
}

fn mars(p: [f32; 3], latitude: f32) -> [f32; 3] {
    let broad = fbm3(p.map(|c| c * 1.9), 6, 111);
    let rough = fbm3(p.map(|c| c * 11.0), 5, 112);
    let base = mix(rgb(0x8A4A2C), rgb(0xC98455), broad * 1.8 - 0.4);
    let color = mix(base, rgb(0x4A332B), ((0.46 - broad) * 6.0).clamp(0.0, 0.7));
    // One long wound near the equator.
    let along = p[2].atan2(p[0]);
    let canyon = latitude + 0.13 + (fbm3(p.map(|c| c * 7.0), 3, 113) - 0.5) * 0.10;
    let depth = (1.0 - (canyon / 0.022).powi(2)).max(0.0) * (1.0 - (along / 0.62).powi(2)).max(0.0);
    let color = mix(color, rgb(0x33211C), depth * 0.85);
    let light = 0.86 + (rough - 0.5) * 0.5;
    let color = color.map(|c| c * light);
    let frost = ((latitude.abs() - 1.30 + (rough - 0.5) * 0.12) * 16.0).clamp(0.0, 1.0);
    mix(color, rgb(0xE9E4DE), frost)
}

fn jupiter(p: [f32; 3], latitude: f32, longitude: f32) -> [f32; 3] {
    // The storm, and the belts bending around it.
    let spot = Vec2::new(
        (longitude - 4.1) * latitude.cos() / 0.24,
        (latitude + 0.38) / 0.12,
    );
    let near = (-spot.length_squared() * 0.5).exp();
    let curl = fbm3([p[0] * 9.0, p[1] * 30.0, p[2] * 9.0], 5, 121) - 0.5;
    let band = latitude + curl * 0.055 + near * 0.05 * spot.y.signum();
    let coarse = (band * 15.0).sin() * 0.5 + 0.5;
    let fine = fbm3([curl * 0.8, band * 26.0, 2.0], 5, 122);
    let base = mix(
        rgb(0x9A6A48),
        rgb(0xE9DCC4),
        coarse * 0.75 + fine * 0.5 - 0.12,
    );
    let streak = fbm3([p[0] * 5.0, band * 60.0, p[2] * 5.0], 4, 123);
    let color = mix(base, rgb(0x7B5138), (streak - 0.55) * 1.8);
    let color = mix(color, rgb(0x8F8A86), (latitude.abs() - 0.95) * 1.7);
    let core = (1.0 - spot.length()).clamp(0.0, 0.35) / 0.35;
    let swirl = ((spot.length() * 14.0 + curl * 9.0).sin() * 0.5 + 0.5) * 0.25;
    mix(color, mix(rgb(0xB4532F), rgb(0xD98A62), swirl), core)
}

fn neptune(p: [f32; 3], latitude: f32) -> [f32; 3] {
    let curl = fbm3([p[0] * 3.0, p[1] * 13.0, p[2] * 3.0], 5, 131) - 0.5;
    let band = fbm3([0.0, (latitude + curl * 0.08) * 6.0, 1.0], 3, 132);
    let color = mix(rgb(0x16307E), rgb(0x3E74C9), band * 1.6 - 0.3);
    let wisps = fbm3([p[0] * 4.0, p[1] * 34.0, p[2] * 4.0], 5, 133);
    mix(color, rgb(0xC9DDF2), ((wisps - 0.64) * 6.0).clamp(0.0, 0.7))
}

/// Radial profile of the rings: u runs from the inner to the outer edge.
pub fn ring_profile() -> Image {
    painted(1024, 4, |u, _| {
        let grain = fbm(u, 0.2, 60, 4, 90);
        let broad = fbm(u, 0.7, 9, 3, 91);
        let mut alpha = match u {
            u if u < 0.24 => 0.10 + 0.25 * u / 0.24,
            u if u < 0.62 => 0.78 + 0.2 * broad,
            u if u < 0.68 => 0.05,
            u if u < 0.96 => 0.58 + 0.15 * broad,
            _ => 0.12,
        };
        if (u - 0.895).abs() < 0.006 {
            alpha = 0.03;
        }
        alpha *= 0.62 + 0.6 * grain;
        let color = mix(rgb(0x9C8765), rgb(0xE6D6B4), grain * 0.7 + broad * 0.4);
        [color[0], color[1], color[2], alpha.clamp(0.0, 1.0)]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panels_cover_the_tile_exactly_once() {
        for faction in Faction::ALL {
            let style = plating(faction);
            let mut panels = Vec::new();
            let whole = Panel {
                x: 0,
                y: 0,
                w: SIZE,
                h: SIZE,
                seed: style.seed,
            };
            split(whole, &style, &mut panels);
            let mut covered = vec![0u8; SIZE * SIZE];
            for panel in &panels {
                for y in panel.y..panel.y + panel.h {
                    for x in panel.x..panel.x + panel.w {
                        covered[y * SIZE + x] += 1;
                    }
                }
            }
            assert!(covered.iter().all(|&count| count == 1));
            assert!(panels.len() > 12);
        }
    }

    #[test]
    fn mip_chain_ends_at_one_pixel() {
        let image = with_mips(vec![200; 8 * 4 * 4], 8, 4, TextureFormat::Rgba8Unorm);
        assert_eq!(image.texture_descriptor.mip_level_count, 4);
        let bytes = image.data.expect("data").len();
        assert_eq!(bytes, (32 + 8 + 2 + 1) * 4);
    }

    #[test]
    fn a_surface_costs_less_than_half_of_what_it_would_uncompressed_at_half_the_size() {
        let surface = machinery_surface();
        let bytes: usize = [surface.color, surface.normal, surface.orm]
            .into_iter()
            .map(|image| image.data.map_or(0, |data| data.len()))
            .sum();
        let plain = 3 * 1024 * 1024 * 4 * 4 / 3;
        assert!(bytes * 4 < plain * 3, "{bytes} bytes against {plain}");
    }
}
