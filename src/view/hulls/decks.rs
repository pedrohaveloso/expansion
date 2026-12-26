//! Carriers and the craft they launch, drawn with the habits of their yards. Stations follow
//! the hull volumes in `sim::yards::decks`.

use super::earth::{drum, gussets, shield, stern};
use super::kit::{CORNERS, Form, Kit, SIDES};
use super::saturn::{boiler, cab, container, engine, spine};
use super::venus::{chines, fin, shroud};
use super::{LAMP_COLD, LAMP_WARM, scaled, v};
use crate::sim::spec::Faction;
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_4, FRAC_PI_8, TAU};

const O: (f32, f32) = (0.0, 0.0);
const OCT: Form = Form::Octagon;
const EDGE: Form = Form::Blade(0.42);
/// Deep pit behind an open door.
const HOLLOW: [f32; 3] = [0.012; 3];

/// Hangar mouth: a lit hole in a heavy frame, with its two leaves slid out of the way.
/// `half` is the opening, in ship space; its size along `out` does not matter.
fn door(y: &mut Kit, position: Vec3, out: Vec3, half: Vec3) {
    let (p, k) = (y.p, y.k);
    let deep = out.abs();
    let half = half * (Vec3::ONE - deep);
    // The leaves slide along the longer side of the opening.
    let long = if half.x.max(half.z) > half.y {
        if half.x > half.z { Vec3::X } else { Vec3::Z }
    } else {
        Vec3::Y
    };
    let short = (Vec3::ONE - deep - long).abs();
    let (length, height) = (half.dot(long), half.dot(short));
    let lamp = if y.ship.faction == Faction::Venus {
        LAMP_COLD
    } else {
        LAMP_WARM
    };
    let frame = 0.42 * k;
    y.s.machinery
        .block(position - out * 0.1, half + deep * 0.16, 0.02, HOLLOW);
    for side in SIDES {
        // Lintels with a strip of light under each.
        y.block(
            position + short * side * (height + frame) + out * 0.1,
            long * (length + frame * 2.0) + short * frame + deep * 0.5 * k,
            p.accent,
        );
        y.s.glow.block(
            position + short * side * (height - 0.12 * k) + out * 0.12,
            long * length * 0.86 + short * 0.07 * k + deep * 0.06,
            0.02,
            scaled(lamp, 0.7),
        );
        y.block(
            position + long * side * (length + frame) + out * 0.1,
            long * frame + short * height + deep * 0.5 * k,
            p.dark,
        );
        y.block(
            position + long * side * (length * 1.28 + frame * 2.0) - out * 0.05,
            long * length * 0.28 + short * height * 0.96 + deep * 0.3 * k,
            scaled(p.main, 0.86),
        );
    }
    // Rails on the floor and the shadow of what stands on them.
    for rail in [-0.4f32, 0.0, 0.4] {
        y.s.machinery.block(
            position + long * rail * length + out * 0.06,
            long * 0.07 * k + short * height * 0.9 + deep * 0.08,
            0.01,
            scaled(p.metal, 0.5),
        );
    }
}

pub(super) fn labrador(y: &mut Kit) {
    let p = y.p;
    shield(y, O, Form::Box(0.4), [-82.0, -75.0], 20.0, 11.4);
    // Two hangars side by side in one box, with the keel left bare under them.
    y.skin(
        O,
        Form::Box(0.26),
        &[
            [-74.0, 13.6, 8.6],
            [-70.6, 17.0, 11.0],
            [-26.0, 17.0, 11.0],
            [-25.0, 16.8, 10.8],
            [-6.0, 17.0, 11.0],
            [-2.0, 12.6, 8.4],
        ],
    );
    for z in [-72.0f32, -48.0, -24.0, -5.0] {
        y.band(O, Form::Box(0.26), [z, 16.9, 10.9], p.accent);
    }
    for side in SIDES {
        for z in [-60.0f32, -36.0, -12.0] {
            door(y, v(side * 17.1, -1.0, z), Vec3::X * side, v(0.0, 5.0, 6.4));
        }
        // Landing stripes on the roof lead to the doors.
        for z in [-66.0f32, -42.0, -18.0] {
            y.block(v(side * 9.6, 11.05, z), v(3.6, 0.08, 0.5), p.accent);
        }
    }
    // Control island over the doors.
    y.skin(
        (0.0, 14.0),
        Form::Box(0.3),
        &[
            [-21.0, 2.8, 3.0],
            [-18.6, 4.0, 4.0],
            [-6.0, 4.0, 4.0],
            [-3.0, 2.6, 2.8],
        ],
    );
    y.visor(v(0.0, 15.4, -20.4), v(2.4, 0.5, 0.6));
    for side in SIDES {
        y.ports(v(side * 4.0, 15.4, -11.0), Vec3::X * side, 8);
    }
    drum(y, O, [-3.0, 14.6], 8.0, 8.0);
    stern(y, O, [12.0, 64.0], 12.0, 11.0, 0.76);
    for (x, u) in CORNERS {
        y.beam(
            v(x * 12.6, u * 7.6, -4.0),
            v(x * 9.0, u * 8.0, 17.0),
            Vec2::new(0.9, 0.7),
            p.main,
        );
    }
    y.lamps(17.6, 9.4, -71.0);
    y.flag(11.4, 2.4, 47.0, 6.0);
    y.outfit(6.0);
}

