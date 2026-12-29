//! Coalition giants.

use super::super::earth::{drum, gussets, shield, stern};
use super::super::kit::{CORNERS, Form, Kit, SIDES};
use super::super::{scaled, v};
use super::galleries;
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_3;

const O: (f32, f32) = (0.0, 0.0);
const OCT: Form = Form::Octagon;

/// Rings of plate joints along a hull.
fn joints(y: &mut Kit, at: (f32, f32), form: Form, w: f32, h: f32, zs: &[f32]) {
    for (index, &z) in zs.iter().enumerate() {
        let tone = if index % 3 == 1 {
            y.p.second
        } else {
            y.p.metal
        };
        y.band(at, form, [z, w, h], tone);
    }
}

/// Command tower: a stepped box with its lit slit and two decks of ports.
fn tower(y: &mut Kit, (x, base): (f32, f32), z: [f32; 2], w: f32, h: f32) {
    let form = Form::Box(0.34);
    let long = z[1] - z[0];
    y.skin(
        (x, base),
        form,
        &[
            [z[0], w * 0.72, h * 0.8],
            [z[0] + long * 0.1, w, h],
            [z[1] - long * 0.16, w, h],
            [z[1], w * 0.62, h * 0.56],
        ],
    );
    y.band((x, base), form, [z[0] + long * 0.16, w, h], y.p.accent);
    y.visor(
        v(x, base + h * 0.44, z[0] + long * 0.02),
        v(w * 0.62, h * 0.1, 1.0),
    );
    galleries(
        y,
        (x, w),
        &[base - h * 0.2, base + h * 0.16],
        &[z[0] + long * 0.5],
        14,
    );
}

pub(in super::super) fn celebes(y: &mut Kit) {
    let p = y.p;
    shield(y, O, OCT, [-135.0, -125.0], 19.0, 19.0);
    gussets(y, 8, (17.0, -125.4), (11.0, -108.0), 1.2);
    drum(y, O, [-125.0, 50.0], 11.0, 11.0);
    joints(
        y,
        O,
        OCT,
        11.0,
        11.0,
        &[-112.0, -72.0, -58.0, -18.0, -4.0, 36.0],
    );
    let ring = Form::Round(24);
    for z in [-92.0f32, -38.0, 16.0] {
        y.bare(
            O,
            ring,
            &[
                [z - 9.0, 16.0, 16.0],
                [z - 6.4, 20.4, 20.4],
                [z + 6.4, 20.4, 20.4],
                [z + 9.0, 16.0, 16.0],
            ],
            p.main,
        );
        for (dz, tone) in [(-5.4f32, p.second), (5.4, p.second), (0.0, p.accent)] {
            y.band(O, ring, [z + dz, 20.2, 20.2], tone);
        }
        for spot in 0..12 {
            let turn = spot as f32 * std::f32::consts::TAU / 12.0;
            let out = Vec2::from_angle(turn).extend(0.0);
            if out.y.abs() < 0.9 {
                y.ports(out * 20.4 + Vec3::Z * (z + 3.0), out, 5);
            }
        }
    }
    stern(y, O, [48.0, 108.0], 19.0, 19.0, 0.86);
    joints(y, O, OCT, 19.0, 19.0, &[66.0, 80.0, 94.0]);
    galleries(y, (0.0, 19.0), &[4.0, -4.0], &[80.0], 16);
    y.visor(v(0.0, 9.6, -121.0), v(5.0, 1.0, 1.0));
    y.lamps(20.4, 0.0, -128.0);
    y.flag(19.2, 9.4, 88.0, 8.0);
    y.outfit(5.0);
}

