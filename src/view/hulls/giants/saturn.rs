//! Free Front giants.

use super::super::kit::{CORNERS, Form, Kit, SIDES};
use super::super::saturn::{boiler, cab, container, spine};
use super::super::{scaled, v};
use super::galleries;
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_3, FRAC_PI_4, TAU};

const O: (f32, f32) = (0.0, 0.0);
const BOX: Form = Form::Box(0.2);
const ICE: [f32; 3] = [0.50, 0.60, 0.66];
const ROCK: [f32; 3] = [0.30, 0.26, 0.22];

/// Box hull under a quilt of plates about `cell` metres wide, no two rows alike.
fn quilt(y: &mut Kit, center: Vec3, half: Vec3, cell: f32) {
    let base = scaled(y.p.metal, 0.74);
    y.s.machinery.block(center, half * 0.96, 0.6, base);
    for axis in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y] {
        let along = Vec3::Z.cross(axis);
        let (deep, wide) = (half.dot(axis.abs()), half.dot(along.abs()));
        let columns = (half.z * 2.0 / cell).round().max(1.0);
        let rows = (wide * 2.0 / cell).round().max(1.0);
        for column in 0..columns as usize {
            for row in 0..rows as usize {
                if y.dice.roll() < 0.09 {
                    continue;
                }
                let z = (column as f32 + 0.5) / columns * 2.0 - 1.0;
                let a = (row as f32 + 0.5) / rows * 2.0 - 1.0;
                let thick = y.dice.range(0.3, 0.8);
                let at =
                    center + axis * (deep - thick * 0.4) + along * a * wide + Vec3::Z * z * half.z;
                let size = axis.abs() * thick
                    + along.abs() * (wide / rows - 0.16)
                    + Vec3::Z * (half.z / columns - 0.16);
                let tone = y.patch();
                y.block(at, size, tone);
            }
        }
    }
}

/// Engine block under the same quilt, with its machinery showing on every side.
fn works(y: &mut Kit, center: Vec3, half: Vec3) {
    quilt(y, center, half, 15.0);
    for axis in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y] {
        let along = Vec3::Z.cross(axis);
        let wide = half.dot(along.abs());
        // The middle of each side is left to the cannons.
        for side in SIDES {
            y.gear(
                center + axis * half.dot(axis.abs()) + along * side * wide * 0.62,
                axis,
                Vec2::new(half.z * 1.3, wide * 0.5),
                0.6 * y.k,
                10,
            );
        }
    }
}

/// Straps of girder around a box hull.
fn straps(y: &mut Kit, at: (f32, f32), w: f32, h: f32, zs: &[f32]) {
    for &z in zs {
        y.band(at, BOX, [z, w, h], y.p.metal);
    }
}

pub(in super::super) fn aegaeon(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 0.0, -120.0), v(15.0, 12.0, 18.0));
    y.drum(
        O,
        &[
            (-104.0, 0.0),
            (-104.0, 8.0),
            (-100.0, 10.6),
            (52.0, 10.6),
            (56.0, 8.0),
            (56.0, 0.0),
        ],
        |ring| {
            if ring == 2 {
                scaled(p.main, 0.9)
            } else {
                p.dark
            }
        },
    );
    for ring in 0..10 {
        let z = -96.0 + ring as f32 * 16.0;
        let tone = if ring % 3 == 0 { p.second } else { p.metal };
        y.hoop(O, [z - 1.2, z + 1.2], [10.0, 11.4], 28, tone);
    }
    galleries(y, (0.0, 10.7), &[1.0, -1.0], &[-88.0, -56.0, -8.0], 8);
    for (star, z) in [-78.0f32, -30.0, 18.0].into_iter().enumerate() {
        for spot in 0..6 {
            let turn = (spot as f32 + if star == 1 { 0.5 } else { 0.0 }) * FRAC_PI_3;
            let out = Vec2::from_angle(turn).extend(0.0);
            y.girder(
                out * 9.0 + Vec3::Z * z,
                out * 29.0 + Vec3::Z * z,
                2.0,
                p.accent,
            );
            y.pipe(
                out * 10.0 + Vec3::Z * (z + 12.0),
                out * 28.0 + Vec3::Z * (z + 3.0),
                0.7,
                p.metal,
            );
            let tone = y.patch();
            y.block(out * 34.0 + Vec3::Z * z, v(5.2, 5.2, 7.0), tone);
            for end in SIDES {
                y.block(
                    out * 34.0 + Vec3::Z * (z + end * 5.0),
                    v(5.7, 5.7, 0.8),
                    p.metal,
                );
            }
        }
    }
    works(y, v(0.0, 0.0, 88.0), v(20.0, 18.0, 34.0));
    y.lamps(15.8, 6.0, -132.0);
    y.flag(20.4, 0.0, 89.0, 8.0);
    y.outfit(5.0);
}