pub(super) fn mediterranean(y: &mut Kit) {
    let p = y.p;
    shield(y, O, OCT, [-105.0, -97.0], 13.0, 11.0);
    gussets(y, 6, (10.0, -97.4), (7.2, -86.0), 0.9);
    drum(y, O, [-98.0, -62.0], 7.4, 7.4);
    drum(y, O, [-62.0, -22.0], 7.4, 7.4);
    drum(y, O, [-22.0, 18.0], 7.4, 7.4);
    for up in SIDES {
        // Flight deck: closed on the sides, open at the bow.
        y.skin(
            (0.0, up * 14.0),
            Form::Box(0.3),
            &[
                [-82.0, 17.4, 4.3],
                [-80.0, 18.0, 4.6],
                [-46.0, 18.0, 4.6],
                [-45.0, 17.8, 4.5],
                [-12.0, 18.0, 4.6],
                [-11.0, 17.8, 4.5],
                [18.0, 18.0, 4.6],
                [22.0, 13.0, 3.4],
            ],
        );
        for z in [-70.0f32, -30.0, 8.0] {
            y.beam(
                v(0.0, up * 6.0, z),
                v(0.0, up * 11.0, z),
                Vec2::new(4.2, 5.0),
                p.main,
            );
        }
        for side in SIDES {
            door(
                y,
                v(side * 9.0, up * 14.0, -82.3),
                Vec3::NEG_Z,
                v(6.6, 3.0, 0.0),
            );
            // Catapults: two rails each, on brackets out past the bow of the deck.
            for rail in SIDES {
                let x = side * 9.0 + rail * 2.2;
                y.beam(
                    v(x, up * 14.0 - 3.4, -78.0),
                    v(x, up * 14.0 - 3.4, -99.0),
                    Vec2::new(0.32, 0.42),
                    p.metal,
                );
            }
            for z in [-88.0f32, -93.5, -98.6] {
                y.block(
                    v(side * 9.0, up * 14.0 - 3.6, z),
                    v(2.6, 0.22, 0.34),
                    p.accent,
                );
            }
            // Heat shields between the two lanes.
            y.plate(
                &[
                    v(side * 1.0, up * 14.0 - 4.0, -82.0),
                    v(side * 1.0, up * 14.0 - 4.0, -88.0),
                    v(side * 1.0, up * 14.0 + 2.4, -82.0),
                ],
                0.4,
                p.dark,
            );
        }
        for z in [-60.0f32, -40.0, -20.0, 0.0] {
            y.block(
                v(0.0, up * 18.62, z),
                v(11.0, 0.08, 0.42),
                if z < -50.0 { p.accent } else { p.dark },
            );
        }
    }
    y.visor(v(0.0, 7.7, -88.0), v(2.8, 0.4, 1.2));
    stern(y, O, [17.0, 83.0], 15.0, 14.0, 0.74);
    for side in SIDES {
        y.ports(v(side * 15.0, 3.0, 36.0), Vec3::X * side, 9);
    }
    y.lamps(18.4, 14.0, -78.0);
    y.flag(14.6, 3.0, 58.0, 8.0);
    y.outfit(8.0);
}

