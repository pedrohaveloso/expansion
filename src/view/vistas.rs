//! Small views of every place a battle can happen, painted from the same planets the sky
//! uses. Painting takes a while, so they are shipped finished, in `assets/places.jpg`.

use super::textures::{unpack, with_mips};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

/// Every view, in pixels.
pub const SIZE: Vec2 = Vec2::new(768.0, 384.0);

/// One view under the other, in the order of `Place::ALL`.
static STRIP: &[u8] = include_bytes!("../../assets/places.jpg");

pub fn views() -> Vec<Image> {
    let (width, height) = (SIZE.x as usize, SIZE.y as usize);
    let texels = unpack(STRIP, "jpg").map_or_else(Vec::new, |(_, texels)| texels);
    let mut views: Vec<Image> = texels
        .chunks_exact(width * height * 4)
        .map(|view| with_mips(view.into(), width, height, TextureFormat::Rgba8UnormSrgb))
        .collect();
    views.resize_with(crate::sim::field::Place::ALL.len(), Image::default);
    views
}

#[cfg(test)]
mod tests {
    use super::super::noise::{fbm3, hash};
    use super::super::textures::{Planet, mix, planet_map, rgb};
    use super::*;
    use crate::sim::field::Place;
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension};
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, OnceLock};

    type Map = Arc<(UVec2, Vec<u8>)>;

    /// Colour of a planet at a point of the unit sphere, seen from outside.
    fn surface_of(planet: Planet, point: Vec3) -> Rgb {
        static MAPS: OnceLock<Mutex<HashMap<usize, Map>>> = OnceLock::new();
        let map = {
            let mut maps = MAPS.get_or_init(Default::default).lock().expect("maps");
            let read = || Arc::new(planet_map(planet).expect("a map"));
            maps.entry(planet as usize).or_insert_with(read).clone()
        };
        let east = -point.z.atan2(point.x);
        let u = (east / std::f32::consts::TAU).rem_euclid(1.0);
        let v = 0.5 - point.y.clamp(-1.0, 1.0).asin() / std::f32::consts::PI;
        let (size, texels) = &*map;
        // Averaged over what a pixel of the view covers.
        let spread = size.x as i32 / 2048;
        let (x, y) = ((u * size.x as f32) as i32, (v * size.y as f32) as i32);
        let mut sum = [0.0; 3];
        for (dx, dy) in [(0, 0), (spread, 0), (0, spread), (spread, spread)] {
            let x = (x + dx).rem_euclid(size.x as i32) as usize;
            let y = (y + dy).clamp(0, size.y as i32 - 1) as usize;
            let at = (y * size.x as usize + x) * 4;
            for channel in 0..3 {
                sum[channel] += f32::from(texels[at + channel]) / 255.0 / 4.0;
            }
        }
        sum
    }

    type Rgb = [f32; 3];

    /// Straight lines of light coming from the upper left, a little behind the viewer.
    const SUN: Vec3 = Vec3::new(-0.62, 0.55, 0.56);

    struct Globe {
        planet: Planet,
        center: Vec2,
        radius: f32,
        /// Longitude facing the viewer.
        turn: f32,
    }

    impl Globe {
        fn at(&self, p: Vec2) -> Option<Rgb> {
            let q = (p - self.center) / self.radius;
            let flat = q.length_squared();
            if flat > 1.0 {
                return None;
            }
            let normal = Vec3::new(q.x, q.y, (1.0 - flat).sqrt());
            let spun = Quat::from_rotation_y(self.turn) * normal;
            let color = surface_of(self.planet, spun);
            let light = (normal.dot(SUN) * 1.15).clamp(0.02, 1.0);
            Some(color.map(|c| c * light))
        }
    }

    fn stars(p: Vec2) -> Rgb {
        let cell = (p * 26.0).floor();
        let (x, y) = (cell.x as i32, cell.y as i32);
        let at = (cell + 0.2 + 0.6 * Vec2::new(hash(x, y, 7), hash(x, y, 8))) / 26.0;
        let bright = hash(x, y, 9);
        if bright > 0.90 && p.distance(at) < 0.0045 {
            [0.7; 3]
        } else {
            [0.012, 0.016, 0.026]
        }
    }

    /// Lumps of stone or ice: center, radius.
    fn rocks(p: Vec2, list: &[(f32, f32, f32)], tint: Rgb) -> Option<Rgb> {
        list.iter().rev().find_map(|&(x, y, radius)| {
            let q = (p - Vec2::new(x, y)) / radius;
            let lump = fbm3([q.x * 1.3 + x * 9.0, q.y * 1.3 + y * 9.0, 0.5], 3, 40);
            let flat = q.length() / (0.72 + 0.56 * lump);
            if flat > 1.0 {
                return None;
            }
            let normal = Vec3::new(q.x, q.y, (1.0 - flat * flat).sqrt()).normalize();
            let grain = fbm3([q.x * 5.0 + x, q.y * 5.0 + y, 1.5], 4, 41);
            let light = (normal.dot(SUN) * 1.1).clamp(0.03, 1.0) * (0.55 + 0.8 * grain);
            Some(tint.map(|c| c * light))
        })
    }

    /// Rings around a globe, seen from a little above; `front` picks the near half.
    fn rings(p: Vec2, globe: &Globe, front: bool) -> Option<Rgb> {
        let q = Vec2::from_angle(0.32).rotate(p - globe.center) / globe.radius;
        if (q.y < 0.0) != front {
            return None;
        }
        let out = Vec2::new(q.x, q.y / 0.26).length();
        let gap = (1.92..1.98).contains(&out);
        if !(1.25..2.35).contains(&out) || gap {
            return None;
        }
        let grain = fbm3([out * 14.0, 0.0, 0.0], 3, 42);
        Some(mix(rgb(0x6F5F46), rgb(0xE2D0AC), grain * 1.3 - 0.1))
    }

    fn scene(place: Place, p: Vec2) -> Rgb {
        let stone = rgb(0x9A8D7C);
        let globe = |planet, x: f32, y: f32, radius: f32, turn: f32| Globe {
            planet,
            center: Vec2::new(x, y),
            radius,
            turn,
        };
        let lone = |globe: Globe| globe.at(p).unwrap_or_else(|| stars(p));
        match place {
            Place::Saturn => {
                let globe = globe(Planet::Saturn, 0.02, 0.02, 0.27, 0.0);
                rings(p, &globe, true)
                    .or_else(|| globe.at(p))
                    .or_else(|| rings(p, &globe, false))
                    .unwrap_or_else(|| stars(p))
            }
            Place::Rings => {
                let blocks = [
                    (-0.72, 0.16, 0.10),
                    (-0.20, 0.24, 0.05),
                    (0.55, 0.20, 0.07),
                    (0.05, -0.05, 0.13),
                    (0.82, -0.16, 0.16),
                    (-0.50, -0.26, 0.20),
                    (0.30, -0.36, 0.11),
                ];
                rocks(p, &blocks, rgb(0xCFE0EA)).unwrap_or_else(|| {
                    // The disc itself runs to the horizon.
                    let depth = (0.30 - p.y).max(0.0);
                    if depth <= 0.0 {
                        return stars(p);
                    }
                    let along = p.x / (depth + 0.12) * 0.6 + 1.2 / (depth + 0.08);
                    let grain = fbm3([along * 2.2, 0.0, 0.0], 4, 43);
                    mix(rgb(0x2B261F), rgb(0xA9977A), grain * 1.4 - 0.25).map(|c| c * 0.62)
                })
            }
            Place::Venus => lone(globe(Planet::Venus, 0.25, -0.62, 1.0, 1.0)),
            Place::Moon => lone(globe(Planet::Moon, -0.35, -0.35, 0.66, 0.6)),
            Place::Earth => {
                let tanks = [
                    (-0.70, 0.18, 0.13),
                    (-0.46, -0.10, 0.17),
                    (-0.82, -0.28, 0.12),
                ];
                let tank = tanks.iter().find_map(|&(x, y, radius)| {
                    let q = (p - Vec2::new(x, y)) / radius;
                    let flat = q.length_squared();
                    (flat < 1.0).then(|| {
                        let normal = Vec3::new(q.x, q.y, (1.0 - flat).sqrt());
                        let band = if q.y.abs() < 0.16 { 0.55 } else { 1.0 };
                        rgb(0xD8DCE0).map(|c| c * band * (normal.dot(SUN) * 1.1).clamp(0.04, 1.0))
                    })
                });
                tank.unwrap_or_else(|| lone(globe(Planet::Earth, 0.42, -0.30, 0.68, 3.9)))
            }
            Place::Mars => lone(globe(Planet::Mars, 0.30, -0.10, 0.44, 3.4)),
            Place::Jupiter => lone(globe(Planet::Jupiter, 0.15, 0.10, 0.92, 3.87)),
            Place::Belt => {
                let field = [
                    (0.78, 0.30, 0.05),
                    (-0.10, 0.34, 0.05),
                    (-0.80, 0.24, 0.08),
                    (0.42, 0.18, 0.10),
                    (0.86, -0.20, 0.14),
                    (0.12, -0.34, 0.09),
                    (-0.32, -0.02, 0.26),
                ];
                rocks(p, &field, stone).unwrap_or_else(|| stars(p))
            }
            Place::Graveyard => {
                // Plates torn from hulls, against a very distant blue.
                let plates = [
                    (-0.55, 0.05, 0.34, 0.07, 0.5),
                    (-0.12, -0.22, 0.22, 0.05, -0.7),
                    (0.12, 0.24, 0.12, 0.05, 1.1),
                    (-0.82, -0.28, 0.12, 0.06, -0.2),
                ];
                let plate = plates.iter().find_map(|&(x, y, long, thick, turn)| {
                    let q = Vec2::from_angle(-turn).rotate(p - Vec2::new(x, y));
                    let ragged = fbm3([q.x * 16.0, x * 7.0, y * 3.0], 3, 44) * 0.09;
                    let inside = q.x.abs() < long - ragged && q.y.abs() < thick - ragged * 0.35;
                    inside.then(|| {
                        let rib = if (q.x * 22.0).fract().abs() < 0.16 {
                            0.5
                        } else {
                            1.0
                        };
                        let light = 0.59 + 0.25 * q.y / thick;
                        rgb(0x8C8880).map(|c| c * light * rib)
                    })
                });
                plate.unwrap_or_else(|| lone(globe(Planet::Neptune, 0.66, 0.08, 0.20, 0.4)))
            }
            Place::Comet => {
                let core = [(-0.42, -0.08, 0.24)];
                rocks(p, &core, rgb(0xC4D6E2)).unwrap_or_else(|| {
                    // The tail spreads away from the light.
                    let q = p - Vec2::new(-0.42, -0.08);
                    let along = q.dot(Vec2::new(0.96, 0.28));
                    let across = q.perp_dot(Vec2::new(0.96, 0.28)).abs();
                    let width = 0.16 + along.max(0.0) * 0.32;
                    let veil =
                        (1.0 - across / width).max(0.0) * (1.0 - along / 1.6).clamp(0.0, 1.0);
                    let veil = if along < -0.2 { 0.0 } else { veil };
                    let wisps = fbm3([along * 2.0, across * 14.0, 0.0], 4, 45);
                    mix(stars(p), rgb(0x9FD0EA), veil * (0.35 + 0.8 * wisps))
                })
            }
        }
    }

    fn draw(place: Place) -> Vec<u8> {
        const SIDE: i32 = 3;
        let mut bytes = Vec::new();
        for y in 0..SIZE.y as i32 {
            for x in 0..SIZE.x as i32 {
                // The view spans ±1 across and ±0.5 up; the samples keep the edges clean.
                let mut sum = [0.0; 3];
                for sample in 0..SIDE * SIDE {
                    let shift = |step: i32| (step as f32 + 0.5) / SIDE as f32;
                    let (dx, dy) = (shift(sample % SIDE), shift(sample / SIDE));
                    let p = Vec2::new(
                        (x as f32 + dx) / SIZE.x * 2.0 - 1.0,
                        0.5 - (y as f32 + dy) / SIZE.y,
                    );
                    let color = scene(place, p);
                    for channel in 0..3 {
                        sum[channel] += color[channel] / (SIDE * SIDE) as f32;
                    }
                }
                bytes.extend(sum.map(|c| (c.clamp(0.0, 1.0) * 255.0) as u8));
                bytes.push(255);
            }
        }
        bytes
    }

    fn draw_all() -> Vec<Vec<u8>> {
        std::thread::scope(|scope| {
            let jobs = Place::ALL.map(|place| scope.spawn(move || draw(place)));
            jobs.map(|job| job.join().expect("drawn")).into()
        })
    }

    /// Paints the views again: `cargo test --lib pack_places -- --ignored`.
    #[test]
    #[ignore = "writes assets/places.jpg"]
    fn pack_places() {
        let views = draw_all();
        let strip = Image::new(
            Extent3d {
                width: SIZE.x as u32,
                height: SIZE.y as u32 * views.len() as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            views.concat(),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::all(),
        );
        let strip = strip.try_into_dynamic().expect("picture").into_rgb8();
        strip.save("assets/places.jpg").expect("saved");
    }

    #[test]
    fn shipped_views_show_the_places_as_they_are() {
        for ((place, fresh), view) in Place::ALL.into_iter().zip(draw_all()).zip(views()) {
            let bytes = view.data.expect("data");
            let gap: u64 = fresh
                .iter()
                .zip(&bytes)
                .map(|(a, b)| u64::from(a.abs_diff(*b)))
                .sum();
            assert!(
                (gap as f64) < fresh.len() as f64 * 5.0,
                "run pack_places, {place:?} changed"
            );
        }
    }
}
