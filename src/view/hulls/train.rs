//! The ships that go with a fleet: electronic warfare, tenders, civilians and the station.
//! Stations of each hull follow the volumes in `sim::yards::train`.

use super::earth::{drum, gussets, shield, stern};
use super::kit::{CORNERS, Form, Kit, SIDES};
use super::saturn::{boiler, cab, container, engine, spine};
use super::venus::{chines, shroud};
use super::{LAMP_COLD, LAMP_WARM, scaled, v};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const O: (f32, f32) = (0.0, 0.0);
const OCT: Form = Form::Octagon;
const EDGE: Form = Form::Blade(0.42);

/// Wall of emitters, `wide` by `tall`, looking out from the ship.
fn array(y: &mut Kit, center: Vec3, out: Vec3, [wide, tall]: [f32; 2], cells: [i32; 2]) {
    let p = y.p;
    let turn = Quat::from_rotation_arc(Vec3::NEG_Z, out);
    let place = Transform::from_translation(center).with_rotation(turn);
    y.at(place, |y| {
        y.block(Vec3::ZERO, v(wide, tall, 0.34), p.second);
        let step = Vec2::new(wide * 1.84 / cells[0] as f32, tall * 1.84 / cells[1] as f32);
        for column in 0..cells[0] {
            for line in 0..cells[1] {
                let at = Vec2::new(column as f32 + 0.5, line as f32 + 0.5) * step
                    - Vec2::new(wide, tall) * 0.92;
                let tone = if (column * 3 + line * 5) % 11 == 0 {
                    p.accent
                } else {
                    scaled(p.main, 0.92)
                };
                y.s.machinery.block(
                    at.extend(-0.4),
                    v(step.x * 0.40, step.y * 0.40, 0.12),
                    0.03,
                    tone,
                );
            }
        }
    });
}

pub(super) fn tyrrhenian(y: &mut Kit) {
    let p = y.p;
    shield(y, O, OCT, [-55.4, -50.6], 6.8, 6.6);
    gussets(y, 6, (5.6, -50.8), (5.2, -44.0), 0.5);
    drum(y, O, [-51.0, -28.0], 5.6, 5.6);
    drum(y, O, [-28.0, -3.0], 5.6, 5.6);
    stern(y, O, [1.0, 43.0], 8.4, 8.4, 0.76);
    for up in SIDES {
        // A tower with a wall of emitters on each face.
        y.skin(
            (0.0, up * 11.4),
            Form::Box(0.24),
            &[
                [-24.0, 1.4, 5.0],
                [-22.4, 2.2, 6.0],
                [-6.0, 2.4, 6.0],
                [-4.0, 1.4, 4.6],
            ],
        );
        for side in SIDES {
            array(
                y,
                v(side * 3.0, up * 11.6, -14.0),
                Vec3::X * side,
                [8.0, 5.0],
                [9, 6],
            );
            for z in [-20.0f32, -8.0] {
                y.beam(
                    v(side * 4.0, up * 4.0, z),
                    v(side * 2.4, up * 7.4, z),
                    Vec2::new(0.4, 0.7),
                    p.accent,
                );
            }
        }
    }
    // Wave guides that feed the towers from the reactor.
    for (x, u) in CORNERS {
        y.pipe(
            v(x * 3.4, u * 7.9, 4.0),
            v(x * 1.4, u * 8.4, -5.0),
            0.42,
            p.metal,
        );
        y.pipe(
            v(x * 3.4, u * 7.9, 4.0),
            v(x * 3.4, u * 8.2, 20.0),
            0.42,
            p.metal,
        );
    }
    for x in [-0.9f32, 0.9] {
        y.pipe(v(x, 17.0, -7.0), v(x * 0.4, 25.0, -6.0), 0.09, p.metal);
    }
    y.visor(v(0.0, 5.7, -43.0), v(2.2, 0.4, 0.8));
    y.lamps(8.5, 0.0, 3.0);
    y.flag(8.0, 1.6, 27.0, 4.4);
    y.outfit(6.0);
}