/// Three quarters of a peacock's tail: plates on ribs, turned edge-on to the enemy.
fn plumage(y: &mut Kit, z: f32, feathers: usize, foot: f32, reach: f32) {
    let p = y.p;
    for feather in 0..feathers {
        let share = feather as f32 / (feathers - 1) as f32 - 0.5;
        let turn = share * 2.3;
        let out = v(turn.sin(), turn.cos(), 0.0);
        let far = reach * (1.0 - share.abs() * 0.42);
        let sweep = 8.0 + share.abs() * 5.0;
        let along = Vec3::Z.cross(out);
        let at = |r: f32, z: f32| out * r + Vec3::Z * z;
        y.plate(
            &[
                at(foot, z),
                at(foot, z + 11.0),
                at(far, z + sweep + 7.0),
                at(far, z + sweep),
            ],
            0.42,
            if feather % 2 == 0 { p.main } else { p.second },
        );
        // The eye of the feather.
        let eye = at(far * 0.84, z + sweep + 2.0);
        y.plate(
            &[
                eye + along * 1.5,
                eye + Vec3::Z * 2.4,
                eye - along * 1.5,
                eye - Vec3::Z * 2.4,
            ],
            0.5,
            p.accent,
        );
    }
}

pub(super) fn juno(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        EDGE,
        &[
            [-79.0, 0.8, 0.7],
            [-70.0, 3.2, 2.8],
            [-52.0, 5.0, 4.2],
            [-34.0, 5.4, 4.6],
            [-14.0, 5.4, 4.6],
        ],
    );
    shroud(y, O, [-24.0, 56.0], 9.4, 7.4);
    chines(
        y,
        &[(-16.0, 8.0), (2.0, 9.4), (22.0, 9.4), (40.0, 9.0)],
        4.4,
        4.0,
    );
    for side in SIDES {
        // Nacelle with a mouth at the front and a hatch underneath.
        y.skin(
            (side * 15.0, 0.0),
            Form::Blade(0.62),
            &[
                [-27.2, 5.0, 4.0],
                [-22.0, 5.6, 4.6],
                [6.0, 5.6, 4.6],
                [7.6, 5.5, 4.5],
                [18.0, 5.4, 4.4],
                [30.0, 2.0, 1.8],
            ],
        );
        door(y, v(side * 15.0, 0.0, -27.3), Vec3::NEG_Z, v(3.4, 2.7, 0.0));
        door(
            y,
            v(side * 15.0, -4.55, 12.0),
            Vec3::NEG_Y,
            v(2.5, 0.0, 6.6),
        );
        for z in [-12.0f32, 6.0, 20.0] {
            y.beam(
                v(side * 6.0, 0.0, z),
                v(side * 11.0, 0.0, z - 2.0),
                Vec2::new(0.7, 3.0),
                p.second,
            );
        }
    }
    plumage(y, 32.0, 7, 6.0, 19.0);
    y.visor(v(0.0, 4.0, -60.0), v(1.6, 0.3, 1.8));
    y.lamps(20.8, 0.0, -20.0);
    y.flag(8.6, 1.6, 26.0, 3.8);
    y.outfit(6.0);
}

pub(super) fn vesta(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        EDGE,
        &[
            [-97.0, 3.0, 2.6],
            [-88.0, 5.0, 4.4],
            [-70.0, 6.6, 5.8],
            [-16.0, 6.6, 5.8],
        ],
    );
    shroud(y, O, [-10.0, 74.0], 10.6, 9.0);
    chines(y, &[(14.0, 10.0), (34.0, 10.6), (56.0, 10.4)], 5.0, 4.6);
    // The ring: an octagon of hangars, open towards the enemy.
    let ring = |z: f32, r: f32| -> Vec<Vec3> {
        (0..8)
            .map(|corner| {
                let turn = corner as f32 * FRAC_PI_4;
                (Vec2::from_angle(turn) * r / FRAC_PI_8.cos()).extend(z)
            })
            .collect()
    };
    let (front, back) = (-14.2f32, 10.0f32);
    let rings = [
        (ring(front, 23.6), ring(front + 2.0, 23.8)),
        (ring(front + 2.0, 23.8), ring(back - 3.0, 23.8)),
        (ring(back - 3.0, 23.8), ring(back, 20.8)),
    ];
    for (band, (near, far)) in rings.iter().enumerate() {
        for side in 0..8 {
            let next = (side + 1) % 8;
            let tone = match band {
                0 => p.accent,
                1 if side % 2 == 0 => p.main,
                1 => scaled(p.main, 0.86),
                _ => p.second,
            };
            y.s.hull
                .quad([near[side], near[next], far[next], far[side]], tone);
        }
    }
    let (inside, outside) = (ring(front, 14.4), ring(front, 23.6));
    let (inside_back, outside_back) = (ring(back, 14.4), ring(back, 20.8));
    for side in 0..8 {
        let next = (side + 1) % 8;
        y.s.hull.quad(
            [inside[side], inside[next], outside[next], outside[side]],
            p.dark,
        );
        y.s.hull.quad(
            [
                outside_back[side],
                outside_back[next],
                inside_back[next],
                inside_back[side],
            ],
            p.second,
        );
        y.s.hull.quad(
            [
                inside_back[side],
                inside_back[next],
                inside[next],
                inside[side],
            ],
            p.dark,
        );
    }
    for spot in 0..8 {
        // Each door sits on its own side of the ring, a lit slot along it.
        let turn = (spot as f32 + 0.5) * FRAC_PI_4;
        let turned = Transform::from_rotation(Quat::from_rotation_z(turn));
        y.at(turned, |y| {
            door(y, v(19.0, 0.0, front - 0.2), Vec3::NEG_Z, v(2.7, 5.4, 0.0));
        });
    }
    for spoke in 0..4 {
        let out = Vec2::from_angle(spoke as f32 * TAU / 4.0);
        for z in [-10.0f32, 4.0] {
            y.beam(
                (out * 6.0).extend(z),
                (out * 15.0).extend(z),
                Vec2::new(1.5, 1.5),
                p.main,
            );
        }
    }
    for up in SIDES {
        fin(
            y,
            0.0,
            [26.0, 50.0],
            up * 8.0,
            [40.0, 54.0],
            up * 17.0,
            p.main,
        );
    }
    y.visor(v(0.0, 5.0, -80.0), v(1.8, 0.3, 2.0));
    y.lamps(24.2, 0.0, -4.0);
    y.flag(9.8, 2.0, 38.0, 4.6);
    y.outfit(8.0);
}

