//! Classes with a hull of their own, built from the same parts as the rest of the fleet.
//! Stations follow the hull volumes in `sim::spec`.

use super::super::meshes::{Paint, regular};
use super::{
    Colors, Dice, Flag, LAMP_COLD, LAMP_GREEN, LAMP_RED, LAMP_WARM, Section, blade, facing_out,
    greebles, keel_gun, nav_lamp, on_surface, oval, saturn, scaled, side_flags, v, windows,
};
use crate::sim::spec::{ModuleKind, ShipSpec};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Centre and half size of one of the ship's hull volumes.
fn volume(ship: &ShipSpec, index: usize) -> (Vec3, Vec3) {
    let shape = ship.hull[index].shape;
    (shape.center.as_vec3(), shape.half.as_vec3())
}

fn lamps(s: &mut Section, x: f32, y: f32, z: f32) {
    nav_lamp(s, v(x, y, z), LAMP_GREEN);
    nav_lamp(s, v(-x, y, z), LAMP_RED);
}

/// Girder between two points, `half` thick across and along the hull.
pub(super) fn arm(s: &mut Section, from: Vec3, to: Vec3, half: Vec2, paint: Paint) {
    let along = to - from;
    let turn = Quat::from_rotation_arc(Vec3::X, along.normalize());
    let place = Transform::from_translation(from + along * 0.5).with_rotation(turn);
    s.hull.at(place, |b| {
        b.block(
            Vec3::ZERO,
            v(along.length() * 0.5, half.x, half.y),
            half.min_element() * 0.35,
            paint,
        );
    });
}

/// Earth pressure section: stretched octagon, collars, ports on the beam and equipment
/// bays above and below.
fn deck(s: &mut Section, (center, half): (Vec3, Vec3), k: f32, paint: &Colors, dice: &mut Dice) {
    s.at(Transform::from_translation(center), |s| {
        let (x, y, z) = (half.x, half.y, half.z);
        let bevel = (1.4 * k).min(z * 0.3);
        s.hull.loft(
            &[
                oval(-z, x * 0.86, y * 0.86),
                oval(-z + bevel, x, y),
                oval(z - bevel, x, y),
                oval(z, x * 0.86, y * 0.86),
            ],
            |segment, side| match segment {
                1 if side % 2 == 0 => paint.main,
                1 => scaled(paint.main, 0.84),
                _ => paint.second,
            },
        );
        let collars = (z / (4.0 * k)).round().max(1.0) as usize;
        for collar in 0..=collars {
            let at = (collar as f32 / collars as f32 * 2.0 - 1.0) * (z - bevel * 1.3);
            s.machinery.loft(
                &[
                    oval(at - 0.3 * k, x * 1.04, y * 1.04),
                    oval(at + 0.3 * k, x * 1.04, y * 1.04),
                ],
                |_, _| {
                    if collar == 0 {
                        paint.accent
                    } else {
                        paint.metal
                    }
                },
            );
        }
        let length = (z - bevel) * 1.7;
        for side in [1.0f32, -1.0] {
            s.at(facing_out(Vec3::Y * side * y, Vec3::Y * side), |s| {
                let count = (length / k).clamp(8.0, 26.0) as usize;
                greebles(s, Vec2::new(length, x * 0.72), 0.7 * k, count, paint, dice);
            });
            let rows = if y > 6.0 { 2 } else { 1 };
            for row in 0..rows {
                let lift = (row as f32 - (rows - 1) as f32 * 0.5) * y * 0.4;
                s.at(facing_out(v(side * x, lift, 0.0), Vec3::X * side), |s| {
                    let pitch = 1.1 * k.sqrt();
                    let count = (length * 0.7 / pitch) as usize;
                    let size = Vec2::new(0.55, 0.3) * k.sqrt();
                    windows(s, count, pitch, size, LAMP_WARM, dice);
                });
            }
        }
    });
}

/// Pair of spaced armour plates across the bow.
fn shield(s: &mut Section, z: [f32; 2], half: Vec2, k: f32, paint: &Colors) {
    let middle = z[0] + (z[1] - z[0]) * 0.45;
    s.hull.loft(
        &[
            oval(z[0], half.x * 0.86, half.y * 0.86),
            oval(z[0] + 0.4 * k, half.x, half.y),
            oval(middle, half.x, half.y),
        ],
        |_, side| {
            if side % 4 == 1 {
                paint.accent
            } else {
                paint.second
            }
        },
    );
    s.machinery.loft(
        &[
            oval(middle, half.x * 0.78, half.y * 0.78),
            oval(middle + 0.5 * k, half.x * 0.78, half.y * 0.78),
        ],
        |_, _| paint.dark,
    );
    s.hull.loft(
        &[
            oval(middle + 0.5 * k, half.x * 0.96, half.y * 0.96),
            oval(z[1], half.x * 0.9, half.y * 0.9),
        ],
        |_, _| paint.main,
    );
}

