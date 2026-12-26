//! Coalition hulls: pressure drums in bands of grey and navy, and a plate in front of
//! everything. Stations follow the hull volumes in `sim::yards::earth`.

use super::kit::{CORNERS, Form, Kit, SIDES};
use super::{scaled, v};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_3, FRAC_PI_4, FRAC_PI_6};

const O: (f32, f32) = (0.0, 0.0);
const OCT: Form = Form::Octagon;

/// Two spaced plates across the bow: the first breaks up what the second has to stop.
pub(super) fn shield(y: &mut Kit, at: (f32, f32), form: Form, z: [f32; 2], w: f32, h: f32) {
    let p = y.p;
    let [z0, z1] = z;
    let gap = z0 + (z1 - z0) * 0.45;
    let lip = (z1 - z0) * 0.14;
    y.bare(
        at,
        form,
        &[[z0, w * 0.88, h * 0.88], [z0 + lip, w, h], [gap, w, h]],
        p.second,
    );
    y.bare(
        at,
        form,
        &[[gap, w * 0.76, h * 0.76], [gap + lip, w * 0.76, h * 0.76]],
        p.dark,
    );
    y.bare(
        at,
        form,
        &[[gap + lip, w * 0.96, h * 0.96], [z1, w * 0.88, h * 0.88]],
        p.main,
    );
    y.band(at, form, [z0 + lip * 2.2, w * 0.99, h * 0.99], p.accent);
}

/// Pressure drum with its collars.
pub(super) fn drum(y: &mut Kit, at: (f32, f32), z: [f32; 2], w: f32, h: f32) {
    let ease = ((z[1] - z[0]) * 0.12).min(1.6 * y.k);
    y.skin(
        at,
        OCT,
        &[
            [z[0], w * 0.86, h * 0.86],
            [z[0] + ease, w, h],
            [z[1] - ease, w, h],
            [z[1], w * 0.86, h * 0.86],
        ],
    );
    y.band(at, OCT, [z[0] + ease * 1.4, w, h], y.p.accent);
    y.band(at, OCT, [z[1] - ease * 1.4, w, h], y.p.metal);
}

/// Engine housing that necks down to the bell.
pub(super) fn stern(y: &mut Kit, at: (f32, f32), z: [f32; 2], w: f32, h: f32, tail: f32) {
    let ease = ((z[1] - z[0]) * 0.18).min(2.4 * y.k);
    y.skin(
        at,
        OCT,
        &[
            [z[0], w * 0.8, h * 0.8],
            [z[0] + ease, w, h],
            [z[1] - ease, w, h],
            [z[1], w * tail, h * tail],
        ],
    );
    y.band(at, OCT, [z[0] + ease * 1.5, w, h], y.p.accent);
}

/// Gussets from the rim of a shield back to the hull behind it.
pub(super) fn gussets(y: &mut Kit, count: usize, rim: (f32, f32), foot: (f32, f32), thick: f32) {
    let step = std::f32::consts::TAU / count as f32;
    for spot in 0..count {
        let out = Vec2::from_angle((spot as f32 + 0.5) * step);
        let at = |(r, z): (f32, f32)| (out * r).extend(z);
        let tone = if spot % 2 == 0 { y.p.main } else { y.p.accent };
        y.plate(&[at(rim), at((foot.0, rim.1)), at(foot)], thick, tone);
    }
}

pub(super) fn dover(y: &mut Kit) {
    let p = y.p;
    // Chevron bow: two slabs that meet in an edge.
    let chevron = Form::Outline(&[
        (1.0, -0.7),
        (1.0, 0.7),
        (0.5, 1.0),
        (-0.5, 1.0),
        (-1.0, 0.7),
        (-1.0, -0.7),
        (-0.5, -1.0),
        (0.5, -1.0),
    ]);
    y.bare(
        O,
        chevron,
        &[
            [-16.2, 1.4, 2.4],
            [-15.4, 3.0, 3.0],
            [-13.4, 6.4, 3.0],
            [-12.6, 6.4, 3.0],
            [-12.0, 4.4, 2.4],
        ],
        p.second,
    );
    y.band(O, chevron, [-13.0, 6.3, 2.9], p.accent);
    for side in SIDES {
        y.beam(
            v(side * 2.4, 0.0, -8.0),
            v(side * 5.6, 0.0, -12.4),
            Vec2::new(0.9, 0.3),
            p.main,
        );
        // Sponson with its own little prow.
        y.skin(
            (side * 5.4, 0.0),
            Form::Box(0.35),
            &[
                [-5.4, 1.2, 0.9],
                [-3.6, 2.2, 1.7],
                [1.4, 2.2, 1.7],
                [3.0, 1.5, 1.2],
            ],
        );
        y.beam(
            v(side * 2.0, 0.0, -1.0),
            v(side * 4.0, 0.0, -1.0),
            Vec2::new(1.0, 1.7),
            p.second,
        );
    }
    drum(y, O, [-13.0, 4.4], 2.9, 2.6);
    y.visor(v(0.0, 2.7, -9.6), v(1.3, 0.28, 0.5));
    stern(y, O, [4.0, 13.2], 3.6, 3.2, 0.7);
    y.block(v(0.0, -2.0, -9.0), v(0.9, 0.9, 5.6), p.second);
    y.lamps(7.7, 0.9, -3.0);
    y.flag(3.55, 0.6, 8.0, 1.8);
    y.outfit(5.0);
}

pub(super) fn skagerrak(y: &mut Kit) {
    let p = y.p;
    shield(y, O, OCT, [-25.2, -22.0], 5.6, 5.6);
    gussets(y, 8, (5.0, -22.2), (3.3, -17.6), 0.3);
    drum(y, O, [-22.4, 1.0], 3.6, 3.6);
    // Collar of guns: twelve flats, one cannon on every third.
    y.bare(
        O,
        Form::Round(12),
        &[
            [1.6, 5.8, 5.8],
            [2.8, 6.8, 6.8],
            [7.2, 6.8, 6.8],
            [8.4, 5.8, 5.8],
        ],
        p.main,
    );
    y.band(O, Form::Round(12), [5.0, 6.6, 6.6], p.second);
    stern(y, O, [8.0, 21.6], 4.4, 4.4, 0.8);
    // Mast and array.
    y.skin(
        (0.0, 7.4),
        Form::Box(0.4),
        &[
            [-11.0, 0.5, 3.6],
            [-9.6, 1.0, 4.2],
            [-6.4, 1.0, 4.2],
            [-5.0, 0.5, 3.6],
        ],
    );
    let face = v(0.0, 14.0, -8.6);
    y.block(face, v(2.6, 2.4, 0.34), p.second);
    for column in -2..=2 {
        for row in -2..=2 {
            y.block(
                face + v(column as f32 * 0.98, row as f32 * 0.9, -0.4),
                v(0.4, 0.36, 0.1),
                scaled(p.main, 0.9),
            );
        }
    }
    for x in SIDES {
        y.pipe(
            v(x * 0.8, 10.8, -6.6),
            v(x * 1.9, 13.2, -8.2),
            0.16,
            p.metal,
        );
        y.beam(
            v(x * 3.4, 0.0, 5.0),
            v(x * 6.4, 0.0, 5.0),
            Vec2::new(0.6, 1.2),
            p.accent,
        );
    }
    y.visor(v(0.0, 3.7, -15.4), v(1.5, 0.3, 0.5));
    y.lamps(6.95, 0.0, 2.8);
    y.flag(3.5, 1.2, -4.0, 2.0);
    y.outfit(5.0);
}