pub(super) fn farbauti(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 1.0, -70.0), v(7.4, 6.2, 11.0));
    // Snow plough of a locomotive, against gravel rather than snow.
    for side in SIDES {
        y.plate(
            &[
                v(0.0, -5.0, -84.0),
                v(side * 7.0, -5.0, -80.4),
                v(side * 7.0, -1.8, -80.4),
                v(0.0, -2.4, -83.0),
            ],
            0.5,
            p.accent,
        );
    }
    spine(y, O, [-60.0, 44.0], 3.6);
    for z in [-38.0f32, -2.0] {
        for side in SIDES {
            // Shed: an ore car with a roof, open on the outside.
            container(y, v(side * 13.0, 0.0, z), v(6.4, 6.8, 14.0));
            door(y, v(side * 19.5, 0.0, z), Vec3::X * side, v(0.0, 4.6, 6.8));
            for along in [-9.0f32, 9.0] {
                for up in SIDES {
                    y.beam(
                        v(side * 3.0, up * 2.6, z + along),
                        v(side * 7.4, up * 4.4, z + along),
                        Vec2::new(0.6, 0.6),
                        p.metal,
                    );
                }
            }
            y.block(v(side * 13.0, -7.1, z), v(4.0, 0.4, 13.0), p.dark);
        }
        // Coupling between one pair and the next.
        y.hoop(O, [z + 15.4, z + 18.6], [3.4, 5.0], 20, p.accent);
    }
    for x in SIDES {
        y.pipe(
            v(x * 9.0, 7.4, -52.0),
            v(x * 9.0, 7.4, 13.0),
            0.45,
            p.accent,
        );
    }
    engine(y, v(0.0, 0.0, 56.0), v(11.0, 11.0, 14.0));
    y.lamps(7.8, 4.0, -76.0);
    y.flag(7.6, 1.4, -66.0, 3.4);
    y.outfit(7.0);
}