/// Every propellant tank as a banded cylinder tied to `spine`, the hull it hangs from.
fn tanks(s: &mut Section, ship: &ShipSpec, spine: f32, k: f32, paint: &Colors) {
    for module in ship.modules.iter().filter(|m| m.kind == ModuleKind::Tank) {
        let center = module.shape.center.as_vec3();
        let half = module.shape.half.as_vec3();
        let radius = half.x.min(half.y) * 1.08;
        let cap = (radius * 0.7).min(half.z * 0.5);
        s.at(Transform::from_translation(center), |s| {
            let mut profile = vec![(-half.z, 0.0)];
            for step in 1..=6 {
                let (sin, cos) = (step as f32 / 6.0 * FRAC_PI_2).sin_cos();
                profile.push((-half.z + cap * (1.0 - cos), radius * sin));
            }
            for step in 0..=6 {
                let (sin, cos) = (step as f32 / 6.0 * FRAC_PI_2).sin_cos();
                profile.push((half.z - cap * (1.0 - sin), radius * cos));
            }
            s.hull.lathe(&profile, 28, |segment| match segment {
                6 => paint.main,
                5 | 7 => paint.accent,
                _ => paint.second,
            });
            let body = half.z - cap;
            for band in 0..4 {
                let z = body * (band as f32 / 1.5 - 1.0);
                let width = 0.16 * k;
                s.machinery.lathe(
                    &[
                        (z - width, radius),
                        (z - width, radius * 1.05),
                        (z + width, radius * 1.05),
                        (z + width, radius),
                    ],
                    28,
                    |_| paint.dark,
                );
                let across = center.truncate();
                let reach = across.length() - spine;
                if reach > 0.0 {
                    let inward = -across.normalize().extend(0.0) * reach;
                    s.machinery
                        .pipe(Vec3::Z * z, Vec3::Z * z + inward, 0.3 * k, 8, paint.metal);
                }
            }
        });
    }
}

/// Muzzle block of a keel gun that runs inside the hull.
fn muzzle(s: &mut Section, at: Vec3, k: f32, paint: &Colors) {
    s.machinery.block(
        at + Vec3::Z * k,
        v(0.75, 0.75, 1.4) * k,
        0.15 * k,
        paint.metal,
    );
    s.machinery.block(
        at - Vec3::Z * 0.45 * k,
        v(0.3, 0.3, 0.1) * k,
        0.02,
        [0.02; 3],
    );
}

pub(super) fn bering(
    ship: &ShipSpec,
    paint: &Colors,
    [bow, middle, stern]: &mut [Section; 3],
) -> Vec<Flag> {
    let mut dice = Dice(101, 0);
    let (plate, neck, drum) = (volume(ship, 0), volume(ship, 1), volume(ship, 2));
    let k = 0.75;
    let (z0, z1) = (plate.0.z - plate.1.z, plate.0.z + plate.1.z);
    shield(bow, [z0, z1], plate.1.truncate(), k, paint);
    deck(bow, neck, k, paint, &mut dice);
    for side in 0..8 {
        let out = Vec2::from_angle((side as f32 + 0.5) * TAU / 8.0);
        bow.machinery.pipe(
            (out * plate.1.x * 0.84).extend(z1 - 0.3),
            (out * neck.1.x * 0.96).extend(z1 + 5.0),
            0.2,
            8,
            paint.accent,
        );
    }
    deck(stern, drum, k, paint, &mut dice);
    tanks(middle, ship, drum.1.x * 0.9, k, paint);
    // Cheek fairings carry the drum's load around the tanks.
    for side in [1.0f32, -1.0] {
        for up in [1.0f32, -1.0] {
            arm(
                middle,
                v(side * 3.0, up * 3.4, 3.2),
                v(side * 7.2, up * 1.8, 3.2),
                Vec2::new(0.35, 1.0),
                paint.second,
            );
        }
    }
    muzzle(bow, ship.railguns[0].position.as_vec3(), 0.7, paint);
    lamps(bow, plate.1.x * 0.96, 0.0, z1 - 0.8);
    lamps(stern, drum.1.x * 1.02, 1.6, 16.0);
    side_flags(neck.1.x + 0.24, 0.9, -5.6, 2.0).into()
}

