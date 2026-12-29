//! Directorate giants.

use super::super::kit::{CORNERS, Form, Kit, SIDES};
use super::super::venus::{chines, fin, shroud};
use super::super::{scaled, v};
use super::galleries;
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const O: (f32, f32) = (0.0, 0.0);
const EDGE: Form = Form::Blade(0.42);

/// Long blade that opens from a point at the bow and keeps its width to the end.
fn blade(y: &mut Kit, at: (f32, f32), z: [f32; 2], w: f32, h: f32) {
    let long = z[1] - z[0];
    y.skin(
        at,
        EDGE,
        &[
            [z[0], w * 0.16, h * 0.16],
            [z[0] + long * 0.1, w * 0.7, h * 0.7],
            [z[0] + long * 0.24, w, h],
            [z[1] - long * 0.03, w, h],
            [z[1], w * 0.94, h * 0.94],
        ],
    );
}

/// Bridge deck with its cold slit, low as the Directorate likes them.
fn deckhouse(y: &mut Kit, (x, base): (f32, f32), z: [f32; 2], w: f32, h: f32) {
    let long = z[1] - z[0];
    y.skin(
        (x, base),
        EDGE,
        &[
            [z[0], w * 0.5, h * 0.4],
            [z[0] + long * 0.24, w, h],
            [z[1] - long * 0.2, w, h],
            [z[1], w * 0.6, h * 0.6],
        ],
    );
    y.visor(
        v(x, base + h * 0.5, z[0] + long * 0.12),
        v(w * 0.4, h * 0.14, 1.2),
    );
}

/// Swept wing between a hull and something beside it, on both sides.
fn wing(y: &mut Kit, root: [(f32, f32); 2], tip: [(f32, f32); 2], thick: f32, paint: [f32; 3]) {
    y.plates(
        &[
            v(root[0].0, 0.0, root[0].1),
            v(tip[0].0, 0.0, tip[0].1),
            v(tip[1].0, 0.0, tip[1].1),
            v(root[1].0, 0.0, root[1].1),
        ],
        thick,
        paint,
    );
}

pub(in super::super) fn asteria(y: &mut Kit) {
    let p = y.p;
    blade(y, O, [-134.0, 24.0], 8.0, 7.0);
    y.skin(
        O,
        EDGE,
        &[
            [18.0, 8.0, 7.0],
            [36.0, 17.0, 12.0],
            [92.0, 17.0, 12.0],
            [110.0, 12.6, 11.0],
        ],
    );
    chines(y, &[(40.0, 17.0), (64.0, 17.0), (88.0, 17.0)], 11.0, 9.0);
    wing(
        y,
        [(7.0, -20.0), (15.0, 60.0)],
        [(35.0, 22.0), (35.0, 70.0)],
        3.0,
        p.main,
    );
    wing(
        y,
        [(7.0, -34.0), (7.0, -22.0)],
        [(34.0, 12.0), (34.0, 19.0)],
        1.2,
        p.accent,
    );
    for x in SIDES {
        y.skin(
            (x * 38.0, 0.0),
            EDGE,
            &[
                [-10.0, 0.8, 0.8],
                [8.0, 5.0, 5.0],
                [76.0, 5.0, 5.0],
                [84.0, 4.4, 4.6],
            ],
        );
        y.ports(v(x * 5.8, 3.2, -90.0), v(x, 1.2, 0.0).normalize(), 16);
        y.ports(v(x * 5.8, 3.2, -40.0), v(x, 1.2, 0.0).normalize(), 14);
        y.ports(v(x * 12.4, 6.0, 62.0), v(x, 1.0, 0.0).normalize(), 14);
    }
    deckhouse(y, (0.0, 7.0), [-92.0, -54.0], 4.4, 3.4);
    y.lamps(43.4, 0.0, 4.0);
    y.flag(42.6, 0.0, 60.0, 5.0);
    y.outfit(5.0);
}