pub(in super::super) fn eggther(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 0.0, -170.0), v(20.0, 16.0, 24.0));
    quilt(y, v(0.0, 0.0, -30.0), v(16.0, 16.0, 118.0), 11.0);
    straps(y, O, 16.4, 16.4, &[-126.0, -84.0, -44.0, 4.0, 44.0]);
    galleries(y, (0.0, 17.0), &[6.0, -6.0], &[-64.0, 24.0], 12);
    for z in [-108.0f32, -20.0, 66.0] {
        for (x, u) in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            let out = v(x, u, 0.0);
            let side = Vec3::Z.cross(out);
            let size = |reach: f32, wide: f32, deep: f32| {
                out.abs() * reach + side.abs() * wide + Vec3::Z * deep
            };
            let tone = y.patch();
            y.block(out * 29.0 + Vec3::Z * z, size(14.0, 5.6, 6.6), tone);
            y.block(out * 41.0 + Vec3::Z * z, size(4.0, 7.0, 8.0), p.second);
            y.block(out * 36.4 + Vec3::Z * z, size(0.9, 7.6, 8.6), p.metal);
            // Lit loopholes all around the lantern room.
            for face in SIDES {
                y.ports(out * 24.0 + side * face * 5.6 + Vec3::Z * z, side * face, 6);
            }
            y.s.glow.block(
                out * 40.0 + Vec3::Z * (z - 8.1),
                size(1.0, 4.4, 0.08),
                0.02,
                [1.0, 0.8, 0.5],
            );
            for along in SIDES {
                y.beam(
                    out * 16.0 + Vec3::Z * (z + along * 18.0),
                    out * 34.0 + Vec3::Z * (z + along * 6.0),
                    Vec2::new(1.4, 1.4),
                    p.accent,
                );
            }
        }
    }
    works(y, v(0.0, 0.0, 134.0), v(27.0, 24.0, 46.0));
    y.lamps(21.0, 8.0, -188.0);
    y.flag(27.6, 0.0, 136.0, 11.0);
    y.outfit(5.0);
}

pub(in super::super) fn geirrod(y: &mut Kit) {
    let p = y.p;
    // The anvil, with the hole the hammer strikes through.
    let anvil = Form::Box(0.24);
    y.bare(
        O,
        anvil,
        &[
            [-152.0, 20.0, 12.0],
            [-148.0, 24.0, 15.0],
            [-128.0, 24.0, 15.0],
            [-124.0, 21.0, 12.0],
        ],
        scaled(p.main, 0.82),
    );
    for z in [-144.0f32, -132.0] {
        y.band(O, anvil, [z, 24.0, 15.0], p.dark);
    }
    y.hoop(O, [-154.6, -150.0], [4.6, 8.0], 28, p.accent);
    for x in SIDES {
        quilt(y, v(x * 18.0, 0.0, -44.0), v(7.0, 11.0, 82.0), 9.0);
        straps(
            y,
            (x * 18.0, 0.0),
            7.3,
            11.3,
            &[-118.0, -81.0, -35.0, 10.0, 34.0],
        );
        // Hydraulic rams beside the slide.
        for up in [6.6f32, -6.6] {
            y.pipe(v(x * 7.6, up, -124.0), v(x * 7.6, up, -40.0), 1.7, p.metal);
            y.pipe(v(x * 7.6, up, -40.0), v(x * 7.6, up, 0.0), 2.6, p.second);
        }
    }
    for z in [-106.0f32, -76.0, -46.0, -16.0] {
        y.hoop(O, [z - 2.0, z + 2.0], [4.4, 7.4], 24, p.accent);
        y.beam(
            v(-12.0, 0.0, z),
            v(-6.0, 0.0, z),
            Vec2::new(1.6, 2.0),
            p.metal,
        );
        y.beam(
            v(6.0, 0.0, z),
            v(12.0, 0.0, z),
            Vec2::new(1.6, 2.0),
            p.metal,
        );
    }
    quilt(y, v(0.0, 0.0, 14.0), v(12.0, 11.0, 26.0), 9.0);
    works(y, v(0.0, 0.0, 84.0), v(28.0, 18.0, 46.0));
    cab(y, v(0.0, 23.0, 74.0), v(9.4, 6.0, 16.0));
    for x in SIDES {
        for spot in 0..5 {
            y.s.glow.block(
                v(x * 25.1, 0.0, -93.0 + spot as f32 * 22.0),
                v(0.12, 2.4, 1.4),
                0.05,
                [2.4, 0.62, 0.1],
            );
        }
    }
    y.lamps(24.8, 8.0, -146.0);
    y.flag(28.6, 0.0, 88.0, 9.0);
    y.outfit(10.0);
}