pub(super) fn magellan(
    ship: &ShipSpec,
    paint: &Colors,
    [bow, middle, stern]: &mut [Section; 3],
) -> Vec<Flag> {
    let mut dice = Dice(103, 0);
    let (spine, drum) = (volume(ship, 0), volume(ship, 3));
    deck(bow, spine, 1.0, paint, &mut dice);
    shield(bow, [-40.0, -37.4], Vec2::splat(6.4), 1.0, paint);
    deck(stern, drum, 1.2, paint, &mut dice);
    for index in [1, 2] {
        let (center, half) = volume(ship, index);
        let side = center.x.signum();
        middle.at(Transform::from_translation(center), |s| {
            // Slab of launch cells: armoured face forward, blow-off panels on the beam.
            s.hull
                .block(Vec3::ZERO, half * v(0.96, 0.96, 1.0), 0.9, paint.main);
            s.hull.block(
                Vec3::Z * (1.6 - half.z),
                v(half.x, half.y, 1.5),
                0.4,
                paint.second,
            );
            s.hull.block(
                Vec3::Z * (half.z - 2.0),
                v(half.x * 0.99, half.y * 0.99, 0.5),
                0.2,
                paint.accent,
            );
            for column in 0..6 {
                for row in 0..3 {
                    let at = v(
                        side * half.x * 0.97,
                        (row as f32 - 1.0) * 4.6,
                        -11.0 + column as f32 * 4.2,
                    );
                    let tone = scaled(paint.main, dice.range(0.72, 1.05));
                    s.hull.block(at, v(0.22, 2.0, 1.8), 0.1, tone);
                }
            }
            for up in [1.0f32, -1.0] {
                s.at(
                    facing_out(Vec3::Y * up * half.y * 0.96, Vec3::Y * up),
                    |s| {
                        greebles(s, Vec2::new(28.0, 7.0), 0.8, 20, paint, &mut dice);
                    },
                );
            }
        });
        for z in [-19.0f32, -8.0, 3.0] {
            for y in [2.4f32, -2.4] {
                arm(
                    middle,
                    v(side * 3.6, y, z),
                    v(side * 9.0, y * 1.8, z),
                    Vec2::new(0.8, 1.5),
                    paint.second,
                );
            }
            middle.machinery.pipe(
                v(side * 4.0, 0.0, z + 2.4),
                v(side * 9.0, 0.0, z + 2.4),
                0.5,
                10,
                paint.metal,
            );
        }
    }
    lamps(middle, 18.2, 5.0, 7.0);
    side_flags(18.35, 0.0, 6.6, 3.4).into()
}

pub(super) fn hormuz(
    ship: &ShipSpec,
    paint: &Colors,
    [bow, middle, stern]: &mut [Section; 3],
) -> Vec<Flag> {
    let mut dice = Dice(107, 0);
    let (fore, collar, aft) = (volume(ship, 0), volume(ship, 1), volume(ship, 2));
    deck(bow, fore, 1.3, paint, &mut dice);
    shield(bow, [-59.6, -56.4], Vec2::splat(9.0), 1.3, paint);
    deck(stern, aft, 1.5, paint, &mut dice);
    // Twenty facets put a flat under each of the ten cannons.
    let (z, reach, thick) = (collar.0.z, collar.1.x / (PI / 20.0).cos(), collar.1.z);
    middle.hull.loft(
        &[
            regular(z - thick, 20, reach * 0.88),
            regular(z - thick * 0.6, 20, reach),
            regular(z + thick * 0.6, 20, reach),
            regular(z + thick, 20, reach * 0.88),
        ],
        |segment, side| match segment {
            1 if side % 2 == 0 => paint.second,
            1 => paint.main,
            _ if side % 4 == 0 => paint.accent,
            _ => scaled(paint.main, 0.88),
        },
    );
    for spoke in 0..10 {
        let turn = Quat::from_rotation_z(spoke as f32 * TAU / 10.0);
        for (face, along) in [(-1.0f32, 26.0f32), (1.0, 15.0)] {
            middle.at(Transform::from_rotation(turn), |s| {
                // Buttress from the rim down to the hull.
                let (rim, foot) = (z + face * thick, z + face * (thick + along * 0.5));
                s.machinery.pipe(
                    v(16.0, 0.0, rim),
                    v(if face < 0.0 { 7.0 } else { 10.4 }, 0.0, foot),
                    0.42,
                    8,
                    paint.metal,
                );
                let place = Transform::from_xyz(12.4, 0.0, rim)
                    .with_rotation(Quat::from_rotation_arc(Vec3::Z, Vec3::Z * face));
                s.at(place, |s| {
                    greebles(s, Vec2::new(6.4, 4.4), 0.9, 6, paint, &mut dice);
                });
            });
        }
    }
    lamps(middle, 19.6, 0.0, z);
    lamps(stern, 11.5, 0.0, 40.0);
    side_flags(aft.1.x + 0.3, -4.4, 22.0, 5.0).into()
}