pub(in super::super) fn penthesilea(y: &mut Kit) {
    let p = y.p;
    blade(y, O, [-190.0, 36.0], 10.0, 9.0);
    y.skin(
        O,
        EDGE,
        &[
            [22.0, 12.0, 9.0],
            [48.0, 26.0, 15.0],
            [136.0, 26.0, 15.0],
            [154.0, 20.0, 13.0],
        ],
    );
    chines(
        y,
        &[(52.0, 26.0), (80.0, 26.0), (108.0, 26.0), (134.0, 26.0)],
        13.6,
        14.0,
    );
    // The horns, in three overlapping lengths each.
    for x in SIDES {
        for (index, (reach, z, half)) in [
            (38.0f32, 36.0f32, 20.0f32),
            (52.0, -2.0, 22.0),
            (58.0, -46.0, 26.0),
        ]
        .into_iter()
        .enumerate()
        {
            let nose = if index == 2 { 0.3 } else { 0.72 };
            y.skin(
                (x * reach, 0.0),
                EDGE,
                &[
                    [z - half, 8.0 * nose, 6.0 * nose],
                    [z - half * 0.6, 8.0, 6.0],
                    [z + half * 0.76, 8.0, 6.0],
                    [z + half, 6.4, 5.0],
                ],
            );
            y.band((x * reach, 0.0), EDGE, [z + half * 0.5, 8.0, 6.0], p.accent);
        }
    }
    wing(
        y,
        [(18.0, 34.0), (24.0, 66.0)],
        [(33.0, 22.0), (36.0, 52.0)],
        6.0,
        p.main,
    );
    wing(
        y,
        [(38.0, 8.0), (44.0, 40.0)],
        [(50.0, -16.0), (50.0, 16.0)],
        5.0,
        p.second,
    );
    // The string, drawn from tip to tip.
    for x in SIDES {
        y.pipe(
            v(x * 56.0, 0.0, -60.0),
            v(x * 8.0, 0.0, 10.0),
            0.8,
            p.accent,
        );
    }
    for z in [-134.0f32, -88.0, -44.0] {
        for x in SIDES {
            y.ports(v(x * 7.2, 4.6, z), v(x, 1.1, 0.0).normalize(), 14);
        }
    }
    deckhouse(y, (0.0, 9.0), [-126.0, -84.0], 5.4, 4.6);
    y.lamps(66.4, 0.0, -40.0);
    y.flag(26.0, 0.0, 70.0, 6.0);
    y.outfit(5.0);
}

pub(in super::super) fn devana(y: &mut Kit) {
    let p = y.p;
    for x in SIDES {
        let at = (x * 17.0, 0.0);
        y.skin(
            at,
            EDGE,
            &[
                [-158.0, 3.6, 3.6],
                [-140.0, 7.0, 7.0],
                [44.0, 7.0, 7.0],
                [50.0, 6.0, 6.0],
            ],
        );
        for ring in 0..9 {
            let tone = if ring % 2 == 0 { p.dark } else { p.accent };
            y.band(at, EDGE, [-134.0 + ring as f32 * 16.0, 7.0, 7.0], tone);
        }
        for z in [-120.0f32, -72.0, -24.0] {
            y.ports(v(x * 22.0, 4.0, z), v(x, 1.0, 0.0).normalize(), 12);
        }
    }
    // Dampers between the prongs.
    for z in [-96.0f32, -52.0] {
        y.beam(
            v(-11.0, 0.0, z),
            v(11.0, 0.0, z),
            Vec2::new(2.6, 1.6),
            p.second,
        );
    }
    y.skin(
        O,
        EDGE,
        &[
            [-12.0, 11.0, 8.0],
            [-4.0, 13.0, 10.0],
            [54.0, 13.0, 10.0],
            [60.0, 18.0, 12.0],
        ],
    );
    shroud(y, O, [48.0, 142.0], 26.0, 16.0);
    chines(y, &[(68.0, 26.0), (88.0, 26.0), (108.0, 26.0)], 14.4, 14.0);
    deckhouse(y, (0.0, 19.0), [68.0, 112.0], 8.0, 5.0);
    y.lamps(24.8, 0.0, -146.0);
    y.flag(26.0, 0.0, 84.0, 6.0);
    y.outfit(6.0);
}