pub(super) fn cook(y: &mut Kit) {
    let p = y.p;
    // Listening dome behind a cage of ribs.
    y.ball(v(0.0, 0.0, -34.0), 3.6, scaled(p.main, 1.1));
    y.hoop(O, [-34.6, -33.4], [3.3, 4.2], 24, p.second);
    for spot in 0..6 {
        let out = Vec2::from_angle(spot as f32 * FRAC_PI_3);
        y.pipe(
            (out * 4.0).extend(-34.0),
            (out * 0.4).extend(-38.2),
            0.14,
            p.accent,
        );
    }
    drum(y, O, [-34.0, -26.4], 4.0, 4.0);
    y.skin(
        O,
        OCT,
        &[[-27.0, 3.0, 3.0], [-25.0, 2.4, 2.4], [0.8, 2.4, 2.4]],
    );
    for z in [-21.0, -15.0, -9.0, -3.0] {
        y.band(O, OCT, [z, 2.4, 2.4], p.metal);
    }
    drum(y, O, [0.0, 16.0], 4.2, 5.4);
    y.visor(v(0.0, 5.5, 2.6), v(2.0, 0.34, 0.6));
    y.ports(v(4.2, 1.0, 8.0), Vec3::X, 7);
    y.ports(v(-4.2, 1.0, 8.0), Vec3::NEG_X, 7);
    stern(y, O, [15.6, 28.6], 5.4, 4.6, 0.86);
    // Tank cradles run the whole length of the tanks.
    for x in SIDES {
        for z in [-8.0, 6.0, 20.0] {
            y.hoop((x * 9.4, 0.0), [z - 0.5, z + 0.5], [3.6, 4.1], 24, p.second);
            y.beam(
                v(x * 2.0, 0.0, z),
                v(x * 6.0, 0.0, z),
                Vec2::new(0.7, 0.8),
                p.main,
            );
        }
    }
    y.block(v(0.0, -3.0, -13.4), v(3.4, 1.4, 2.6), p.second);
    y.block(v(0.0, 4.6, -20.0), v(0.9, 1.4, 9.0), p.second);
    y.lamps(13.4, 0.0, 6.0);
    y.flag(4.15, -1.6, 11.6, 2.4);
    y.outfit(8.0);
}

pub(super) fn malacca(y: &mut Kit) {
    let p = y.p;
    shield(y, O, OCT, [-41.0, -36.8], 8.0, 8.0);
    gussets(y, 8, (7.2, -37.0), (4.8, -30.0), 0.4);
    drum(y, O, [-37.0, -3.0], 5.2, 5.2);
    drum(y, O, [-3.4, 18.0], 5.6, 5.6);
    // Cross of gun arms, each a stubby wing with a square head.
    for (x, u) in CORNERS {
        let out = v(x, u, 0.0).normalize();
        y.beam(
            out * 5.0 + v(0.0, 0.0, 2.0),
            out * 10.4 + v(0.0, 0.0, 2.6),
            Vec2::new(1.3, 3.2),
            p.second,
        );
        y.skin(
            (x * 8.6, u * 8.6),
            Form::Box(0.3),
            &[
                [-2.6, 2.2, 2.2],
                [-0.8, 3.4, 3.4],
                [6.8, 3.4, 3.4],
                [8.6, 2.6, 2.6],
            ],
        );
        y.band(
            (x * 8.6, u * 8.6),
            Form::Box(0.3),
            [3.0, 3.4, 3.4],
            p.accent,
        );
        y.pipe(
            out * 7.4 + Vec3::Z * 8.0,
            out * 5.6 + Vec3::Z * 20.0,
            0.36,
            p.metal,
        );
    }
    stern(y, O, [17.4, 36.4], 7.4, 7.4, 0.78);
    y.visor(v(0.0, 5.3, -19.6), v(2.2, 0.4, 0.6));
    y.lamps(7.9, 0.0, -37.6);
    y.flag(5.45, -1.0, 13.6, 2.8);
    y.outfit(4.0);
}

pub(super) fn sunda(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        OCT,
        &[
            [-58.0, 4.6, 4.6],
            [-56.0, 6.4, 6.4],
            [-47.0, 6.4, 6.4],
            [-45.0, 8.0, 8.0],
        ],
    );
    let ring = Form::Round(16);
    for (z, half) in [(-40.0f32, 6.0f32), (24.0, 6.6)] {
        y.bare(
            O,
            ring,
            &[
                [z - half, 9.6, 9.6],
                [z - half * 0.6, 12.0, 12.0],
                [z + half * 0.6, 12.0, 12.0],
                [z + half, 9.6, 9.6],
            ],
            p.main,
        );
        y.band(O, ring, [z - half * 0.52, 11.9, 11.9], p.second);
        y.band(O, ring, [z + half * 0.52, 11.9, 11.9], p.second);
        for spot in 0..8 {
            let out = Vec2::from_angle((spot as f32 + 0.5) * FRAC_PI_4).extend(0.0);
            y.gear(out * 11.9 + Vec3::Z * z, out, Vec2::new(5.4, 2.6), 0.6, 7);
        }
    }
    drum(y, O, [-35.0, 18.0], 5.4, 5.4);
    for z in [-20.0, -9.0, 2.0] {
        for (x, u) in CORNERS {
            y.hoop(
                (x * 8.6, u * 4.4),
                [z - 0.6, z + 0.6],
                [3.0, 3.4],
                20,
                p.accent,
            );
        }
        y.block(v(0.0, 0.0, z), v(6.8, 1.0, 0.9), p.second);
    }
    stern(y, O, [30.0, 52.4], 8.4, 8.4, 0.82);
    y.visor(v(0.0, 9.6, -46.4), v(2.6, 0.5, 0.5));
    y.lamps(12.4, 1.8, -45.0);
    y.flag(8.3, 1.6, 40.0, 3.4);
    y.outfit(4.0);
}

pub(super) fn tasman(y: &mut Kit) {
    let p = y.p;
    shield(y, O, OCT, [-65.2, -58.8], 13.0, 10.0);
    for x in SIDES {
        y.beam(
            v(x * 8.6, 0.0, -48.0),
            v(x * 12.0, 0.0, -59.4),
            Vec2::new(2.4, 0.7),
            p.accent,
        );
    }
    drum(y, O, [-59.0, -1.0], 10.0, 7.0);
    drum(y, O, [-1.4, 49.0], 13.0, 8.4);
    // Gun decks, each smaller than the one it stands on.
    let step = Form::Box(0.28);
    for up in SIDES {
        y.skin(
            (0.0, up * 11.0),
            step,
            &[
                [1.0, 6.4, 2.6],
                [3.6, 8.0, 3.4],
                [32.0, 8.0, 3.4],
                [35.0, 6.0, 2.4],
            ],
        );
        y.skin(
            (0.0, up * 16.6),
            step,
            &[
                [7.0, 3.2, 2.0],
                [9.0, 4.4, 2.8],
                [23.0, 4.4, 2.8],
                [25.0, 3.2, 2.0],
            ],
        );
        y.band((0.0, up * 11.0), step, [18.0, 8.0, 3.4], p.accent);
        for x in SIDES {
            y.plate(
                &[
                    v(x * 7.6, up * 8.6, 10.0),
                    v(x * 12.4, up * 5.4, 10.0),
                    v(x * 7.6, up * 8.6, 27.0),
                ],
                0.5,
                p.second,
            );
        }
    }
    y.visor(v(0.0, 17.0, 6.8), v(3.0, 0.7, 0.5));
    for x in SIDES {
        y.skin(
            (x * 7.4, 0.0),
            OCT,
            &[[46.0, 5.0, 5.0], [48.6, 6.4, 6.4], [54.0, 5.6, 5.6]],
        );
    }
    y.lamps(13.2, 2.0, 2.0);
    y.flag(9.9, -2.0, -22.0, 4.0);
    y.outfit(4.0);
}

pub(super) fn bass(y: &mut Kit) {
    let p = y.p;
    drum(y, O, [-10.0, 6.0], 3.0, 3.0);
    stern(y, O, [5.6, 16.0], 3.8, 3.8, 0.76);
    // The gun rides in a cradle on the cabin's back, breech over the engine.
    y.skin(
        (0.0, 4.4),
        Form::Box(0.3),
        &[
            [-9.6, 0.9, 0.9],
            [-7.6, 1.4, 1.4],
            [6.6, 1.5, 1.5],
            [8.6, 1.1, 1.0],
        ],
    );
    for z in [-7.0, -2.0, 3.0] {
        for x in SIDES {
            y.plate(
                &[
                    v(x * 1.3, 5.6, z),
                    v(x * 2.9, 1.6, z - 0.9),
                    v(x * 2.9, 1.6, z + 0.9),
                ],
                0.3,
                p.accent,
            );
        }
        y.band((0.0, 4.4), Form::Box(0.3), [z, 1.5, 1.5], p.dark);
    }
    y.visor(v(0.0, 0.8, -9.9), v(1.7, 0.4, 0.2));
    y.ports(v(3.0, 0.6, -4.0), Vec3::X, 5);
    y.ports(v(-3.0, 0.6, -4.0), Vec3::NEG_X, 5);
    y.block(v(0.0, -2.4, -7.8), v(1.2, 0.8, 2.6), p.second);
    y.lamps(3.2, 1.6, -8.8);
    y.flag(3.75, 0.8, 10.4, 1.9);
    y.outfit(13.0);
}