pub(super) fn indian(
    ship: &ShipSpec,
    paint: &Colors,
    [bow, middle, stern]: &mut [Section; 3],
) -> Vec<Flag> {
    let mut dice = Dice(109, 0);
    let (gallery, citadel, drum) = (volume(ship, 0), volume(ship, 1), volume(ship, 2));
    let (front, back) = (gallery.0.z - gallery.1.z, gallery.0.z + gallery.1.z);
    // Two armoured jaws with the three barrels between them.
    for up in [1.0f32, -1.0] {
        bow.hull.block(
            v(0.0, up * 4.9, front + 17.0),
            v(12.6, 1.4, 16.0),
            0.6,
            paint.main,
        );
        bow.hull.block(
            v(0.0, up * 5.2, front + 1.6),
            v(13.0, 1.5, 1.8),
            0.5,
            paint.accent,
        );
        bow.at(
            facing_out(v(0.0, up * 6.3, front + 17.0), Vec3::Y * up),
            |s| {
                greebles(s, Vec2::new(26.0, 18.0), 0.9, 26, paint, &mut dice);
            },
        );
    }
    for x in [12.0f32, 4.2, -4.2, -12.0] {
        bow.hull.block(
            v(x, 0.0, front + 20.0),
            v(0.7, 4.4, 13.0),
            0.25,
            paint.second,
        );
    }
    let body = f32::midpoint(front + 30.0, back);
    let long = (back - front - 30.0) * 0.5;
    deck(
        bow,
        (v(0.0, 0.0, body), v(gallery.1.x, gallery.1.y, long)),
        1.6,
        paint,
        &mut dice,
    );
    for gun in &ship.railguns {
        let at = gun.position.as_vec3();
        keel_gun(bow, at, 40.0, 1.7, paint);
        muzzle(bow, at + Vec3::Z * 0.8, 1.5, paint);
    }
    deck(middle, citadel, 1.9, paint, &mut dice);
    deck(stern, drum, 1.9, paint, &mut dice);
    tanks(stern, ship, drum.1.x * 0.9, 1.8, paint);
    middle.hull.block(
        v(0.0, 13.0, 8.0),
        v(4.4, 2.0, 6.4),
        0.8,
        scaled(paint.main, 0.95),
    );
    middle.at(
        Transform::from_xyz(0.0, 13.4, 1.55).with_rotation(Quat::from_rotation_y(PI)),
        |s| windows(s, 7, 1.1, Vec2::new(0.8, 0.5), LAMP_WARM, &mut dice),
    );
    lamps(bow, 13.8, 0.0, front + 2.0);
    lamps(stern, 13.6, 6.0, 66.0);
    side_flags(citadel.1.x + 0.35, -3.6, 21.0, 6.0).into()
}

/// Venus hull: a run of blade stations, ivory above and wine below.
fn blades(s: &mut Section, stations: &[(f32, f32, f32)], band: usize, paint: &Colors) {
    let hull: Vec<_> = stations.iter().map(|&(z, w, h)| blade(z, w, h)).collect();
    s.hull.loft(&hull, |segment, side| match side {
        _ if segment == band => paint.accent,
        0..=2 => paint.main,
        _ => paint.second,
    });
}