pub(super) fn metis(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        EDGE,
        &[
            [-52.0, 1.2, 1.0],
            [-46.0, 3.2, 2.7],
            [-34.0, 4.6, 3.9],
            [-10.0, 4.6, 3.9],
            [2.0, 4.4, 3.7],
        ],
    );
    shroud(y, O, [-3.0, 44.0], 7.6, 6.2);
    chines(y, &[(4.0, 6.8), (18.0, 7.6), (32.0, 7.4)], 3.6, 3.2);
    // The hoop: a loop of antenna, thickest where a transmitter sits on it.
    y.hoop(O, [-6.0, -2.0], [15.4, 17.2], 48, p.main);
    y.hoop(O, [-6.5, -5.7], [15.0, 17.6], 48, p.accent);
    y.hoop(O, [-2.3, -1.5], [15.0, 17.6], 48, p.second);
    for spot in 0..4 {
        let out = Vec2::from_angle(spot as f32 * FRAC_PI_2);
        let along = Vec2::from_angle((spot as f32 + 1.0) * FRAC_PI_2);
        let half = (out.abs() * 1.6 + along.abs() * 3.4).extend(2.8);
        y.block((out * 16.4).extend(-4.0), half, p.main);
        // Swept spokes, thin enough to look like wings from ahead.
        y.plate(
            &[
                (out * 4.0).extend(-14.0),
                (out * 4.0).extend(-1.0),
                (out * 15.6).extend(-2.2),
                (out * 15.6).extend(-5.8),
            ],
            0.5,
            p.second,
        );
    }
    // Rods all around, tuned to different voices.
    for rod in 0..28 {
        let turn = (rod as f32 + 0.5) / 28.0 * TAU;
        let out = Vec2::from_angle(turn);
        let long = 3.0 + 2.2 * (turn * 3.0).sin().abs();
        y.pipe(
            (out * 16.6).extend(-5.8),
            (out * 17.4).extend(-5.8 - long),
            0.09,
            if rod % 4 == 0 { p.accent } else { p.metal },
        );
    }
    y.visor(v(0.0, 3.2, -40.0), v(1.5, 0.3, 1.8));
    y.lamps(7.7, 0.0, 6.0);
    y.flag(7.0, 1.4, 22.0, 3.4);
    y.outfit(5.0);
}

pub(super) fn tarqeq(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 0.0, -47.0), v(6.4, 5.6, 9.0));
    spine(y, O, [-38.0, 19.0], 2.3);
    engine(y, v(0.0, 0.0, 32.0), v(9.6, 9.6, 13.0));
    for side in SIDES {
        container(y, v(side * 7.6, 0.0, 0.0), v(4.2, 4.2, 9.0));
        for z in [-6.0f32, 6.0] {
            y.beam(
                v(side * 1.8, 0.0, z),
                v(side * 4.0, 0.0, z),
                Vec2::new(0.5, 0.8),
                p.metal,
            );
        }
    }
    // The dish: petals riveted on ribs, some of them from another dish.
    let hub = v(0.0, 21.0, -10.6);
    let bowl = |r: f32| -14.0 - 3.6 * (r / 13.0).powi(2) + 1.8;
    let petals = 16;
    for petal in 0..petals {
        let (a, b) = (
            petal as f32 / petals as f32 * TAU,
            (petal as f32 + 1.0) / petals as f32 * TAU,
        );
        for (inner, outer) in [(1.6f32, 7.4f32), (7.6, 13.0)] {
            let at =
                |turn: f32, r: f32| (Vec2::from_angle(turn) * r).extend(bowl(r)) + Vec3::Y * 21.0;
            let tone = y.patch();
            y.plate(
                &[at(a, inner), at(a, outer), at(b, outer), at(b, inner)],
                0.32,
                tone,
            );
        }
        let out = Vec2::from_angle(a);
        y.pipe(
            hub + Vec3::Z * 1.0,
            (out * 12.6).extend(bowl(12.6) + 0.5) + Vec3::Y * 21.0,
            0.16,
            p.metal,
        );
    }
    y.drum(
        (0.0, 21.0),
        &[
            (-12.6, 0.0),
            (-12.4, 2.4),
            (-9.0, 2.4),
            (-8.0, 1.2),
            (-8.0, 0.0),
        ],
        |_| p.dark,
    );
    // Three legs hold the ear in front of it.
    for leg in 0..3 {
        let out = Vec2::from_angle(leg as f32 / 3.0 * TAU + FRAC_PI_2);
        y.pipe(
            (out * 11.4).extend(bowl(11.4)) + Vec3::Y * 21.0,
            (out * 1.0).extend(-29.6) + Vec3::Y * 21.0,
            0.2,
            p.accent,
        );
    }
    // Mast that lifts it over the cab.
    for side in SIDES {
        y.beam(
            v(side * 2.0, 1.8, -4.0),
            v(side * 0.9, 20.0, -9.0),
            Vec2::new(0.6, 0.9),
            p.accent,
        );
        y.beam(
            v(side * 2.0, 1.8, 10.0),
            v(side * 0.6, 17.6, -8.6),
            Vec2::new(0.4, 0.6),
            p.metal,
        );
    }
    y.lamps(9.8, 0.0, 22.0);
    y.flag(9.7, 2.0, 34.0, 4.0);
    y.outfit(6.0);
}