pub(super) fn torres(y: &mut Kit) {
    let p = y.p;
    // One slab, bevelled like a chisel, with a gun along each edge.
    let slab = Form::Box(0.34);
    y.skin(
        O,
        slab,
        &[
            [-27.0, 2.0, 5.0],
            [-24.6, 3.4, 6.6],
            [-9.0, 3.4, 6.6],
            [7.0, 3.4, 6.6],
            [9.4, 3.0, 5.0],
        ],
    );
    for z in [-22.0, -14.0, 0.0] {
        y.band(O, slab, [z, 3.4, 6.6], p.second);
    }
    for x in SIDES {
        y.block(v(x * 3.5, 0.0, -10.0), v(0.3, 1.5, 12.0), p.second);
        y.ports(v(x * 3.8, 0.0, -11.0), Vec3::X * x, 11);
        y.beam(
            v(x * 3.2, 0.0, 1.0),
            v(x * 5.0, 0.0, 1.0),
            Vec2::new(0.6, 3.4),
            p.accent,
        );
    }
    for up in SIDES {
        y.block(v(0.0, up * 6.4, -6.0), v(1.6, 0.7, 7.0), p.second);
    }
    stern(y, O, [8.6, 23.4], 5.0, 5.0, 0.78);
    y.visor(v(0.0, 1.6, -26.8), v(1.4, 0.4, 0.3));
    y.lamps(3.7, 5.0, -23.4);
    y.flag(4.9, 1.0, 14.8, 2.2);
    y.outfit(5.0);
}

pub(super) fn drake(y: &mut Kit) {
    let p = y.p;
    y.bare(
        O,
        Form::Round(12),
        &[[-49.0, 2.0, 2.0], [-47.0, 2.6, 2.6], [1.0, 2.6, 2.6]],
        scaled(p.metal, 1.1),
    );
    // Field rings on six spokes, with capacitor boxes between them.
    for z in [-42.0f32, -29.0, -16.0] {
        y.hoop(O, [z - 1.3, z + 1.3], [4.8, 6.4], 30, p.main);
        y.band(O, Form::Round(24), [z, 6.3, 6.3], p.accent);
        for spot in 0..6 {
            let out = Vec2::from_angle(spot as f32 * FRAC_PI_3).extend(0.0);
            y.beam(
                out * 2.4 + Vec3::Z * z,
                out * 5.2 + Vec3::Z * z,
                Vec2::new(0.4, 0.8),
                p.second,
            );
            if spot % 2 == 0 {
                y.block(
                    out * 3.2 + Vec3::Z * (z + 6.4),
                    Vec3::new(0.8, 0.8, 3.4),
                    p.second,
                );
            }
        }
    }
    for angle in [0.5f32, 2.6, 4.7] {
        let at = (Vec2::from_angle(angle) * 4.9).extend(0.0);
        y.pipe(at + Vec3::Z * -41.0, at + Vec3::Z * 0.0, 0.34, p.metal);
    }
    drum(y, O, [-2.4, 20.0], 7.4, 6.6);
    y.skin(
        (0.0, 6.4),
        Form::Box(0.4),
        &[
            [-0.6, 2.2, 1.0],
            [1.6, 3.6, 1.9],
            [10.0, 3.6, 1.9],
            [13.0, 2.2, 0.9],
        ],
    );
    y.visor(v(0.0, 7.2, 0.6), v(2.4, 0.5, 0.4));
    stern(y, O, [19.4, 36.8], 8.0, 8.0, 0.8);
    y.lamps(6.7, 0.0, -16.0);
    y.flag(7.3, -2.2, 9.0, 3.0);
    y.outfit(6.0);
}

pub(super) fn marmara(y: &mut Kit) {
    let p = y.p;
    shield(y, O, OCT, [-52.6, -47.4], 10.0, 9.0);
    gussets(y, 8, (8.6, -47.8), (6.4, -39.0), 0.5);
    drum(y, O, [-48.0, 4.0], 7.4, 6.0);
    // Raised gun deck, stepped like a stair.
    let deck = Form::Box(0.3);
    y.skin(
        (0.0, 8.0),
        deck,
        &[
            [-27.0, 3.4, 1.6],
            [-24.0, 5.0, 3.4],
            [-3.0, 5.0, 3.4],
            [0.0, 4.0, 2.4],
        ],
    );
    y.band((0.0, 8.0), deck, [-21.0, 5.0, 3.4], p.accent);
    drum(y, O, [3.2, 40.8], 9.4, 7.4);
    y.skin(
        (0.0, 9.6),
        deck,
        &[
            [6.6, 3.0, 2.8],
            [8.6, 4.4, 3.6],
            [19.0, 4.4, 3.6],
            [22.0, 2.6, 1.8],
        ],
    );
    y.visor(v(0.0, 11.4, 7.6), v(3.0, 0.6, 0.6));
    for x in SIDES {
        y.ports(v(x * 7.4, 1.6, -18.0), Vec3::X * x, 12);
        y.plate(
            &[
                v(x * 9.0, 0.6, 4.0),
                v(x * 12.0, 0.6, 7.0),
                v(x * 12.0, 0.6, 30.0),
                v(x * 9.0, 0.6, 33.0),
            ],
            0.6,
            p.second,
        );
    }
    stern(y, O, [38.0, 45.0], 8.0, 7.6, 0.8);
    y.lamps(9.6, 0.0, -48.4);
    y.flag(4.9, 8.4, -13.0, 2.8);
    y.outfit(4.0);
}

pub(super) fn caspian(y: &mut Kit) {
    let p = y.p;
    // Gun first: a tube wide enough to walk through, cased in rings.
    let tube = Form::Round(14);
    y.bare(
        (0.0, -6.0),
        tube,
        &[
            [-68.0, 3.4, 3.4],
            [-65.0, 4.4, 4.4],
            [30.0, 4.4, 4.4],
            [33.0, 3.2, 3.2],
        ],
        p.main,
    );
    for ring in 0..9 {
        let z = -62.0 + ring as f32 * 10.6;
        y.band(
            (0.0, -6.0),
            tube,
            [z, 4.5, 4.5],
            if ring % 3 == 0 { p.accent } else { p.dark },
        );
    }
    drum(y, (0.0, 3.6), [-44.0, -4.0], 7.0, 5.0);
    y.visor(v(0.0, 6.2, -43.0), v(3.4, 0.7, 0.6));
    for x in SIDES {
        y.plate(
            &[
                v(x * 6.6, 1.0, -38.0),
                v(x * 4.2, -5.0, -38.0),
                v(x * 4.2, -5.0, -12.0),
                v(x * 6.6, 1.0, -12.0),
            ],
            0.6,
            p.second,
        );
    }
    drum(y, O, [10.0, 38.0], 10.4, 11.0);
    stern(y, O, [37.0, 54.8], 9.0, 9.0, 0.84);
    // Propellant drums on a rack along the back.
    for z in [-20.0f32, 2.0] {
        for reach in [-5.0f32, 5.0] {
            y.beam(
                v(-10.6, 13.4, z + reach),
                v(10.6, 13.4, z + reach),
                Vec2::new(0.6, 0.6),
                p.second,
            );
            for x in SIDES {
                y.beam(
                    v(x * 3.0, 8.0, z + reach),
                    v(x * 3.0, 13.0, z + reach),
                    Vec2::new(0.5, 0.5),
                    p.accent,
                );
            }
        }
    }
    y.lamps(7.3, 5.4, -36.0);
    y.flag(10.3, 1.0, 24.0, 4.0);
    y.outfit(6.0);
}