pub(in super::super) fn thiazzi(y: &mut Kit) {
    let p = y.p;
    for (index, u) in [17.0f32, -17.0].into_iter().enumerate() {
        let tones = if index == 0 {
            [p.main, p.second, p.accent]
        } else {
            [p.second, p.accent, p.main]
        };
        y.drum(
            (0.0, u),
            &[
                (-216.0, 0.0),
                (-216.0, 6.0),
                (-208.0, 7.0),
                (-156.0, 7.0),
                (-154.0, 8.0),
                (-92.0, 8.0),
                (-90.0, 9.0),
                (24.0, 9.0),
                (24.0, 0.0),
            ],
            |ring| match ring {
                2 => tones[0],
                4 => tones[1],
                6 => tones[2],
                _ => p.dark,
            },
        );
        for ring in 0..11 {
            let z = -204.0 + ring as f32 * 16.0;
            let r = if z < -155.0 {
                7.0
            } else if z < -91.0 {
                8.0
            } else {
                9.0
            };
            y.hoop(
                (0.0, u),
                [z - 1.6, z + 1.6],
                [r - 0.4, r + 1.3],
                28,
                p.metal,
            );
        }
        for z in [-130.0f32, -100.0, -72.0] {
            for x in SIDES {
                y.beam(
                    v(x * 7.0, u * 0.8, z),
                    v(x * 23.0, u * 0.3, z),
                    Vec2::new(1.8, 1.8),
                    p.accent,
                );
            }
        }
    }
    for z in [-184.0f32, -150.0, -116.0, -82.0, -48.0] {
        y.block(v(0.0, 0.0, z), v(2.4, 9.4, 3.0), p.accent);
    }
    for x in SIDES {
        quilt(y, v(x * 29.0, 0.0, -96.0), v(8.0, 10.0, 42.0), 8.0);
        straps(y, (x * 29.0, 0.0), 8.3, 10.3, &[-130.0, -99.0, -62.0]);
        for up in [4.0f32, -4.0] {
            y.ports(v(x * 37.6, up, -111.0), Vec3::X * x, 7);
            y.ports(v(x * 37.6, up, -85.0), Vec3::X * x, 7);
        }
    }
    // Trunnion ring that both barrels push against.
    y.hoop(O, [-32.0, -8.0], [27.0, 33.0], 40, scaled(p.main, 0.9));
    y.hoop(O, [-24.0, -16.0], [32.6, 34.4], 40, p.accent);
    for spot in 0..12 {
        let out = Vec2::from_angle((spot as f32 + 0.5) * TAU / 12.0).extend(0.0);
        let tone = y.patch();
        y.plate(
            &[
                out * 12.0 + Vec3::Z * -10.0,
                out * 31.0 + Vec3::Z * -10.0,
                out * 22.0 + Vec3::Z * 22.0,
                out * 12.0 + Vec3::Z * 22.0,
            ],
            2.4,
            tone,
        );
    }
    y.visor(v(0.0, 0.0, -33.0), v(16.0, 2.4, 1.6));
    y.block(v(0.0, 0.0, -20.0), v(26.0, 7.0, 11.0), p.second);
    quilt(y, v(0.0, 0.0, 62.0), v(22.0, 28.0, 70.0), 13.0);
    straps(y, O, 22.6, 28.6, &[4.0, 38.0, 74.0, 104.0, 126.0]);
    galleries(y, (0.0, 23.0), &[6.0, -6.0], &[24.0, 98.0], 12);
    works(y, v(0.0, 0.0, 164.0), v(33.0, 30.0, 34.0));
    y.lamps(38.2, 7.0, -130.0);
    y.flag(33.6, 0.0, 162.0, 11.0);
    y.outfit(8.0);
}