/// Trenches of machinery along the top and bottom of a blade.
fn trenches(
    s: &mut Section,
    at: Vec3,
    lift: f32,
    size: Vec2,
    rise: f32,
    paint: &Colors,
    dice: &mut Dice,
) {
    for up in [1.0f32, -1.0] {
        s.at(facing_out(at + Vec3::Y * up * lift, Vec3::Y * up), |s| {
            let count = (size.x * 1.4 / rise.max(0.4)).clamp(8.0, 24.0) as usize;
            greebles(s, size, rise, count, paint, dice);
        });
    }
}

/// Lit gallery along the lower chine of a blade.
fn gallery(s: &mut Section, at: Vec3, side: f32, count: usize, size: f32, dice: &mut Dice) {
    let turn = Quat::from_rotation_y(side * FRAC_PI_2) * Quat::from_rotation_x(0.75);
    s.at(Transform::from_translation(at).with_rotation(turn), |s| {
        windows(
            s,
            count,
            size * 1.7,
            Vec2::new(size, size * 0.5),
            LAMP_COLD,
            dice,
        );
    });
}

pub(super) fn sif(
    ship: &ShipSpec,
    paint: &Colors,
    [bow, middle, stern]: &mut [Section; 3],
) -> Vec<Flag> {
    let mut dice = Dice(113, 0);
    blades(
        bow,
        &[
            (-14.0, 0.15, 0.1),
            (-9.0, 0.95, 0.75),
            (-8.6, 1.0, 0.8),
            (-3.0, 1.6, 1.25),
        ],
        1,
        paint,
    );
    blades(
        middle,
        &[(-3.0, 1.6, 1.25), (1.4, 1.9, 1.4), (2.0, 2.5, 1.65)],
        1,
        paint,
    );
    blades(
        stern,
        &[
            (2.0, 2.5, 1.65),
            (7.6, 2.7, 1.75),
            (8.2, 2.6, 1.7),
            (9.8, 1.7, 1.4),
        ],
        1,
        paint,
    );
    tanks(stern, ship, 1.4, 0.45, paint);
    // Four swept fins in a cross.
    for fin in 0..4 {
        let turn = Quat::from_rotation_z(PI * 0.25 + fin as f32 * FRAC_PI_2);
        stern.at(Transform::from_rotation(turn), |s| {
            for (face, order) in [(0.09f32, [0usize, 1, 2, 3]), (-0.09, [3, 2, 1, 0])] {
                let outline = [
                    v(1.2, face, 3.0),
                    v(4.4, face, 8.4),
                    v(4.4, face, 10.6),
                    v(1.2, face, 9.2),
                ];
                let tone = if fin < 2 { paint.main } else { paint.second };
                s.hull.quad(order.map(|corner| outline[corner]), tone);
            }
            s.hull
                .block(v(4.4, 0.0, 9.5), v(0.16, 0.16, 1.5), 0.05, paint.accent);
        });
    }
    trenches(
        middle,
        v(0.0, 0.0, -0.6),
        1.32,
        Vec2::new(3.6, 1.1),
        0.22,
        paint,
        &mut dice,
    );
    bow.at(facing_out(v(0.0, 1.1, -4.6), Vec3::Y), |s| {
        windows(s, 3, 0.5, Vec2::new(0.36, 0.6), LAMP_COLD, &mut dice);
    });
    keel_gun(bow, ship.railguns[0].position.as_vec3(), 10.6, 0.5, paint);
    lamps(stern, 2.75, 0.0, 7.0);
    side_flags(2.62, 0.45, 5.6, 1.1).into()
}