pub(in super::super) fn parvati(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        Form::Round(8),
        &[
            [-220.0, 4.8, 4.8],
            [-206.0, 7.0, 7.0],
            [-150.0, 9.0, 9.0],
            [20.0, 9.0, 9.0],
            [28.0, 13.0, 13.0],
        ],
    );
    for ring in 0..11 {
        let tone = if ring % 3 == 0 { p.accent } else { p.dark };
        y.hoop(
            O,
            [-172.0 + ring as f32 * 17.0, -169.0 + ring as f32 * 17.0],
            [8.0, 10.6],
            24,
            tone,
        );
    }
    // Guard: three rows of petals, open like a flower towards the enemy.
    for (row, (reach, z, count, tone)) in [
        (42.0f32, 20.0f32, 12, p.main),
        (33.0, 12.0, 12, p.second),
        (22.0, 4.0, 8, p.main),
    ]
    .into_iter()
    .enumerate()
    {
        for spot in 0..count {
            let turn = (spot as f32 + if row == 1 { 0.5 } else { 0.0 }) * TAU / count as f32;
            let out = Vec2::from_angle(turn).extend(0.0);
            let side = out.cross(Vec3::Z);
            let wide = reach * TAU / count as f32 * 0.44;
            y.plate(
                &[
                    out * 10.0 + side * wide * 0.4 + Vec3::Z * (z + 18.0),
                    out * 10.0 - side * wide * 0.4 + Vec3::Z * (z + 18.0),
                    out * reach * 0.86 - side * wide + Vec3::Z * (z + 8.0),
                    out * reach + Vec3::Z * z,
                    out * reach * 0.86 + side * wide + Vec3::Z * (z + 8.0),
                ],
                2.0,
                tone,
            );
        }
    }
    y.hoop(O, [28.0, 39.0], [30.0, 40.6], 48, p.main);
    y.hoop(O, [31.0, 35.0], [40.0, 41.6], 48, p.accent);
    y.skin(
        O,
        EDGE,
        &[
            [34.0, 14.0, 12.0],
            [46.0, 22.0, 17.0],
            [126.0, 22.0, 17.0],
            [132.0, 25.0, 19.0],
        ],
    );
    chines(
        y,
        &[(50.0, 22.0), (76.0, 22.0), (102.0, 22.0), (126.0, 22.0)],
        15.4,
        12.0,
    );
    shroud(y, O, [122.0, 198.0], 31.0, 24.0);
    for x in SIDES {
        for z in [62.0f32, 88.0, 112.0] {
            y.ports(v(x * 12.0, 15.6, z), v(x * 0.4, 1.0, 0.0).normalize(), 9);
        }
    }
    y.visor(v(0.0, 16.6, 47.0), v(6.0, 1.4, 1.6));
    y.lamps(42.6, 0.0, 30.0);
    y.flag(31.0, 0.0, 168.0, 8.0);
    y.outfit(5.0);
}