pub(in super::super) fn beli(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 0.0, -112.0), v(14.0, 12.0, 26.0));
    spine(y, O, [-88.0, 70.0], 8.0);
    y.block(v(0.0, 0.0, -10.0), v(6.4, 6.4, 76.0), scaled(p.metal, 0.86));
    for (index, (reach, u, z)) in [
        (30.0f32, 8.0f32, -62.0f32),
        (48.0, 20.0, -44.0),
        (30.0, -10.0, -20.0),
        (48.0, -22.0, -2.0),
    ]
    .into_iter()
    .enumerate()
    {
        for x in SIDES {
            container(y, v(x * reach, u, z), v(8.0, 7.0, 20.0));
            // Each tine grows out of the one before it.
            let root = if index % 2 == 0 {
                v(x * 7.0, u.signum() * 4.0, z + 16.0)
            } else {
                v(x * 32.0, u.signum() * 11.0, z + 4.0)
            };
            y.beam(
                root,
                v(x * (reach - 6.0), u, z + 10.0),
                Vec2::new(2.6, 2.6),
                p.accent,
            );
            if index % 2 == 0 {
                y.beam(
                    v(x * 7.0, u.signum() * 4.0, z - 14.0),
                    v(x * (reach - 6.0), u, z - 10.0),
                    Vec2::new(2.0, 2.0),
                    p.metal,
                );
            }
            y.block(v(x * reach, u, z - 20.2), v(7.4, 6.4, 0.6), p.dark);
        }
    }
    works(y, v(0.0, 0.0, 104.0), v(22.0, 20.0, 36.0));
    y.lamps(15.0, 7.0, -132.0);
    y.flag(22.4, 0.0, 103.0, 8.0);
    y.outfit(5.0);
}

pub(in super::super) fn mundilfari(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 0.0, -188.0), v(17.0, 14.0, 22.0));
    y.drum(
        O,
        &[
            (-168.0, 0.0),
            (-168.0, 9.0),
            (-162.0, 11.8),
            (104.0, 11.8),
            (108.0, 9.0),
            (108.0, 0.0),
        ],
        |ring| {
            if ring == 2 {
                scaled(p.accent, 0.8)
            } else {
                p.dark
            }
        },
    );
    for (z, reach) in [(-108.0f32, 27.0f32), (2.0, 47.0)] {
        for end in [-24.0f32, 24.0] {
            // Bearings and the wheel that turns on them.
            y.hoop(O, [z + end - 3.0, z + end + 3.0], [11.0, 15.0], 36, p.metal);
            y.hoop(
                O,
                [z + end - 1.6, z + end + 1.6],
                [reach - 9.0, reach - 5.0],
                48,
                p.second,
            );
        }
        for spot in 0..8 {
            let out = Vec2::from_angle(spot as f32 * FRAC_PI_4);
            let at = (out.x * reach, out.y * reach);
            let tone = y.patch();
            y.drum(
                at,
                &[
                    (z - 34.0, 0.0),
                    (z - 34.0, 6.4),
                    (z - 31.0, 7.4),
                    (z + 30.0, 7.4),
                    (z + 34.0, 5.4),
                    (z + 34.0, 0.0),
                ],
                |ring| if ring == 0 { p.dark } else { tone },
            );
            for end in [-24.0f32, 0.0, 24.0] {
                y.hoop(at, [z + end - 1.0, z + end + 1.0], [7.0, 8.0], 24, p.metal);
            }
            for end in [-24.0f32, 24.0] {
                y.beam(
                    (out * 12.0).extend(z + end),
                    (out * (reach - 6.0)).extend(z + end),
                    Vec2::new(1.8, 1.8),
                    p.accent,
                );
            }
        }
    }
    galleries(y, (0.0, 11.9), &[1.4, -1.4], &[-152.0, -56.0], 8);
    boiler(y, v(0.0, 0.0, 150.0), v(29.0, 29.0, 44.0));
    y.lamps(18.0, 7.0, -204.0);
    y.flag(28.4, 0.0, 149.0, 9.0);
    y.outfit(5.0);
}