/// Portal crane across the deck at `z`, `reach` metres to each side and `tall` high.
fn gantry(y: &mut Kit, z: f32, foot: f32, reach: f32, tall: f32) {
    let p = y.p;
    for side in SIDES {
        y.beam(
            v(side * reach, foot, z),
            v(side * reach * 0.94, tall, z),
            Vec2::new(0.5, 0.8),
            p.accent,
        );
    }
    y.beam(
        v(-reach, tall, z),
        v(reach, tall, z),
        Vec2::new(0.6, 0.9),
        p.accent,
    );
    let hook = reach * y.dice.range(-0.5, 0.5);
    y.block(v(hook, tall - 0.9, z), v(1.3, 0.8, 1.2), p.dark);
    y.pipe(
        v(hook, tall - 1.4, z),
        v(hook, tall - 4.0, z),
        0.12,
        p.metal,
    );
    y.s.glow.block(
        v(hook, tall - 1.8, z - 1.1),
        v(0.5, 0.12, 0.08),
        0.02,
        LAMP_WARM,
    );
}

pub(super) fn hudson(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        OCT,
        &[
            [-64.0, 6.8, 6.2],
            [-62.0, 8.4, 7.6],
            [-53.0, 8.4, 7.6],
            [-50.0, 7.0, 6.6],
        ],
    );
    y.band(O, OCT, [-55.0, 8.4, 7.6], p.accent);
    // Keel of the dock.
    y.skin(
        (0.0, -5.6),
        Form::Box(0.34),
        &[
            [-50.0, 5.0, 2.6],
            [-46.0, 6.4, 3.2],
            [-20.0, 6.4, 3.2],
            [-19.0, 6.2, 3.1],
            [14.0, 6.4, 3.2],
            [38.0, 6.0, 3.0],
        ],
    );
    stern(y, O, [36.0, 63.0], 10.4, 10.4, 0.8);
    // The deck and what is stacked on it: spare parts, magazines, a hospital block.
    y.block(v(0.0, -2.2, -8.0), v(11.0, 0.5, 29.0), p.dark);
    for (z, half) in [(-28.0f32, 6.4f32), (-8.0, 8.4), (9.0, 5.6)] {
        for side in SIDES {
            let tone = if z > 0.0 {
                p.main
            } else {
                scaled(p.main, 0.86)
            };
            y.block(v(side * 5.7, 2.8, z), v(5.2, 4.6, half), tone);
            y.block(
                v(side * 5.7, 2.8, z - half * 0.5),
                v(5.36, 4.76, 0.3),
                p.second,
            );
            y.gear(
                v(side * 10.9, 3.0, z),
                Vec3::X * side,
                Vec2::new(half * 1.3, 5.0),
                0.5,
                7,
            );
        }
    }
    // A cross on the block where the wounded go.
    for side in SIDES {
        y.block(v(side * 11.0, 3.0, 9.0), v(0.14, 2.4, 0.8), p.accent);
        y.block(v(side * 11.0, 3.0, 9.0), v(0.14, 0.8, 2.4), p.accent);
        y.ports(v(side * 10.95, 5.6, 9.0), Vec3::X * side, 6);
    }
    for z in [-37.5f32, -18.0, 1.6, 17.4] {
        gantry(y, z, -2.4, 12.4, 12.6);
    }
    for x in SIDES {
        y.beam(
            v(x * 11.7, 12.6, -37.5),
            v(x * 11.7, 12.6, 17.4),
            Vec2::new(0.4, 0.4),
            p.metal,
        );
        y.beam(
            v(x * 7.0, 0.0, -50.0),
            v(x * 11.0, -2.2, -37.0),
            Vec2::new(0.8, 0.8),
            p.main,
        );
        y.beam(
            v(x * 11.0, -2.2, 20.0),
            v(x * 9.0, 0.0, 38.0),
            Vec2::new(0.8, 0.8),
            p.main,
        );
    }
    y.visor(v(0.0, 7.7, -59.0), v(3.0, 0.5, 0.9));
    y.lamps(8.6, 0.0, -61.0);
    y.flag(10.0, 2.0, 50.0, 5.0);
    y.outfit(6.0);
}

