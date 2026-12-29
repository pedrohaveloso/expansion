//! Missiles and guns, one model each. The battle and the pictures on the menus use the same
//! ones, so what a card shows is what flies.
//!
//! Earth builds plain heavy cylinders, Venus thin needles with swept fins, Saturn whatever
//! can be welded together. Within a nation, the shape follows what the weapon is for.

use super::{Coat, Colors, Dice, Section, bake, coated, colors, greebles, scaled, signature, v};
use crate::sim::arms::{Belt, Cannon, Missile, Rail, Slug, Special};
use crate::sim::spec::Branch;
use crate::view::meshes::{Paint, regular};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

/// Length of the longest missile, metres.
pub const LONGEST: f32 = 8.0;

/// Fins around the axis: how many, from where to where along it, how far out and how thick.
pub(super) struct Fins {
    pub(super) count: usize,
    pub(super) root: [f32; 2],
    /// Leading and trailing edge at the tip.
    pub(super) tip: [f32; 2],
    /// Radius at the body and at the tip.
    pub(super) span: [f32; 2],
}

pub(super) fn fins(s: &mut Section, fins: &Fins, paint: Paint) {
    const HALF: f32 = 0.035;
    let [near, far] = fins.span;
    for index in 0..fins.count {
        let turn = index as f32 * TAU / fins.count as f32 + FRAC_PI_4;
        s.at(Transform::from_rotation(Quat::from_rotation_z(turn)), |s| {
            let side = |x: f32| {
                [
                    v(x, near, fins.root[0]),
                    v(x, near, fins.root[1]),
                    v(x, far, fins.tip[1]),
                    v(x, far, fins.tip[0]),
                ]
            };
            let (left, right) = (side(-HALF), side(HALF));
            s.hull.quad(right, paint);
            s.hull.quad([left[3], left[2], left[1], left[0]], paint);
            for edge in 1..4 {
                let next = (edge + 1) % 4;
                s.hull
                    .quad([left[edge], left[next], right[next], right[edge]], paint);
            }
        });
    }
}

/// Engine bell at the tail.
pub(super) fn bell(s: &mut Section, z: f32, throat: f32, mouth: f32, paint: &Colors) {
    let end = z + mouth * 1.5;
    s.machinery
        .lathe(&[(z, throat), (end, mouth)], 20, |_| paint.metal);
    s.machinery.lathe(
        &[
            (end, mouth * 0.92),
            (z + 0.05, throat * 0.6),
            (z + 0.05, 0.0),
        ],
        20,
        |_| [0.05; 3],
    );
}

/// Body of revolution from nose to tail; `tones` paints each stretch.
pub(super) fn body(s: &mut Section, profile: &[(f32, f32)], tones: &[Paint]) {
    s.hull
        .lathe(profile, 24, |at| tones[at.min(tones.len() - 1)]);
}

/// Rounded nose from a point to the full radius.
pub(super) fn ogive(z: f32, length: f32, radius: f32) -> [(f32, f32); 5] {
    [0.0f32, 0.12, 0.38, 0.70, 1.0]
        .map(|t| (z + length * t, radius * (1.0 - (1.0 - t).powi(2)).sqrt()))
}

pub(super) fn shaped(nose: [(f32, f32); 5], rest: &[(f32, f32)]) -> Vec<(f32, f32)> {
    nose.into_iter().chain(rest.iter().copied()).collect()
}

/// The nose points at -Z and the middle of the body sits at the origin.
pub fn missile(model: Missile) -> Section {
    let paint = colors(model.spec().faction);
    let mut s = Section::new();
    match model {
        Missile::Brisa
        | Missile::Minuano
        | Missile::Mistral
        | Missile::Siroco
        | Missile::Zonda
        | Missile::Harmata => earth(&mut s, model, &paint),
        Missile::Naja
        | Missile::Urutu
        | Missile::Aspide
        | Missile::Serpe
        | Missile::Basilisco
        | Missile::Surucucu => venus(&mut s, model, &paint),
        Missile::Rebite
        | Missile::Arpao
        | Missile::Broca
        | Missile::Marreta
        | Missile::Cascalho
        | Missile::Picareta => saturn(&mut s, model, &paint),
        Missile::Tufao
        | Missile::Calmaria
        | Missile::Quimera
        | Missile::Jararaca
        | Missile::Avalanche
        | Missile::BateEstaca => signature::missile(&mut s, model, &paint),
        Missile::Ourico | Missile::Caravela | Missile::Abrolho => mine(&mut s, model, &paint),
        Missile::Terral | Missile::Caninana | Missile::Tacha => dart(&mut s, model, &paint),
        Missile::Aurora => lance(&mut s, &paint),
    }
    s
}

/// The directed warhead: a fat drum with a dark plate at the front, where everything goes.
fn lance(s: &mut Section, paint: &Colors) {
    let warning = [0.72, 0.52, 0.02];
    let skin = [
        (-3.4, 0.0),
        (-3.4, 0.86),
        (-3.1, 0.98),
        (-1.0, 0.98),
        (-0.7, 0.62),
        (0.4, 0.62),
        (0.7, 0.86),
        (3.0, 0.86),
        (3.2, 0.7),
    ];
    s.hull.lathe(&skin, 24, |at| match at {
        0 => [0.03; 3],
        1 | 4 => paint.metal,
        2 => paint.main,
        3 | 5 => warning,
        _ => scaled(paint.main, 0.8),
    });
    // Three dark marks on yellow, the same everywhere.
    for blade in 0..6 {
        let out = Quat::from_rotation_z((blade as f32 + 0.5) / 6.0 * TAU) * Vec3::X;
        s.machinery.pipe(
            out * 0.70 + Vec3::Z * -0.6,
            out * 0.70 + Vec3::Z * 0.6,
            0.07,
            8,
            paint.dark,
        );
        if blade % 2 == 0 {
            s.machinery
                .block(out * 1.0 - Vec3::Z * 2.0, Vec3::splat(0.16), 0.04, warning);
        }
    }
    let shape = Fins {
        count: 4,
        root: [1.6, 3.0],
        tip: [2.2, 3.0],
        span: [0.86, 1.5],
    };
    fins(s, &shape, paint.metal);
    bell(s, 3.1, 0.4, 0.62, paint);
}

/// Interceptors: mostly engine, with side jets to turn at once and a collar of steel instead of
/// a warhead.
fn dart(s: &mut Section, model: Missile, paint: &Colors) {
    let (long, thick, fins) = match model {
        Missile::Terral => (1.9, 0.30, 4),
        Missile::Caninana => (2.2, 0.22, 3),
        _ => (1.5, 0.40, 6),
    };
    let body = [
        (-long, 0.0),
        (-long + 0.35, thick * 0.55),
        (-long + 0.8, thick),
        (long * 0.55, thick),
        (long * 0.62, thick * 1.12),
        (long * 0.9, thick * 1.12),
    ];
    s.hull.lathe(&body, 18, |at| match at {
        0 | 1 => paint.accent,
        2 => paint.main,
        _ => paint.second,
    });
    s.machinery
        .at(Transform::from_xyz(0.0, 0.0, -long + 1.0), |b| {
            b.lathe(
                &[
                    (-0.16, thick * 1.04),
                    (-0.1, thick * 1.35),
                    (0.1, thick * 1.35),
                    (0.16, thick * 1.04),
                ],
                18,
                |_| paint.metal,
            );
        });
    for fin in 0..fins {
        let turn = Transform::from_rotation(Quat::from_rotation_z(fin as f32 / fins as f32 * TAU));
        s.at(turn, |s| {
            s.hull.block(
                v(0.0, thick * 1.8, long * 0.62),
                v(0.035, thick * 0.9, 0.34),
                0.02,
                paint.accent,
            );
            // A jet to the side.
            s.machinery.pipe(
                v(0.0, thick * 0.9, -long * 0.2),
                v(0.0, thick * 1.2, -long * 0.2),
                0.07,
                8,
                paint.dark,
            );
        });
    }
    bell(s, long * 0.9, thick * 0.9, thick, paint);
}