pub(super) fn austral(y: &mut Kit) {
    let p = y.p;
    // Wide flat stem, more anvil than arrow.
    let anvil = Form::Box(0.4);
    shield(y, O, anvil, [-92.0, -84.0], 16.0, 9.0);
    for x in SIDES {
        y.plate(
            &[
                v(x * 15.0, 0.0, -84.6),
                v(x * 12.0, 0.0, -84.6),
                v(x * 12.4, 0.0, -68.0),
            ],
            1.4,
            p.accent,
        );
    }
    let deck = Form::Box(0.32);
    y.skin(
        O,
        deck,
        &[
            [-85.0, 10.0, 6.0],
            [-81.0, 13.0, 7.0],
            [-42.0, 13.0, 7.0],
            [-41.0, 13.0, 7.0],
            [40.0, 13.0, 7.0],
            [44.0, 12.0, 6.6],
        ],
    );
    for z in [-72.0, -42.0, -6.0, 28.0] {
        y.band(O, deck, [z, 13.0, 7.0], p.second);
    }
    drum(y, O, [42.0, 82.0], 18.0, 10.0);
    // Citadel.
    y.skin(
        (0.0, 13.6),
        anvil,
        &[
            [45.0, 4.0, 3.4],
            [47.6, 6.0, 4.6],
            [63.0, 6.0, 4.6],
            [67.0, 3.6, 2.6],
        ],
    );
    y.visor(v(0.0, 15.6, 45.8), v(4.0, 0.9, 0.7));
    y.ports(v(6.0, 13.0, 54.0), Vec3::X, 9);
    y.ports(v(-6.0, 13.0, 54.0), Vec3::NEG_X, 9);
    for x in SIDES {
        y.block(v(x * 13.4, 0.0, -44.0), v(0.7, 2.6, 26.0), p.second);
        y.ports(v(x * 14.2, 0.0, -44.0), Vec3::X * x, 22);
        y.skin(
            (x * 9.6, 0.0),
            OCT,
            &[[78.0, 6.4, 6.4], [81.0, 8.0, 8.0], [85.0, 7.0, 7.0]],
        );
    }
    y.lamps(16.2, 0.0, -86.0);
    y.flag(17.8, 1.6, 62.0, 6.0);
    y.outfit(4.0);
}

pub(super) fn palk(y: &mut Kit) {
    let p = y.p;
    drum(y, O, [-17.2, 2.0], 2.7, 2.4);
    y.visor(v(0.0, 1.4, -17.3), v(1.4, 0.4, 0.2));
    stern(y, O, [1.4, 14.4], 3.6, 3.4, 0.78);
    // Slanted boxes: the lids lean outwards so the flame clears the cabin.
    for x in SIDES {
        let at = (x * 4.8, 2.2);
        let lid = Form::Box(0.18);
        y.skin(
            at,
            lid,
            &[
                [-5.6, 1.8, 1.6],
                [-5.2, 1.9, 1.7],
                [2.6, 1.9, 1.7],
                [3.6, 1.4, 1.2],
            ],
        );
        y.band(at, lid, [-4.8, 1.9, 1.7], p.accent);
        y.band(at, lid, [0.0, 1.9, 1.7], p.second);
        y.plate(
            &[
                v(x * 2.4, 1.6, -4.0),
                v(x * 4.0, 2.6, -4.0),
                v(x * 4.0, 2.6, 2.0),
                v(x * 2.4, 1.6, 2.0),
            ],
            0.5,
            p.second,
        );
        y.pipe(v(x * 4.8, 0.6, 2.0), v(x * 3.0, -1.0, 5.0), 0.3, p.metal);
    }
    y.block(v(0.0, -2.2, -12.6), v(0.8, 0.8, 4.6), p.second);
    y.lamps(6.85, 2.2, -4.4);
    y.flag(3.55, 0.6, 7.6, 1.8);
    y.outfit(5.0);
}

pub(super) fn corinth(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        OCT,
        &[[-28.0, 1.8, 1.8], [-26.0, 3.4, 3.4], [-14.0, 3.4, 3.4]],
    );
    y.visor(v(0.0, 2.6, -26.6), v(1.5, 0.4, 0.5));
    // The cylinder: fluted like a revolver, with the six chambers in its face.
    let mut stations = Vec::new();
    for spot in 0..12 {
        let turn = (spot as f32 + 0.5) * FRAC_PI_6;
        stations.push(Vec2::from_angle(turn) * if spot % 2 == 0 { 7.4 } else { 6.5 });
    }
    y.drum(
        O,
        &[
            (-14.0, 0.0),
            (-14.0, 6.6),
            (-13.0, 7.0),
            (-1.4, 7.0),
            (0.0, 6.2),
            (0.0, 0.0),
        ],
        |s| {
            if s == 1 { p.accent } else { p.main }
        },
    );
    for (spot, at) in stations.iter().enumerate() {
        let tone = if spot % 2 == 0 { p.second } else { p.dark };
        y.pipe(at.extend(-12.6), at.extend(-1.4), 0.55, tone);
    }
    for z in [-11.6, -7.0, -2.6] {
        y.band(O, Form::Round(20), [z, 7.1, 7.1], p.metal);
    }
    drum(y, O, [-0.6, 14.6], 4.4, 4.4);
    stern(y, O, [13.6, 22.6], 5.2, 5.2, 0.78);
    y.lamps(3.7, 0.0, -25.0);
    y.flag(4.3, 1.0, 7.0, 2.2);
    y.outfit(2.4);
}

pub(super) fn bahama(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        OCT,
        &[
            [-46.0, 4.6, 3.6],
            [-44.0, 7.0, 5.4],
            [-38.6, 7.0, 5.4],
            [-37.0, 9.0, 4.4],
        ],
    );
    // Barge hull with a coaming around the cells.
    let barge = Form::Box(0.36);
    y.skin(
        O,
        barge,
        &[
            [-38.0, 9.4, 4.0],
            [-36.0, 10.4, 4.6],
            [-6.0, 10.4, 4.6],
            [16.0, 10.4, 4.6],
            [18.6, 8.6, 4.4],
        ],
    );
    for z in [-26.0f32, -18.0, -10.0] {
        for x in [-6.0f32, -2.0, 2.0, 6.0] {
            y.block(v(x, 4.8, z), v(1.7, 0.5, 3.2), scaled(p.main, 0.92));
        }
        y.block(v(0.0, 4.9, z + 4.0), v(8.4, 0.5, 0.4), p.accent);
    }
    for x in SIDES {
        y.block(v(x * 8.6, 4.9, -18.0), v(0.4, 0.7, 13.0), p.second);
        y.ports(v(x * 10.4, 0.4, -14.0), Vec3::X * x, 14);
    }
    y.skin(
        (0.0, 6.2),
        Form::Box(0.3),
        &[
            [6.0, 3.6, 1.8],
            [8.0, 5.0, 2.4],
            [16.0, 5.0, 2.4],
            [18.4, 3.4, 1.6],
        ],
    );
    y.visor(v(0.0, 7.2, 6.8), v(3.4, 0.5, 0.5));
    stern(y, O, [17.6, 38.0], 8.4, 6.6, 0.84);
    y.lamps(10.7, 0.0, -34.0);
    y.flag(8.3, 0.8, 27.0, 3.0);
    y.outfit(3.0);
}

pub(super) fn andaman(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        OCT,
        &[
            [-55.0, 3.4, 3.4],
            [-52.0, 6.0, 6.0],
            [-39.0, 6.0, 6.0],
            [-36.6, 4.8, 4.8],
            [23.0, 4.8, 4.8],
        ],
    );
    y.visor(v(0.0, 5.0, -52.4), v(2.8, 0.7, 0.6));
    y.ports(v(6.0, 0.6, -45.0), Vec3::X, 8);
    y.ports(v(-6.0, 0.6, -45.0), Vec3::NEG_X, 8);
    let quiver = Form::Box(0.24);
    for (x, u) in CORNERS {
        let at = (x * 9.6, u * 9.6);
        y.skin(
            at,
            quiver,
            &[
                [-29.0, 4.0, 4.0],
                [-28.0, 4.4, 4.4],
                [10.0, 4.4, 4.4],
                [13.0, 3.0, 3.0],
            ],
        );
        y.band(at, quiver, [-26.0, 4.4, 4.4], p.accent);
        y.band(at, quiver, [-8.0, 4.4, 4.4], p.second);
        y.band(at, quiver, [7.0, 4.4, 4.4], p.second);
        let out = v(x, u, 0.0).normalize();
        for z in [-20.0f32, -4.0, 9.0] {
            y.beam(
                out * 5.0 + Vec3::Z * z,
                out * 9.4 + Vec3::Z * z,
                Vec2::new(1.0, 1.5),
                p.second,
            );
        }
    }
    stern(y, O, [22.0, 46.0], 8.6, 8.6, 0.84);
    y.lamps(14.3, 11.0, -24.0);
    y.flag(8.5, 1.4, 33.0, 3.4);
    y.outfit(3.0);
}