pub(in super::super) fn bebhionn(y: &mut Kit) {
    let p = y.p;
    let white = [0.66, 0.64, 0.58];
    let liner = Form::Round(16);
    let lash = |y: &mut Kit, at: (f32, f32), z: [f32; 2], r: f32, tone: [f32; 3]| {
        y.bare(
            at,
            liner,
            &[
                [z[0], r * 0.42, r * 0.42],
                [z[0] + 5.0, r * 0.76, r * 0.76],
                [z[0] + 14.0, r, r],
                [z[1] - 8.0, r, r],
                [z[1], r * 0.8, r * 0.8],
            ],
            white,
        );
        let bays = ((z[1] - z[0] - 26.0) / 22.0) as usize;
        for bay in 0..=bays {
            let at_z = z[0] + 16.0 + bay as f32 * 22.0;
            y.band(at, liner, [at_z, r, r], tone);
            // Promenade decks, still lit.
            for x in SIDES {
                for up in [0.34f32, 0.0, -0.34] {
                    let out = v(x, up, 0.0).normalize();
                    y.ports(v(at.0, at.1, at_z + 11.0) + out * (r + 0.1), out, 8);
                }
            }
        }
    };
    lash(y, (0.0, 5.0), [-172.0, 60.0], 14.0, p.second);
    lash(y, (32.0, -4.0), [-128.0, 68.0], 12.0, p.accent);
    lash(y, (-32.0, -4.0), [-128.0, 68.0], 12.0, p.second);
    for z in [-96.0f32, -48.0, 0.0, 44.0] {
        for x in SIDES {
            y.beam(
                v(x * 10.0, 3.0, z),
                v(x * 23.0, -2.0, z),
                Vec2::new(4.0, 2.6),
                p.accent,
            );
            // Cable around the three of them.
            y.pipe(v(x * 4.0, 19.6, z), v(x * 34.0, 8.6, z), 0.7, p.metal);
            y.pipe(v(x * 34.0, -16.6, z), v(0.0, -11.6, z), 0.7, p.metal);
        }
    }
    cab(y, v(0.0, 22.0, -112.0), v(8.0, 4.0, 14.0));
    works(y, v(0.0, 0.0, 104.0), v(21.0, 20.0, 44.0));
    y.lamps(44.6, -4.0, -112.0);
    y.flag(21.4, 0.0, 106.0, 9.0);
    y.outfit(5.0);
}

pub(in super::super) fn alvaldi(y: &mut Kit) {
    let p = y.p;
    quilt(y, v(0.0, 0.0, -206.0), v(26.0, 22.0, 34.0), 22.0);
    straps(y, O, 26.6, 22.6, &[-236.0, -186.0]);
    y.visor(v(0.0, 17.6, -239.8), v(15.0, 1.8, 1.4));
    quilt(y, v(0.0, 0.0, -30.0), v(18.0, 18.0, 142.0), 22.0);
    straps(y, O, 18.6, 18.6, &[-162.0, -40.0, 80.0]);
    // What was on the slips when the yard sailed: a liner, a freighter, a tug and a gunboat.
    for (index, (x, z, half)) in [
        (36.0f32, -108.0f32, v(12.0, 18.0, 46.0)),
        (-36.0, -96.0, v(12.0, 18.0, 46.0)),
        (38.0, 14.0, v(14.0, 15.0, 50.0)),
        (-38.0, 26.0, v(14.0, 15.0, 50.0)),
    ]
    .into_iter()
    .enumerate()
    {
        let center = v(x, 0.0, z);
        if index % 2 == 0 {
            quilt(y, center, half, 22.0);
        } else {
            for bay in 0..2 {
                let step = half.z;
                let at = center + Vec3::Z * (-half.z + step * (bay as f32 + 0.5));
                container(y, at, v(half.x, half.y, step * 0.48));
            }
        }
        for up in [6.0f32, -6.0] {
            for dz in [-0.62f32, -0.02, 0.5] {
                y.ports(
                    v(x + x.signum() * (half.x + 0.6), up, z + dz * half.z),
                    Vec3::X * x.signum(),
                    7,
                );
            }
        }
        for dz in [-0.7f32, 0.0, 0.7] {
            y.beam(
                v(x.signum() * 16.0, 0.0, z + dz * half.z),
                v(x.signum() * 26.0, 0.0, z + dz * half.z),
                Vec2::new(4.0, 9.0),
                p.accent,
            );
        }
    }
    // Gantries of the yard over the after slips.
    for z in [-38.0f32, 70.0] {
        for x in SIDES {
            y.beam(
                v(x * 58.0, 21.0, z),
                v(x * 58.0, -21.0, z),
                Vec2::new(1.4, 1.4),
                p.accent,
            );
            y.beam(
                v(x * 58.0, 21.0, z),
                v(x * 17.0, 21.0, z),
                Vec2::new(1.4, 1.4),
                p.accent,
            );
            y.beam(
                v(x * 58.0, -21.0, z),
                v(x * 17.0, -21.0, z),
                Vec2::new(1.4, 1.4),
                p.accent,
            );
        }
    }
    cab(y, v(0.0, 30.0, 20.0), v(14.0, 12.0, 34.0));
    works(y, v(0.0, 0.0, 154.0), v(36.0, 32.0, 52.0));
    straps(y, O, 36.4, 32.4, &[112.0, 154.0, 196.0]);
    y.lamps(27.4, 8.0, -230.0);
    y.flag(36.8, 10.0, 176.0, 22.0);
    y.outfit(6.0);
}