/// Mines: a body that sleeps, with the motor it will need tucked behind it.
fn mine(s: &mut Section, model: Missile, paint: &Colors) {
    let horn = |s: &mut Section, out: Vec3, from: f32, to: f32, thick: f32, tone: Paint| {
        s.machinery.pipe(out * from, out * to, thick, 8, tone);
    };
    match model {
        // A ball covered in feelers.
        Missile::Ourico => {
            s.hull.sphere(Vec3::ZERO, 0.95, 16, |row| {
                if row == 7 || row == 8 {
                    paint.accent
                } else {
                    paint.second
                }
            });
            for ring in 0..3 {
                for spot in 0..6 {
                    let turn = (spot as f32 + ring as f32 * 0.5) * TAU / 6.0;
                    let lift = (ring as f32 - 1.0) * 0.8;
                    let out = v(turn.cos() * lift.cos(), turn.sin() * lift.cos(), lift.sin());
                    horn(s, out, 0.9, 1.45, 0.07, paint.metal);
                }
            }
            bell(s, 0.8, 0.2, 0.3, paint);
        }
        // A dark lens trailing long antennae.
        Missile::Caravela => {
            let lens = [
                (-0.7, 0.0),
                (-0.5, 0.75),
                (0.0, 1.15),
                (0.35, 0.7),
                (0.6, 0.0),
            ];
            body(
                s,
                &lens,
                &[paint.dark, paint.dark, paint.second, paint.dark],
            );
            for spot in 0..5 {
                let at = Vec2::from_angle(spot as f32 * TAU / 5.0) * 0.6;
                s.machinery.pipe(
                    at.extend(0.2),
                    (at * 1.7).extend(2.6),
                    0.045,
                    6,
                    paint.metal,
                );
            }
            bell(s, 0.5, 0.18, 0.28, paint);
        }
        // Four spikes and a gas bottle: however it lands, one of them points at you.
        _ => {
            for (index, out) in [
                v(0.0, 0.0, -1.0),
                v(0.94, 0.0, 0.33),
                v(-0.47, 0.82, 0.33),
                v(-0.47, -0.82, 0.33),
            ]
            .into_iter()
            .enumerate()
            {
                let tone = if index % 2 == 0 {
                    paint.main
                } else {
                    paint.accent
                };
                s.at(super::on_surface(Vec3::ZERO, out), |s| {
                    body(
                        s,
                        &[(0.4, 0.62), (0.9, 0.56), (2.0, 0.0)],
                        &[paint.dark, tone],
                    );
                });
            }
            s.hull.sphere(Vec3::ZERO, 0.8, 12, |_| paint.second);
            bell(s, 0.7, 0.22, 0.34, paint);
        }
    }
}

fn earth(s: &mut Section, model: Missile, paint: &Colors) {
    let (main, blue, gold, dark) = (paint.main, paint.second, paint.accent, paint.dark);
    match model {
        // Short and plain.
        Missile::Brisa => {
            let rest = [(-0.7, 0.36), (-0.45, 0.36), (1.6, 0.36)];
            body(
                s,
                &shaped(ogive(-2.1, 0.9, 0.36), &rest),
                &[gold, gold, gold, gold, main, gold, main],
            );
            let shape = Fins {
                count: 4,
                root: [0.8, 1.6],
                tip: [1.15, 1.6],
                span: [0.36, 0.74],
            };
            fins(s, &shape, paint.metal);
            bell(s, 1.6, 0.2, 0.28, paint);
        }
        Missile::Minuano => {
            let rest = [
                (-0.9, 0.46),
                (-0.55, 0.46),
                (0.9, 0.46),
                (1.2, 0.46),
                (2.3, 0.46),
            ];
            body(
                s,
                &shaped(ogive(-2.9, 1.2, 0.46), &rest),
                &[dark, dark, main, main, main, gold, main, blue, main],
            );
            let shape = Fins {
                count: 4,
                root: [1.2, 2.3],
                tip: [1.7, 2.3],
                span: [0.46, 0.98],
            };
            fins(s, &shape, paint.metal);
            bell(s, 2.3, 0.26, 0.36, paint);
        }
        // A slim second stage on a fat tank: most of it is fuel.
        Missile::Mistral => {
            let rest = [
                (-0.6, 0.36),
                (-0.3, 0.60),
                (0.1, 0.60),
                (2.4, 0.60),
                (2.8, 0.60),
                (3.2, 0.5),
            ];
            body(
                s,
                &shaped(ogive(-3.9, 1.1, 0.36), &rest),
                &[gold, gold, main, main, main, dark, blue, main, blue, dark],
            );
            for (z, reach) in [(-1.4, 0.72), (2.4, 1.05)] {
                let shape = Fins {
                    count: 4,
                    root: [z, z + 0.75],
                    tip: [z + 0.4, z + 0.75],
                    span: [if z < 0.0 { 0.36 } else { 0.6 }, reach],
                };
                fins(s, &shape, gold);
            }
            bell(s, 3.2, 0.3, 0.46, paint);
        }
        // Blunt and thick, with straps holding the warhead.
        Missile::Siroco => {
            let rest = [
                (-1.7, 0.86),
                (-1.4, 0.86),
                (0.2, 0.86),
                (0.5, 0.86),
                (2.2, 0.86),
                (2.6, 0.62),
            ];
            body(
                s,
                &shaped(ogive(-2.9, 0.8, 0.86), &rest),
                &[blue, blue, blue, blue, blue, gold, main, gold, main, dark],
            );
            let shape = Fins {
                count: 4,
                root: [1.2, 2.5],
                tip: [1.6, 2.5],
                span: [0.8, 1.28],
            };
            fins(s, &shape, paint.metal);
            bell(s, 2.6, 0.4, 0.56, paint);
        }
        // A glass eye and steering vanes near it.
        Missile::Zonda => {
            s.machinery
                .sphere(v(0.0, 0.0, -2.45), 0.42, 10, |_| [0.02, 0.16, 0.30]);
            let profile = [
                (-2.5, 0.40),
                (-2.35, 0.52),
                (-2.05, 0.52),
                (1.9, 0.48),
                (2.3, 0.48),
            ];
            body(s, &profile, &[gold, gold, main, blue]);
            for (root, reach) in [([-1.6, -0.9], 1.22), ([1.4, 2.3], 1.0)] {
                let shape = Fins {
                    count: 4,
                    root,
                    tip: [root[0] + 0.35, root[1]],
                    span: [0.48, reach],
                };
                fins(s, &shape, paint.metal);
            }
            bell(s, 2.3, 0.28, 0.38, paint);
        }
        // Four warheads in a crown.
        _ => {
            for quarter in 0..4 {
                let at = Vec2::from_angle(quarter as f32 * FRAC_PI_2 + FRAC_PI_4) * 0.40;
                s.at(Transform::from_xyz(at.x, at.y, 0.0), |s| {
                    let rest = [(-1.5, 0.33), (-1.0, 0.33)];
                    body(
                        s,
                        &shaped(ogive(-3.4, 1.1, 0.33), &rest),
                        &[gold, gold, gold, gold, main],
                    );
                });
            }
            let profile = [
                (-1.2, 0.0),
                (-1.2, 0.80),
                (-0.8, 0.80),
                (2.4, 0.74),
                (2.8, 0.6),
            ];
            body(s, &profile, &[dark, blue, main, dark]);
            let shape = Fins {
                count: 4,
                root: [1.6, 2.6],
                tip: [2.0, 2.6],
                span: [0.7, 1.15],
            };
            fins(s, &shape, paint.metal);
            bell(s, 2.8, 0.36, 0.5, paint);
        }
    }
}