pub(in super::super) fn okhotsk(y: &mut Kit) {
    let p = y.p;
    let slab = Form::Box(0.3);
    shield(y, O, slab, [-194.0, -182.0], 30.0, 16.0);
    for x in SIDES {
        y.beam(
            v(x * 15.0, 0.0, -160.0),
            v(x * 27.0, 0.0, -183.0),
            Vec2::new(5.0, 1.6),
            p.accent,
        );
    }
    y.skin(
        O,
        slab,
        &[
            [-184.0, 14.0, 10.0],
            [-178.0, 17.0, 12.0],
            [-40.0, 17.0, 12.0],
            [-36.0, 20.0, 13.0],
        ],
    );
    joints(
        y,
        O,
        slab,
        17.0,
        12.0,
        &[-166.0, -138.0, -110.0, -78.0, -54.0],
    );
    galleries(
        y,
        (0.0, 17.0),
        &[4.0, 0.0, -4.0],
        &[-146.0, -106.0, -66.0],
        12,
    );
    y.skin(
        O,
        slab,
        &[
            [-37.0, 20.0, 12.0],
            [-30.0, 26.0, 15.0],
            [88.0, 26.0, 15.0],
            [96.0, 22.0, 14.0],
        ],
    );
    joints(y, O, slab, 26.0, 15.0, &[-20.0, 78.0]);
    for up in SIDES {
        for (base, w, h, from, to) in [
            (20.0f32, 18.0f32, 6.0f32, -20.0f32, 80.0f32),
            (30.0, 11.0, 5.0, -4.0, 56.0),
        ] {
            let at = (0.0, up * base);
            y.skin(
                at,
                slab,
                &[
                    [from, w * 0.8, h * 0.8],
                    [from + 5.0, w, h],
                    [to - 6.0, w, h],
                    [to, w * 0.76, h * 0.7],
                ],
            );
            y.band(at, slab, [from + 9.0, w, h], p.accent);
            y.band(at, slab, [to - 10.0, w, h], p.second);
        }
        // Buttresses under the guns.
        for z in [-2.0f32, 30.0, 62.0] {
            y.plates(
                &[
                    v(17.4, up * 24.0, z),
                    v(25.6, up * 13.0, z),
                    v(17.4, up * 14.0, z + 8.0),
                ],
                1.4,
                p.second,
            );
        }
    }
    y.visor(v(0.0, 32.0, -3.4), v(6.4, 1.2, 1.0));
    galleries(y, (0.0, 11.0), &[30.0], &[16.0, 37.0], 8);
    stern(y, O, [92.0, 166.0], 24.0, 20.0, 0.9);
    joints(y, O, OCT, 24.0, 20.0, &[122.0, 140.0]);
    y.lamps(31.0, 6.0, -188.0);
    y.flag(24.2, 5.0, 130.0, 11.0);
    y.outfit(5.0);
}

pub(in super::super) fn beaufort(y: &mut Kit) {
    let p = y.p;
    let deck = Form::Box(0.36);
    shield(y, O, deck, [-159.0, -147.0], 26.0, 13.0);
    y.skin(
        O,
        deck,
        &[
            [-148.0, 17.0, 9.0],
            [-140.0, 21.0, 11.0],
            [44.0, 21.0, 11.0],
            [50.0, 24.0, 13.0],
        ],
    );
    joints(
        y,
        O,
        deck,
        21.0,
        11.0,
        &[-134.0, -101.0, -59.0, -17.0, 26.0, 38.0],
    );
    for x in SIDES {
        // Blast plates beside each turret.
        for z in [-122.0f32, -80.0, -38.0, 4.0] {
            y.block(v(x * 11.0, 11.2, z + 10.0), v(3.0, 0.7, 9.0), p.second);
        }
        y.plate(
            &[
                v(x * 24.0, 0.0, -147.0),
                v(x * 20.0, 0.0, -147.0),
                v(x * 20.6, 0.0, -118.0),
            ],
            2.4,
            p.accent,
        );
    }
    galleries(y, (0.0, 21.0), &[0.0], &[-116.0, -80.0], 16);
    stern(y, O, [46.0, 138.0], 28.0, 16.0, 0.9);
    joints(y, O, OCT, 28.0, 16.0, &[74.0, 92.0, 110.0]);
    galleries(y, (0.0, 28.0), &[3.6, -3.6], &[92.0], 18);
    tower(y, (0.0, 23.0), [60.0, 104.0], 10.0, 8.0);
    y.lamps(27.0, 0.0, -153.0);
    y.flag(21.2, 1.0, 12.0, 8.0);
    y.outfit(5.0);
}