pub(super) fn hyrrokkin(y: &mut Kit) {
    let p = y.p;
    // The drum: eight long slabs of whatever plate there was, over a cage of hoops.
    for slab in 0..8 {
        let turn = slab as f32 * FRAC_PI_4;
        let turned = Transform::from_rotation(Quat::from_rotation_z(turn));
        for bay in 0..5 {
            let z = -94.0 + bay as f32 * 16.0;
            let tone = y.patch();
            let lift = y.dice.range(-0.25, 0.35);
            y.s.hull.at(turned, |b| {
                b.block(v(19.0 + lift, 0.0, z), v(4.2, 9.3, 7.7), 0.7, tone);
            });
        }
        // Girders on the seams, and a lamp at the end of each to find the way home.
        let seam = Transform::from_rotation(Quat::from_rotation_z(turn + FRAC_PI_8));
        y.s.machinery.at(seam, |b| {
            b.block(v(24.2, 0.0, -62.0), v(0.8, 0.9, 40.6), 0.2, p.metal);
        });
        y.s.glow.at(seam, |b| {
            b.block(v(24.2, 0.0, -102.9), v(0.5, 0.5, 0.12), 0.05, LAMP_WARM);
        });
        // Craft hang from brackets along the inside.
        y.s.machinery.at(turned, |b| {
            for z in [-88.0f32, -68.0, -48.0] {
                b.block(v(13.4, 0.0, z), v(1.6, 0.4, 5.0), 0.1, p.accent);
                b.block(v(12.2, 0.0, z), v(0.3, 2.6, 0.3), 0.05, p.dark);
            }
        });
    }
    let lined = Transform::from_rotation(Quat::from_rotation_z(FRAC_PI_8));
    y.at(lined, |y| {
        for z in [-102.4f32, -70.0, -38.0] {
            y.hoop(O, [z - 0.7, z + 0.9], [14.4, 25.0], 8, p.dark);
        }
    });
    // Bulkhead at the bottom of the drum, with the lights on.
    y.drum(
        O,
        &[
            (-22.6, 0.0),
            (-22.6, 19.6),
            (-20.0, 20.6),
            (-8.0, 20.6),
            (-5.6, 14.0),
            (-5.6, 0.0),
        ],
        |segment| match segment {
            0 => p.dark,
            2 => p.main,
            _ => p.second,
        },
    );
    for lamp in 0..6 {
        let at = Vec2::from_angle(lamp as f32 * TAU / 6.0) * 9.0;
        y.s.glow.block(
            at.extend(-22.75),
            v(1.4, 0.35, 0.08),
            0.02,
            scaled(LAMP_WARM, 0.8),
        );
    }
    // Launch rails down the middle.
    for up in SIDES {
        for x in SIDES {
            y.beam(
                v(x * 1.6, up * 8.6, -22.0),
                v(x * 1.6, up * 8.6, -101.0),
                Vec2::new(0.3, 0.3),
                p.metal,
            );
        }
        for z in [-90.0f32, -66.0, -42.0] {
            y.beam(
                v(0.0, up * 8.8, z),
                v(0.0, up * 15.6, z),
                Vec2::new(0.7, 0.5),
                p.metal,
            );
        }
    }
    spine(y, O, [-6.0, 52.0], 4.6);
    boiler(y, v(0.0, 0.0, 66.0), v(14.0, 14.0, 17.0));
    for (x, u) in CORNERS {
        y.girder(
            v(x * 13.0, u * 13.0, -7.0),
            v(x * 8.6, u * 8.6, 52.0),
            1.0,
            scaled(p.accent, 0.8),
        );
    }
    y.visor(v(0.0, 20.8, -13.0), v(4.0, 0.7, 2.0));
    y.lamps(24.6, 6.0, -98.0);
    y.flag(23.6, 0.6, -62.0, 5.4);
    y.outfit(8.0);
}

pub(super) fn petrel(y: &mut Kit) {
    let p = y.p;
    shield(y, O, OCT, [-7.2, -6.1], 2.0, 1.7);
    drum(y, O, [-6.0, -1.4], 1.4, 1.3);
    drum(y, O, [-1.4, 5.2], 1.5, 1.4);
    y.visor(v(0.0, 1.34, -4.4), v(0.7, 0.14, 0.6));
    for side in SIDES {
        // Stub wings carry the pods and the missiles.
        y.beam(
            v(side * 1.0, -0.7, -1.8),
            v(side * 3.2, -0.9, -1.8),
            Vec2::new(0.16, 0.9),
            p.main,
        );
        y.beam(
            v(side * 1.0, -1.0, -4.0),
            v(side * 1.5, -1.5, -4.0),
            Vec2::new(0.16, 0.6),
            p.second,
        );
        y.beam(
            v(side * 1.2, 0.0, 3.0),
            v(side * 2.8, 0.0, 3.0),
            Vec2::new(0.14, 0.5),
            p.metal,
        );
    }
    y.block(v(0.0, 1.5, 2.4), v(0.4, 0.35, 1.6), p.accent);
    y.lamps(2.1, 0.0, -6.0);
    y.flag(1.42, 0.2, 0.6, 0.9);
    y.outfit(1.0);
}