fn venus(s: &mut Section, model: Missile, paint: &Colors) {
    let (main, wine, orange, dark) = (paint.main, paint.second, paint.accent, paint.dark);
    // Everything from here is a needle: point, swell, tail.
    let mut needle = |front: f32, tail: f32, radius: f32, tones: &[Paint]| {
        let span = tail - front;
        let profile = [0.0, 0.18, 0.42, 0.5, 0.86, 1.0].map(|t: f32| {
            let swell = (t * PI * 0.62).sin().powf(0.8);
            (front + span * t, radius * swell)
        });
        body(s, &profile, tones);
    };
    match model {
        // Tiny, with wings as long as the body.
        Missile::Naja => {
            needle(-1.9, 1.7, 0.34, &[orange, main, wine, main, wine]);
            for (root, tip, reach) in [
                ([0.0, 1.6], [1.4, 1.9], 1.05),
                ([-1.0, -0.6], [-0.6, -0.4], 0.62),
            ] {
                let shape = Fins {
                    count: 4,
                    root,
                    tip,
                    span: [0.22, reach],
                };
                fins(s, &shape, orange);
            }
            bell(s, 1.65, 0.18, 0.26, paint);
        }
        Missile::Urutu => {
            needle(-2.7, 2.3, 0.42, &[wine, main, orange, main, wine]);
            let shape = Fins {
                count: 3,
                root: [0.8, 2.2],
                tip: [2.1, 2.6],
                span: [0.3, 1.02],
            };
            fins(s, &shape, orange);
            bell(s, 2.25, 0.22, 0.34, paint);
        }
        // Mostly engine.
        Missile::Aspide => {
            needle(-3.6, 1.6, 0.30, &[orange, orange, main, wine, dark]);
            let shape = Fins {
                count: 3,
                root: [0.1, 1.6],
                tip: [1.9, 2.3],
                span: [0.2, 0.86],
            };
            fins(s, &shape, wine);
            s.machinery
                .lathe(&[(1.5, 0.22), (1.8, 0.40), (2.3, 0.40)], 20, |_| {
                    paint.metal
                });
            bell(s, 2.3, 0.36, 0.62, paint);
        }
        // Flat faces that send echoes elsewhere, no fins, no colour.
        Missile::Serpe => {
            let facet = |z: f32, wide: f32, tall: f32| {
                let mut ring = regular(z, 6, 1.0);
                for point in &mut ring.points {
                    *point *= Vec2::new(wide, tall);
                }
                ring
            };
            let rings = [
                facet(-2.7, 0.03, 0.02),
                facet(-1.1, 0.62, 0.30),
                facet(1.3, 0.74, 0.40),
                facet(2.4, 0.44, 0.24),
            ];
            s.hull.loft(&rings, |segment, side| {
                let shade = if (side + segment) % 2 == 0 { 1.0 } else { 1.7 };
                scaled(dark, shade)
            });
            s.glow.quad(
                [
                    v(-0.26, -0.05, 2.42),
                    v(0.26, -0.05, 2.42),
                    v(0.26, 0.05, 2.42),
                    v(-0.26, 0.05, 2.42),
                ],
                [0.9, 0.35, 0.1],
            );
        }
        // Two boosters strapped to a long dart.
        Missile::Basilisco => {
            needle(-3.8, 2.8, 0.42, &[orange, main, wine, main, wine]);
            for side in [-1.0f32, 1.0] {
                s.at(Transform::from_xyz(0.0, side * 0.60, 0.9), |s| {
                    let rest = [(1.2, 0.26), (1.5, 0.26)];
                    body(
                        s,
                        &shaped(ogive(-1.5, 0.8, 0.26), &rest),
                        &[wine, wine, wine, wine, main, orange],
                    );
                    bell(s, 1.5, 0.16, 0.24, paint);
                });
            }
            let shape = Fins {
                count: 4,
                root: [1.7, 2.7],
                tip: [2.5, 3.0],
                span: [0.3, 0.92],
            };
            fins(s, &shape, orange);
            bell(s, 2.75, 0.24, 0.36, paint);
        }
        // A long hard rod ahead of a heavy body.
        _ => {
            let profile = [
                (-3.6, 0.0),
                (-3.2, 0.12),
                (-1.5, 0.15),
                (-1.4, 0.34),
                (-0.6, 0.60),
                (-0.2, 0.62),
                (1.9, 0.58),
                (2.5, 0.36),
            ];
            body(
                s,
                &profile,
                &[paint.metal, paint.metal, orange, wine, orange, main, wine],
            );
            let shape = Fins {
                count: 3,
                root: [0.9, 2.2],
                tip: [2.2, 2.8],
                span: [0.52, 1.25],
            };
            fins(s, &shape, wine);
            bell(s, 2.45, 0.3, 0.44, paint);
        }
    }
}

fn saturn(s: &mut Section, model: Missile, paint: &Colors) {
    let (rust, teal, sand, dark) = (paint.main, paint.second, paint.accent, paint.dark);
    match model {
        // A rivet: round head, short shank.
        Missile::Rebite => {
            let rest = [(-0.65, 0.58), (-0.62, 0.34), (0.9, 0.34), (1.3, 0.34)];
            body(
                s,
                &shaped(ogive(-1.4, 0.65, 0.58), &rest),
                &[sand, sand, sand, sand, sand, dark, rust, teal],
            );
            let shape = Fins {
                count: 4,
                root: [0.6, 1.3],
                tip: [0.7, 1.3],
                span: [0.34, 0.6],
            };
            fins(s, &shape, dark);
            bell(s, 1.3, 0.2, 0.28, paint);
        }
        // Barbs behind the point.
        Missile::Arpao => {
            let profile = [
                (-3.0, 0.0),
                (-2.2, 0.26),
                (-1.2, 0.26),
                (-1.1, 0.46),
                (1.3, 0.46),
                (1.6, 0.46),
                (2.4, 0.46),
            ];
            body(s, &profile, &[sand, sand, dark, rust, teal, rust]);
            let barbs = Fins {
                count: 4,
                root: [-2.5, -2.0],
                tip: [-1.5, -1.4],
                span: [0.16, 0.72],
            };
            fins(s, &barbs, sand);
            let shape = Fins {
                count: 4,
                root: [1.6, 2.4],
                tip: [1.7, 2.4],
                span: [0.46, 0.95],
            };
            fins(s, &shape, teal);
            bell(s, 2.4, 0.28, 0.38, paint);
        }
        // Stepped cutting head.
        Missile::Broca => {
            let mut profile = vec![(-3.1, 0.0)];
            for step in 0..5 {
                let (z, r) = (-2.8 + step as f32 * 0.34, 0.16 + step as f32 * 0.11);
                profile.extend([(z, r), (z + 0.22, r + 0.03), (z + 0.24, r - 0.05)]);
            }
            profile.extend([(-1.1, 0.48), (1.5, 0.48), (1.8, 0.48), (2.4, 0.48)]);
            let count = profile.len();
            s.hull.lathe(&profile, 24, |at| match at {
                at if at + 4 >= count => [rust, sand, rust][(at + 4 - count).min(2)],
                at if at % 3 == 0 => dark,
                _ => paint.metal,
            });
            let shape = Fins {
                count: 6,
                root: [1.7, 2.4],
                tip: [1.8, 2.4],
                span: [0.48, 0.8],
            };
            fins(s, &shape, dark);
            bell(s, 2.4, 0.28, 0.38, paint);
        }
        // A sledgehammer: a wide flat head on a thick handle.
        Missile::Marreta => {
            let profile = [
                (-2.6, 0.0),
                (-2.6, 1.02),
                (-2.3, 1.14),
                (-1.0, 1.14),
                (-0.7, 1.0),
                (-0.7, 0.66),
                (2.2, 0.66),
                (2.6, 0.5),
            ];
            body(s, &profile, &[sand, sand, rust, sand, dark, rust, dark]);
            for side in 0..4 {
                let at = Vec2::from_angle(side as f32 * FRAC_PI_2) * 0.78;
                s.machinery
                    .pipe(at.extend(-0.7), at.extend(2.0), 0.13, 10, teal);
            }
            bell(s, 2.6, 0.42, 0.62, paint);
        }
        // Six small rounds in a rack.
        Missile::Cascalho => {
            for round in 0..6 {
                let at = Vec2::from_angle(round as f32 * TAU / 6.0) * 0.56;
                s.at(Transform::from_xyz(at.x, at.y, 0.0), |s| {
                    let rest = [(0.2, 0.27)];
                    let tone = if round % 2 == 0 { rust } else { sand };
                    body(
                        s,
                        &shaped(ogive(-2.8, 0.5, 0.27), &rest),
                        &[teal, teal, teal, teal, tone],
                    );
                });
            }
            for z in [-1.7f32, -0.5] {
                s.machinery.lathe(
                    &[(z, 0.0), (z, 0.88), (z + 0.24, 0.88), (z + 0.24, 0.0)],
                    24,
                    |_| dark,
                );
            }
            let profile = [(0.1, 0.0), (0.1, 0.70), (2.0, 0.70), (2.5, 0.5)];
            body(s, &profile, &[dark, rust, dark]);
            bell(s, 2.5, 0.4, 0.54, paint);
        }
        // An open frame full of tanks, with a pick across the nose.
        _ => {
            s.machinery.truss([-1.9, 3.0], 0.34, 0.8, 0.05, dark);
            for (at, tone) in [(-1.0f32, rust), (0.25, sand), (1.5, rust)] {
                s.hull.sphere(v(0.0, 0.0, at), 0.60, 12, |_| tone);
            }
            let profile = [(-3.3, 0.0), (-2.7, 0.30), (-1.8, 0.36), (-1.6, 0.2)];
            body(s, &profile, &[teal, teal, dark]);
            let pick = Fins {
                count: 2,
                root: [-2.8, -2.1],
                tip: [-1.9, -1.8],
                span: [0.2, 1.15],
            };
            fins(s, &pick, sand);
            let profile = [(2.3, 0.0), (2.3, 0.52), (3.1, 0.52), (3.2, 0.4)];
            body(s, &profile, &[teal, teal, dark]);
            bell(s, 3.2, 0.32, 0.46, paint);
        }
    }
}