pub(super) fn coral(y: &mut Kit) {
    let p = y.p;
    for x in SIDES {
        let at = (x * 18.0, 0.0);
        // Pods as tall as houses, sharpened fore and aft.
        let pod = Form::Box(0.3);
        y.skin(
            at,
            pod,
            &[
                [-54.0, 2.4, 4.6],
                [-48.0, 6.4, 9.0],
                [-34.0, 6.4, 9.0],
                [36.0, 6.4, 9.0],
                [39.0, 5.6, 7.0],
            ],
        );
        for z in [-40.0, -8.0, 24.0] {
            y.band(at, pod, [z, 6.4, 9.0], p.second);
        }
        for z in [-28.0f32, -16.0] {
            for u in [5.4f32, 0.0, -5.4] {
                y.block(v(x * 24.4, u, z), v(0.4, 2.3, 4.6), scaled(p.main, 0.86));
            }
        }
        stern(y, at, [38.0, 58.0], 6.0, 7.4, 0.8);
        y.ports(v(x * 24.4, 3.0, 24.0), Vec3::X * x, 9);
    }
    // Beams: the forward one carries the bridge, the after one the workshops.
    let beam = Form::Outline(&[
        (1.0, -0.7),
        (1.0, 0.7),
        (0.6, 1.0),
        (-0.6, 1.0),
        (-1.0, 0.7),
        (-1.0, -0.7),
        (-0.6, -1.0),
        (0.6, -1.0),
    ]);
    y.skin(
        O,
        beam,
        &[
            [-26.0, 12.4, 2.4],
            [-23.0, 12.4, 4.0],
            [-9.0, 12.4, 4.0],
            [-7.0, 12.4, 2.8],
        ],
    );
    y.skin(
        O,
        beam,
        &[
            [21.0, 12.4, 3.0],
            [23.0, 12.4, 5.0],
            [37.0, 12.4, 5.0],
            [39.0, 12.4, 3.4],
        ],
    );
    y.visor(v(0.0, 1.4, -26.2), v(5.0, 0.7, 0.4));
    for z in [2.0f32, 12.0] {
        y.girder(v(-12.0, 0.0, z), v(12.0, 0.0, z), 1.3, p.accent);
    }
    y.lamps(24.7, 7.0, -44.0);
    y.flag(24.35, -4.0, 8.0, 5.0);
    y.outfit(3.0);
}

pub(super) fn sargasso(y: &mut Kit) {
    let p = y.p;
    // The honeycomb: a deep frame of cells instead of a shield.
    let face = Form::Box(0.16);
    y.skin(
        O,
        face,
        &[
            [-79.0, 16.0, 12.0],
            [-76.0, 16.0, 12.0],
            [-46.0, 16.0, 12.0],
            [-34.0, 16.0, 12.0],
            [-31.0, 11.0, 8.4],
        ],
    );
    for x in [-10.5f32, -3.5, 3.5, 10.5] {
        for u in [6.6f32, 0.0, -6.6] {
            for side in SIDES {
                y.block(v(x + side * 3.2, u, -79.8), v(0.36, 3.3, 1.0), p.second);
                y.block(v(x, u + side * 3.0, -79.8), v(3.5, 0.36, 1.0), p.second);
            }
        }
    }
    y.band(O, face, [-75.0, 16.0, 12.0], p.accent);
    y.band(O, face, [-40.0, 16.0, 12.0], p.second);
    drum(y, O, [-33.0, 30.0], 9.0, 7.0);
    y.visor(v(0.0, 7.0, -29.0), v(4.0, 0.7, 0.9));
    for x in SIDES {
        let slab = Form::Box(0.3);
        y.skin(
            (x * 14.0, 0.0),
            slab,
            &[
                [-14.0, 1.8, 5.0],
                [-10.0, 4.0, 8.0],
                [36.0, 4.0, 8.0],
                [40.0, 2.4, 6.0],
            ],
        );
        y.band((x * 14.0, 0.0), slab, [14.0, 4.0, 8.0], p.accent);
        for z in [-4.0f32, 14.0, 30.0] {
            y.beam(
                v(x * 8.4, 0.0, z),
                v(x * 10.6, 0.0, z),
                Vec2::new(3.4, 2.2),
                p.second,
            );
        }
        y.skin(
            (x * 8.0, 0.0),
            OCT,
            &[[60.0, 6.0, 6.0], [62.0, 7.0, 7.0], [67.0, 6.2, 6.2]],
        );
    }
    drum(y, O, [28.0, 64.0], 12.0, 10.0);
    y.lamps(16.4, 9.0, -74.0);
    y.flag(16.0, 0.0, -50.0, 6.0);
    y.outfit(4.0);
}

pub(super) fn pacific(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        OCT,
        &[
            [-102.0, 6.0, 6.0],
            [-99.0, 10.0, 10.0],
            [-88.0, 10.0, 10.0],
            [-85.0, 7.0, 7.0],
            [-76.0, 7.0, 7.0],
        ],
    );
    y.visor(v(0.0, 7.4, -99.6), v(4.4, 1.0, 0.8));
    y.ports(v(10.0, 1.0, -93.0), Vec3::X, 8);
    y.ports(v(-10.0, 1.0, -93.0), Vec3::NEG_X, 8);
    let block = Form::Box(0.22);
    for z in [-62.0f32, -18.0, 26.0] {
        y.skin(
            O,
            block,
            &[
                [z - 15.0, 14.0, 9.6],
                [z - 12.6, 17.0, 12.0],
                [z + 12.6, 17.0, 12.0],
                [z + 15.0, 14.0, 9.6],
            ],
        );
        y.band(O, block, [z - 11.0, 17.0, 12.0], p.accent);
        y.band(O, block, [z + 11.0, 17.0, 12.0], p.second);
        for up in SIDES {
            for x in SIDES {
                for shift in [-7.0f32, 7.0] {
                    y.block(
                        v(x * 9.6, up * 12.2, z + shift),
                        v(3.0, 0.5, 3.0),
                        scaled(p.main, 0.86),
                    );
                }
            }
        }
    }
    for z in [-40.0f32, 4.0] {
        y.skin(O, OCT, &[[z - 7.6, 6.0, 6.0], [z + 7.6, 6.0, 6.0]]);
        for (x, u) in CORNERS {
            y.girder(
                v(x * 11.0, u * 8.0, z - 8.0),
                v(x * 11.0, u * 8.0, z + 8.0),
                1.0,
                p.metal,
            );
        }
    }
    drum(y, O, [40.0, 92.0], 15.0, 13.0);
    y.band(O, OCT, [66.0, 15.0, 13.0], p.second);
    y.lamps(17.3, 6.0, -70.0);
    y.flag(14.8, 0.0, 66.0, 6.4);
    y.outfit(4.0);
}

pub(super) fn baltic(y: &mut Kit) {
    let p = y.p;
    shield(y, O, OCT, [-33.2, -28.8], 9.0, 7.6);
    gussets(y, 6, (7.2, -29.0), (5.0, -23.0), 0.4);
    drum(y, O, [-29.0, 1.0], 5.6, 5.0);
    let house = Form::Box(0.34);
    for x in SIDES {
        let at = (x * 7.6, 0.0);
        y.skin(
            at,
            house,
            &[
                [-19.4, 1.4, 2.0],
                [-17.0, 2.6, 3.2],
                [-4.0, 2.6, 3.2],
                [-2.0, 1.6, 2.2],
            ],
        );
        y.band(at, house, [-10.4, 2.6, 3.2], p.accent);
        y.block(v(x * 6.0, 0.0, -10.0), v(0.9, 2.4, 6.4), p.second);
    }
    drum(y, O, [0.4, 9.6], 6.0, 5.4);
    stern(y, O, [9.0, 27.8], 6.6, 6.0, 0.8);
    y.block(v(0.0, 4.2, -22.0), v(1.4, 1.1, 7.0), p.second);
    y.visor(v(0.0, 5.2, -13.0), v(2.2, 0.4, 0.7));
    y.lamps(9.0, 0.0, -29.6);
    y.flag(6.5, 1.4, 16.0, 2.6);
    y.outfit(6.0);
}