pub(in super::super) fn laptev(y: &mut Kit) {
    let p = y.p;
    for x in SIDES {
        let at = (x * 31.0, 0.0);
        shield(y, at, OCT, [-182.0, -170.0], 18.0, 18.0);
        drum(y, at, [-171.0, 46.0], 14.0, 14.0);
        joints(
            y,
            at,
            OCT,
            14.0,
            14.0,
            &[-160.0, -122.0, -103.0, -66.0, -46.0, -8.0, 14.0, 32.0],
        );
        galleries(
            y,
            (x * 31.0, 14.0),
            &[3.0, -3.0],
            &[-132.0, -99.0, -65.0, -31.0],
            9,
        );
        for z in [-20.0f32, 20.0, 56.0] {
            y.beam(
                v(x * 14.0, 0.0, z),
                v(x * 20.0, 0.0, z),
                Vec2::new(7.0, 7.0),
                p.second,
            );
        }
        // Yokes that hold the great barrel.
        for z in [-150.0f32, -100.0] {
            for up in SIDES {
                y.beam(
                    v(x * 4.0, up * 2.4, z),
                    v(x * 19.0, up * 5.0, z + 8.0),
                    Vec2::new(2.4, 1.6),
                    p.accent,
                );
            }
        }
    }
    let slab = Form::Box(0.3);
    y.skin(
        O,
        slab,
        &[
            [-50.0, 10.0, 8.0],
            [-42.0, 17.0, 12.0],
            [66.0, 17.0, 12.0],
            [74.0, 24.0, 16.0],
        ],
    );
    y.skin(
        O,
        slab,
        &[
            [66.0, 38.0, 17.0],
            [78.0, 45.0, 22.0],
            [184.0, 45.0, 22.0],
            [195.0, 40.0, 17.0],
        ],
    );
    joints(y, O, slab, 45.0, 22.0, &[84.0, 108.0, 144.0, 178.0]);
    galleries(y, (0.0, 45.0), &[12.0, 0.0, -12.0], &[109.0, 143.0], 12);
    tower(y, (0.0, 30.0), [88.0, 144.0], 12.0, 9.0);
    y.lamps(49.6, 0.0, -176.0);
    y.flag(45.2, 0.0, 174.0, 10.0);
    y.outfit(108.0);
}

pub(in super::super) fn arafura(y: &mut Kit) {
    let p = y.p;
    shield(y, O, OCT, [-152.0, -140.0], 15.0, 15.0);
    drum(y, O, [-141.0, 74.0], 12.0, 12.0);
    joints(y, O, OCT, 12.0, 12.0, &[-134.0, -106.0, -86.0, 24.0, 58.0]);
    galleries(y, (0.0, 12.0), &[2.6, -2.6], &[-112.0], 10);
    y.visor(v(0.0, 8.4, -136.0), v(4.0, 1.0, 1.0));
    let cell = Form::Box(0.24);
    for spot in 0..6 {
        let out = Vec2::from_angle(spot as f32 * FRAC_PI_3);
        let at = (out.x * 27.0, out.y * 27.0);
        y.skin(
            at,
            cell,
            &[
                [-78.0, 8.2, 8.2],
                [-75.0, 9.0, 9.0],
                [8.0, 9.0, 9.0],
                [14.0, 6.6, 6.6],
            ],
        );
        let tone = if spot % 2 == 0 { p.accent } else { p.second };
        for z in [-70.0f32, -64.0, 2.0] {
            y.band(at, cell, [z, 9.0, 9.0], tone);
        }
        for z in [-58.0f32, -30.0, -2.0] {
            y.beam(
                (out * 10.0).extend(z),
                (out * 19.0).extend(z),
                Vec2::new(3.4, 3.0),
                p.second,
            );
        }
        // Hoist rails between one silo and the next.
        let next = Vec2::from_angle((spot + 1) as f32 * FRAC_PI_3) * 27.0;
        let from = Vec2::from(at);
        let way = (next - from).normalize();
        for z in [-66.0f32, 4.0] {
            y.pipe(
                (from + way * 7.0).extend(z),
                (next - way * 7.0).extend(z),
                1.2,
                p.metal,
            );
        }
    }
    stern(y, O, [70.0, 138.0], 25.0, 20.0, 0.88);
    joints(y, O, OCT, 25.0, 20.0, &[92.0, 114.0]);
    galleries(y, (0.0, 25.0), &[4.0, -4.0], &[104.0], 12);
    y.lamps(16.0, 0.0, -146.0);
    y.flag(25.2, 0.0, 116.0, 8.0);
    y.outfit(5.0);
}