/// Barrel group of a cannon.
struct Barrels {
    count: usize,
    /// Distance from the axis of the group, and radius of each barrel.
    spread: f32,
    bore: f32,
    /// Where they end; the shells leave from -2.9.
    muzzle: f32,
}

/// Defence cannon on its ring; barrels point at -Z.
pub fn cannon(model: Cannon) -> Section {
    let mut s = bare_cannon(model);
    bake(&mut s);
    s
}

/// The same cannon as one class mounts it: every line of ships shields, feeds and aims its
/// guns in its own way, and no two classes paint them alike.
pub fn ship_cannon(model: Cannon, coat: Coat) -> Section {
    let mut s = bare_cannon(model);
    dress(&mut s, coat);
    bake(&mut s);
    s
}

fn dress(s: &mut Section, coat: Coat) {
    let class = coat.class;
    let paint = coated(class.faction(), coat.paint);
    let mut dice = Dice(class.serial() * 13 + 5, 0);
    let tone = match (dice.roll() * 4.0) as u32 {
        0 => paint.main,
        1 => paint.second,
        2 => paint.accent,
        _ => scaled(paint.second, 1.5),
    };
    let size = dice.range(0.9, 1.12);
    let stripes = 1 + (dice.roll() * 3.0) as usize;
    match class.branch() {
        // Escorts track on their own: a mast with a dish beside the gun.
        Branch::Escort => {
            let side = if dice.roll() < 0.5 { 1.0 } else { -1.0 };
            let foot = v(side * 1.05, 0.5, 0.7);
            let top = foot + v(0.0, 1.5 * size, 0.0);
            s.machinery.pipe(foot, top, 0.07, 8, paint.metal);
            s.machinery.at(Transform::from_translation(top), |b| {
                b.lathe(
                    &[(-0.30, 0.52 * size), (-0.05, 0.30), (0.0, 0.0)],
                    16,
                    |_| paint.metal,
                );
            });
            s.hull.sphere(top + v(0.0, 0.0, -0.36), 0.10, 8, |_| tone);
        }
        // Gunners keep a low wedge in front, out of the way of their own turrets.
        Branch::Gunnery => {
            for side in [1.0f32, -1.0] {
                let turn = Quat::from_rotation_y(side * 0.7);
                let seat = Transform::from_xyz(side * 0.75 * size, 0.55, -0.75).with_rotation(turn);
                s.hull.at(seat, |b| {
                    b.block(Vec3::ZERO, v(0.62, 0.55, 0.09), 0.04, tone);
                });
            }
        }
        // Missile boats seal theirs under a dome.
        Branch::Missiles => {
            s.hull.at(
                Transform::from_xyz(0.0, 0.62, 0.85).with_scale(v(1.0, 0.85, 0.8)),
                |b| {
                    b.sphere(Vec3::ZERO, 0.98 * size, 12, |row| {
                        if row == 5 { tone } else { paint.main }
                    });
                },
            );
        }
        // The line of battle boxes them in from both sides.
        Branch::Line => {
            for side in [1.0f32, -1.0] {
                let x = side * (1.12 * size);
                s.hull
                    .block(v(x, 0.72, 0.1), v(0.10, 0.72, 1.05), 0.06, paint.main);
                for stripe in 0..stripes {
                    let z = -0.5 + stripe as f32 * 0.45;
                    s.hull
                        .block(v(x + side * 0.08, 0.72, z), v(0.04, 0.72, 0.10), 0.02, tone);
                }
            }
        }
        // Assault ships expect to be shot at: a thick slanted face with a slot for the barrel.
        Branch::Assault => {
            let slope = Quat::from_rotation_x(0.42);
            for side in [1.0f32, -1.0] {
                let seat = Transform::from_xyz(side * 0.72, 0.62, -0.95).with_rotation(slope);
                s.hull.at(seat, |b| {
                    b.block(Vec3::ZERO, v(0.40 * size, 0.95, 0.17), 0.06, paint.main);
                    b.block(v(0.0, 0.45, -0.16), v(0.36, 0.10, 0.05), 0.02, tone);
                });
            }
            s.hull.at(
                Transform::from_xyz(0.0, 1.62, -0.55).with_rotation(slope),
                |b| b.block(Vec3::ZERO, v(1.05 * size, 0.18, 0.16), 0.06, tone),
            );
        }
        // Carriers feed them from drums and leave the rest open.
        Branch::Carrier => {
            for side in [1.0f32, -1.0] {
                let from = v(side * 1.08, 0.42, 1.15);
                s.machinery
                    .pipe(from, from + v(0.0, 0.95 * size, 0.0), 0.40, 14, tone);
                s.machinery.pipe(
                    from + v(0.0, 0.6, 0.0),
                    v(side * 0.5, 0.8, 0.2),
                    0.12,
                    8,
                    paint.dark,
                );
            }
        }
        // Whoever listens wears antennas even on the guns.
        Branch::Watch => {
            for (index, side) in [1.0f32, -1.0, 0.45].into_iter().enumerate() {
                let foot = v(side * 0.85, 0.9, 0.75);
                let tall = 1.1 + 0.35 * index as f32;
                s.machinery
                    .pipe(foot, foot + v(0.0, tall, 0.25), 0.035, 6, paint.metal);
            }
            s.hull
                .block(v(0.0, 1.42, 0.45), v(0.8 * size, 0.08, 0.35), 0.03, tone);
        }
        // Tenders bolt a lamp and a rail on them.
        Branch::Support => {
            s.machinery
                .pipe(v(-0.9, 1.5, 0.9), v(0.9, 1.5, 0.9), 0.05, 8, tone);
            s.glow.block(
                v(0.0, 1.62, 0.9),
                v(0.16, 0.08, 0.06),
                0.02,
                super::LAMP_WARM,
            );
        }
    }
}