pub(in super::super) fn louhi(y: &mut Kit) {
    let p = y.p;
    let cell = Form::Box(0.4);
    for (index, (x, z)) in [
        (0.0f32, -104.0f32),
        (19.0, -86.0),
        (-19.0, -86.0),
        (38.0, -62.0),
        (-38.0, -62.0),
    ]
    .into_iter()
    .enumerate()
    {
        let at = (x, 0.0);
        y.skin(
            at,
            cell,
            &[
                [z - 46.0, 5.6, 4.8],
                [z - 38.0, 7.0, 6.0],
                [z + 46.0, 7.0, 6.0],
                [z + 52.0, 6.0, 5.4],
            ],
        );
        let tone = if index % 2 == 0 { p.accent } else { p.second };
        for dz in [-34.0f32, -30.0, 6.0, 30.0] {
            y.band(at, cell, [z + dz, 7.0, 6.0], tone);
        }
    }
    // Webs of plate between the fingers.
    wing(
        y,
        [(6.0, -64.0), (6.0, -20.0)],
        [(13.0, -52.0), (13.0, -20.0)],
        5.0,
        p.second,
    );
    wing(
        y,
        [(25.0, -48.0), (25.0, -14.0)],
        [(32.0, -36.0), (32.0, -14.0)],
        5.0,
        p.second,
    );
    y.skin(
        O,
        Form::Blade(0.7),
        &[
            [-28.0, 36.0, 7.0],
            [-20.0, 40.0, 9.0],
            [36.0, 40.0, 9.0],
            [48.0, 28.0, 9.0],
        ],
    );
    shroud(y, O, [40.0, 128.0], 25.0, 14.0);
    chines(y, &[(60.0, 25.0), (80.0, 25.0), (98.0, 25.0)], 12.6, 13.0);
    y.band(O, Form::Blade(0.7), [-14.0, 40.0, 9.0], p.accent);
    for x in SIDES {
        for z in [2.0f32, 26.0] {
            y.ports(v(x * 33.6, 5.0, z), v(x * 0.7, 1.0, 0.0).normalize(), 10);
        }
    }
    deckhouse(y, (0.0, 9.0), [-14.0, 32.0], 8.0, 4.6);
    y.lamps(45.6, 0.0, -70.0);
    y.flag(45.2, 0.0, -26.0, 5.0);
    y.outfit(5.0);
}

pub(in super::super) fn tahmina(y: &mut Kit) {
    let p = y.p;
    let deck = Form::Blade(0.74);
    y.skin(
        O,
        deck,
        &[
            [-210.0, 20.0, 5.0],
            [-196.0, 30.0, 9.0],
            [88.0, 30.0, 9.0],
            [94.0, 32.0, 12.0],
        ],
    );
    for z in [-190.0f32, -160.0, -118.0, -60.0, 0.0, 60.0] {
        y.band(
            O,
            deck,
            [z, 30.0, 9.0],
            if z < -180.0 { p.accent } else { p.second },
        );
    }
    let step = Form::Box(0.3);
    for up in SIDES {
        for (base, w, h, z0, z1) in [
            (14.0f32, 22.0f32, 5.0f32, -124.0f32, 84.0f32),
            (23.4, 14.0, 4.4, -38.0, 78.0),
        ] {
            let at = (0.0, up * base);
            y.skin(
                at,
                step,
                &[
                    [z0, w * 0.7, h * 0.7],
                    [z0 + 8.0, w, h],
                    [z1 - 6.0, w, h],
                    [z1, w * 0.8, h * 0.8],
                ],
            );
            y.band(at, step, [z0 + 12.0, w, h], p.accent);
        }
        for x in SIDES {
            for z in [-104.0f32, -84.0, -64.0] {
                y.block(v(x * 15.0, up * 19.1, z), v(3.6, 0.5, 6.0), p.second);
            }
            for z in [-26.0f32, -6.0, 14.0, 34.0] {
                y.block(v(x * 9.0, up * 27.9, z), v(3.4, 0.5, 6.0), p.second);
            }
            for z in [-74.0f32, -34.0, 6.0, 46.0] {
                y.ports(v(x * 22.0, up * 14.0, z), Vec3::X * x, 10);
            }
        }
    }
    deckhouse(y, (0.0, 27.4), [50.0, 78.0], 8.0, 3.6);
    shroud(y, O, [88.0, 194.0], 34.0, 22.0);
    chines(
        y,
        &[(110.0, 34.0), (134.0, 34.0), (158.0, 34.0)],
        20.0,
        19.0,
    );
    y.lamps(31.0, 0.0, -184.0);
    y.flag(34.0, 0.0, 112.0, 6.0);
    y.outfit(5.0);
}

