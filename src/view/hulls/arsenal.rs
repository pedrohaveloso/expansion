//! Missiles and guns, one model each. The battle and the pictures on the menus use the same
//! ones, so what a card shows is what flies.
//!
//! Earth builds plain heavy cylinders, Venus thin needles with swept fins, Saturn whatever
//! can be welded together. Within a nation, the shape follows what the weapon is for.

use super::{Colors, Dice, Section, bake, colors, greebles, scaled, v};
use crate::sim::arms::{Cannon, Missile, Rail};
use crate::view::meshes::{Paint, regular};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

/// Length of the longest missile, metres.
#[cfg(test)]
pub const LONGEST: f32 = 8.0;

/// Fins around the axis: how many, from where to where along it, how far out and how thick.
struct Fins {
    count: usize,
    root: [f32; 2],
    /// Leading and trailing edge at the tip.
    tip: [f32; 2],
    /// Radius at the body and at the tip.
    span: [f32; 2],
}

fn fins(s: &mut Section, fins: &Fins, paint: Paint) {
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
fn bell(s: &mut Section, z: f32, throat: f32, mouth: f32, paint: &Colors) {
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
fn body(s: &mut Section, profile: &[(f32, f32)], tones: &[Paint]) {
    s.hull
        .lathe(profile, 24, |at| tones[at.min(tones.len() - 1)]);
}

/// Rounded nose from a point to the full radius.
fn ogive(z: f32, length: f32, radius: f32) -> [(f32, f32); 5] {
    [0.0f32, 0.12, 0.38, 0.70, 1.0]
        .map(|t| (z + length * t, radius * (1.0 - (1.0 - t).powi(2)).sqrt()))
}

fn shaped(nose: [(f32, f32); 5], rest: &[(f32, f32)]) -> Vec<(f32, f32)> {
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
    }
    s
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
        // Recoil cylinder above the barrel.
        Cannon::Marrao | Cannon::Baluarte => {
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
        Rail::Agulha | Rail::Florete | Rail::Estoque | Rail::Rapieira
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