fn bare_cannon(model: Cannon) -> Section {
    let paint = colors(model.spec().faction);
    let mut s = Section::new();
    let barrels = |count, spread, bore, muzzle| Barrels {
        count,
        spread,
        bore,
        muzzle,
    };
    // Width and height of the housing.
    let (wide, tall, group) = match model {
        Cannon::Guarda => (0.62, 0.55, barrels(6, 0.17, 0.065, -2.9)),
        Cannon::Sentinela => (0.52, 0.62, barrels(8, 0.17, 0.045, -2.7)),
        Cannon::Baluarte => (0.86, 0.52, barrels(1, 0.0, 0.17, -2.9)),
        Cannon::Vespa => (0.40, 0.42, barrels(4, 0.11, 0.045, -2.8)),
        Cannon::Libelula => (0.36, 0.46, barrels(6, 0.13, 0.04, -2.9)),
        Cannon::Vespao => (0.56, 0.40, barrels(2, 0.24, 0.085, -2.9)),
        Cannon::Prego => (0.66, 0.50, barrels(3, 0.17, 0.08, -2.5)),
        Cannon::Lixa => (0.72, 0.62, barrels(2, 0.30, 0.17, -2.0)),
        Cannon::Marrao => (0.92, 0.66, barrels(1, 0.0, 0.32, -2.3)),
        Cannon::Vigia => (0.58, 0.66, barrels(2, 0.26, 0.075, -2.75)),
        Cannon::Muralha => (0.95, 0.60, barrels(4, 0.36, 0.10, -2.85)),
        Cannon::Mariposa => (0.34, 0.40, barrels(9, 0.16, 0.032, -2.6)),
        Cannon::Ferrao => (0.48, 0.44, barrels(1, 0.0, 0.12, -2.95)),
        Cannon::Ralador => (0.84, 0.70, barrels(5, 0.34, 0.12, -1.95)),
        Cannon::Martelete => (1.02, 0.64, barrels(2, 0.40, 0.26, -2.35)),
    };
    s.hull
        .block(v(0.0, 0.75, 0.25), v(wide, tall, 0.85), 0.2, paint.main);
    s.hull.block(
        v(0.0, 0.8, -0.35),
        v(wide * 0.74, tall * 0.74, 0.5),
        0.14,
        paint.second,
    );
    for x in [wide + 0.1, -wide - 0.1] {
        s.machinery
            .block(v(x, 0.6, 0.1), v(0.16, 0.42, 0.55), 0.08, paint.metal);
    }
    for barrel in 0..group.count {
        let at = Vec2::from_angle(barrel as f32 * TAU / group.count as f32) * group.spread;
        let from = v(at.x, 0.8 + at.y, -0.6);
        let to = v(at.x, 0.8 + at.y, group.muzzle);
        s.machinery
            .pipe(from, to, group.bore, 10, scaled(paint.metal, 0.7));
        if group.bore > 0.08 {
            // Muzzle brakes and shoulders on the large ones.
            let brake = v(0.0, 0.0, 0.34);
            s.machinery
                .pipe(to + brake, to, group.bore * 1.5, 10, paint.dark);
            let shoulder = v(0.0, 0.0, -0.75);
            s.machinery
                .pipe(from, from + shoulder, group.bore * 1.55, 10, paint.accent);
        }
    }
    if group.count > 2 {
        // Clamps that keep a cluster together.
        let around = group.spread + group.bore * 1.6;
        s.machinery.at(Transform::from_xyz(0.0, 0.8, 0.0), |b| {
            for z in [-1.5f32, group.muzzle + 0.15] {
                b.lathe(
                    &[(z, 0.0), (z, around), (z + 0.16, around), (z + 0.16, 0.0)],
                    16,
                    |_| paint.dark,
                );
            }
        });
    }
    match model {
        // Search dishes of the ones made to hunt missiles.
        Cannon::Sentinela => s
            .hull
            .sphere(v(0.0, 1.62, 0.35), 0.42, 10, |_| paint.accent),
        Cannon::Libelula => {
            for x in [-0.5f32, 0.5] {
                s.hull.sphere(v(x, 1.28, 0.2), 0.30, 10, |_| paint.accent);
            }
        }
        // Drums of grenades.
        Cannon::Lixa => {
            for x in [-1.05f32, 1.05] {
                s.hull
                    .pipe(v(x, 0.75, 0.8), v(x, 0.75, -0.3), 0.46, 16, paint.accent);
            }
        }
        // Two search dishes, one for each barrel.
        Cannon::Vigia => {
            for (x, z) in [(-0.42f32, 0.2), (0.42, 0.55)] {
                s.hull.sphere(v(x, 1.60, z), 0.34, 10, |row| {
                    if row > 5 { paint.dark } else { paint.accent }
                });
            }
        }
        // Wings that carry the heat of nine barrels away.
        Cannon::Mariposa => {
            for x in [-1.0f32, 1.0] {
                for blade in 0..3 {
                    let y = 0.55 + blade as f32 * 0.28;
                    s.hull.block(
                        v(x * 0.85, y, 0.25),
                        v(0.42, 0.035, 0.6),
                        0.02,
                        paint.accent,
                    );
                }
            }
        }
        // A sleeve along the whole barrel, as on the long guns.
        Cannon::Ferrao => {
            s.hull
                .pipe(v(0.0, 0.8, -0.8), v(0.0, 0.8, -2.0), 0.22, 14, paint.second);
            s.hull
                .block(v(0.0, 1.28, -0.4), v(0.10, 0.10, 0.9), 0.03, paint.accent);
        }
        // Hopper of nails on top.
        Cannon::Ralador => {
            s.hull
                .block(v(0.0, 1.75, 0.4), v(0.62, 0.34, 0.55), 0.12, paint.accent);
            s.hull
                .block(v(0.0, 1.35, 0.4), v(0.34, 0.16, 0.34), 0.05, paint.dark);
        }
        // Recoil cylinder above the barrel.
        Cannon::Marrao | Cannon::Baluarte | Cannon::Martelete | Cannon::Muralha => {
            s.machinery.pipe(
                v(0.0, 1.32, 0.6),
                v(0.0, 1.32, -1.3),
                0.14,
                10,
                paint.accent,
            );
        }
        Cannon::Guarda | Cannon::Vespa | Cannon::Vespao | Cannon::Prego => s.machinery.block(
            v(0.36, 0.8 + tall, 0.0),
            v(0.2, 0.18, 0.3),
            0.05,
            paint.dark,
        ),
    }
    s
}

/// Head of a special weapon. It stands on the ring of a defence cannon and points at -Z,
/// except for mine racks, which open outwards.
pub fn special(model: Special) -> Section {
    let paint = colors(model.spec().faction);
    let mut s = Section::new();
    match model {
        model if model.is_own() => signature::special(&mut s, model, &paint),
        Special::Farol | Special::Prisma | Special::Macarico => laser(&mut s, model, &paint),
        Special::Trovao | Special::Clava | Special::Pilao => howitzer(&mut s, model, &paint),
        Special::Granizo | Special::Enxame | Special::Chuvisco => pod(&mut s, model, &paint),
        Special::Ourico | Special::Caravela | Special::Abrolho => rack(&mut s, model, &paint),
        Special::Estatica | Special::Veu | Special::Chiado => antenna(&mut s, model, &paint),
        _ => coils(&mut s, model, &paint),
    }
    bake(&mut s);
    s
}

/// Glass eye of a laser, the only blue thing on any hull.
pub(super) const LENS: Paint = [0.4, 2.4, 4.6];

fn laser(s: &mut Section, model: Special, paint: &Colors) {
    let eye = v(0.0, 1.05, 0.0);
    let (ball, lens) = match model {
        Special::Farol => (0.95, 0.52),
        Special::Prisma => (0.80, 0.44),
        _ => (0.86, 0.36),
    };
    // Fork that holds the eye.
    for x in [ball + 0.14, -ball - 0.14] {
        s.hull
            .block(v(x, 0.72, 0.1), v(0.16, 0.72, 0.6), 0.1, paint.main);
        s.machinery.pipe(
            v(x * 1.16, 1.05, 0.0),
            v(x * 0.7, 1.05, 0.0),
            0.3,
            14,
            paint.metal,
        );
    }
    s.hull.sphere(eye, ball, 18, |row| {
        if row % 5 == 0 {
            paint.accent
        } else {
            paint.second
        }
    });
    s.machinery.at(Transform::from_translation(eye), |b| {
        let mouth = -ball * 1.12;
        b.barrel(
            &[
                (-ball * 0.5, lens * 1.3),
                (mouth, lens * 1.3),
                (mouth, lens),
                (mouth + 0.1, lens * 0.96),
            ],
            24,
            |_| paint.dark,
        );
    });
    s.glow.at(Transform::from_translation(eye), |b| {
        let mouth = -ball * 1.12 + 0.1;
        b.barrel(&[(mouth, lens), (mouth - 0.05, 0.0)], 24, |_| LENS);
    });
    match model {
        // Cooling fins behind, like the lamp of a lighthouse.
        Special::Farol => {
            for fin in 0..5 {
                let z = 0.75 + fin as f32 * 0.24;
                s.machinery
                    .block(v(0.0, 1.05, z), v(0.62, 0.62, 0.05), 0.02, paint.metal);
            }
        }
        // Three smaller eyes that feed the large one.
        Special::Prisma => {
            for (x, y) in [(-0.62f32, 1.85f32), (0.62, 1.85), (0.0, 2.12)] {
                s.hull
                    .pipe(v(x, y, 0.7), v(x, y, -0.7), 0.24, 14, paint.main);
                s.glow.pipe(v(x, y, -0.7), v(x, y, -0.74), 0.17, 12, LENS);
            }
        }
        // A cutting torch with its hoses showing.
        _ => {
            s.machinery.pipe(
                v(0.0, 1.05, -0.8),
                v(0.0, 1.05, -2.0),
                0.46,
                16,
                paint.metal,
            );
            s.hull.pipe(
                v(0.0, 1.05, -1.5),
                v(0.0, 1.05, -1.8),
                0.6,
                16,
                paint.accent,
            );
            s.glow
                .pipe(v(0.0, 1.05, -2.0), v(0.0, 1.05, -2.05), 0.3, 14, LENS);
            for x in [0.5f32, -0.5] {
                s.machinery
                    .pipe(v(x, 0.2, 0.9), v(x * 0.7, 1.1, -1.4), 0.11, 8, paint.accent);
            }
        }
    }
}