pub(super) fn harpy(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        EDGE,
        &[
            [-7.4, 0.12, 0.1],
            [-5.4, 0.8, 0.7],
            [-2.6, 1.3, 1.05],
            [2.4, 1.4, 1.1],
            [5.4, 1.1, 1.0],
        ],
    );
    // Wings swept the wrong way, on purpose.
    y.plates(
        &[
            v(1.0, -0.1, 0.6),
            v(5.6, -0.3, -4.6),
            v(5.8, -0.3, -3.2),
            v(1.0, -0.1, 4.4),
        ],
        0.2,
        p.main,
    );
    y.plates(
        &[
            v(4.6, -0.12, -3.2),
            v(5.6, -0.16, -4.3),
            v(5.7, -0.16, -3.4),
            v(4.7, -0.12, -2.1),
        ],
        0.12,
        p.accent,
    );
    for side in SIDES {
        fin(y, side * 1.0, [2.6, 5.0], 0.6, [4.4, 5.8], 2.4, p.second);
        for (x, z) in [(2.4f32, -2.0f32), (3.6, -3.0)] {
            y.beam(
                v(side * x, -0.3, z + 1.6),
                v(side * x, -0.7, z + 1.6),
                Vec2::new(0.1, 0.8),
                p.dark,
            );
        }
    }
    chines(y, &[(-3.0, 1.2), (0.4, 1.4), (3.4, 1.4)], 0.8, 0.7);
    y.visor(v(0.0, 0.92, -3.8), v(0.34, 0.12, 0.9));
    y.lamps(5.8, -0.3, -4.0);
    y.flag(1.2, 0.5, 2.0, 0.7);
    y.outfit(1.0);
}

pub(super) fn tick(y: &mut Kit) {
    let p = y.p;
    // Diving bell of a miner, looking forward through its one good window.
    y.skin(
        O,
        Form::Round(10),
        &[
            [-5.6, 0.9, 0.9],
            [-4.8, 1.7, 1.7],
            [-3.2, 2.0, 2.0],
            [-1.6, 1.8, 1.8],
            [-0.8, 1.2, 1.2],
        ],
    );
    y.visor(v(0.0, 0.7, -5.3), v(0.8, 0.3, 0.3));
    y.hoop(O, [-3.5, -2.9], [1.8, 2.12], 20, p.accent);
    spine(y, O, [-1.0, 5.2], 0.9);
    let tones = [y.patch(), y.patch()];
    y.block(v(0.0, 0.0, 0.6), v(1.1, 1.1, 1.1), tones[0]);
    y.block(v(0.0, -0.4, 3.2), v(1.2, 0.8, 1.2), tones[1]);
    for side in SIDES {
        // The arms that once held a rock and now hold rockets.
        y.beam(
            v(side * 1.2, -0.4, -1.0),
            v(side * 2.7, -0.7, -1.6),
            Vec2::new(0.24, 0.24),
            p.metal,
        );
        y.beam(
            v(side * 2.7, -0.7, -1.6),
            v(side * 3.0, -0.8, -2.9),
            Vec2::new(0.22, 0.3),
            p.accent,
        );
        for up in SIDES {
            y.pipe(
                v(side * 0.8, up * 0.8, -0.8),
                v(side * 1.2, up * 1.2, 5.0),
                0.12,
                p.metal,
            );
        }
        y.beam(
            v(side * 0.9, 1.0, -4.4),
            v(side * 1.0, 1.6, -4.2),
            Vec2::new(0.2, 0.7),
            p.dark,
        );
    }
    y.lamps(2.1, 0.6, -3.2);
    y.flag(1.9, 0.0, -2.2, 0.8);
    y.outfit(1.0);
}

pub(super) fn swallow(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        OCT,
        &[
            [-6.4, 0.5, 0.45],
            [-5.4, 1.0, 0.9],
            [-3.0, 1.3, 1.2],
            [2.0, 1.3, 1.2],
            [4.8, 1.0, 0.95],
        ],
    );
    y.band(O, OCT, [-2.6, 1.32, 1.22], p.accent);
    y.visor(v(0.0, 1.0, -4.3), v(0.5, 0.16, 0.7));
    // Bent wings: up from the root, then level, then back.
    y.plates(
        &[
            v(1.0, 0.1, -2.4),
            v(2.9, 0.9, -1.2),
            v(2.9, 0.9, 1.0),
            v(1.0, 0.1, 2.2),
        ],
        0.24,
        p.main,
    );
    y.plates(
        &[
            v(2.9, 0.9, -1.2),
            v(5.9, 0.5, 2.0),
            v(5.7, 0.5, 2.9),
            v(2.9, 0.9, 1.0),
        ],
        0.18,
        p.second,
    );
    for side in SIDES {
        // Forked tail, one long feather on each side of the engine.
        y.plate(
            &[
                v(side * 0.7, 0.5, 3.4),
                v(side * 1.2, 0.9, 3.4),
                v(side * 2.6, 1.8, 8.0),
                v(side * 2.2, 1.7, 8.2),
            ],
            0.16,
            p.accent,
        );
        y.beam(
            v(side * 1.0, -0.4, -1.4),
            v(side * 2.0, -0.6, -1.4),
            Vec2::new(0.14, 0.7),
            p.dark,
        );
    }
    y.lamps(5.8, 0.5, 2.4);
    y.flag(1.32, 0.2, 0.4, 0.8);
    y.outfit(1.0);
}

