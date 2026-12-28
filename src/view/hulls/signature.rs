//! Weapons made for one ship each. They share the tools and the mounts of the arsenal and
//! nothing of its shapes: whoever sees one should know which ship it is on.

use super::arsenal::{COPPER, Fins, LENS, bell, body, fins, ogive, shaped};
use super::{Colors, Section, scaled, v};
use crate::sim::arms::{Missile, Rail, Special};
use crate::view::meshes::Paint;
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const HOLE: Paint = [0.03; 3];

pub fn missile(s: &mut Section, model: Missile, paint: &Colors) {
    match model {
        // Seven warheads packed in a drum, with the engine of something larger.
        Missile::Tufao => {
            for round in 0..7 {
                let at = if round == 0 {
                    Vec2::ZERO
                } else {
                    Vec2::from_angle(round as f32 * TAU / 6.0) * 0.64
                };
                let front = if round == 0 { -3.9 } else { -3.5 };
                s.at(Transform::from_xyz(at.x, at.y, 0.0), |s| {
                    let gold = paint.accent;
                    body(
                        s,
                        &shaped(ogive(front, 1.0, 0.30), &[(-1.7, 0.30), (-1.5, 0.30)]),
                        &[gold, gold, gold, gold, paint.main],
                    );
                });
            }
            let drum = [
                (-1.7, 0.0),
                (-1.7, 1.02),
                (-1.3, 1.08),
                (-0.7, 1.08),
                (-0.5, 1.0),
                (2.5, 1.0),
                (3.0, 0.74),
            ];
            let tones = [
                paint.dark,
                paint.second,
                paint.second,
                paint.accent,
                paint.main,
                paint.second,
            ];
            body(s, &drum, &tones);
            let shape = Fins {
                count: 6,
                root: [1.7, 2.8],
                tip: [2.2, 2.8],
                span: [0.95, 1.36],
            };
            fins(s, &shape, paint.metal);
            bell(s, 3.0, 0.5, 0.68, paint);
        }
        // A glider painted like the sky it crosses: two long wings and no bright part.
        Missile::Calmaria => {
            let grey = scaled(paint.dark, 1.8);
            let hull = [
                (-3.4, 0.0),
                (-3.0, 0.30),
                (-2.2, 0.48),
                (-0.6, 0.55),
                (1.6, 0.50),
                (2.7, 0.30),
            ];
            body(s, &hull, &[paint.dark, grey, paint.dark, grey, paint.dark]);
            for side in [-1.0f32, 1.0] {
                s.hull.block(
                    v(side * 1.05, 0.0, 0.5),
                    v(0.75, 0.05, 0.55),
                    0.03,
                    paint.dark,
                );
                s.hull
                    .block(v(side * 1.75, 0.18, 0.95), v(0.05, 0.24, 0.35), 0.02, grey);
            }
            s.hull
                .block(v(0.0, 0.55, 1.9), v(0.04, 0.42, 0.5), 0.02, paint.dark);
            // Cooled exhaust: a slot instead of a bell.
            s.machinery
                .block(v(0.0, 0.0, 2.75), v(0.34, 0.10, 0.14), 0.03, HOLE);
        }
        // Three needles that share one tail.
        Missile::Quimera => {
            for head in 0..3 {
                let turn = head as f32 * TAU / 3.0 + FRAC_PI_2;
                let at = Vec2::from_angle(turn) * 0.42;
                let front = -3.7 + head as f32 * 0.35;
                s.at(Transform::from_xyz(at.x, at.y, 0.0), |s| {
                    let needle = [
                        (front, 0.0),
                        (front + 0.9, 0.20),
                        (front + 2.0, 0.28),
                        (0.9, 0.24),
                    ];
                    let tone = [paint.accent, paint.second, paint.main][head];
                    body(s, &needle, &[paint.metal, tone, tone]);
                });
                let shape = Fins {
                    count: 1,
                    root: [-0.8, 0.8],
                    tip: [0.3, 0.9],
                    span: [0.6, 1.25],
                };
                s.at(
                    Transform::from_rotation(Quat::from_rotation_z(
                        turn - FRAC_PI_2 - std::f32::consts::FRAC_PI_4,
                    )),
                    |s| fins(s, &shape, paint.accent),
                );
            }
            let tail = [(0.4, 0.0), (0.7, 0.62), (1.1, 0.66), (2.6, 0.5), (2.9, 0.4)];
            body(
                s,
                &tail,
                &[paint.dark, paint.second, paint.main, paint.dark],
            );
            bell(s, 2.9, 0.3, 0.46, paint);
        }
        // A body in links, each with vanes of its own, that never flies straight.
        Missile::Jararaca => {
            let mut profile = vec![(-3.2, 0.0), (-2.7, 0.24), (-2.5, 0.30)];
            for link in 0..5 {
                let z = -2.4 + link as f32 * 0.92;
                profile.extend([
                    (z, 0.34),
                    (z + 0.66, 0.34),
                    (z + 0.72, 0.22),
                    (z + 0.86, 0.22),
                ]);
            }
            let count = profile.len();
            s.hull.lathe(&profile, 22, |at| match at {
                0 | 1 => paint.accent,
                at if at + 1 == count => paint.dark,
                at if at < 3 => paint.metal,
                at => match (at - 3) % 4 {
                    0 if (at - 3) / 4 % 2 == 0 => paint.second,
                    0 => paint.main,
                    _ => paint.dark,
                },
            });
            for link in 0..5 {
                let z = -2.3 + link as f32 * 0.92;
                let shape = Fins {
                    count: 2,
                    root: [z, z + 0.5],
                    tip: [z + 0.3, z + 0.55],
                    span: [0.3, 0.85],
                };
                let turn = Quat::from_rotation_z(link as f32 * FRAC_PI_2);
                s.at(Transform::from_rotation(turn), |s| {
                    fins(s, &shape, paint.accent);
                });
            }
            bell(s, 2.2, 0.2, 0.34, paint);
        }
        // A crate of ten rounds with an engine welded to it.
        Missile::Avalanche => {
            for round in 0..10 {
                let x = (round % 5) as f32 * 0.46 - 0.92;
                let y = (round / 5) as f32 * 0.52 - 0.26;
                s.at(Transform::from_xyz(x, y, 0.0), |s| {
                    let tone = if round % 2 == 0 {
                        paint.accent
                    } else {
                        paint.second
                    };
                    body(
                        s,
                        &shaped(ogive(-2.9, 0.5, 0.20), &[(-0.4, 0.20)]),
                        &[tone, tone, tone, tone, paint.main],
                    );
                });
            }
            for z in [-1.9f32, -0.9] {
                s.machinery
                    .block(v(0.0, 0.0, z), v(1.25, 0.60, 0.12), 0.05, paint.dark);
            }
            s.hull
                .block(v(0.0, 0.0, 0.5), v(1.2, 0.62, 0.95), 0.16, paint.main);
            for x in [-0.6f32, 0.6] {
                s.at(Transform::from_xyz(x, 0.0, 0.0), |s| {
                    let tank = [(1.3, 0.0), (1.3, 0.5), (2.5, 0.5), (2.8, 0.36)];
                    body(s, &tank, &[paint.dark, paint.accent, paint.dark]);
                    bell(s, 2.8, 0.28, 0.42, paint);
                });
            }
        }
        // A pile driver: a square ram on four columns.
        _ => {
            s.hull
                .block(v(0.0, 0.0, -2.6), v(0.86, 0.86, 0.75), 0.10, paint.metal);
            s.hull
                .block(v(0.0, 0.0, -3.45), v(0.60, 0.60, 0.22), 0.05, paint.dark);
            for x in [-0.62f32, 0.62] {
                for y in [-0.62f32, 0.62] {
                    s.machinery
                        .pipe(v(x, y, -1.9), v(x, y, 1.6), 0.15, 10, paint.second);
                }
            }
            for z in [-1.1f32, 0.2] {
                s.hull
                    .block(v(0.0, 0.0, z), v(0.92, 0.92, 0.16), 0.05, paint.accent);
            }
            let core = [(-1.8, 0.0), (-1.8, 0.44), (1.2, 0.44)];
            body(s, &core, &[paint.dark, paint.main]);
            let tail = [(1.2, 0.0), (1.2, 0.96), (2.4, 0.96), (2.8, 0.66)];
            body(s, &tail, &[paint.dark, paint.main, paint.dark]);
            bell(s, 2.8, 0.46, 0.66, paint);
        }
    }
}