pub(in super::super) fn lachesis(y: &mut Kit) {
    let p = y.p;
    blade(y, O, [-170.0, -18.0], 10.0, 9.0);
    for x in SIDES {
        let at = (x * 34.0, 0.0);
        y.skin(
            at,
            EDGE,
            &[
                [-114.0, 2.6, 2.6],
                [-94.0, 6.6, 6.6],
                [-78.0, 8.0, 8.0],
                [30.0, 8.0, 8.0],
                [36.0, 7.0, 7.4],
            ],
        );
        y.skin(
            at,
            EDGE,
            &[
                [30.0, 7.0, 7.0],
                [42.0, 9.0, 9.0],
                [66.0, 9.0, 9.0],
                [76.0, 7.0, 7.0],
            ],
        );
        for z in [-70.0f32, -30.0, 10.0] {
            y.band(at, EDGE, [z, 8.0, 8.0], p.accent);
        }
        for z in [-52.0f32, -8.0] {
            y.ports(v(x * 39.8, 4.6, z), v(x, 1.0, 0.0).normalize(), 12);
        }
        for z in [-118.0f32, -72.0] {
            y.ports(v(x * 7.2, 4.6, z), v(x, 1.1, 0.0).normalize(), 14);
        }
    }
    wing(
        y,
        [(8.0, -58.0), (16.0, 6.0)],
        [(28.0, -34.0), (28.0, 6.0)],
        5.0,
        p.main,
    );
    wing(
        y,
        [(8.0, -72.0), (8.0, -62.0)],
        [(28.0, -48.0), (28.0, -40.0)],
        1.6,
        p.accent,
    );
    y.skin(
        O,
        Form::Blade(0.6),
        &[
            [-26.0, 12.0, 9.0],
            [-10.0, 28.0, 13.0],
            [78.0, 28.0, 13.0],
            [86.0, 22.0, 13.0],
        ],
    );
    deckhouse(y, (0.0, 17.0), [8.0, 60.0], 10.0, 5.6);
    shroud(y, O, [74.0, 148.0], 24.0, 18.0);
    chines(
        y,
        &[(-4.0, 28.0), (24.0, 28.0), (52.0, 28.0), (76.0, 28.0)],
        12.0,
        10.6,
    );
    y.lamps(43.0, 0.0, -80.0);
    y.flag(42.4, 0.0, 22.0, 5.0);
    y.outfit(6.0);
}

