//! Small views of every place a battle can happen, painted from the same planets the sky uses.

use super::noise::{fbm3, hash};
use super::textures::{Planet, mix, painted_rows, rgb, surface_of};
use crate::sim::field::Place;
use bevy::prelude::*;

const SIZE: (usize, usize) = (288, 144);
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
        let color = surface_of(self.planet, spun.to_array());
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
            tank.unwrap_or_else(|| lone(globe(Planet::Earth, 0.42, -0.30, 0.68, 2.4)))
        }
        Place::Mars => lone(globe(Planet::Mars, 0.30, -0.10, 0.44, 1.3)),
        Place::Jupiter => lone(globe(Planet::Jupiter, 0.15, 0.10, 0.92, 2.5)),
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
                let veil = (1.0 - across / width).max(0.0) * (1.0 - along / 1.6).clamp(0.0, 1.0);
                let veil = if along < -0.2 { 0.0 } else { veil };
                let wisps = fbm3([along * 2.0, across * 14.0, 0.0], 4, 45);
                mix(stars(p), rgb(0x9FD0EA), veil * (0.35 + 0.8 * wisps))
            })
        }
    }
}

pub fn draw(place: Place) -> Image {
    let (w, h) = SIZE;
    painted_rows(w, h, move |u, v| {
        // The view spans ±1 across and ±0.5 up; four samples keep the edges clean.
        let mut sum = [0.0; 3];
        for (dx, dy) in [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)] {
            let p = Vec2::new((u + dx / w as f32) * 2.0 - 1.0, 0.5 - (v + dy / h as f32));
            let color = scene(place, p);
            for channel in 0..3 {
                sum[channel] += color[channel] / 4.0;
            }
        }
        sum
    })
}