pub(super) fn hestia(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        EDGE,
        &[
            [-60.0, 1.4, 1.2],
            [-54.0, 3.6, 3.1],
            [-46.0, 4.6, 4.0],
            [-32.0, 4.6, 4.0],
            [-28.0, 4.0, 3.4],
        ],
    );
    shroud(y, O, [26.0, 58.0], 8.4, 7.0);
    for (index, z) in [-20.0f32, 0.0, 20.0].into_iter().enumerate() {
        let tone = [p.main, p.main, p.second][index];
        y.s.hull.sphere(v(0.0, 0.0, z), 7.6, 22, |row| {
            if row % 7 == 3 { p.accent } else { tone }
        });
        for side in SIDES {
            y.ports(v(side * 7.5, 0.8, z), Vec3::X * side, 7);
        }
        y.hoop(O, [z - 0.9, z + 0.9], [7.2, 8.2], 36, p.metal);
    }
    // Neck between the globes.
    y.drum(
        O,
        &[(-30.0, 0.0), (-30.0, 3.0), (28.0, 3.0), (28.0, 0.0)],
        |_| p.dark,
    );
    // The garden shows through the last globe.
    for spot in 0..5 {
        let turn = spot as f32 / 5.0 * TAU;
        let out = Vec2::from_angle(turn);
        y.s.glow.block(
            (out * 7.25).extend(23.0),
            v(0.5, 0.5, 0.9),
            0.05,
            [0.5, 2.2, 0.7],
        );
    }
    // Ribs from bow to stern, like the fingers of two hands.
    for (x, u) in CORNERS {
        let ring: Vec<Vec3> = [
            (4.0f32, -36.0f32),
            (10.0, -22.0),
            (11.0, 0.0),
            (10.0, 22.0),
            (6.6, 34.0),
        ]
        .iter()
        .map(|&(r, z)| v(x * r * 0.76, u * r * 0.65, z))
        .collect();
        for pair in ring.windows(2) {
            y.beam(pair[0], pair[1], Vec2::new(0.55, 0.8), p.main);
        }
    }
    for side in SIDES {
        // Workshops where the ribs meet, with an arm folded beside each.
        for z in [-10.0f32, 10.0] {
            y.block(v(side * 9.4, 0.0, z), v(1.6, 4.2, 2.6), p.second);
            for u in SIDES {
                y.beam(
                    v(side * 9.4, u * 3.6, z),
                    v(side * 8.0, u * 6.9, z),
                    Vec2::new(0.6, 0.6),
                    p.metal,
                );
            }
        }
        y.pipe(
            v(side * 9.6, 4.4, -10.0),
            v(side * 11.6, 6.8, 0.0),
            0.3,
            p.accent,
        );
        y.pipe(
            v(side * 11.6, 6.8, 0.0),
            v(side * 9.6, 4.4, 10.0),
            0.3,
            p.accent,
        );
    }
    y.visor(v(0.0, 3.4, -52.0), v(1.6, 0.3, 1.8));
    y.lamps(8.5, 0.0, 34.0);
    y.flag(7.8, 1.6, 42.0, 3.6);
    y.outfit(5.0);
}