/// Copper windings of a coilgun, bright enough to be told from any other barrel.
pub(super) const COPPER: Paint = [0.95, 0.46, 0.20];

/// A coilgun is a row of magnets on a rail, with nothing between them but the tube.
fn coils(s: &mut Section, model: Special, paint: &Colors) {
    let (bore, reach, rings) = match model {
        Special::Balestra => (0.34, 4.9, 5),
        Special::Virote => (0.24, 5.5, 8),
        _ => (0.50, 4.2, 3),
    };
    let axis = 1.0;
    s.machinery.at(Transform::from_xyz(0.0, axis, 0.0), |b| {
        b.barrel(
            &[
                (0.9, 0.0),
                (0.9, bore * 1.2),
                (-reach, bore * 1.2),
                (-reach, bore * 0.8),
                (-reach + 0.6, bore * 0.7),
                (-reach + 0.6, 0.0),
            ],
            20,
            |segment| if segment > 2 { [0.03; 3] } else { paint.metal },
        );
    });
    let gap = (reach - 0.7) / rings as f32;
    for ring in 0..rings {
        let at = -0.75 - ring as f32 * gap;
        let long = gap * 0.27;
        s.machinery.at(Transform::from_xyz(0.0, axis, at), |b| {
            b.barrel(
                &[
                    (long, bore * 1.2),
                    (long, bore * 2.1),
                    (long * 0.7, bore * 2.2),
                    (-long * 0.7, bore * 2.2),
                    (-long, bore * 2.1),
                    (-long, bore * 1.2),
                ],
                20,
                |segment| if segment == 2 { COPPER } else { paint.dark },
            );
        });
    }
    match model {
        // Two limbs brace the magnets, like the bow it is named after.
        Special::Balestra => {
            for side in [-1.0f32, 1.0] {
                let root = v(side * 0.95, 0.75, 0.4);
                let tip = v(side * bore * 2.3, axis, -reach + 1.0);
                s.machinery.pipe(root, tip, 0.12, 10, paint.metal);
                s.hull.block(
                    v(side * 0.95, 0.8, 0.5),
                    v(0.28, 0.55, 0.9),
                    0.12,
                    paint.main,
                );
            }
            s.hull
                .block(v(0.0, 0.75, 1.1), v(0.8, 0.6, 0.45), 0.14, paint.second);
        }
        // One slim spine above the tube and a cell on each side.
        Special::Virote => {
            s.machinery.pipe(
                v(0.0, axis + bore * 2.6, 0.6),
                v(0.0, axis + bore * 2.6, -reach + 0.8),
                0.09,
                10,
                paint.accent,
            );
            for side in [-0.75f32, 0.75] {
                s.hull.pipe(
                    v(side, 0.75, -0.7),
                    v(side, 0.75, 1.2),
                    0.32,
                    16,
                    paint.main,
                );
            }
        }
        // A slab of capacitors as heavy as what it throws.
        _ => {
            s.hull
                .block(v(0.0, 0.75, 0.75), v(1.35, 0.75, 0.95), 0.2, paint.main);
            for column in 0..4 {
                let x = column as f32 * 0.62 - 0.93;
                s.machinery
                    .pipe(v(x, 1.4, 0.8), v(x, 2.0, 0.8), 0.24, 12, paint.accent);
            }
        }
    }
}

/// Jammers have no barrel: what points at the enemy is a wall of emitters.
fn antenna(s: &mut Section, model: Special, paint: &Colors) {
    s.hull
        .block(v(0.0, 0.5, 0.25), v(0.7, 0.5, 0.7), 0.14, paint.main);
    s.machinery
        .pipe(v(0.0, 0.6, 0.0), v(0.0, 1.5, 0.0), 0.24, 12, paint.metal);
    match model {
        // A flat array, tile by tile.
        Special::Estatica => {
            s.hull
                .block(v(0.0, 1.6, -0.35), v(1.5, 1.05, 0.16), 0.12, paint.second);
            for column in 0..6 {
                for line in 0..4 {
                    let at = v(
                        column as f32 * 0.46 - 1.15,
                        line as f32 * 0.46 + 0.91,
                        -0.55,
                    );
                    let tone = if (column + line) % 5 == 0 {
                        paint.accent
                    } else {
                        paint.metal
                    };
                    s.machinery.block(at, v(0.18, 0.18, 0.05), 0.02, tone);
                }
            }
            for x in [-1.2f32, 1.2] {
                s.machinery
                    .pipe(v(x, 1.6, -0.2), v(x * 0.4, 0.8, 0.6), 0.07, 8, paint.metal);
            }
        }
        // Two folded wings of thin rods.
        Special::Veu => {
            for side in [-1.0f32, 1.0] {
                for rod in 0..8 {
                    let lean = 0.25 + rod as f32 * 0.16;
                    let tip = v(side * lean.sin() * 2.1, 1.5 + lean.cos() * 1.3, -0.9);
                    let tone = if rod % 3 == 0 {
                        paint.accent
                    } else {
                        paint.metal
                    };
                    s.machinery
                        .pipe(v(side * 0.12, 1.45, 0.0), tip, 0.045, 6, tone);
                }
            }
            s.hull.sphere(v(0.0, 1.5, -0.1), 0.42, 14, |row| {
                if row == 6 { paint.accent } else { paint.main }
            });
        }
        // Horns taken from four different ships.
        _ => {
            for (x, y, wide) in [
                (-0.62f32, 1.15f32, 0.50f32),
                (0.60, 1.05, 0.42),
                (-0.40, 2.05, 0.38),
                (0.48, 1.95, 0.56),
            ] {
                s.hull.at(Transform::from_xyz(x, y, 0.0), |b| {
                    b.lathe(
                        &[
                            (-1.1, wide),
                            (-1.05, wide * 0.92),
                            (-0.3, wide * 0.4),
                            (0.4, wide * 0.4),
                            (0.45, 0.0),
                        ],
                        12,
                        |at| if at == 0 { paint.accent } else { paint.main },
                    );
                });
                s.machinery
                    .pipe(v(x, y, 0.3), v(0.0, 0.7, 0.5), 0.09, 8, paint.metal);
            }
        }
    }
}