pub(in super::super) fn gridr(y: &mut Kit) {
    let p = y.p;
    y.boulder(v(0.0, 0.0, -132.0), v(33.0, 27.0, 21.0), 0.12, ICE);
    // Bars that hold the ice to the ship.
    for spot in 0..10 {
        let out = Vec2::from_angle((spot as f32 + 0.5) * TAU / 10.0);
        let rim = v(out.x * 33.0, out.y * 27.0, -126.0);
        y.pipe(rim, v(out.x * 14.0, out.y * 14.0, -100.0), 1.3, p.accent);
        y.pipe(rim, v(out.x * 22.0, out.y * 18.0, -148.0), 1.0, p.metal);
    }
    y.hoop(O, [-114.0, -108.0], [14.0, 24.0], 36, p.second);
    quilt(y, v(0.0, 0.0, -30.0), v(15.0, 15.0, 80.0), 10.0);
    straps(y, O, 15.5, 15.5, &[-104.0, -72.0, -34.0, 8.0, 44.0]);
    galleries(y, (0.0, 15.8), &[5.0, -5.0], &[0.0], 10);
    for x in SIDES {
        // Iron gloves: slabs with knuckles.
        quilt(y, v(x * 31.0, 0.0, -48.0), v(9.0, 16.0, 34.0), 11.0);
        for up in [-11.0f32, -3.7, 3.7, 11.0] {
            y.block(v(x * 31.0, up, -83.0), v(7.4, 3.2, 4.0), p.accent);
        }
        for z in [-62.0f32, -34.0] {
            y.beam(
                v(x * 13.0, 0.0, z),
                v(x * 24.0, 0.0, z),
                Vec2::new(5.0, 6.0),
                p.metal,
            );
        }
    }
    works(y, v(0.0, 0.0, 92.0), v(25.0, 22.0, 42.0));
    straps(y, O, 25.4, 22.4, &[60.0, 124.0]);
    y.lamps(41.0, 10.0, -76.0);
    y.flag(25.6, 0.0, 93.0, 9.0);
    y.outfit(5.0);
}