pub(super) fn aegean(y: &mut Kit) {
    let p = y.p;
    shield(y, O, OCT, [-38.2, -33.8], 7.6, 7.0);
    y.skin(
        O,
        OCT,
        &[
            [-34.6, 4.6, 4.0],
            [-32.0, 5.6, 4.8],
            [-6.0, 5.6, 4.8],
            [4.0, 5.6, 4.8],
            [7.0, 7.0, 6.0],
        ],
    );
    for z in [-28.0, -8.0, 2.0] {
        y.band(O, OCT, [z, 5.6, 4.8], p.metal);
    }
    drum(y, O, [6.0, 28.0], 8.0, 6.4);
    // Bridge tower: leaning forward, windows on three floors.
    let tower = Form::Box(0.36);
    y.skin(
        (0.0, 10.4),
        tower,
        &[
            [6.4, 2.0, 3.2],
            [8.0, 3.0, 4.2],
            [13.6, 3.0, 4.2],
            [15.6, 2.0, 3.0],
        ],
    );
    y.plate(
        &[v(0.0, 6.0, 0.0), v(0.0, 13.0, 7.2), v(0.0, 6.0, 7.2)],
        1.6,
        p.second,
    );
    y.visor(v(0.0, 12.8, 6.8), v(2.2, 0.5, 0.4));
    for u in [8.6f32, 10.4] {
        y.ports(v(3.0, u, 10.8), Vec3::X, 4);
        y.ports(v(-3.0, u, 10.8), Vec3::NEG_X, 4);
    }
    stern(y, O, [27.0, 36.6], 6.0, 6.0, 0.84);
    y.block(v(0.0, -5.2, 0.0), v(2.4, 0.8, 9.0), p.second);
    y.lamps(7.6, 0.0, -35.0);
    y.flag(7.9, 0.4, 17.0, 3.0);
    y.outfit(3.0);
}

pub(super) fn ionian(y: &mut Kit) {
    let p = y.p;
    shield(y, O, Form::Box(0.42), [-48.4, -43.6], 9.0, 7.0);
    for x in SIDES {
        y.plate(
            &[
                v(x * 8.6, 0.0, -44.0),
                v(x * 6.0, 0.0, -44.0),
                v(x * 6.2, 0.0, -31.0),
            ],
            0.9,
            p.accent,
        );
    }
    // Narrow hull that flares into the engine deck without a step.
    y.skin(
        O,
        OCT,
        &[
            [-44.0, 5.2, 4.4],
            [-41.0, 6.4, 5.4],
            [-14.0, 6.4, 5.4],
            [2.0, 6.4, 5.4],
            [6.0, 8.6, 6.0],
            [34.0, 8.6, 6.0],
            [36.6, 7.4, 5.0],
        ],
    );
    for z in [-38.0, -16.0, 0.0, 20.0] {
        y.band(
            O,
            OCT,
            [
                z,
                if z > 4.0 { 8.6 } else { 6.4 },
                if z > 4.0 { 6.0 } else { 5.4 },
            ],
            p.metal,
        );
    }
    for x in SIDES {
        stern(y, (x * 6.8, 0.0), [33.0, 47.0], 4.6, 4.8, 0.8);
        y.plate(
            &[
                v(x * 8.4, 2.0, 6.0),
                v(x * 11.8, 2.8, 12.0),
                v(x * 11.8, 2.8, 24.0),
                v(x * 8.4, 2.0, 30.0),
            ],
            0.4,
            p.second,
        );
        y.ports(v(x * 6.4, 1.0, -20.0), Vec3::X * x, 12);
    }
    y.skin(
        (0.0, 6.2),
        Form::Box(0.4),
        &[
            [-18.0, 1.4, 1.0],
            [-15.6, 3.0, 2.0],
            [-6.0, 3.0, 2.0],
            [-2.0, 1.6, 0.8],
        ],
    );
    y.visor(v(0.0, 7.2, -16.2), v(2.0, 0.45, 0.5));
    y.lamps(9.1, 0.0, -45.0);
    y.flag(8.5, -1.2, 12.0, 3.0);
    y.outfit(3.0);
}

pub(super) fn caribbean(y: &mut Kit) {
    let p = y.p;
    shield(y, O, OCT, [-71.4, -64.8], 15.0, 12.0);
    gussets(y, 8, (12.0, -65.0), (8.4, -54.0), 0.7);
    drum(y, O, [-65.0, 9.0], 9.6, 8.0);
    // Armour belt, in five strakes on short arms.
    for x in SIDES {
        for strake in 0..5 {
            let z = -41.4 + strake as f32 * 13.7;
            let tone = if strake % 2 == 0 { p.main } else { p.second };
            y.block(v(x * 14.6, 0.0, z), v(1.6, 8.2, 6.5), tone);
            y.block(v(x * 16.0, 0.0, z), v(0.4, 5.0, 5.2), scaled(tone, 0.86));
            for u in [4.6f32, -4.6] {
                y.beam(
                    v(x * 9.0, u * 0.8, z),
                    v(x * 13.4, u, z),
                    Vec2::new(0.6, 1.2),
                    p.metal,
                );
            }
        }
    }
    drum(y, O, [7.6, 60.0], 13.0, 10.0);
    y.visor(v(0.0, 8.6, -28.0), v(3.4, 0.8, 1.0));
    y.skin(
        (0.0, 9.0),
        Form::Box(0.4),
        &[
            [-26.0, 2.0, 1.4],
            [-23.0, 4.0, 2.8],
            [-13.0, 4.0, 2.8],
            [-9.0, 2.0, 1.2],
        ],
    );
    for x in SIDES {
        y.skin(
            (x * 7.0, 0.0),
            OCT,
            &[[56.0, 5.4, 5.4], [58.0, 6.4, 6.4], [62.0, 5.6, 5.6]],
        );
    }
    y.lamps(16.6, 6.0, -46.0);
    y.flag(12.9, 2.0, 34.0, 4.6);
    y.outfit(4.0);
}

pub(super) fn arctic(y: &mut Kit) {
    let p = y.p;
    // Icebreaker stem: a vertical edge that widens into the hull.
    let stem = Form::Outline(&[
        (1.0, -0.72),
        (1.0, 0.72),
        (0.0, 1.0),
        (-1.0, 0.72),
        (-1.0, -0.72),
        (0.0, -1.0),
    ]);
    y.bare(
        O,
        stem,
        &[
            [-92.0, 0.7, 10.0],
            [-90.0, 1.4, 12.0],
            [-78.0, 4.4, 12.0],
            [-66.0, 7.6, 12.0],
            [-60.0, 9.6, 11.0],
        ],
        p.second,
    );
    for u in [7.0f32, 0.0, -7.0] {
        for x in SIDES {
            y.plate(
                &[
                    v(x * 2.0, u + 1.7, -88.6),
                    v(x * 4.9, u + 1.7, -77.6),
                    v(x * 8.3, u + 1.7, -65.0),
                    v(x * 8.3, u - 1.7, -65.0),
                    v(x * 4.9, u - 1.7, -77.6),
                    v(x * 2.0, u - 1.7, -88.6),
                ],
                1.3,
                p.main,
            );
        }
    }
    y.skin(
        O,
        OCT,
        &[
            [-65.0, 9.0, 8.0],
            [-61.0, 12.0, 10.0],
            [-30.0, 12.0, 10.0],
            [2.0, 12.0, 10.0],
            [6.0, 14.0, 10.4],
        ],
    );
    for z in [-56.0, -31.0, -2.0] {
        y.band(O, OCT, [z, 12.0, 10.0], p.metal);
    }
    drum(y, O, [4.0, 64.0], 17.0, 11.0);
    y.skin(
        (0.0, 14.6),
        Form::Box(0.34),
        &[
            [16.0, 3.6, 2.8],
            [19.0, 6.0, 4.4],
            [38.0, 6.0, 4.4],
            [43.0, 3.6, 2.2],
        ],
    );
    y.visor(v(0.0, 16.4, 17.2), v(4.0, 0.9, 0.7));
    y.ports(v(6.0, 14.0, 28.0), Vec3::X, 11);
    y.ports(v(-6.0, 14.0, 28.0), Vec3::NEG_X, 11);
    y.plate(
        &[v(0.0, 10.4, 1.0), v(0.0, 16.0, 17.0), v(0.0, 10.4, 17.0)],
        2.4,
        p.accent,
    );
    y.lamps(12.4, 3.0, -58.0);
    y.flag(16.8, 2.0, 30.0, 5.4);
    y.outfit(4.0);
}