/// Coils, their half width and height, half gap between the rails, half width of the housing.
pub fn frame(model: Rail) -> (usize, f32, f32, f32, f32) {
    match model {
        Rail::Meridiano => (11, 1.30, 1.05, 0.74, 2.9),
        Rail::Moncao => (6, 0.62, 0.44, 0.34, 1.9),
        Rail::Tridente => (6, 0.60, 0.46, 0.34, 2.4),
        Rail::Alabarda => (20, 0.62, 0.62, 0.34, 1.9),
        Rail::Leque => (9, 0.74, 0.74, 0.44, 1.7),
        Rail::Sabre => (14, 0.44, 0.44, 0.24, 1.8),
        Rail::Mo => (4, 1.80, 1.50, 1.02, 3.1),
        Rail::Saraiva => (3, 1.30, 1.10, 0.74, 2.6),
        _ => (4, 1.25, 1.05, 0.70, 2.6),
    }
}

/// What sets one of these railguns apart, over the housing and the rails.
pub fn rail(s: &mut Section, model: Rail, paint: &Colors) {
    let house = frame(model).4;
    match model {
        // Held by four recoil cylinders and a frame at the muzzle.
        Rail::Meridiano => {
            for x in [house * 0.72, -house * 0.72] {
                for y in [0.95f32, -0.55] {
                    s.machinery
                        .pipe(v(x, y, -1.0), v(x * 0.8, y, -7.4), 0.30, 12, paint.accent);
                }
            }
            for z in [-7.5f32, -13.4] {
                s.hull
                    .block(v(0.0, 1.35, z), v(1.75, 0.20, 0.34), 0.08, paint.second);
                s.hull
                    .block(v(0.0, -1.15, z), v(1.75, 0.20, 0.34), 0.08, paint.second);
                for x in [1.65f32, -1.65] {
                    s.hull
                        .block(v(x, 0.1, z), v(0.20, 1.35, 0.34), 0.08, paint.second);
                }
            }
        }
        // Two drums feed it, and fins carry the heat of so many shots.
        Rail::Moncao => {
            for x in [1.45f32, -1.45] {
                s.hull
                    .pipe(v(x, 0.9, 2.6), v(x, 0.9, -1.4), 0.92, 20, paint.accent);
                s.machinery
                    .pipe(v(x, 0.9, -1.4), v(x * 0.4, 0.5, -3.0), 0.26, 10, paint.dark);
            }
            for fin in 0..9 {
                let z = -4.6 - fin as f32 * 0.9;
                s.machinery
                    .block(v(0.0, 0.1, z), v(1.05, 0.86, 0.05), 0.02, paint.metal);
            }
        }
        // Three pairs of rails side by side.
        Rail::Tridente => {
            for x in [1.35f32, -1.35] {
                for y in [0.30f32, -0.10] {
                    s.machinery
                        .block(v(x, y, -7.2), v(0.16, 0.10, 5.6), 0.03, paint.metal);
                }
                for coil in 0..5 {
                    let z = -3.4 - coil as f32 * 1.9;
                    let tone = if coil % 2 == 0 {
                        paint.accent
                    } else {
                        paint.dark
                    };
                    s.machinery
                        .block(v(x, 0.1, z), v(0.52, 0.42, 0.34), 0.08, tone);
                }
            }
            s.hull
                .block(v(0.0, 0.1, -3.0), v(2.0, 0.62, 0.4), 0.12, paint.main);
        }
        // A blade along the barrel, like the pole arm.
        Rail::Alabarda => {
            for (z, tall, long) in [(-5.4f32, 0.95f32, 2.0f32), (-10.2, 0.62, 2.6)] {
                s.hull.block(
                    v(0.0, 0.7 + tall, z),
                    v(0.07, tall, long),
                    0.03,
                    paint.second,
                );
                s.hull.block(
                    v(0.0, -0.5 - tall * 0.6, z),
                    v(0.07, tall * 0.6, long),
                    0.03,
                    paint.accent,
                );
            }
            for x in [1.0f32, -1.0] {
                s.machinery.pipe(
                    v(x, 0.4, 0.0),
                    v(x * 0.75, 0.2, -8.0),
                    0.16,
                    10,
                    paint.metal,
                );
            }
        }
        // Five mouths in a row.
        Rail::Leque => {
            s.hull
                .block(v(0.0, 0.1, -12.7), v(1.5, 0.52, 0.85), 0.16, paint.second);
            for mouth in 0..5 {
                let x = mouth as f32 * 0.56 - 1.12;
                s.machinery
                    .pipe(v(x, 0.1, -13.2), v(x, 0.1, -13.95), 0.21, 12, HOLE);
                s.machinery.pipe(
                    v(x * 0.3, 0.75, -4.0),
                    v(x, 0.4, -12.2),
                    0.07,
                    6,
                    paint.accent,
                );
            }
        }
        // A second barrel under the first.
        Rail::Sabre => {
            s.machinery.pipe(
                v(0.0, -0.95, -1.4),
                v(0.0, -0.95, -13.8),
                0.30,
                14,
                paint.metal,
            );
            for ring in 0..7 {
                let z = -3.0 - ring as f32 * 1.55;
                s.machinery.at(Transform::from_xyz(0.0, -0.95, z), |b| {
                    b.lathe(
                        &[(-0.18, 0.0), (-0.18, 0.48), (0.18, 0.48), (0.18, 0.0)],
                        16,
                        |_| {
                            if ring % 2 == 0 {
                                paint.accent
                            } else {
                                paint.dark
                            }
                        },
                    );
                });
            }
            s.hull
                .block(v(0.0, -0.42, -6.8), v(0.09, 0.30, 4.6), 0.03, paint.second);
        }
        // Millstones: four wheels thicker than most turrets.
        Rail::Mo => {
            for wheel in 0..4 {
                let z = -3.6 - wheel as f32 * 2.7;
                s.hull.at(Transform::from_xyz(0.0, 0.1, z), |b| {
                    b.lathe(
                        &[
                            (-0.55, 1.2),
                            (-0.55, 2.15),
                            (-0.35, 2.3),
                            (0.35, 2.3),
                            (0.55, 2.15),
                            (0.55, 1.2),
                        ],
                        20,
                        |segment| match segment {
                            2 => paint.accent,
                            1 | 3 => paint.dark,
                            _ => paint.main,
                        },
                    );
                });
            }
        }
        // A wheel of sixteen mouths.
        Rail::Saraiva => {
            s.hull.at(Transform::from_xyz(0.0, 0.1, 0.0), |b| {
                b.lathe(
                    &[
                        (-13.6, 0.0),
                        (-13.6, 1.75),
                        (-13.3, 1.9),
                        (-12.0, 1.9),
                        (-11.4, 1.1),
                    ],
                    24,
                    |segment| match segment {
                        0 => paint.dark,
                        2 => paint.accent,
                        _ => paint.second,
                    },
                );
            });
            for mouth in 0..16 {
                let (ring, spot, of) = if mouth < 5 {
                    (0.62, mouth, 5)
                } else {
                    (1.32, mouth - 5, 11)
                };
                let at = Vec2::from_angle(spot as f32 * TAU / of as f32) * ring;
                s.machinery.pipe(
                    v(at.x, 0.1 + at.y, -13.5),
                    v(at.x, 0.1 + at.y, -13.8),
                    0.22,
                    10,
                    HOLE,
                );
            }
        }
        // Four heavy barrels chained together.
        _ => {
            for x in [0.85f32, -0.85] {
                for y in [0.80f32, -0.60] {
                    s.machinery
                        .pipe(v(x, y, -2.0), v(x, y, -13.8), 0.42, 14, paint.metal);
                    s.machinery
                        .pipe(v(x, y, -13.2), v(x, y, -13.85), 0.30, 12, HOLE);
                }
            }
            for z in [-4.5f32, -8.5, -12.6] {
                s.hull
                    .block(v(0.0, 0.1, z), v(1.55, 1.40, 0.28), 0.10, paint.accent);
            }
        }
    }
}