pub(in super::super) fn skrymir(y: &mut Kit) {
    let p = y.p;
    y.boulder(v(0.0, 0.0, -120.0), v(48.0, 40.0, 84.0), 0.13, ROCK);
    // Mine heads, lights and rails on the rock, where people drilled for eighty years.
    for x in SIDES {
        for z in [-150.0f32, -120.0, -90.0] {
            y.block(v(x * 43.0, 0.0, z), v(3.0, 6.0, 6.0), p.metal);
            for up in [12.0f32, -12.0] {
                y.block(v(x * 41.0, up, z + 16.0), v(4.6, 4.6, 5.0), p.second);
            }
        }
        for up in SIDES {
            for z in [-140.0f32, -80.0] {
                y.block(v(x * 17.0, up * 34.4, z), v(8.0, 3.4, 9.0), p.second);
            }
        }
        for up in [4.0f32, -5.0] {
            y.ports(v(x * 46.4, up, -105.0), Vec3::X * x, 7);
            y.ports(v(x * 46.4, up, -135.0), Vec3::X * x, 7);
        }
    }
    for (index, z) in [-172.0f32, -112.0, -62.0].into_iter().enumerate() {
        let shrink = [0.82f32, 1.03, 0.78][index];
        let sides = 14;
        for spot in 0..sides {
            let at = |spot: usize| {
                let turn = spot as f32 * TAU / sides as f32;
                v(turn.cos() * 48.0 * shrink, turn.sin() * 40.0 * shrink, z)
            };
            y.beam(at(spot), at(spot + 1), Vec2::new(1.8, 2.2), p.accent);
        }
    }
    y.block(v(0.0, 0.0, -198.0), v(19.0, 9.0, 7.0), p.second);
    y.visor(v(0.0, 11.4, -198.0), v(9.0, 1.4, 1.6));
    quilt(y, v(0.0, 0.0, 44.0), v(22.0, 22.0, 82.0), 13.0);
    straps(y, O, 22.6, 22.6, &[-16.0, 24.0, 66.0, 108.0]);
    galleries(y, (0.0, 23.0), &[14.0, -14.0], &[6.0, 48.0, 90.0], 10);
    works(y, v(0.0, 0.0, 154.0), v(34.0, 28.0, 40.0));
    y.lamps(47.6, 4.0, -76.0);
    y.flag(34.6, 0.0, 156.0, 11.0);
    y.outfit(5.0);
}

pub(in super::super) fn jarnsaxa(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 0.0, -206.0), v(18.0, 14.0, 24.0));
    for u in SIDES {
        quilt(y, v(0.0, u * 33.0, -72.0), v(36.0, 9.0, 116.0), 14.0);
        straps(
            y,
            (0.0, u * 33.0),
            36.5,
            9.5,
            &[-184.0, -128.0, -72.0, -16.0, 40.0],
        );
        for x in SIDES {
            for z in [-134.0f32, -84.0, -34.0, 12.0] {
                y.ports(v(x * 37.0, u * 33.0, z), Vec3::X * x, 9);
            }
        }
        // Doors in the floor, each with its frame of lamps.
        for z in [-146.0f32, -92.0, -38.0, 16.0] {
            y.block(v(20.0, u * 23.8, z), v(8.0, 0.6, 9.0), p.dark);
            for end in SIDES {
                y.s.glow.block(
                    v(20.0, u * 23.1, z + end * 9.4),
                    v(7.0, 0.1, 0.4),
                    0.02,
                    [1.0, 0.8, 0.5],
                );
            }
        }
    }
    y.block(v(0.0, 0.0, -46.0), v(8.6, 8.6, 136.0), scaled(p.metal, 0.9));
    straps(y, O, 9.0, 9.0, &[-170.0, -120.0, -70.0, -20.0, 30.0, 80.0]);
    galleries(y, (0.0, 9.0), &[2.6, -2.6], &[-96.0, -46.0, 6.0], 12);
    for z in [-150.0f32, 24.0] {
        for u in SIDES {
            quilt(y, v(0.0, u * 16.0, z), v(8.0, 9.0, 9.0), 8.0);
        }
    }
    // Pillars at the edges, with cranes that run between them.
    for z in [-176.0f32, -110.0, -44.0, 22.0] {
        for x in SIDES {
            y.girder(v(x * 32.0, -25.0, z), v(x * 32.0, 25.0, z), 2.6, p.accent);
        }
    }
    y.girder(v(-32.0, 20.0, -78.0), v(32.0, 20.0, -78.0), 2.0, p.second);
    y.block(v(-14.0, 17.0, -78.0), v(3.0, 2.0, 3.0), p.accent);
    works(y, v(0.0, 0.0, 138.0), v(34.0, 34.0, 48.0));
    straps(y, O, 34.5, 34.5, &[98.0, 138.0, 178.0]);
    for (x, u) in CORNERS {
        y.beam(
            v(x * 24.0, u * 30.0, 34.0),
            v(x * 24.0, u * 28.0, 94.0),
            Vec2::new(4.0, 4.0),
            p.metal,
        );
    }
    y.lamps(37.6, 26.0, -186.0);
    y.flag(34.8, 14.0, 150.0, 11.0);
    y.outfit(5.0);
}