fn howitzer(s: &mut Section, model: Special, paint: &Colors) {
    let (bore, reach, wide) = match model {
        Special::Trovao => (0.36, 4.6, 1.15),
        Special::Clava => (0.27, 5.2, 0.95),
        _ => (0.50, 3.7, 1.30),
    };
    s.hull
        .block(v(0.0, 0.85, 0.35), v(wide, 0.80, 1.35), 0.32, paint.main);
    s.hull.block(
        v(0.0, 0.95, -0.95),
        v(wide * 0.62, 0.62, 0.5),
        0.2,
        paint.second,
    );
    s.machinery.at(Transform::from_xyz(0.0, 0.95, 0.0), |b| {
        // Sleeve, barrel, brake.
        b.barrel(
            &[
                (-1.2, bore * 1.9),
                (-reach * 0.52, bore * 1.7),
                (-reach * 0.52, bore * 1.15),
                (-reach + bore * 2.2, bore),
                (-reach + bore * 2.2, bore * 1.7),
                (-reach, bore * 1.7),
                (-reach, bore * 0.8),
                (-reach + 0.5, bore * 0.7),
                (-reach + 0.5, 0.0),
            ],
            22,
            |segment| match segment {
                0 | 1 => paint.accent,
                4 | 5 => paint.dark,
                7 | 8 => [0.03; 3],
                _ => paint.metal,
            },
        );
    });
    for x in [wide * 0.5, -wide * 0.5] {
        s.machinery
            .pipe(v(x, 1.55, 0.4), v(x, 1.45, -1.9), 0.13, 10, paint.metal);
    }
    match model {
        // Shells waiting on the drum behind.
        Special::Pilao => {
            s.hull
                .pipe(v(-1.0, 0.9, 1.9), v(1.0, 0.9, 1.9), 0.75, 18, paint.accent);
        }
        Special::Clava => {
            s.hull
                .block(v(0.0, 1.75, 0.5), v(0.3, 0.22, 0.6), 0.08, paint.second);
        }
        _ => {
            s.hull
                .block(v(0.0, 0.8, 1.95), v(0.8, 0.55, 0.4), 0.12, paint.second);
        }
    }
}

/// Box of rockets, all mouths visible.
fn pod(s: &mut Section, model: Special, paint: &Colors) {
    let (columns, rows, bore) = match model {
        Special::Granizo => (3, 2, 0.25),
        Special::Enxame => (4, 2, 0.19),
        _ => (5, 2, 0.25),
    };
    let step = bore * 2.35;
    let half = v(
        columns as f32 * step / 2.0 + 0.1,
        rows as f32 * step / 2.0 + 0.1,
        1.5,
    );
    let center = v(0.0, 0.85, -0.1);
    let tone = if model == Special::Chuvisco {
        paint.accent
    } else {
        paint.main
    };
    s.hull.block(center, half, 0.1, tone);
    s.hull.block(
        center + v(0.0, 0.0, 0.2),
        half * v(1.04, 1.05, 0.2),
        0.04,
        paint.second,
    );
    for tube in 0..columns * rows {
        let at = center
            + v(
                ((tube % columns) as f32 - (columns - 1) as f32 / 2.0) * step,
                ((tube / columns) as f32 - (rows - 1) as f32 / 2.0) * step,
                -half.z,
            );
        s.machinery.pipe(
            at + Vec3::Z * 0.1,
            at - Vec3::Z * 0.10,
            bore,
            12,
            paint.dark,
        );
        s.hull.at(Transform::from_translation(at), |b| {
            b.lathe(&[(-0.24, 0.0), (-0.11, bore * 0.72)], 12, |_| paint.accent);
        });
    }
    if model == Special::Enxame {
        // Swept cheeks, because everything there has to look fast.
        for x in [half.x, -half.x] {
            s.hull.block(
                v(x * 1.12, 0.85, 0.5),
                v(0.07, half.y * 0.8, 1.2),
                0.03,
                paint.second,
            );
        }
    }
}

/// Rack of mines seen from outside: four noses behind a frame.
fn rack(s: &mut Section, model: Special, paint: &Colors) {
    s.hull
        .block(v(0.0, 0.0, -0.1), v(1.5, 1.5, 0.5), 0.2, paint.main);
    for x in [-0.72f32, 0.72] {
        for y in [-0.72f32, 0.72] {
            s.machinery.at(Transform::from_xyz(x, y, 0.0), |b| {
                b.barrel(
                    &[
                        (-0.55, 0.62),
                        (-0.85, 0.62),
                        (-0.85, 0.5),
                        (-0.62, 0.46),
                        (-0.62, 0.0),
                    ],
                    20,
                    |segment| if segment < 2 { paint.metal } else { [0.05; 3] },
                );
            });
            let nose = v(x, y, -0.74);
            match model {
                Special::Ourico => {
                    s.hull.sphere(nose, 0.36, 10, |_| paint.accent);
                    s.machinery
                        .pipe(nose, nose - Vec3::Z * 0.6, 0.06, 6, paint.metal);
                }
                Special::Caravela => s.hull.sphere(nose, 0.38, 10, |_| paint.second),
                _ => s.hull.at(Transform::from_translation(nose), |b| {
                    b.lathe(&[(-0.55, 0.0), (0.1, 0.4)], 10, |_| paint.accent);
                }),
            }
        }
    }
    s.hull
        .block(v(0.0, 0.0, -0.75), v(0.12, 1.5, 0.12), 0.04, paint.second);
}

const STEEL: Paint = [0.46, 0.48, 0.52];
const TUNGSTEN: Paint = [0.20, 0.21, 0.24];
const BRASS: Paint = [0.72, 0.50, 0.16];
const SIGNAL: Paint = [0.85, 0.20, 0.06];
const YELLOW: Paint = [0.90, 0.62, 0.08];

/// Slug of a railgun, point at -Z. Only the menus show them; in battle they are streaks.
pub fn slug(kind: Slug) -> Section {
    let mut s = Section::new();
    let paint = colors(crate::sim::spec::Faction::Earth);
    let tail = |s: &mut Section, z: f32, radius: f32, reach: f32| {
        let shape = Fins {
            count: 4,
            root: [z - 0.8, z],
            tip: [z - 0.35, z],
            span: [radius, reach],
        };
        fins(s, &shape, STEEL);
    };
    match kind {
        Slug::Dart => {
            let profile = [
                (-3.0, 0.0),
                (-1.9, 0.30),
                (2.6, 0.30),
                (2.8, 0.2),
                (2.8, 0.0),
            ];
            body(&mut s, &profile, &[TUNGSTEN, STEEL, paint.dark]);
            tail(&mut s, 2.7, 0.3, 0.8);
        }
        // Twice as long for its width, carried in a sabot that falls away.
        Slug::Lance => {
            let profile = [(-3.9, 0.0), (-3.0, 0.16), (3.6, 0.16), (3.7, 0.0)];
            body(&mut s, &profile, &[TUNGSTEN, TUNGSTEN, STEEL]);
            for (z, reach) in [(-0.6f32, 0.62f32), (0.5, 0.62)] {
                let sabot = [
                    (z - 0.5, 0.16),
                    (z, reach),
                    (z + 0.35, reach),
                    (z + 0.4, 0.16),
                ];
                body(&mut s, &sabot, &[BRASS, YELLOW, BRASS]);
            }
            tail(&mut s, 3.6, 0.16, 0.6);
        }
        // Rings scored to come apart.
        Slug::Frangible => {
            body(&mut s, &[(-2.4, 0.0), (-1.7, 0.42)], &[STEEL]);
            for ring in 0..7 {
                let z = -1.7 + ring as f32 * 0.6;
                let tone = if ring % 2 == 0 { STEEL } else { BRASS };
                let slice = [(z, 0.42), (z + 0.05, 0.5), (z + 0.45, 0.5), (z + 0.5, 0.42)];
                body(&mut s, &slice, &[TUNGSTEN, tone, TUNGSTEN]);
                body(&mut s, &[(z + 0.5, 0.34), (z + 0.6, 0.34)], &[TUNGSTEN]);
            }
            body(&mut s, &[(2.4, 0.4), (2.5, 0.0)], &[STEEL]);
        }
        // A flask of something nobody wants aboard.
        Slug::Incendiary => {
            let profile = [
                (-2.6, 0.0),
                (-2.2, 0.26),
                (-1.4, 0.46),
                (-1.1, 0.46),
                (1.4, 0.46),
                (1.7, 0.46),
                (2.4, 0.30),
                (2.4, 0.0),
            ];
            body(
                &mut s,
                &profile,
                &[STEEL, STEEL, YELLOW, SIGNAL, YELLOW, STEEL, STEEL],
            );
            tail(&mut s, 2.4, 0.3, 0.85);
        }
    }
    bake(&mut s);
    s
}