pub(in super::super) fn mirovia(y: &mut Kit) {
    let p = y.p;
    let head = Form::Box(0.4);
    y.skin(
        O,
        head,
        &[
            [-228.0, 12.0, 9.0],
            [-220.0, 18.0, 14.0],
            [-186.0, 18.0, 14.0],
            [-180.0, 11.0, 10.0],
        ],
    );
    y.band(O, head, [-216.0, 18.0, 14.0], p.accent);
    y.visor(v(0.0, 6.4, -227.0), v(8.0, 1.4, 1.2));
    galleries(y, (0.0, 18.0), &[5.0, -5.0], &[-202.0], 14);
    drum(y, O, [-182.0, 104.0], 10.0, 10.0);
    let slab = Form::Box(0.2);
    for (index, z) in [-134.0f32, -66.0, 2.0, 70.0].into_iter().enumerate() {
        y.skin(
            O,
            slab,
            &[
                [z - 26.0, 30.0, 11.0],
                [z - 22.0, 34.0, 14.0],
                [z + 22.0, 34.0, 14.0],
                [z + 26.0, 30.0, 11.0],
            ],
        );
        let tone = if index % 2 == 0 { p.accent } else { p.second };
        y.band(O, slab, [z - 19.6, 34.0, 14.0], tone);
        y.band(O, slab, [z + 19.6, 34.0, 14.0], p.second);
        for (x, dz) in [(13.0f32, -12.0f32), (25.0, 10.0)] {
            for (a, b) in CORNERS {
                y.block(
                    v(a * x, b * 14.1, z + dz),
                    v(4.4, 0.6, 5.0),
                    scaled(p.main, 0.84),
                );
            }
        }
        galleries(y, (0.0, 34.0), &[5.0, -5.0], &[z], 10);
        for (x, u) in CORNERS {
            y.girder(
                v(x * 22.0, u * 8.0, z + 25.0),
                v(x * 22.0, u * 8.0, z + 43.0),
                2.0,
                p.metal,
            );
        }
    }
    stern(y, O, [106.0, 194.0], 31.0, 22.0, 0.9);
    joints(y, O, OCT, 31.0, 22.0, &[136.0, 166.0]);
    y.lamps(19.4, 3.0, -222.0);
    y.flag(31.2, 0.0, 178.0, 9.0);
    y.outfit(5.0);
}

pub(in super::super) fn levantine(y: &mut Kit) {
    let p = y.p;
    shield(y, O, OCT, [-165.0, -151.0], 27.0, 27.0);
    gussets(y, 8, (24.0, -151.4), (17.0, -124.0), 1.6);
    drum(y, O, [-152.0, -42.0], 17.0, 17.0);
    joints(y, O, OCT, 17.0, 17.0, &[-140.0, -102.0, -64.0]);
    galleries(y, (0.0, 17.0), &[4.0, -4.0], &[-120.0, -92.0, -56.0], 9);
    drum(y, O, [-44.0, 48.0], 24.0, 22.0);
    joints(y, O, OCT, 24.0, 22.0, &[-20.0, -8.0, 12.0, 24.0]);
    galleries(y, (0.0, 24.0), &[6.0, -6.0], &[-14.0, 14.0], 11);
    tower(y, (0.0, 31.0), [-7.0, 27.0], 10.0, 11.0);
    y.plate(
        &[v(0.0, 21.0, -34.0), v(0.0, 38.0, -5.0), v(0.0, 21.0, -5.0)],
        3.0,
        p.accent,
    );
    stern(y, O, [54.0, 146.0], 28.0, 24.0, 0.88);
    joints(y, O, OCT, 28.0, 24.0, &[84.0, 108.0, 128.0]);
    y.lamps(28.6, 0.0, -158.0);
    y.flag(24.2, 0.0, 42.0, 9.0);
    y.outfit(5.0);
}