pub fn special(s: &mut Section, model: Special, paint: &Colors) {
    match model {
        // An eye with a crown of cooling fins, open like a sunrise.
        Special::Alvorada => {
            eye(s, v(0.0, 1.15, 0.0), 1.02, 0.66, paint);
            for ray in 0..9 {
                let turn = Quat::from_rotation_z((ray as f32 - 4.0) * 0.36);
                let seat = Transform::from_xyz(0.0, 1.15, 0.55).with_rotation(turn);
                s.machinery.at(seat, |b| {
                    b.block(v(0.0, 1.42, 0.0), v(0.10, 0.46, 0.55), 0.03, paint.metal);
                    b.block(v(0.0, 1.86, 0.0), v(0.13, 0.07, 0.6), 0.03, paint.accent);
                });
            }
        }
        // A long telescope: what it loses in force it makes up in distance.
        Special::Vesper => {
            let axis = 1.1;
            s.hull
                .block(v(0.0, 0.55, 0.5), v(0.62, 0.55, 0.8), 0.18, paint.main);
            s.machinery.at(Transform::from_xyz(0.0, axis, 0.0), |b| {
                b.barrel(
                    &[
                        (1.3, 0.0),
                        (1.3, 0.44),
                        (-1.2, 0.44),
                        (-1.35, 0.60),
                        (-3.6, 0.66),
                        (-3.6, 0.56),
                        (-3.3, 0.54),
                    ],
                    24,
                    |segment| match segment {
                        3 => paint.second,
                        4 | 5 => paint.dark,
                        _ => paint.metal,
                    },
                );
            });
            s.glow.at(Transform::from_xyz(0.0, axis, 0.0), |b| {
                b.barrel(&[(-3.54, 0.56), (-3.59, 0.0)], 24, |_| LENS);
            });
            for z in [-1.6f32, -2.5, -3.3] {
                s.hull.at(Transform::from_xyz(0.0, axis, z), |b| {
                    b.lathe(&[(-0.08, 0.68), (0.0, 0.74), (0.08, 0.68)], 24, |_| {
                        paint.accent
                    });
                });
            }
        }
        // The door of a furnace, with bellows on both sides.
        Special::Forja => {
            s.hull
                .block(v(0.0, 1.0, 0.2), v(1.15, 0.95, 1.0), 0.16, paint.main);
            s.machinery
                .block(v(0.0, 1.0, -0.95), v(0.95, 0.80, 0.28), 0.10, paint.dark);
            s.machinery
                .pipe(v(0.0, 1.0, -1.1), v(0.0, 1.0, -1.75), 0.62, 18, paint.metal);
            s.glow
                .pipe(v(0.0, 1.0, -1.7), v(0.0, 1.0, -1.8), 0.44, 16, LENS);
            for x in [1.35f32, -1.35] {
                for fold in 0..5 {
                    let z = -0.4 + fold as f32 * 0.34;
                    s.hull
                        .block(v(x, 0.95, z), v(0.24, 0.62, 0.11), 0.04, paint.accent);
                }
            }
            for x in [-0.5f32, 0.5] {
                s.machinery
                    .pipe(v(x, 1.9, 0.5), v(x, 2.7, 0.7), 0.22, 12, paint.dark);
            }
        }
        // A mortar as wide as it is long.
        Special::Geleira | Special::Vulcao => mortar(s, model, paint),
        // A thrower on two arms, with the magnets in cages.
        Special::Catapulta | Special::Falange => thrower(s, model, paint),
        // A honeycomb of thin tubes.
        Special::Revoada => {
            for side in [-1.0f32, 1.0] {
                let x = side * 0.78;
                s.hull
                    .block(v(x, 0.95, 0.0), v(0.66, 0.66, 1.15), 0.12, paint.main);
                s.hull.block(
                    v(side * 1.52, 0.95, 0.45),
                    v(0.06, 0.52, 1.0),
                    0.03,
                    paint.accent,
                );
                for tube in 0..8 {
                    let at = v(
                        x + (tube % 3) as f32 * 0.38 - 0.38 + (tube / 3 % 2) as f32 * 0.10,
                        0.57 + (tube / 3) as f32 * 0.38,
                        -1.15,
                    );
                    s.machinery
                        .pipe(at, at - Vec3::Z * 0.12, 0.15, 10, paint.dark);
                    s.hull.at(Transform::from_translation(at), |b| {
                        b.lathe(&[(-0.24, 0.0), (-0.12, 0.10)], 10, |_| paint.accent);
                    });
                }
            }
            s.machinery
                .pipe(v(-0.3, 0.95, 0.3), v(0.3, 0.95, 0.3), 0.3, 12, paint.metal);
        }
        // Five barrels full of nails.
        _ => {
            for tube in 0..5 {
                let x = tube as f32 * 0.72 - 1.44;
                let y = 0.95 + if tube % 2 == 0 { 0.0 } else { 0.42 };
                let tone = if tube % 2 == 0 {
                    paint.main
                } else {
                    paint.second
                };
                s.hull.pipe(v(x, y, 1.1), v(x, y, -1.3), 0.40, 16, tone);
                s.machinery
                    .pipe(v(x, y, -1.3), v(x, y, -1.42), 0.36, 14, paint.dark);
                for nail in 0..5 {
                    let at = Vec2::from_angle(nail as f32 * TAU / 5.0) * 0.20;
                    s.machinery.pipe(
                        v(x + at.x, y + at.y, -1.4),
                        v(x + at.x, y + at.y, -1.72),
                        0.045,
                        6,
                        paint.metal,
                    );
                }
            }
            for z in [-0.7f32, 0.6] {
                s.machinery
                    .block(v(0.0, 1.1, z), v(1.95, 0.10, 0.14), 0.04, paint.accent);
            }
            s.hull
                .block(v(0.0, 0.35, 0.0), v(1.3, 0.35, 0.9), 0.12, paint.dark);
        }
    }
}