/// Links of the belt that feeds the defence cannons, points at -Z.
pub fn belt(kind: Belt) -> Section {
    let mut s = Section::new();
    let rounds = 5;
    for round in 0..rounds {
        let x = 0.0;
        let y = (round as f32 - 2.0) * 0.62;
        let tone = match (kind, round % 2) {
            (Belt::Mixed, 0) | (Belt::Tungsten, _) => TUNGSTEN,
            (Belt::Mixed | Belt::Proximity, _) => SIGNAL,
        };
        s.at(Transform::from_xyz(x, y, 0.0), |s| {
            let case = [(2.0, 0.0), (2.0, 0.26), (0.0, 0.26), (-0.4, 0.2)];
            let mut case = case;
            case.reverse();
            body(s, &case, &[BRASS]);
            let point = match kind {
                Belt::Tungsten => vec![(-2.2, 0.0), (-1.5, 0.12), (-0.4, 0.17)],
                Belt::Mixed if round % 2 == 0 => vec![(-2.2, 0.0), (-1.5, 0.12), (-0.4, 0.17)],
                // Blunt, with the fuse in the nose.
                _ => vec![
                    (-1.8, 0.0),
                    (-1.8, 0.09),
                    (-1.5, 0.12),
                    (-1.2, 0.2),
                    (-0.4, 0.2),
                ],
            };
            let tones = if point.len() == 3 {
                vec![tone, tone]
            } else {
                vec![STEEL, STEEL, STEEL, tone]
            };
            body(s, &point, &tones);
        });
        for z in [0.3f32, 1.4] {
            s.machinery
                .block(v(x, y, z), v(0.28, 0.34, 0.1), 0.03, STEEL);
        }
    }
    bake(&mut s);
    s
}

/// Railgun turret; the rails point at -Z and end where every mount expects them to.
pub fn rail(model: Rail) -> Section {
    let paint = colors(model.spec().faction);
    let mut s = Section::new();
    // Coils along the rails, their half width and height, half gap between the rails, and
    // half width of the housing.
    let (coils, wide, tall, gap, house) = match model {
        Rail::Aldeia => (5, 0.58, 0.42, 0.32, 1.5),
        Rail::Forte => (7, 0.72, 0.52, 0.42, 2.0),
        Rail::Bastiao => (8, 0.86, 0.66, 0.50, 2.2),
        Rail::Cidadela => (9, 1.12, 0.88, 0.64, 2.6),
        Rail::Agulha => (10, 0.34, 0.34, 0.20, 1.1),
        Rail::Florete => (12, 0.42, 0.42, 0.24, 1.3),
        Rail::Estoque => (12, 0.52, 0.52, 0.30, 1.6),
        Rail::Rapieira => (16, 0.60, 0.60, 0.34, 1.8),
        Rail::Pua => (3, 0.80, 0.70, 0.46, 1.9),
        Rail::Malho => (4, 1.05, 0.90, 0.58, 2.3),
        Rail::Britadeira => (3, 1.20, 1.00, 0.66, 2.3),
        Rail::Bigorna => (5, 1.45, 1.20, 0.80, 2.8),
        model => signature::frame(model),
    };
    s.hull
        .block(v(0.0, 0.0, 0.9), v(house, 1.15, 2.9), 0.55, paint.main);
    s.hull.block(
        v(0.0, 0.35, -1.9),
        v(house * 0.58, 0.85, 1.1),
        0.3,
        paint.second,
    );
    s.machinery.lathe_y(-2.1, -1.0, 2.3, paint.metal);
    for x in [gap, -gap] {
        s.machinery.block(
            v(x, 0.1, -7.6),
            v(gap * 0.42, tall * 0.65, 6.2),
            0.05,
            paint.metal,
        );
    }
    let round = matches!(
        model,
        Rail::Agulha
            | Rail::Florete
            | Rail::Estoque
            | Rail::Rapieira
            | Rail::Alabarda
            | Rail::Leque
            | Rail::Sabre
    );
    let step = 10.2 / coils as f32;
    for coil in 0..coils {
        let z = -3.4 - coil as f32 * step;
        let tone = if coil % 3 == 0 {
            paint.accent
        } else {
            paint.dark
        };
        if round {
            // Closed rings, for a straighter shot.
            s.machinery.at(Transform::from_xyz(0.0, 0.1, z), |b| {
                b.lathe(
                    &[(-0.16, 0.0), (-0.16, wide), (0.16, wide), (0.16, 0.0)],
                    18,
                    |_| tone,
                );
            });
        } else {
            let thick = (step * 0.24).clamp(0.24, 0.62);
            s.machinery
                .block(v(0.0, 0.1, z), v(wide, tall, thick), 0.1, tone);
        }
    }
    match model {
        // Recoil cylinders.
        Rail::Bastiao | Rail::Cidadela => {
            for x in [house * 0.75, -house * 0.75] {
                s.machinery
                    .pipe(v(x, 0.7, -1.0), v(x, 0.7, -5.4), 0.34, 12, paint.accent);
            }
        }
        // Radiating blades that carry the heat of a faster shot away.
        Rail::Estoque | Rail::Rapieira => {
            for y in [0.95f32, -0.75] {
                s.hull
                    .block(v(0.0, y, -7.0), v(0.06, 0.30, 4.0), 0.02, paint.second);
            }
        }
        // A muzzle with nine holes.
        Rail::Britadeira => {
            s.hull
                .block(v(0.0, 0.1, -13.2), v(1.45, 1.25, 0.7), 0.15, paint.accent);
            for hole in 0..9 {
                let at = v(
                    (hole % 3) as f32 * 0.8 - 0.8,
                    (hole / 3) as f32 * 0.7 - 0.6,
                    0.0,
                );
                s.machinery.pipe(
                    at + v(0.0, 0.0, -13.2),
                    at + v(0.0, 0.0, -13.95),
                    0.24,
                    10,
                    [0.03; 3],
                );
            }
        }
        Rail::Bigorna => {
            s.hull
                .block(v(0.0, 0.1, -13.0), v(1.7, 1.5, 0.8), 0.2, paint.second);
        }
        Rail::Aldeia | Rail::Forte | Rail::Agulha | Rail::Florete | Rail::Pua | Rail::Malho => {}
        model => signature::rail(&mut s, model, &paint),
    }
    let mut dice = Dice(3, 0);
    s.at(
        Transform::from_xyz(0.0, 1.12, 1.4).with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
        |s| {
            let size = Vec2::new(house * 1.5, 3.2);
            greebles(s, size, 0.45, 8, &paint, &mut dice);
        },
    );
    bake(&mut s);
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(section: &Section) -> (Vec3, Vec3) {
        let points = section
            .hull
            .positions
            .iter()
            .chain(&section.machinery.positions)
            .chain(&section.glow.positions);
        points.fold(
            (Vec3::INFINITY, Vec3::NEG_INFINITY),
            |(low, high), point| (low.min(*point), high.max(*point)),
        )
    }

    #[test]
    fn no_two_missiles_share_a_silhouette() {
        let shapes = Missile::ALL.map(|model| {
            let (low, high) = bounds(&missile(model));
            assert!(high.z - low.z <= LONGEST, "{model:?} is too long");
            assert!(low.z < 0.0 && high.z > 0.0, "{model:?} is off centre");
            high - low
        });
        for (index, shape) in shapes.iter().enumerate() {
            for other in &shapes[..index] {
                assert!(shape.distance(*other) > 0.05, "{index} looks like another");
            }
        }
    }

    #[test]
    fn guns_end_where_the_shots_leave() {
        for model in Cannon::ALL {
            let (low, _) = bounds(&cannon(model));
            assert!((-3.0..-1.9).contains(&low.z), "{model:?} ends at {}", low.z);
        }
        for model in Special::ALL {
            let (low, high) = bounds(&special(model));
            assert!(
                (-6.0..-0.55).contains(&low.z) && high.z < 3.0,
                "{model:?} goes from {} to {}",
                low.z,
                high.z
            );
        }
        for model in Rail::ALL {
            let (low, _) = bounds(&rail(model));
            assert!(
                (-14.1..-13.5).contains(&low.z),
                "{model:?} ends at {}",
                low.z
            );
        }
    }
}