pub(super) fn freyja(
    ship: &ShipSpec,
    paint: &Colors,
    [bow, middle, stern]: &mut [Section; 3],
) -> Vec<Flag> {
    let mut dice = Dice(127, 0);
    blades(
        bow,
        &[
            (-42.0, 0.5, 0.35),
            (-32.0, 2.4, 1.7),
            (-31.2, 2.5, 1.8),
            (-14.0, 3.8, 2.8),
        ],
        1,
        paint,
    );
    blades(
        middle,
        &[
            (-14.0, 3.8, 2.8),
            (-1.0, 4.8, 3.4),
            (0.0, 6.4, 4.4),
            (14.0, 7.6, 5.0),
        ],
        1,
        paint,
    );
    blades(
        stern,
        &[
            (14.0, 7.6, 5.0),
            (24.0, 7.6, 5.0),
            (25.0, 7.4, 4.9),
            (31.0, 4.8, 4.0),
        ],
        1,
        paint,
    );
    // Armed outrigger, starboard only.
    middle.at(Transform::from_xyz(15.0, 0.0, 0.0), |s| {
        blades(
            s,
            &[
                (-24.0, 2.6, 2.2),
                (-19.0, 3.6, 3.0),
                (-18.0, 3.7, 3.1),
                (16.0, 3.7, 3.1),
                (27.0, 1.2, 0.9),
            ],
            1,
            paint,
        );
        trenches(
            s,
            v(0.0, 0.0, 8.0),
            3.0,
            Vec2::new(12.0, 2.6),
            0.6,
            paint,
            &mut dice,
        );
    });
    for (z, sweep) in [(-6.0f32, 5.0f32), (9.0, 3.0), (18.0, -2.0)] {
        arm(
            middle,
            v(3.4, 0.0, z + sweep),
            v(12.6, 0.0, z),
            Vec2::new(0.6, 1.7),
            paint.second,
        );
        middle.machinery.pipe(
            v(3.4, 0.9, z + sweep + 1.0),
            v(12.6, 0.9, z + 1.0),
            0.28,
            8,
            paint.metal,
        );
    }
    // Counterweight blister and crew gallery on the empty side.
    middle.hull.block(
        v(-7.0, 0.0, 10.0),
        v(1.6, 2.2, 7.0),
        0.8,
        scaled(paint.main, 0.92),
    );
    gallery(middle, v(-6.6, -1.9, 3.0), -1.0, 7, 0.6, &mut dice);
    gallery(middle, v(6.0, -1.9, 4.0), 1.0, 6, 0.6, &mut dice);
    trenches(
        middle,
        v(0.0, 0.0, 6.0),
        4.6,
        Vec2::new(10.0, 4.0),
        0.7,
        paint,
        &mut dice,
    );
    keel_gun(bow, ship.railguns[0].position.as_vec3(), 32.0, 1.0, paint);
    nav_lamp(middle, v(18.9, 0.0, 12.0), LAMP_GREEN);
    nav_lamp(middle, v(-8.8, 0.0, 12.0), LAMP_RED);
    let [mut starboard, port] = side_flags(8.75, 0.0, 9.0, 3.2);
    starboard.transform.translation = v(18.9, 0.2, 2.0);
    vec![starboard, port]
}

pub(super) fn themis(
    ship: &ShipSpec,
    paint: &Colors,
    [bow, middle, stern]: &mut [Section; 3],
) -> Vec<Flag> {
    let mut dice = Dice(131, 0);
    blades(
        bow,
        &[
            (-62.0, 1.0, 0.7),
            (-54.0, 2.6, 1.9),
            (-53.0, 2.7, 2.0),
            (-22.0, 3.3, 2.5),
        ],
        1,
        paint,
    );
    blades(
        middle,
        &[
            (-22.0, 3.3, 2.5),
            (-2.0, 3.8, 2.9),
            (-1.0, 4.6, 3.6),
            (8.0, 6.4, 4.8),
        ],
        1,
        paint,
    );
    blades(
        stern,
        &[
            (8.0, 6.4, 4.8),
            (36.0, 6.4, 4.8),
            (37.2, 6.2, 4.7),
            (45.0, 4.4, 4.0),
        ],
        1,
        paint,
    );
    let gun = ship.railguns[0].position.as_vec3();
    keel_gun(bow, gun, 68.0, 1.35, paint);
    // Capacitor drums along the barrel, paired over the spine.
    for step in 0..9 {
        let z = -50.0 + step as f32 * 5.4;
        for side in [1.0f32, -1.0] {
            let x = side * (2.3 + step as f32 * 0.09);
            bow.machinery.pipe(
                v(x, -1.9, z),
                v(x, -1.9, z + 3.6),
                0.62,
                12,
                if step % 3 == 0 {
                    paint.accent
                } else {
                    paint.metal
                },
            );
        }
    }
    // Rangefinder boom over the bow.
    let sight = v(0.0, 3.0, -44.0);
    bow.hull.block(sight, v(0.7, 0.55, 3.4), 0.25, paint.second);
    bow.machinery
        .pipe(sight, v(0.0, 3.6, -14.0), 0.26, 8, paint.metal);
    for z in [-42.0f32, -30.0, -18.0] {
        bow.machinery
            .pipe(v(0.0, 3.2, z), v(0.0, 1.6, z + 1.4), 0.2, 8, paint.metal);
    }
    tanks(stern, ship, 5.0, 1.0, paint);
    trenches(
        middle,
        v(0.0, 0.0, 16.0),
        4.7,
        Vec2::new(14.0, 3.6),
        0.8,
        paint,
        &mut dice,
    );
    gallery(middle, v(5.4, -1.9, 10.0), 1.0, 9, 0.62, &mut dice);
    gallery(middle, v(-5.4, -1.9, 10.0), -1.0, 9, 0.62, &mut dice);
    lamps(stern, 12.3, 0.0, 24.0);
    [1.0f32, -1.0]
        .map(|side| Flag {
            transform: facing_side(v(side * 5.0, 1.9, 30.0), side, 0.98),
            size: Vec2::new(4.2, 2.8),
        })
        .into()
}