/// Ball in a fork, with its glass towards -Z.
fn eye(s: &mut Section, at: Vec3, ball: f32, lens: f32, paint: &Colors) {
    for x in [ball + 0.12, -ball - 0.12] {
        s.hull
            .block(v(x, 0.72, 0.1), v(0.15, 0.72, 0.6), 0.08, paint.main);
    }
    s.hull.sphere(at, ball, 18, |row| {
        if row % 4 == 0 {
            paint.accent
        } else {
            paint.second
        }
    });
    let mouth = -ball * 1.12;
    s.machinery.at(Transform::from_translation(at), |b| {
        b.barrel(
            &[
                (-ball * 0.4, lens * 1.25),
                (mouth, lens * 1.25),
                (mouth, lens),
                (mouth + 0.1, lens * 0.96),
            ],
            24,
            |_| paint.dark,
        );
    });
    s.glow.at(Transform::from_translation(at), |b| {
        b.barrel(&[(mouth + 0.1, lens), (mouth + 0.05, 0.0)], 24, |_| LENS);
    });
}

fn mortar(s: &mut Section, model: Special, paint: &Colors) {
    let earth = model == Special::Geleira;
    let (bore, reach, wide) = if earth {
        (0.62, 4.0, 1.45)
    } else {
        (0.86, 3.1, 1.65)
    };
    s.hull
        .block(v(0.0, 0.7, 0.4), v(wide, 0.70, 1.3), 0.24, paint.main);
    s.machinery.at(Transform::from_xyz(0.0, 1.05, 0.0), |b| {
        b.barrel(
            &[
                (0.9, 0.0),
                (0.9, bore * 1.35),
                (-reach * 0.35, bore * 1.55),
                (-reach * 0.35, bore * 1.22),
                (-reach + 0.5, bore * 1.22),
                (-reach + 0.5, bore * 1.5),
                (-reach, bore * 1.5),
                (-reach, bore),
                (-reach + 0.8, bore * 0.9),
                (-reach + 0.8, 0.0),
            ],
            24,
            |segment| match segment {
                1 => paint.second,
                4 | 5 => paint.accent,
                7 | 8 => HOLE,
                _ => paint.metal,
            },
        );
    });
    if earth {
        // Shells on a rail along each side.
        for side in [-1.0f32, 1.0] {
            for shell in 0..3 {
                let z = 1.2 - shell as f32 * 0.85;
                s.at(Transform::from_xyz(side * 1.62, 0.95, z), |s| {
                    body(
                        s,
                        &shaped(ogive(-0.42, 0.4, 0.30), &[(0.34, 0.30), (0.34, 0.0)]),
                        &[
                            paint.accent,
                            paint.accent,
                            paint.accent,
                            paint.accent,
                            paint.metal,
                        ],
                    );
                });
            }
        }
    } else {
        // Bands around the mouth, and a loading arm.
        for ring in 0..3 {
            let z = -0.9 - ring as f32 * 0.55;
            s.hull.at(Transform::from_xyz(0.0, 1.05, z), |b| {
                b.lathe(
                    &[(-0.12, bore * 1.5), (0.0, bore * 1.72), (0.12, bore * 1.5)],
                    24,
                    |_| paint.second,
                );
            });
        }
        s.machinery
            .pipe(v(1.5, 0.6, 1.4), v(1.5, 2.3, 0.9), 0.16, 10, paint.dark);
        s.machinery
            .pipe(v(1.5, 2.3, 0.9), v(0.3, 2.2, 0.4), 0.13, 10, paint.dark);
    }
}