pub(in super::super) fn panthalassa(y: &mut Kit) {
    let p = y.p;
    shield(y, O, OCT, [-247.0, -236.0], 35.0, 35.0);
    y.bare(
        O,
        OCT,
        &[
            [-234.0, 27.0, 27.0],
            [-232.4, 30.0, 30.0],
            [-229.0, 30.0, 30.0],
        ],
        p.second,
    );
    gussets(y, 12, (31.0, -236.0), (23.0, -200.0), 2.0);
    drum(y, O, [-231.0, -98.0], 23.0, 23.0);
    joints(y, O, OCT, 23.0, 23.0, &[-216.0, -165.0, -114.0]);
    galleries(
        y,
        (0.0, 23.0),
        &[7.0, 0.0, -7.0],
        &[-196.0, -164.0, -132.0],
        8,
    );
    drum(y, O, [-100.0, 32.0], 31.0, 28.0);
    joints(y, O, OCT, 31.0, 28.0, &[-76.0, -60.0, -8.0, 8.0]);
    galleries(y, (0.0, 31.0), &[9.0, -9.0], &[-66.0, -34.0, -2.0], 9);
    let flank = Form::Box(0.3);
    for x in SIDES {
        let at = (x * 48.0, 0.0);
        y.skin(
            at,
            flank,
            &[
                [-86.0, 3.0, 5.0],
                [-72.0, 11.0, 15.0],
                [88.0, 11.0, 15.0],
                [96.0, 8.0, 11.0],
            ],
        );
        joints(y, at, flank, 11.0, 15.0, &[-68.0, -32.0, 0.0, 34.0, 70.0]);
        for z in [-46.0f32, -16.0, 14.0] {
            y.beam(
                v(x * 28.0, 0.0, z),
                v(x * 38.0, 0.0, z),
                Vec2::new(9.0, 8.0),
                p.second,
            );
        }
        for z in [56.0f32, 80.0] {
            y.beam(
                v(x * 33.0, 0.0, z),
                v(x * 38.0, 0.0, z),
                Vec2::new(9.0, 9.0),
                p.accent,
            );
        }
        for z in [-50.0f32, -18.0, 14.0, 46.0] {
            for up in [7.0f32, -7.0] {
                y.ports(v(x * 59.0, up, z), Vec3::X * x, 9);
            }
        }
    }
    tower(y, (0.0, 40.0), [-55.0, -5.0], 13.0, 13.0);
    y.plate(
        &[
            v(0.0, 27.0, -94.0),
            v(0.0, 48.0, -52.0),
            v(0.0, 27.0, -52.0),
        ],
        4.0,
        p.accent,
    );
    stern(y, O, [32.0, 204.0], 35.0, 31.0, 0.9);
    joints(
        y,
        O,
        OCT,
        35.0,
        31.0,
        &[64.0, 94.0, 104.0, 134.0, 164.0, 186.0],
    );
    y.lamps(36.8, 0.0, -238.0);
    y.flag(59.2, 0.0, -32.0, 9.0);
    y.outfit(6.0);
}