pub(super) fn sylph(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        EDGE,
        &[
            [-7.6, 0.08, 0.08],
            [-5.2, 0.7, 0.6],
            [-2.0, 1.2, 1.05],
            [2.4, 1.2, 1.05],
            [5.0, 0.9, 0.85],
        ],
    );
    y.visor(v(0.0, 0.78, -4.2), v(0.3, 0.12, 0.9));
    // The wing is a ring; the hull hangs in the middle of it by four blades.
    y.hoop(O, [0.4, 2.6], [3.0, 3.24], 28, p.main);
    y.hoop(O, [0.1, 0.4], [3.02, 3.2], 28, p.accent);
    for (x, u) in CORNERS {
        y.plate(
            &[
                v(x * 0.7, u * 0.6, -0.4),
                v(x * 0.7, u * 0.6, 2.8),
                v(x * 2.2, u * 2.1, 2.4),
                v(x * 2.2, u * 2.1, 0.8),
            ],
            0.14,
            p.second,
        );
    }
    for side in SIDES {
        y.beam(
            v(side * 1.0, 0.0, -1.5),
            v(side * 2.2, 0.0, -1.5),
            Vec2::new(0.1, 0.8),
            p.dark,
        );
    }
    y.lamps(3.3, 0.0, 1.4);
    y.flag(1.12, 0.3, -0.8, 0.6);
    y.outfit(1.0);
}

pub(super) fn hornet(y: &mut Kit) {
    let p = y.p;
    // Two pressure tanks nobody missed, joined at a waist.
    y.skin(
        O,
        Form::Round(12),
        &[
            [-6.2, 0.6, 0.6],
            [-5.4, 1.5, 1.4],
            [-3.6, 1.9, 1.8],
            [-1.8, 1.5, 1.4],
            [-1.2, 0.8, 0.8],
        ],
    );
    for (ring, z) in [-0.6f32, 0.6, 1.8, 3.0].into_iter().enumerate() {
        let wide = 1.5 - (ring as f32 - 0.8).abs() * 0.16;
        let tone = if ring % 2 == 0 { p.accent } else { p.dark };
        y.skin(
            O,
            Form::Round(12),
            &[
                [z - 0.6, wide * 0.9, wide * 0.9],
                [z, wide, wide],
                [z + 0.62, wide * 0.92, wide * 0.92],
            ],
        );
        y.hoop(
            O,
            [z - 0.18, z + 0.22],
            [wide * 0.96, wide + 0.05],
            20,
            tone,
        );
    }
    y.visor(v(0.0, 1.0, -5.5), v(0.9, 0.3, 0.3));
    for side in SIDES {
        y.beam(
            v(side * 1.6, -0.3, -3.6),
            v(side * 2.4, -0.4, -3.8),
            Vec2::new(0.24, 0.6),
            p.metal,
        );
        // Short wings cut out of a tank lid.
        let tone = y.patch();
        y.plate(
            &[
                v(side * 0.9, 0.9, -0.8),
                v(side * 3.4, 2.2, 0.8),
                v(side * 3.0, 2.0, 2.4),
                v(side * 0.9, 0.9, 1.0),
            ],
            0.16,
            tone,
        );
    }
    y.lamps(3.4, 2.2, 1.4);
    y.flag(1.86, 0.0, -3.4, 0.7);
    y.outfit(1.0);
}

pub(super) fn albatross(y: &mut Kit) {
    let p = y.p;
    shield(y, O, Form::Box(0.4), [-10.2, -9.0], 2.5, 2.1);
    drum(y, O, [-9.0, -2.6], 1.8, 1.7);
    drum(y, O, [-2.6, 6.6], 2.0, 1.8);
    y.visor(v(0.0, 1.8, -7.4), v(0.9, 0.18, 0.7));
    // One long plank from tip to tip, with a brace under each half.
    y.plates(
        &[
            v(1.6, 0.9, -2.6),
            v(7.4, 1.2, -1.0),
            v(7.4, 1.2, 0.9),
            v(1.6, 0.9, 2.4),
        ],
        0.34,
        p.main,
    );
    y.plates(
        &[
            v(6.2, 1.42, -1.1),
            v(7.4, 1.46, -0.9),
            v(7.4, 1.46, 0.8),
            v(6.2, 1.42, 1.0),
        ],
        0.1,
        p.accent,
    );
    for side in SIDES {
        y.beam(
            v(side * 1.6, -1.0, 0.0),
            v(side * 4.8, 0.95, 0.0),
            Vec2::new(0.22, 0.7),
            p.metal,
        );
        for z in [-5.6f32, -2.6] {
            y.beam(
                v(side * 1.4, -0.6, z),
                v(side * 3.2, -0.9, z),
                Vec2::new(0.24, 0.5),
                p.second,
            );
        }
    }
    y.block(v(0.0, 2.2, 5.0), v(0.3, 1.0, 1.6), p.second);
    y.lamps(7.5, 1.2, 0.0);
    y.flag(2.02, 0.3, 0.6, 1.3);
    y.outfit(1.4);
}