pub(in super::super) fn atropos(y: &mut Kit) {
    let p = y.p;
    // The blades: tall, flat on the inside, ground to an edge at the point.
    let shear = Form::Upright(0.5);
    for x in SIDES {
        let at = (x * 17.0, 0.0);
        y.skin(
            at,
            shear,
            &[
                [-246.0, 2.6, 7.4],
                [-224.0, 6.0, 12.0],
                [-196.0, 9.0, 16.0],
                [-38.0, 9.0, 16.0],
                [-30.0, 8.0, 14.0],
            ],
        );
        for z in [-188.0f32, -150.0, -122.0, -84.0, -52.0] {
            y.band(at, shear, [z, 9.0, 16.0], p.second);
        }
        // Honed strip along the inner side.
        for up in SIDES {
            y.plate(
                &[
                    v(x * 7.4, up * 2.0, -214.0),
                    v(x * 7.4, up * 7.6, -190.0),
                    v(x * 7.4, up * 7.6, -44.0),
                    v(x * 7.4, up * 2.0, -44.0),
                ],
                0.8,
                p.accent,
            );
        }
        for up in [5.0f32, -5.0] {
            for z in [-150.0f32, -112.0, -74.0] {
                y.ports(v(x * 26.0, up, z), Vec3::X * x, 12);
            }
        }
        // Handle: a long nacelle and the bow of the ring that holds it.
        let hold = (x * 46.0, 0.0);
        y.skin(
            hold,
            EDGE,
            &[
                [8.0, 3.0, 3.0],
                [28.0, 11.0, 11.0],
                [46.0, 14.0, 14.0],
                [160.0, 14.0, 14.0],
                [164.0, 13.7, 13.7],
                [178.0, 11.0, 12.0],
            ],
        );
        for z in [86.0f32, 142.0] {
            y.band(hold, EDGE, [z, 14.0, 14.0], p.accent);
        }
    }
    wing(
        y,
        [(26.0, 14.0), (30.0, 44.0)],
        [(38.0, 28.0), (38.0, 66.0)],
        9.0,
        p.main,
    );
    wing(
        y,
        [(16.0, 140.0), (16.0, 172.0)],
        [(35.0, 134.0), (35.0, 160.0)],
        7.0,
        p.second,
    );
    // The pivot.
    y.skin(
        O,
        Form::Blade(0.6),
        &[
            [-34.0, 26.0, 16.0],
            [-24.0, 34.0, 22.0],
            [36.0, 34.0, 22.0],
            [48.0, 22.0, 18.0],
        ],
    );
    for up in SIDES {
        let place = Transform::from_xyz(0.0, up * 21.6, 4.0)
            .with_rotation(Quat::from_rotation_x(-up * FRAC_PI_2));
        let (accent, metal, dark) = (p.accent, p.metal, p.dark);
        y.s.hull.at(place, |b| {
            b.lathe(
                &[
                    (0.0, 19.0),
                    (1.4, 19.0),
                    (2.2, 18.0),
                    (2.2, 8.0),
                    (1.0, 7.0),
                    (1.0, 0.0),
                ],
                40,
                |ring| match ring {
                    0 | 1 => accent,
                    2 => metal,
                    _ => dark,
                },
            );
        });
    }
    deckhouse(y, (0.0, 27.0), [-18.0, 32.0], 12.0, 6.0);
    y.skin(
        O,
        EDGE,
        &[
            [40.0, 18.0, 15.0],
            [62.0, 19.0, 17.0],
            [168.0, 19.0, 17.0],
            [186.0, 15.0, 15.0],
        ],
    );
    chines(
        y,
        &[(64.0, 19.0), (98.0, 19.0), (132.0, 19.0), (166.0, 19.0)],
        15.4,
        10.0,
    );
    y.lamps(26.6, 0.0, -192.0);
    y.flag(60.2, 0.0, 84.0, 7.0);
    y.outfit(70.0);
}