pub(super) fn kiel(y: &mut Kit) {
    let p = y.p;
    // Wedge in three plates, thick enough to ram a rock.
    let wedge = Form::Box(0.3);
    y.bare(
        O,
        wedge,
        &[
            [-17.4, 2.6, 1.8],
            [-14.6, 5.8, 4.4],
            [-13.0, 6.6, 5.0],
            [-10.6, 6.6, 5.0],
            [-9.0, 5.2, 4.0],
        ],
        p.second,
    );
    // Ribs that keep a hit on one plate from cracking the next.
    for (z, w, h) in [(-16.2f32, 4.1f32, 3.0f32), (-14.6, 5.8, 4.4)] {
        y.band(O, wedge, [z, w, h], p.main);
    }
    y.block(v(0.0, 0.0, -17.0), v(1.6, 1.1, 0.9), p.main);
    y.band(O, wedge, [-11.6, 6.5, 4.9], p.accent);
    drum(y, O, [-9.4, 9.0], 3.6, 3.2);
    stern(y, O, [8.0, 16.4], 4.4, 4.0, 0.78);
    y.visor(v(0.0, 3.3, -5.6), v(1.5, 0.32, 0.6));
    y.block(v(0.0, 2.4, -12.0), v(1.1, 1.4, 4.6), p.second);
    y.lamps(6.9, 2.0, -10.4);
    y.flag(3.55, 0.6, 1.0, 1.8);
    y.outfit(4.0);
}

pub(super) fn dardanelles(y: &mut Kit) {
    let p = y.p;
    // The two gates.
    for x in SIDES {
        for (row, u) in [3.4f32, -3.4].into_iter().enumerate() {
            for column in 0..3 {
                let z = -22.8 + column as f32 * 12.8;
                let tone = if (row + column) % 2 == 0 {
                    p.main
                } else {
                    p.second
                };
                y.block(v(x * 7.6, u, z), v(1.5, 3.2, 6.1), tone);
                y.block(v(x * 9.1, u, z), v(0.24, 2.0, 4.6), scaled(tone, 0.85));
            }
        }
        for z in [-24.0f32, -11.0, 2.0] {
            for u in SIDES {
                y.beam(
                    v(x * 3.4, u * 1.6, z),
                    v(x * 6.6, u * 3.4, z),
                    Vec2::new(0.5, 0.9),
                    p.accent,
                );
            }
        }
    }
    shield(y, O, OCT, [-27.8, -24.4], 5.6, 5.0);
    drum(y, O, [-24.6, 12.0], 4.0, 4.0);
    stern(y, O, [11.0, 25.0], 6.2, 5.8, 0.78);
    y.visor(v(0.0, 4.1, -12.0), v(1.8, 0.4, 0.7));
    y.block(v(0.0, -3.2, -18.0), v(1.2, 1.2, 6.0), p.second);
    y.lamps(9.4, 5.6, -27.0);
    y.flag(6.1, 1.0, 17.0, 2.4);
    y.outfit(4.0);
}

pub(super) fn suez(y: &mut Kit) {
    let p = y.p;
    // Each plate a size larger than the one in front.
    for (index, (z, r)) in [(-38.0f32, 8.0f32), (-32.0, 10.6), (-26.0, 13.0)]
        .into_iter()
        .enumerate()
    {
        let tone = [p.second, p.main, p.second][index];
        y.bare(
            O,
            OCT,
            &[
                [z - 1.4, r * 0.9, r * 0.9],
                [z - 0.7, r, r],
                [z + 0.9, r, r],
                [z + 1.4, r * 0.92, r * 0.92],
            ],
            tone,
        );
        y.band(O, OCT, [z, r * 0.99, r * 0.99], p.accent);
        if index < 2 {
            for spot in 0..8 {
                let out = Vec2::from_angle((spot as f32 + 0.5) * FRAC_PI_4);
                y.pipe(
                    (out * r * 0.8).extend(z + 1.2),
                    (out * r * 0.95).extend(z + 5.0),
                    0.42,
                    p.metal,
                );
            }
        }
    }
    gussets(y, 8, (11.8, -24.4), (6.0, -12.0), 0.6);
    drum(y, O, [-25.0, 5.4], 6.4, 6.4);
    stern(y, O, [4.6, 29.0], 8.4, 8.4, 0.78);
    y.visor(v(0.0, 6.5, -9.4), v(2.6, 0.5, 0.8));
    y.lamps(13.4, 2.6, -27.4);
    y.flag(8.3, 1.4, 14.0, 3.0);
    y.outfit(3.0);
}

pub(super) fn panama(y: &mut Kit) {
    let p = y.p;
    // Four walls around an empty middle, keyed together at the corners.
    let wall = Form::Outline(&[
        (1.0, -0.6),
        (1.0, 0.6),
        (0.92, 1.0),
        (-0.92, 1.0),
        (-1.0, 0.6),
        (-1.0, -0.6),
        (-0.92, -1.0),
        (0.92, -1.0),
    ]);
    let side = Form::Outline(&[
        (1.0, -0.9),
        (1.0, 0.9),
        (0.6, 1.0),
        (-0.6, 1.0),
        (-1.0, 0.9),
        (-1.0, -0.9),
        (-0.6, -1.0),
        (0.6, -1.0),
    ]);
    for up in SIDES {
        y.skin(
            (0.0, up * 14.0),
            wall,
            &[
                [-36.0, 15.6, 2.4],
                [-34.0, 17.0, 3.4],
                [-14.0, 17.0, 3.4],
                [6.0, 17.0, 3.4],
                [8.0, 15.6, 2.4],
            ],
        );
        y.band((0.0, up * 14.0), wall, [-31.0, 17.0, 3.4], p.accent);
        y.skin(
            (up * 14.0, 0.0),
            side,
            &[
                [-35.4, 2.6, 11.0],
                [-33.6, 3.4, 11.0],
                [5.6, 3.4, 11.0],
                [7.4, 2.6, 11.0],
            ],
        );
    }
    for (x, u) in CORNERS {
        y.block(v(x * 15.6, u * 12.4, -14.0), v(2.2, 2.2, 22.4), p.second);
        // Arms that hold the engine in the middle of the frame.
        for z in [-6.0f32, 4.0] {
            y.beam(
                v(x * 5.6, u * 5.6, z + 4.0),
                v(x * 12.0, u * 11.4, z),
                Vec2::new(1.2, 1.8),
                p.accent,
            );
        }
    }
    // The gates of the lock: two leaves that meet in an edge towards the enemy.
    for x in SIDES {
        let leaf = |u0: f32, u1: f32| {
            [
                v(x * 0.2, u0, -35.6),
                v(x * 10.8, u0, -30.0),
                v(x * 10.8, u1, -30.0),
                v(x * 0.2, u1, -35.6),
            ]
        };
        for (step, tone) in [p.second, p.main, p.second].into_iter().enumerate() {
            let low = -10.4 + step as f32 * 7.0;
            y.plate(&leaf(low, low + 6.6), 2.2, tone);
        }
        for u in [-7.0f32, 0.0, 7.0] {
            y.beam(
                v(x * 2.0, u, -32.4),
                v(x * 10.6, u, -28.4),
                Vec2::new(0.7, 0.9),
                p.accent,
            );
        }
        y.beam(
            v(x * 4.0, 0.0, -29.0),
            v(x * 3.0, 0.0, -9.0),
            Vec2::new(0.9, 0.9),
            p.metal,
        );
    }
    drum(y, O, [-10.0, 12.0], 7.0, 7.0);
    stern(y, O, [11.0, 38.0], 8.0, 8.0, 0.82);
    y.visor(v(0.0, 14.6, -36.0), v(5.0, 0.8, 0.4));
    y.ports(v(0.0, 10.6, -14.0), Vec3::NEG_Y, 12);
    y.lamps(17.4, 11.0, -32.0);
    y.flag(17.3, 0.0, -10.0, 4.6);
    y.outfit(3.0);
}