pub(super) fn erinys(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        EDGE,
        &[
            [-12.0, 0.1, 0.1],
            [-8.6, 1.0, 0.8],
            [-3.0, 1.8, 1.35],
            [4.0, 1.9, 1.45],
            [8.0, 1.5, 1.2],
        ],
    );
    chines(
        y,
        &[(-5.0, 1.6), (0.0, 2.0), (4.0, 2.1), (7.4, 1.8)],
        1.0,
        0.9,
    );
    y.visor(v(0.0, 1.06, -6.0), v(0.36, 0.14, 1.3));
    // Cradle on the back: the two lances ride in the open.
    for z in [-7.0f32, -4.2, -1.4] {
        y.beam(
            v(-1.8, 1.35, z),
            v(1.8, 1.35, z),
            Vec2::new(0.16, 0.4),
            p.accent,
        );
    }
    y.plates(
        &[
            v(1.4, -0.3, 2.0),
            v(5.2, -1.4, 7.4),
            v(5.0, -1.4, 8.6),
            v(1.4, -0.3, 6.6),
        ],
        0.22,
        p.main,
    );
    fin(y, 0.0, [3.0, 7.4], 1.3, [6.8, 8.6], 3.8, p.second);
    y.lamps(5.2, -1.4, 8.0);
    y.flag(1.7, 0.4, 2.4, 0.9);
    y.outfit(1.4);
}

pub(super) fn beetle(y: &mut Kit) {
    let p = y.p;
    // Head with two lamps, and a back of old plate split down the middle.
    y.skin(
        O,
        Form::Box(0.4),
        &[[-8.9, 1.1, 0.9], [-8.2, 1.7, 1.4], [-5.8, 1.8, 1.5]],
    );
    y.visor(v(0.0, 0.8, -8.8), v(1.0, 0.24, 0.3));
    y.block(v(0.0, 0.1, 0.6), v(1.7, 1.1, 6.2), p.dark);
    for side in SIDES {
        for (index, z) in [-4.6f32, -1.6, 1.4, 4.2].into_iter().enumerate() {
            let tone = y.patch();
            let grown = [0.82f32, 1.0, 1.0, 0.84][index];
            y.plate(
                &[
                    v(side * 0.12, 2.3 * grown, z - 1.5),
                    v(side * 2.0 * grown, 1.9 * grown, z - 1.5),
                    v(side * 2.0 * grown, 1.9 * grown, z + 1.6),
                    v(side * 0.12, 2.3 * grown, z + 1.6),
                ],
                0.4,
                tone,
            );
            y.plate(
                &[
                    v(side * 2.0 * grown, 1.9 * grown, z - 1.5),
                    v(side * 3.1 * grown, 0.2, z - 1.5),
                    v(side * 3.1 * grown, 0.2, z + 1.6),
                    v(side * 2.0 * grown, 1.9 * grown, z + 1.6),
                ],
                0.4,
                scaled(tone, 0.88),
            );
        }
        // Mandibles that used to hold a drill, and legs that hold the missiles.
        y.beam(
            v(side * 1.4, -0.7, -8.4),
            v(side * 0.7, -0.9, -10.6),
            Vec2::new(0.3, 0.34),
            p.accent,
        );
        for z in [-5.8f32, -3.4] {
            y.beam(
                v(side * 1.4, -0.8, z),
                v(side * 1.6, -1.6, z),
                Vec2::new(0.3, 0.3),
                p.metal,
            );
        }
    }
    y.pipe(v(0.0, 2.6, -5.8), v(0.0, 2.6, 5.4), 0.16, p.accent);
    y.lamps(3.2, 0.2, -5.6);
    y.flag(3.12, 0.6, 1.2, 1.0);
    y.outfit(1.4);
}