/// Lies on the upper facet of a blade, leaning inwards by `lean` radians.
fn facing_side(at: Vec3, side: f32, lean: f32) -> Transform {
    let normal = v(side * lean.cos(), lean.sin(), 0.0);
    let turn = Quat::from_rotation_z(side * lean) * Quat::from_rotation_y(side * FRAC_PI_2);
    Transform::from_translation(at + normal * 0.5).with_rotation(turn)
}

pub(super) fn lakshmi(
    ship: &ShipSpec,
    paint: &Colors,
    [bow, middle, stern]: &mut [Section; 3],
) -> Vec<Flag> {
    let mut dice = Dice(137, 0);
    blades(
        bow,
        &[
            (-66.0, 1.0, 0.7),
            (-50.0, 4.4, 3.2),
            (-49.0, 4.6, 3.3),
            (-26.0, 6.6, 4.8),
        ],
        1,
        paint,
    );
    blades(
        middle,
        &[
            (-26.0, 6.6, 4.8),
            (0.0, 7.4, 5.4),
            (1.2, 9.4, 6.8),
            (26.0, 12.0, 8.4),
        ],
        1,
        paint,
    );
    blades(
        stern,
        &[
            (26.0, 12.0, 8.4),
            (46.0, 12.0, 8.4),
            (47.4, 11.6, 8.2),
            (58.0, 7.4, 6.6),
        ],
        1,
        paint,
    );
    for index in 2..6 {
        let (center, half) = volume(ship, index);
        let (side, up) = (center.x.signum(), center.y.signum());
        middle.at(Transform::from_translation(center), |s| {
            // The edge of each blade sweeps back from a long point.
            blades(
                s,
                &[
                    (-half.z - 4.0, 0.7, 0.5),
                    (-half.z + 4.0, 3.2, 2.5),
                    (-half.z + 5.2, 3.4, 2.7),
                    (8.0, half.x, half.y),
                    (half.z - 6.0, half.x, half.y),
                    (half.z + 6.0, 1.0, 0.7),
                ],
                1,
                paint,
            );
            trenches(
                s,
                v(0.0, 0.0, 10.0),
                3.3,
                Vec2::new(13.0, 3.2),
                0.7,
                paint,
                &mut dice,
            );
        });
        for (z, sweep) in [(-4.0f32, 8.0f32), (16.0, 7.0)] {
            let (from, to) = (
                v(side * 6.4, up * 2.6, z + sweep),
                center.with_z(z) - v(side * 3.0, up * 1.8, 0.0),
            );
            arm(middle, from, to, Vec2::new(0.9, 2.8), paint.second);
            middle.machinery.pipe(
                from + Vec3::Z * 3.0,
                to + Vec3::Z * 3.0,
                0.42,
                10,
                paint.metal,
            );
        }
        let lamp = if side > 0.0 { LAMP_GREEN } else { LAMP_RED };
        nav_lamp(middle, center + v(side * 4.7, 0.0, 16.0), lamp);
    }
    gallery(middle, v(8.8, -3.0, 12.0), 1.0, 10, 0.8, &mut dice);
    gallery(middle, v(-8.8, -3.0, 12.0), -1.0, 10, 0.8, &mut dice);
    for x in [3.0f32, -3.0] {
        trenches(
            bow,
            v(x * 0.6, 0.0, -26.0),
            4.6,
            Vec2::new(15.0, 3.0),
            0.9,
            paint,
            &mut dice,
        );
        trenches(
            stern,
            v(x, 0.0, 40.0),
            8.3,
            Vec2::new(16.0, 4.0),
            1.0,
            paint,
            &mut dice,
        );
    }
    [1.0f32, -1.0]
        .map(|side| Flag {
            transform: facing_side(v(side * 8.6, 4.2, 37.0), side, 0.76),
            size: Vec2::new(6.6, 4.4),
        })
        .into()
}