pub(in super::super) fn amundsen(y: &mut Kit) {
    let p = y.p;
    // Stem of an icebreaker: a chisel that spreads into two cheeks.
    let stem = Form::Box(0.46);
    y.bare(
        O,
        stem,
        &[
            [-150.0, 13.0, 6.0],
            [-140.0, 19.0, 12.0],
            [-118.0, 28.0, 19.0],
            [-104.0, 30.0, 21.0],
            [-90.0, 30.0, 21.0],
            [-86.0, 25.0, 18.0],
        ],
        p.second,
    );
    for up in SIDES {
        y.plates(
            &[
                v(1.0, up * 6.6, -149.0),
                v(8.0, up * 7.0, -148.0),
                v(16.0, up * 21.4, -105.0),
                v(1.0, up * 21.8, -105.0),
            ],
            1.6,
            p.main,
        );
    }
    y.band(O, stem, [-96.0, 30.0, 21.0], p.accent);
    let hull = Form::Box(0.32);
    y.skin(
        O,
        hull,
        &[
            [-87.0, 20.0, 15.0],
            [-84.0, 21.0, 16.0],
            [64.0, 21.0, 16.0],
            [70.0, 24.0, 18.0],
        ],
    );
    joints(y, O, hull, 21.0, 16.0, &[-74.0, -32.0, 14.0, 42.0]);
    for x in SIDES {
        let at = (x * 34.0, 0.0);
        y.skin(
            at,
            hull,
            &[
                [-68.0, 3.0, 5.0],
                [-56.0, 8.0, 13.0],
                [42.0, 8.0, 13.0],
                [48.0, 5.0, 9.0],
            ],
        );
        joints(y, at, hull, 8.0, 13.0, &[-50.0, -14.0, 14.0, 36.0]);
        for z in [-40.0f32, 0.0, 34.0] {
            y.beam(
                v(x * 20.0, 0.0, z),
                v(x * 27.0, 0.0, z),
                Vec2::new(6.0, 8.0),
                p.accent,
            );
        }
        for up in [5.0f32, -5.0] {
            y.ports(v(x * 42.0, up, -12.0), Vec3::X * x, 14);
        }
    }
    stern(y, O, [66.0, 142.0], 27.0, 20.0, 0.9);
    joints(y, O, OCT, 27.0, 20.0, &[94.0, 116.0]);
    y.visor(v(0.0, 17.0, -80.0), v(8.0, 1.6, 1.2));
    y.lamps(31.0, 0.0, -112.0);
    y.flag(27.2, 0.0, 74.0, 6.0);
    y.outfit(5.0);
}

pub(in super::super) fn rheic(y: &mut Kit) {
    let p = y.p;
    let wall = Form::Box(0.26);
    y.bare(
        O,
        wall,
        &[
            [-212.0, 36.0, 22.0],
            [-204.0, 46.0, 30.0],
            [-160.0, 46.0, 30.0],
            [-156.0, 40.0, 26.0],
        ],
        p.second,
    );
    // Slabs of face-hardened plate, laid like bricks.
    for row in [-1.0f32, 0.0, 1.0] {
        for column in [-1.5f32, -0.5, 0.5, 1.5] {
            let shift = if row == 0.0 { 0.0 } else { 2.0 };
            let at = v(column * 17.0 + shift, row * 13.6, -211.0);
            let tone = if (column + row) as i32 % 2 == 0 {
                p.main
            } else {
                scaled(p.main, 0.86)
            };
            y.block(at, v(7.9, 6.2, 1.4), tone);
        }
    }
    joints(y, O, wall, 46.0, 30.0, &[-200.0, -182.0, -164.0]);
    y.skin(
        O,
        OCT,
        &[
            [-158.0, 22.0, 16.0],
            [-152.0, 24.0, 18.0],
            [-76.0, 24.0, 18.0],
            [-70.0, 22.0, 16.0],
        ],
    );
    joints(y, O, OCT, 24.0, 18.0, &[-140.0, -114.0, -88.0]);
    galleries(y, (0.0, 24.0), &[4.0, -4.0], &[-127.0, -101.0], 9);
    for (x, u) in CORNERS {
        y.beam(
            v(x * 34.0, u * 20.0, -158.0),
            v(x * 30.0, u * 18.0, -70.0),
            Vec2::new(2.6, 2.6),
            p.accent,
        );
    }
    y.skin(
        O,
        wall,
        &[
            [-72.0, 38.0, 25.0],
            [-68.0, 42.0, 28.0],
            [-48.0, 42.0, 28.0],
            [-44.0, 38.0, 25.0],
        ],
    );
    y.band(O, wall, [-64.0, 42.0, 28.0], p.accent);
    y.visor(v(0.0, 21.0, -72.0), v(14.0, 1.8, 1.4));
    let hull = Form::Box(0.32);
    y.skin(
        O,
        hull,
        &[
            [-45.0, 26.0, 19.0],
            [-41.0, 28.0, 21.0],
            [112.0, 28.0, 21.0],
            [118.0, 31.0, 23.0],
        ],
    );
    joints(y, O, hull, 28.0, 21.0, &[-34.0, -6.0, 26.0, 58.0, 100.0]);
    stern(y, O, [116.0, 188.0], 35.0, 26.0, 0.92);
    joints(y, O, OCT, 35.0, 26.0, &[142.0, 160.0]);
    y.lamps(47.0, 0.0, -204.0);
    y.flag(46.2, 0.0, -183.0, 9.0);
    y.outfit(5.0);
}