pub(super) fn suttung(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 1.0, -57.0), v(7.0, 6.0, 9.0));
    spine(y, O, [-48.0, 38.0], 2.4);
    engine(y, v(0.0, 0.0, 48.0), v(10.6, 10.6, 12.0));
    for z in [-30.0f32, -4.0, 22.0] {
        boiler(y, v(0.0, 0.0, z), v(10.0, 10.0, 9.0));
    }
    for (index, z) in [-17.0f32, 9.0, 34.6].into_iter().enumerate() {
        // Crane on a ring between two vats, each reaching to its own side.
        y.hoop(O, [z - 1.6, z + 1.6], [2.2, 4.6], 20, p.metal);
        let side = if index % 2 == 0 { 1.0 } else { -1.0 };
        let elbow = v(side * 12.6, 8.0, z - 6.0);
        y.beam(v(side * 3.4, 2.4, z), elbow, Vec2::new(0.6, 0.8), p.accent);
        y.beam(
            elbow,
            v(side * 13.8, 2.6, z - 15.0),
            Vec2::new(0.45, 0.6),
            p.accent,
        );
        y.block(v(side * 13.8, 1.8, z - 15.6), v(1.0, 0.7, 1.2), p.dark);
    }
    for side in SIDES {
        // Pipes that run past every vat.
        y.pipe(
            v(side * 7.6, -7.6, -40.0),
            v(side * 7.6, -7.6, 37.0),
            0.4,
            p.metal,
        );
        for z in [-30.0f32, -4.0, 22.0] {
            y.pipe(v(side * 7.6, -7.6, z), v(side * 6.4, -6.4, z), 0.4, p.metal);
        }
    }
    y.lamps(10.8, 0.0, 40.0);
    y.flag(10.7, 2.0, 50.0, 4.6);
    y.outfit(6.0);
}

pub(super) fn tanker(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 0.0, -70.0), v(6.4, 5.6, 7.0));
    spine(y, O, [-63.0, 54.0], 2.2);
    engine(y, v(0.0, 0.0, 62.0), v(8.0, 8.0, 8.0));
    for z in [-40.0f32, -14.0, 12.0, 38.0] {
        for side in SIDES {
            y.beam(
                v(side * 1.6, 0.0, z),
                v(side * 4.0, 0.0, z),
                Vec2::new(0.9, 1.2),
                p.accent,
            );
            // Warning band: everybody knows what is inside.
            y.s.machinery
                .at(Transform::from_xyz(side * 12.6, 0.0, z), |b| {
                    b.lathe(
                        &[(-0.8, 9.6), (-0.8, 10.2), (0.8, 10.2), (0.8, 9.6)],
                        32,
                        |_| [0.72, 0.10, 0.04],
                    );
                });
            y.pipe(v(side * 3.0, 3.0, z), v(side * 9.0, 9.2, z), 0.36, p.metal);
        }
    }
    for u in SIDES {
        y.pipe(v(0.0, u * 2.8, -60.0), v(0.0, u * 2.8, 54.0), 0.5, p.accent);
    }
    y.lamps(8.2, 0.0, 58.0);
    y.outfit(0.0);
}