fn thrower(s: &mut Section, model: Special, paint: &Colors) {
    let axis = 1.05;
    if model == Special::Catapulta {
        for x in [-0.62f32, 0.62] {
            s.machinery
                .block(v(x, axis, -1.9), v(0.17, 0.34, 3.2), 0.05, paint.metal);
        }
        for cage in 0..4 {
            let z = -0.6 - cage as f32 * 1.25;
            s.machinery
                .block(v(0.0, axis, z), v(1.05, 0.78, 0.26), 0.10, COPPER);
            s.hull.block(
                v(0.0, axis + 0.80, z),
                v(1.12, 0.09, 0.34),
                0.03,
                paint.accent,
            );
            s.hull.block(
                v(0.0, axis - 0.76, z),
                v(1.12, 0.09, 0.34),
                0.03,
                paint.accent,
            );
        }
        s.hull
            .block(v(0.0, 0.85, 1.35), v(1.35, 0.80, 0.8), 0.20, paint.main);
        return;
    }
    // Six slim tubes that fire in turn.
    for tube in 0..6 {
        let at = Vec2::from_angle(tube as f32 * TAU / 6.0) * 0.52;
        s.machinery.pipe(
            v(at.x, axis + at.y, 0.6),
            v(at.x, axis + at.y, -4.9),
            0.15,
            12,
            paint.metal,
        );
    }
    for ring in 0..7 {
        let z = -0.7 - ring as f32 * 0.64;
        s.machinery.at(Transform::from_xyz(0.0, axis, z), |b| {
            b.lathe(
                &[(-0.10, 0.30), (-0.10, 0.76), (0.10, 0.76), (0.10, 0.30)],
                20,
                |segment| if segment == 1 { COPPER } else { paint.dark },
            );
        });
    }
    s.hull
        .block(v(0.0, 0.8, 0.95), v(0.82, 0.72, 0.75), 0.20, paint.main);
    s.hull
        .block(v(0.0, 1.75, 0.6), v(0.10, 0.30, 0.9), 0.04, paint.accent);
}