pub(super) fn bengal(y: &mut Kit) {
    let p = y.p;
    // Shell: a rim, and sloped plates climbing from it to a flat back.
    let rim = Form::Outline(&[
        (1.0, -0.2),
        (1.0, 0.2),
        (0.62, 1.0),
        (-0.62, 1.0),
        (-1.0, 0.2),
        (-1.0, -0.2),
        (-0.62, -1.0),
        (0.62, -1.0),
    ]);
    y.skin(
        O,
        rim,
        &[
            [-46.0, 12.0, 3.0],
            [-40.0, 20.0, 5.6],
            [-34.0, 22.0, 6.4],
            [12.0, 22.0, 6.4],
            [20.0, 18.0, 6.0],
            [23.0, 14.0, 5.6],
        ],
    );
    let back = Form::Box(0.44);
    for up in SIDES {
        y.skin(
            (0.0, up * 7.6),
            back,
            &[
                [-30.0, 8.0, 1.6],
                [-24.0, 13.0, 3.4],
                [8.0, 13.0, 3.4],
                [14.0, 9.0, 2.0],
            ],
        );
        for row in 0..4 {
            for x in SIDES {
                let z = -27.0 + row as f32 * 11.4;
                y.block(
                    v(x * 16.4, up * 5.0, z),
                    v(3.6, 0.7, 4.8),
                    if row % 2 == 0 {
                        p.second
                    } else {
                        scaled(p.main, 0.9)
                    },
                );
            }
        }
    }
    y.band(O, rim, [-10.0, 22.0, 6.4], p.accent);
    stern(y, O, [20.0, 47.0], 14.0, 8.0, 0.86);
    y.visor(v(0.0, 1.4, -46.2), v(5.4, 0.7, 0.4));
    y.lamps(22.3, 0.0, -36.0);
    y.flag(13.9, 1.0, 34.0, 4.4);
    y.outfit(3.0);
}

pub(super) fn weddell(y: &mut Kit) {
    let p = y.p;
    shield(y, O, OCT, [-68.8, -63.2], 17.0, 11.6);
    shield(y, O, OCT, [-59.8, -54.2], 19.0, 13.0);
    for spot in 0..8 {
        let out = Vec2::from_angle((spot as f32 + 0.5) * FRAC_PI_4);
        y.pipe(
            (out * Vec2::new(14.0, 9.4)).extend(-63.6),
            (out * Vec2::new(16.0, 10.8)).extend(-59.4),
            0.8,
            p.metal,
        );
    }
    // Shoulders.
    let slab = Form::Box(0.3);
    for x in SIDES {
        let at = (x * 14.0, 0.0);
        y.skin(
            at,
            slab,
            &[
                [-55.0, 4.4, 8.6],
                [-48.0, 5.4, 10.0],
                [-24.0, 5.4, 10.0],
                [-20.0, 3.4, 7.0],
            ],
        );
        y.band(at, slab, [-46.0, 5.4, 10.0], p.accent);
        y.band(at, slab, [-27.0, 5.4, 10.0], p.second);
        for z in [-44.0f32, -28.0] {
            y.beam(
                v(x * 7.0, 0.0, z),
                v(x * 10.0, 0.0, z),
                Vec2::new(5.0, 3.0),
                p.second,
            );
        }
    }
    drum(y, O, [-54.6, 22.0], 9.0, 9.0);
    stern(y, O, [20.6, 56.0], 13.0, 12.0, 0.86);
    y.visor(v(0.0, 9.1, -19.0), v(3.6, 0.7, 1.0));
    y.lamps(19.6, 0.0, -60.0);
    y.flag(12.9, 2.0, 38.0, 4.8);
    y.outfit(3.0);
}

pub(super) fn ross(y: &mut Kit) {
    let p = y.p;
    let hex = Form::Round(6);
    y.skin(
        O,
        hex,
        &[
            [-76.0, 6.0, 6.0],
            [-70.0, 11.0, 11.0],
            [-66.0, 12.0, 12.0],
            [-42.0, 12.0, 12.0],
            [-39.0, 14.0, 14.0],
        ],
    );
    y.skin(
        O,
        hex,
        &[
            [-40.0, 13.0, 13.0],
            [-37.0, 14.0, 14.0],
            [-4.0, 14.0, 14.0],
            [26.0, 14.0, 14.0],
            [29.0, 12.4, 12.4],
        ],
    );
    for z in [-60.0, -30.0, -6.0, 20.0] {
        let r = if z < -40.0 { 12.0 } else { 14.0 };
        y.band(O, hex, [z, r, r], p.second);
    }
    // Skirts: hung on arms, overlapping the length of the keep.
    for spot in 0..6 {
        let out = Vec2::from_angle((spot as f32 + 0.5) * FRAC_PI_3).extend(0.0);
        let along = out.cross(Vec3::Z);
        for piece in 0..3 {
            let z = -27.0 + piece as f32 * 17.0;
            let tone = if (piece + spot) % 2 == 0 {
                p.main
            } else {
                p.second
            };
            let corner = |a: f32, b: f32| out * 21.4 + along * a * 9.0 + Vec3::Z * (z + b * 8.2);
            y.plate(
                &[
                    corner(-1.0, -1.0),
                    corner(-1.0, 1.0),
                    corner(1.0, 1.0),
                    corner(1.0, -1.0),
                ],
                2.4,
                tone,
            );
            for side in SIDES {
                y.beam(
                    out * 13.6 + along * side * 4.0 + Vec3::Z * z,
                    out * 20.4 + along * side * 5.0 + Vec3::Z * z,
                    Vec2::new(0.8, 1.4),
                    p.metal,
                );
            }
        }
    }
    stern(y, O, [28.0, 64.0], 15.0, 15.0, 0.84);
    y.visor(v(0.0, 9.0, -70.8), v(4.4, 1.0, 0.8));
    y.lamps(24.0, 9.0, -36.0);
    y.flag(14.8, 1.8, 46.0, 5.4);
    y.outfit(3.0);
}

pub(super) fn barents(y: &mut Kit) {
    let p = y.p;
    // Arrowhead that covers all three hulls.
    let head = Form::Outline(&[
        (1.0, -0.34),
        (1.0, 0.34),
        (0.4, 1.0),
        (-0.4, 1.0),
        (-1.0, 0.34),
        (-1.0, -0.34),
        (-0.4, -1.0),
        (0.4, -1.0),
    ]);
    y.bare(
        O,
        head,
        &[
            [-94.0, 7.0, 4.0],
            [-90.0, 12.0, 8.0],
            [-76.0, 20.0, 12.0],
            [-70.0, 22.0, 13.0],
            [-66.0, 20.0, 12.0],
        ],
        p.second,
    );
    for up in SIDES {
        for x in SIDES {
            y.plate(
                &[
                    v(x * 1.0, up * 8.4, -90.6),
                    v(x * 1.0, up * 13.2, -69.0),
                    v(x * 8.6, up * 13.2, -69.0),
                    v(x * 4.6, up * 8.4, -90.6),
                ],
                1.0,
                p.main,
            );
            y.plate(
                &[
                    v(x * 11.8, up * 3.4, -90.0),
                    v(x * 21.8, up * 5.6, -70.6),
                    v(x * 10.4, up * 12.6, -70.6),
                    v(x * 6.4, up * 7.8, -90.0),
                ],
                1.0,
                p.main,
            );
        }
    }
    y.band(O, head, [-71.0, 21.8, 12.8], p.accent);
    drum(y, O, [-67.0, 38.0], 11.0, 11.0);
    let hull = Form::Box(0.3);
    for x in SIDES {
        let at = (x * 24.0, 0.0);
        y.skin(
            at,
            hull,
            &[
                [-66.0, 3.0, 4.0],
                [-44.0, 7.4, 9.0],
                [-4.0, 7.4, 9.0],
                [33.0, 7.4, 9.0],
                [38.0, 5.6, 6.4],
            ],
        );
        for z in [-38.0, -4.0, 28.0] {
            y.band(at, hull, [z, 7.4, 9.0], p.second);
        }
        for z in [-30.0f32, 0.0, 26.0] {
            y.beam(
                v(x * 10.0, 0.0, z),
                v(x * 17.4, 0.0, z),
                Vec2::new(4.0, 4.6),
                p.second,
            );
            y.block(v(x * 14.0, 0.0, z), v(2.6, 4.8, 1.2), p.accent);
        }
        y.ports(v(x * 31.4, 4.0, -20.0), Vec3::X * x, 14);
    }
    stern(y, O, [36.6, 79.0], 17.0, 13.0, 0.84);
    y.visor(v(0.0, 11.2, -28.0), v(4.4, 0.9, 1.2));
    y.lamps(22.4, 0.0, -73.0);
    y.flag(16.8, 2.0, 58.0, 6.0);
    y.outfit(3.0);
}