pub(in super::super) fn ulfrun(y: &mut Kit) {
    let p = y.p;
    // The edge: a crescent of plate standing on its point.
    let rim: Vec<Vec3> = (0..=10)
        .map(|step| {
            let turn = (step as f32 / 10.0 - 0.5) * 2.1;
            v(0.0, turn.sin() * 50.0, -96.0 - turn.cos() * 42.0 + 1.0)
        })
        .collect();
    for (index, pair) in rim.windows(2).enumerate() {
        let tone = if index % 2 == 0 {
            p.main
        } else {
            scaled(p.main, 0.88)
        };
        for x in SIDES {
            y.plate(
                &[
                    pair[0],
                    pair[1],
                    v(x * 8.8, pair[1].y * 0.86, -112.0),
                    v(x * 8.8, pair[0].y * 0.86, -112.0),
                ],
                1.2,
                tone,
            );
        }
    }
    y.skin(
        O,
        Form::Box(0.2),
        &[[-113.0, 8.8, 43.0], [-92.0, 9.0, 42.0], [-86.0, 8.0, 34.0]],
    );
    for up in SIDES {
        y.plate(
            &[
                v(0.0, up * 34.0, -88.0),
                v(0.0, up * 10.0, -88.0),
                v(0.0, up * 10.0, -34.0),
            ],
            7.0,
            p.second,
        );
        y.band(
            (0.0, up * 26.0),
            Form::Box(0.2),
            [-101.0, 9.0, 1.4],
            p.accent,
        );
    }
    galleries(y, (0.0, 9.0), &[7.0, -7.0], &[-100.0], 5);
    y.skin(
        O,
        EDGE,
        &[
            [-88.0, 10.0, 10.0],
            [-78.0, 13.0, 12.0],
            [66.0, 13.0, 12.0],
            [72.0, 16.0, 14.0],
        ],
    );
    for z in [-68.0f32, -30.0, 14.0, 56.0] {
        y.band(O, EDGE, [z, 13.0, 12.0], p.accent);
    }
    for x in SIDES {
        let at = (x * 25.0, 0.0);
        y.skin(
            at,
            Form::Box(0.36),
            &[
                [-14.0, 3.0, 4.0],
                [-6.0, 6.0, 7.0],
                [50.0, 6.0, 7.0],
                [56.0, 4.6, 5.6],
            ],
        );
        y.beam(
            v(x * 11.0, 0.0, 20.0),
            v(x * 20.0, 0.0, 20.0),
            Vec2::new(12.0, 4.0),
            p.second,
        );
        y.ports(v(x * 9.4, 6.2, -44.0), v(x, 1.0, 0.0).normalize(), 18);
    }
    shroud(y, O, [60.0, 136.0], 23.0, 17.0);
    deckhouse(y, (0.0, 12.0), [-60.0, -20.0], 5.6, 4.6);
    chines(y, &[(76.0, 23.0), (92.0, 23.0), (108.0, 23.0)], 15.4, 12.6);
    y.lamps(9.6, 20.0, -110.0);
    y.flag(31.2, 0.0, 20.0, 5.0);
    y.outfit(5.0);
}

pub(in super::super) fn nemesis(y: &mut Kit) {
    let p = y.p;
    let keep = Form::Outline(&[
        (1.0, -0.4),
        (1.0, 0.4),
        (0.4, 1.0),
        (-0.4, 1.0),
        (-1.0, 0.4),
        (-1.0, -0.4),
        (-0.4, -1.0),
        (0.4, -1.0),
    ]);
    y.skin(
        O,
        keep,
        &[
            [-204.0, 11.0, 11.0],
            [-194.0, 17.0, 17.0],
            [-184.0, 21.0, 21.0],
            [-50.0, 21.0, 21.0],
            [-46.0, 24.0, 24.0],
        ],
    );
    y.skin(
        O,
        keep,
        &[
            [-48.0, 25.0, 25.0],
            [-42.0, 27.0, 27.0],
            [92.0, 27.0, 27.0],
            [98.0, 24.0, 24.0],
        ],
    );
    for z in [-178.0f32, -146.0, -98.0, -62.0] {
        y.band(
            O,
            keep,
            [z, 21.0, 21.0],
            if z < -170.0 { p.accent } else { p.second },
        );
    }
    for z in [-20.0f32, 22.0, 80.0] {
        y.band(O, keep, [z, 27.0, 27.0], p.second);
    }
    for spot in 0..4 {
        let out = Vec2::from_angle(spot as f32 * FRAC_PI_2).extend(0.0);
        let at = |r: f32, z: f32| out * r + Vec3::Z * z;
        // The gore and, over it, the edge itself.
        y.plate(
            &[
                at(26.0, -50.0),
                at(50.0, -36.0),
                at(50.0, 58.0),
                at(26.0, 66.0),
            ],
            9.6,
            p.main,
        );
        for piece in 0..3 {
            let z = -46.0 + piece as f32 * 34.0;
            y.plate(
                &[
                    at(43.0, z),
                    at(50.6, z + 6.0),
                    at(50.6, z + 31.0),
                    at(43.0, z + 31.0),
                ],
                11.0,
                p.accent,
            );
        }
        y.plate(
            &[
                at(19.0, -188.0),
                at(27.0, -160.0),
                at(27.0, -78.0),
                at(19.0, -62.0),
            ],
            4.6,
            p.second,
        );
    }
    for (x, u) in CORNERS {
        let out = v(x, u, 0.0).normalize();
        for z in [-156.0f32, -112.0, -76.0] {
            y.ports(out * 20.8 + Vec3::Z * z, out, 9);
        }
    }
    y.visor(v(0.0, 17.6, -189.0), v(5.0, 1.4, 1.4));
    y.skin(
        O,
        keep,
        &[
            [94.0, 24.0, 24.0],
            [104.0, 29.0, 29.0],
            [166.0, 29.0, 29.0],
            [184.0, 24.0, 24.0],
        ],
    );
    y.lamps(51.0, 0.0, -30.0);
    y.flag(29.0, 0.0, 126.0, 8.0);
    y.outfit(5.0);
}