/// Saturn brawler: the common frame behind overlapping slabs cut from a mining shield.
pub(super) fn mimas(ship: &ShipSpec, paint: &Colors, sections: &mut [Section; 3]) -> Vec<Flag> {
    let flags = saturn(ship, paint, sections);
    let mut dice = Dice(139, 0);
    let (center, half) = volume(ship, 0);
    let front = center.z - half.z;
    let bow = &mut sections[0];
    for row in 0..3 {
        for column in 0..3 {
            let at = v(
                (column as f32 - 1.0) * half.x * 0.68,
                (row as f32 - 1.0) * half.y * 0.68,
                front - 0.9 - 0.7 * ((row + column) % 2) as f32,
            );
            let tone = match dice.roll() {
                r if r < 0.55 => scaled(paint.main, dice.range(0.7, 1.05)),
                r if r < 0.8 => scaled(paint.second, dice.range(0.8, 1.2)),
                _ => paint.dark,
            };
            bow.hull
                .block(at, v(half.x * 0.36, half.y * 0.36, 0.9), 0.35, tone);
            for (x, y) in [(1.0f32, 1.0f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                let bolt = at + v(x * half.x * 0.27, y * half.y * 0.27, -0.9);
                bow.machinery.sphere(bolt, 0.34, 6, |_| paint.metal);
            }
        }
    }
    // Shock absorbers run from the slab back past the magazines.
    for (x, y) in [(1.0f32, 1.0f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        let from = v(x * half.x * 0.7, y * half.y * 0.8, center.z + half.z);
        let to = v(x * 5.6, y * 6.4, 13.0);
        let knee = from.lerp(to, 0.45);
        sections[1].machinery.pipe(from, knee, 0.95, 14, paint.dark);
        sections[1].machinery.pipe(knee, to, 0.58, 12, paint.metal);
        sections[1].hull.sphere(from, 1.3, 10, |_| paint.accent);
    }
    flags
}

/// Folded crane: a slewing base, two lattice booms and a grapple.
fn crane(s: &mut Section, base: Vec3, out: Vec3, elbow: Vec3, tip: Vec3, paint: &Colors) {
    s.hull.at(on_surface(base, out), |b| {
        b.lathe(
            &[(-1.0, 3.0), (0.8, 3.0), (1.8, 2.2), (1.8, 0.0)],
            20,
            |segment| {
                if segment == 0 {
                    paint.accent
                } else {
                    paint.main
                }
            },
        );
    });
    let shoulder = base + out * 1.8;
    for (from, to, half) in [(shoulder, elbow, 1.0f32), (elbow, tip, 0.75)] {
        let along = to - from;
        let place = Transform::from_translation(from)
            .with_rotation(Quat::from_rotation_arc(Vec3::Z, along.normalize()));
        s.machinery.at(place, |b| {
            b.truss([0.0, along.length()], half, 2.4, 0.16, paint.accent);
        });
        s.hull.sphere(to, half * 1.35, 10, |_| paint.second);
    }
    s.machinery
        .pipe(shoulder + out, elbow + out * 0.8, 0.34, 8, paint.metal);
    for claw in 0..3 {
        let turn = Quat::from_axis_angle(out, claw as f32 * TAU / 3.0);
        let side = turn * Vec3::Z;
        s.machinery
            .pipe(tip, tip + side * 1.6 - out * 1.2, 0.3, 8, paint.dark);
        s.machinery.pipe(
            tip + side * 1.6 - out * 1.2,
            tip + side * 0.8 - out * 3.0,
            0.24,
            8,
            paint.dark,
        );
    }
}

/// Saturn yard ship: the common frame plus the two cranes it was built around.
pub(super) fn enceladus(ship: &ShipSpec, paint: &Colors, sections: &mut [Section; 3]) -> Vec<Flag> {
    let flags = saturn(ship, paint, sections);
    crane(
        &mut sections[1],
        v(13.0, 8.0, -20.0),
        Vec3::Y,
        v(15.0, 16.0, -4.0),
        v(13.0, 14.0, 13.0),
        paint,
    );
    crane(
        &mut sections[1],
        v(-13.0, -8.0, 14.0),
        Vec3::NEG_Y,
        v(-15.0, -16.0, -2.0),
        v(-13.0, -13.0, -18.0),
        paint,
    );
    flags
}