pub(super) fn liner(y: &mut Kit) {
    let p = y.p;
    let white = scaled(p.accent, 1.35);
    y.bare(
        O,
        OCT,
        &[
            [-86.0, 2.4, 2.0],
            [-82.0, 5.6, 4.8],
            [-74.0, 7.0, 6.0],
            [-66.0, 7.0, 6.0],
            [-64.0, 9.0, 8.0],
            [-16.0, 9.0, 8.0],
            [-14.0, 6.4, 6.0],
        ],
        white,
    );
    y.bare(
        O,
        OCT,
        &[
            [-6.0, 6.4, 6.0],
            [-3.0, 10.0, 9.0],
            [54.0, 10.0, 9.0],
            [57.0, 8.0, 8.0],
            [80.0, 8.0, 8.0],
            [84.0, 5.6, 5.6],
        ],
        white,
    );
    y.drum(
        O,
        &[(-16.0, 0.0), (-16.0, 5.0), (-4.0, 5.0), (-4.0, 0.0)],
        |_| p.dark,
    );
    // Cabins, row over row.
    for side in SIDES {
        for z in [-56.0f32, -44.0, -32.0, -20.0, 4.0, 16.0, 28.0, 40.0, 50.0] {
            let wide = if z < 0.0 { 9.05 } else { 10.05 };
            for up in [-1.8f32, 0.0, 1.8] {
                y.ports(v(side * wide, up, z), Vec3::X * side, 8);
            }
        }
        for u in SIDES {
            y.block(v(side * 5.0, u * 8.3, -40.0), v(2.0, 0.5, 18.0), p.second);
            y.block(v(side * 5.4, u * 9.3, 26.0), v(2.2, 0.5, 24.0), p.second);
        }
    }
    // The promenade: a wheel with a garden inside and people looking out.
    y.hoop(O, [-13.0, -5.0], [19.6, 24.4], 56, white);
    y.hoop(O, [-9.8, -8.2], [24.2, 24.9], 56, p.second);
    for spot in 0..40 {
        let out = Vec2::from_angle(spot as f32 / 40.0 * TAU);
        for z in [-11.6f32, -6.4] {
            y.s.glow.block(
                (out * 24.42).extend(z),
                (out.abs() * 0.12 + out.perp().abs() * 1.0).extend(0.42),
                0.02,
                LAMP_WARM,
            );
        }
    }
    for spoke in 0..6 {
        let out = Vec2::from_angle(spoke as f32 / 6.0 * TAU);
        y.beam(
            (out * 4.6).extend(-9.0),
            (out * 20.0).extend(-9.0),
            Vec2::new(0.9, 1.1),
            white,
        );
    }
    y.band(O, OCT, [-60.0, 9.0, 8.0], p.main);
    y.band(O, OCT, [51.0, 10.0, 9.0], p.main);
    y.visor(v(0.0, 5.4, -79.0), v(3.0, 0.5, 1.2));
    y.lamps(10.2, 0.0, 0.0);
    y.outfit(0.0);
}

pub(super) fn station(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        OCT,
        &[
            [-30.0, 11.0, 11.0],
            [-26.0, 15.0, 15.0],
            [-10.0, 15.0, 15.0],
            [-8.6, 14.6, 14.6],
            [8.6, 14.6, 14.6],
            [10.0, 15.0, 15.0],
            [26.0, 15.0, 15.0],
            [30.0, 11.0, 11.0],
        ],
    );
    drum(y, O, [-58.0, -29.0], 9.0, 9.0);
    boiler(y, v(0.0, 0.0, 46.0), v(11.0, 11.0, 16.0));
    for spot in 0..4 {
        let turn = Quat::from_rotation_z(spot as f32 * FRAC_PI_2);
        y.at(Transform::from_rotation(turn), |y| {
            // Everything is drawn once, along +X.
            for u in SIDES {
                y.girder(v(14.0, 0.0, u * 2.2), v(51.0, 0.0, u * 2.2), 1.6, p.accent);
            }
            y.pipe(v(14.0, 2.6, 0.0), v(51.0, 2.6, 0.0), 0.8, p.metal);
            y.block(v(33.0, 0.0, 0.0), v(4.0, 3.8, 3.8), p.main);
            y.block(v(62.0, 0.0, 0.0), v(11.6, 11.6, 19.4), scaled(p.main, 0.9));
            for z in [-13.0f32, 0.0, 13.0] {
                let tone = y.patch();
                y.block(v(62.0, 0.0, z), v(12.0, 12.0, 4.6), tone);
            }
            for u in SIDES {
                y.ports(v(62.0, u * 12.05, 0.0), Vec3::Y * u, 8);
            }
            y.s.glow
                .block(v(33.0, 0.0, -4.0), v(2.4, 0.3, 0.1), 0.02, LAMP_COLD);
        });
    }
    // Docking ports with their lights on, at both ends of the hub.
    for u in SIDES {
        y.ports(v(0.0, u * 15.05, -18.0), Vec3::Y * u, 14);
        y.ports(v(0.0, u * 15.05, 18.0), Vec3::Y * u, 14);
        y.ports(v(u * 15.05, 0.0, -18.0), Vec3::X * u, 14);
    }
    y.visor(v(0.0, 9.2, -48.0), v(3.6, 0.6, 2.0));
    y.lamps(15.2, 4.0, -22.0);
    y.flag(15.0, 5.0, 0.0, 8.0);
    y.outfit(13.0);
}