pub(in super::super) fn biscay(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        OCT,
        &[
            [-196.0, 13.0, 13.0],
            [-188.0, 19.0, 19.0],
            [98.0, 19.0, 19.0],
            [104.0, 22.0, 22.0],
        ],
    );
    y.band(O, OCT, [-184.0, 19.0, 19.0], p.accent);
    y.visor(v(0.0, 9.0, -195.4), v(5.0, 1.2, 1.0));
    let deck = Form::Box(0.16);
    for (x, u) in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        let at = (x * 35.0, u * 35.0);
        let (w, h) = if u == 0.0 { (13.0, 22.0) } else { (22.0, 13.0) };
        y.skin(
            at,
            deck,
            &[
                [-174.0, w * 0.96, h * 0.96],
                [-166.0, w, h],
                [30.0, w, h],
                [36.0, w * 0.8, h * 0.8],
            ],
        );
        // Mouth of the flight deck, lit from inside.
        y.bare(
            at,
            deck,
            &[[-174.6, w * 0.8, h * 0.8], [-173.4, w * 0.8, h * 0.8]],
            p.dark,
        );
        y.s.glow.block(
            v(at.0, at.1, -174.7),
            v(w * 0.62, h * 0.62, 0.1),
            0.05,
            scaled([1.0, 0.8, 0.5], 0.5),
        );
        for (index, z) in [-168.0f32, -118.0, -74.0, -30.0, 14.0, 26.0]
            .into_iter()
            .enumerate()
        {
            let tone = if index == 0 { p.accent } else { p.second };
            y.band(at, deck, [z, w, h], tone);
        }
        let out = v(x, u, 0.0);
        let side = Vec3::Z.cross(out);
        for row in SIDES {
            for z in [-140.0f32, -96.0, -52.0, -8.0] {
                y.ports(out * 48.0 + side * row * 8.6 + Vec3::Z * z, out, 9);
            }
        }
    }
    for (x, u) in CORNERS {
        for z in [-150.0f32, -96.0, -42.0, 12.0] {
            y.beam(
                v(x * 24.0, u * 14.0, z),
                v(x * 14.0, u * 24.0, z),
                Vec2::new(2.0, 2.0),
                p.accent,
            );
        }
    }
    tower(y, (0.0, 45.0), [36.0, 84.0], 10.0, 9.0);
    y.block(v(0.0, 30.0, 62.0), v(8.0, 9.0, 24.0), p.second);
    stern(y, O, [98.0, 190.0], 33.0, 33.0, 0.88);
    joints(y, O, OCT, 33.0, 33.0, &[130.0, 150.0, 170.0]);
    y.lamps(49.0, 20.0, -170.0);
    y.flag(48.2, 0.0, -118.0, 9.0);
    y.outfit(5.0);
}