pub(in super::super) fn moira(y: &mut Kit) {
    let p = y.p;
    blade(y, O, [-218.0, 58.0], 11.0, 10.0);
    let form = Form::Box(0.12);
    for (index, z) in [-120.0f32, -48.0, 24.0].into_iter().enumerate() {
        let tone = [p.main, scaled(p.main, 0.92), p.main][index];
        for (x, u, w, h) in [
            (1.0f32, 0.0f32, 8.0f32, 31.6f32),
            (-1.0, 0.0, 8.0, 31.6),
            (0.0, 1.0, 26.4, 8.0),
            (0.0, -1.0, 26.4, 8.0),
        ] {
            let at = (x * 34.0, u * 34.0);
            y.bare(
                at,
                form,
                &[
                    [z - 22.0, w * 0.96, h * 0.96],
                    [z - 18.0, w, h],
                    [z + 18.0, w, h],
                    [z + 22.0, w * 0.9, h * 0.94],
                ],
                tone,
            );
            y.band(at, form, [z - 14.0, w, h], p.accent);
            y.band(at, form, [z + 15.0, w, h], p.second);
        }
        // Spokes, and the doors with their light.
        for (x, u) in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            y.beam(
                v(x * 9.0, u * 8.0, z),
                v(x * 27.0, u * 27.0, z),
                Vec2::new(5.0, 2.4),
                p.second,
            );
        }
        for x in SIDES {
            for up in [8.0f32, -8.0] {
                y.block(v(x * 42.1, up, z), v(0.5, 6.4, 9.0), p.dark);
                y.s.glow.block(
                    v(x * 42.7, up, z),
                    v(0.08, 5.0, 0.5),
                    0.02,
                    [0.5, 0.72, 1.0],
                );
            }
            y.ports(v(x * 42.0, 26.0, z), Vec3::X * x, 8);
            y.ports(v(x * 42.0, -26.0, z), Vec3::X * x, 8);
        }
    }
    y.skin(
        O,
        EDGE,
        &[
            [46.0, 12.0, 10.0],
            [68.0, 28.0, 21.0],
            [170.0, 28.0, 21.0],
            [190.0, 21.0, 18.0],
        ],
    );
    chines(
        y,
        &[(74.0, 28.0), (106.0, 28.0), (138.0, 28.0), (168.0, 28.0)],
        19.0,
        15.0,
    );
    deckhouse(y, (0.0, 10.0), [-196.0, -154.0], 5.0, 4.6);
    fin(y, 0.0, [70.0, 104.0], 19.0, [92.0, 106.0], 36.0, p.main);
    y.lamps(43.4, 30.0, -128.0);
    y.flag(42.2, 0.0, 41.0, 5.0);
    y.outfit(5.0);
}
