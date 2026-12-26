//! Directorate hulls: ivory blades over wine-dark bellies. Curves come from long stations,
//! never from decoration. Stations follow the hull volumes in `sim::yards::venus`.

use super::kit::{CORNERS, Form, Kit, SIDES};
use super::{scaled, v};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_6, TAU};

const O: (f32, f32) = (0.0, 0.0);
const EDGE: Form = Form::Blade(0.42);
const FINE: Form = Form::Blade(0.2);

/// Armour laid along both chines, standing off the hull by a hand's width.
pub(super) fn chines(y: &mut Kit, stations: &[(f32, f32)], rise: f32, reach: f32) {
    let tone = y.p.main;
    // Clear of the facet underneath, which slopes the same way.
    let lift = Vec2::new(rise, reach).normalize() * 0.34 * y.k;
    for pair in stations.windows(2) {
        let [(z0, w0), (z1, w1)] = [
            (pair[0].0, pair[0].1 + lift.x),
            (pair[1].0, pair[1].1 + lift.x),
        ];
        let slot = (z1 - z0) * 0.06;
        for up in SIDES {
            y.plates(
                &[
                    v(w0, 0.1 * up, z0 + slot),
                    v(w1, 0.1 * up, z1 - slot),
                    v(w1 - reach, (rise + lift.y) * up, z1 - slot * 2.4),
                    v(w0 - reach, (rise + lift.y) * up, z0 + slot * 2.4),
                ],
                0.28 * y.k,
                scaled(tone, 0.96),
            );
        }
    }
}

/// Vertical fin on the centre line, above or below.
pub(super) fn fin(
    y: &mut Kit,
    x: f32,
    root: [f32; 2],
    base: f32,
    tip: [f32; 2],
    top: f32,
    paint: [f32; 3],
) {
    let thick = 0.5 * y.k;
    y.plate(
        &[
            v(x, base, root[0]),
            v(x, base, root[1]),
            v(x, top, tip[1]),
            v(x, top, tip[0]),
        ],
        thick,
        paint,
    );
}

/// Engine shroud: a blade that rounds off into the bell.
pub(super) fn shroud(y: &mut Kit, at: (f32, f32), z: [f32; 2], w: f32, h: f32) {
    let length = z[1] - z[0];
    y.skin(
        at,
        EDGE,
        &[
            [z[0], w * 0.8, h * 0.84],
            [z[0] + length * 0.2, w, h],
            [z[0] + length * 0.66, w, h],
            [z[0] + length * 0.7, w * 0.98, h * 0.98],
            [z[1], w * 0.7, h * 0.8],
        ],
    );
}

pub(super) fn dali(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        EDGE,
        &[
            [-15.4, 0.35, 0.3],
            [-12.0, 1.1, 0.9],
            [-6.0, 1.5, 1.2],
            [-2.4, 2.0, 1.5],
        ],
    );
    y.skin(
        O,
        EDGE,
        &[
            [-2.6, 2.0, 1.5],
            [1.0, 2.8, 1.9],
            [7.4, 2.8, 1.9],
            [8.0, 2.7, 1.85],
            [11.2, 1.8, 1.6],
        ],
    );
    // Swept canards with a cannon at each tip.
    y.plates(
        &[
            v(1.4, 0.0, -5.4),
            v(5.6, 0.0, -3.0),
            v(5.6, 0.0, -1.6),
            v(1.8, 0.0, -0.6),
        ],
        0.8,
        p.main,
    );
    y.plates(
        &[
            v(2.0, 0.42, -4.4),
            v(5.2, 0.42, -2.9),
            v(5.2, 0.42, -2.3),
            v(2.0, 0.42, -2.4),
        ],
        0.12,
        p.accent,
    );
    chines(y, &[(-0.4, 2.3), (3.4, 2.8), (7.6, 2.8)], 1.3, 1.1);
    y.visor(v(0.0, 1.4, -4.4), v(0.7, 0.2, 0.7));
    y.block(v(0.0, -1.5, -5.4), v(0.7, 0.6, 2.0), p.second);
    y.lamps(5.7, 0.0, -2.0);
    y.flag(2.5, 0.7, 5.4, 1.2);
    y.outfit(4.6);
}

pub(super) fn leda(y: &mut Kit) {
    let p = y.p;
    // Lens-thin body; the wing grows out of it without a seam.
    let lens = Form::Outline(&[
        (1.0, 0.0),
        (0.62, 0.7),
        (0.24, 1.0),
        (-0.24, 1.0),
        (-0.62, 0.7),
        (-1.0, 0.0),
        (-0.62, -0.7),
        (-0.24, -1.0),
        (0.24, -1.0),
        (0.62, -0.7),
    ]);
    y.skin(
        O,
        lens,
        &[
            [-20.4, 0.8, 0.5],
            [-16.0, 3.6, 1.2],
            [-8.0, 6.0, 1.75],
            [2.0, 6.8, 1.85],
            [10.0, 5.6, 1.8],
            [14.0, 3.8, 1.7],
        ],
    );
    y.plates(
        &[
            v(4.0, 0.0, -9.0),
            v(12.4, 0.0, -0.6),
            v(13.7, 0.0, 6.0),
            v(12.0, 0.0, 9.6),
            v(4.6, 0.0, 10.4),
        ],
        1.5,
        p.main,
    );
    y.plates(
        &[
            v(6.0, 0.8, -3.0),
            v(12.0, 0.8, 1.8),
            v(12.8, 0.8, 5.6),
            v(6.4, 0.8, 6.2),
        ],
        0.2,
        p.accent,
    );
    y.plates(
        &[
            v(6.0, -0.8, 6.2),
            v(12.8, -0.8, 5.6),
            v(12.0, -0.8, 1.8),
            v(6.0, -0.8, -3.0),
        ],
        0.2,
        p.second,
    );
    y.visor(v(0.0, 1.55, -11.0), v(1.2, 0.24, 0.9));
    shroud(y, O, [10.6, 20.0], 3.4, 2.4);
    for x in SIDES {
        fin(y, x * 3.0, [8.0, 16.0], 0.6, [13.0, 17.4], 4.0, p.second);
    }
    y.lamps(13.9, 0.0, 4.0);
    y.flag(3.05, 2.2, 13.6, 1.5);
    y.outfit(5.0);
}

pub(super) fn ushas(y: &mut Kit) {
    let p = y.p;
    let spine = Form::Round(6);
    y.skin(
        O,
        spine,
        &[
            [-30.6, 0.9, 0.9],
            [-26.0, 2.6, 2.6],
            [-16.0, 3.4, 3.4],
            [8.0, 3.4, 3.4],
            [11.0, 3.8, 3.8],
        ],
    );
    // Three blades, a third of a turn apart.
    for spot in 0..3 {
        let out = Vec2::from_angle(FRAC_PI_2 + spot as f32 * TAU / 3.0).extend(0.0);
        let at = |r: f32, z: f32| out * r + Vec3::Z * z;
        y.plate(
            &[
                at(2.6, -9.0),
                at(12.4, 0.0),
                at(13.4, 9.0),
                at(11.8, 14.0),
                at(2.8, 14.4),
            ],
            1.7,
            p.main,
        );
        y.plate(
            &[at(4.0, -5.0), at(11.4, 1.4), at(11.8, 4.6), at(4.0, 0.0)],
            1.96,
            p.second,
        );
        y.plate(
            &[at(11.6, 0.4), at(13.7, 1.6), at(14.0, 9.4), at(12.4, 12.0)],
            2.1,
            p.accent,
        );
    }
    shroud(y, O, [10.0, 26.0], 4.2, 4.2);
    y.visor(v(0.0, 3.2, -16.0), v(1.3, 0.3, 0.9));
    y.lamps(11.8, -7.6, 6.0);
    y.flag(0.95, 7.0, 7.0, 2.6);
    y.outfit(6.0);
}

pub(super) fn aino(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        EDGE,
        &[
            [-38.0, 1.2, 0.9],
            [-32.0, 3.2, 2.6],
            [-22.0, 4.4, 3.4],
            [-6.0, 4.4, 3.4],
            [0.0, 5.0, 3.8],
        ],
    );
    y.skin(
        O,
        EDGE,
        &[
            [-0.4, 5.0, 3.8],
            [6.0, 6.0, 4.4],
            [20.0, 6.0, 4.4],
            [21.0, 5.9, 4.3],
            [28.0, 4.0, 3.6],
        ],
    );
    // The hoop, faceted like a cut stone, on four swept struts.
    y.hoop(O, [-2.8, 2.8], [12.6, 14.6], 32, p.main);
    y.hoop(O, [-1.0, 1.0], [14.3, 14.85], 32, p.accent);
    y.hoop(O, [2.0, 3.4], [12.9, 13.9], 32, p.second);
    for (x, u) in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        let out = v(x, u, 0.0);
        let inner = if u == 0.0 { 4.6 } else { 3.4 };
        y.plate(
            &[
                out * inner + Vec3::Z * 4.0,
                out * inner + Vec3::Z * 13.0,
                out * 13.0 + Vec3::Z * 2.4,
                out * 13.0 + Vec3::Z * -2.4,
            ],
            0.9,
            p.second,
        );
    }
    chines(y, &[(-28.0, 3.9), (-18.0, 4.4), (-7.0, 4.4)], 2.2, 1.8);
    y.visor(v(0.0, 3.1, -25.0), v(1.6, 0.34, 1.0));
    y.lamps(14.95, 1.4, 0.0);
    y.flag(5.5, 1.4, 14.0, 2.2);
    y.outfit(5.0);
}

pub(super) fn niobe(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        EDGE,
        &[
            [-49.0, 1.0, 0.8],
            [-42.0, 3.4, 2.8],
            [-30.0, 4.8, 3.8],
            [-6.0, 4.8, 3.8],
            [0.0, 6.4, 4.2],
        ],
    );
    y.skin(
        O,
        EDGE,
        &[
            [-0.6, 6.4, 4.2],
            [4.0, 9.0, 4.4],
            [12.0, 9.0, 4.4],
            [17.0, 7.0, 3.4],
            [21.0, 2.0, 1.4],
        ],
    );
    // Tails that sweep back from the shoulders.
    for x in SIDES {
        y.skin(
            (x * 11.6, 0.0),
            EDGE,
            &[
                [4.0, 1.4, 1.8],
                [12.0, 3.2, 3.4],
                [20.0, 3.8, 3.8],
                [38.0, 3.8, 3.8],
                [39.0, 3.7, 3.7],
                [44.4, 2.8, 3.0],
            ],
        );
        y.plate(
            &[
                v(x * 5.0, 0.0, -4.0),
                v(x * 12.6, 0.0, 8.0),
                v(x * 12.6, 0.0, 18.0),
                v(x * 5.0, 0.0, 15.0),
            ],
            2.6,
            p.main,
        );
        y.plate(
            &[
                v(x * 14.6, 0.0, 16.0),
                v(x * 17.4, 0.0, 26.0),
                v(x * 17.4, 0.0, 34.0),
                v(x * 14.6, 0.0, 38.0),
            ],
            0.7,
            p.accent,
        );
    }
    chines(
        y,
        &[(-38.0, 4.0), (-26.0, 4.8), (-15.0, 4.8), (-5.0, 5.0)],
        2.4,
        2.0,
    );
    y.visor(v(0.0, 3.5, -31.0), v(1.8, 0.4, 1.2));
    y.lamps(17.5, 0.0, 30.0);
    y.flag(15.4, 1.2, 28.6, 2.4);
    y.outfit(4.0);
}

pub(super) fn atalanta(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        FINE,
        &[
            [-59.6, 0.7, 0.6],
            [-50.0, 2.8, 2.2],
            [-34.0, 4.4, 3.6],
            [-8.0, 4.4, 3.6],
            [6.0, 5.2, 4.4],
        ],
    );
    y.skin(
        O,
        EDGE,
        &[
            [5.6, 5.2, 4.4],
            [12.0, 6.6, 5.4],
            [28.0, 6.6, 5.4],
            [29.0, 6.5, 5.3],
            [35.0, 3.0, 2.8],
        ],
    );
    for (x, u) in CORNERS {
        let at = (x * 10.0, u * 7.0);
        y.skin(
            at,
            EDGE,
            &[
                [21.0, 1.0, 1.0],
                [26.0, 3.2, 3.2],
                [40.0, 3.6, 3.6],
                [41.0, 3.5, 3.5],
                [46.4, 2.7, 2.9],
            ],
        );
        y.plate(
            &[
                v(x * 5.0, u * 3.4, 10.0),
                v(x * 9.4, u * 6.4, 25.0),
                v(x * 9.4, u * 6.4, 40.0),
                v(x * 5.0, u * 3.4, 31.0),
            ],
            1.1,
            p.second,
        );
    }
    chines(
        y,
        &[(-46.0, 3.3), (-34.0, 4.4), (-21.0, 4.4), (-9.0, 4.4)],
        2.4,
        1.9,
    );
    y.visor(v(0.0, 3.3, -34.0), v(1.7, 0.4, 1.4));
    y.lamps(13.7, 8.6, 34.0);
    y.flag(6.2, 1.8, 20.0, 2.6);
    y.outfit(4.0);
}

pub(super) fn rusalka(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        EDGE,
        &[
            [-17.6, 0.7, 0.6],
            [-13.0, 1.8, 1.5],
            [-6.0, 2.2, 1.8],
            [6.0, 2.2, 1.8],
            [8.6, 2.6, 2.1],
        ],
    );
    shroud(y, O, [8.0, 16.0], 3.0, 2.4);
    // Keel fin that also holds the only launcher.
    y.plate(
        &[
            v(0.0, -1.2, -3.6),
            v(0.0, -1.2, 11.0),
            v(0.0, -6.6, 9.4),
            v(0.0, -6.8, 1.0),
        ],
        1.3,
        p.second,
    );
    y.plate(
        &[
            v(0.0, -5.0, 0.4),
            v(0.0, -5.0, 9.6),
            v(0.0, -6.7, 9.3),
            v(0.0, -6.7, 1.0),
        ],
        1.5,
        p.accent,
    );
    y.pipe(v(0.0, -5.4, -1.8), v(0.0, -5.4, 3.0), 0.6, p.metal);
    chines(y, &[(-9.6, 2.0), (-3.0, 2.2), (4.4, 2.2)], 1.2, 1.0);
    y.visor(v(0.0, 1.7, -8.4), v(0.8, 0.22, 0.8));
    y.lamps(3.1, 0.0, 10.4);
    y.flag(0.7, -3.6, 6.4, 1.7);
    y.outfit(7.0);
}

pub(super) fn nokomis(y: &mut Kit) {
    let p = y.p;
    // Starboard: the gun and its long case.
    y.skin(
        (3.0, 0.0),
        EDGE,
        &[
            [-26.0, 0.9, 0.8],
            [-20.0, 2.1, 1.9],
            [-10.0, 2.4, 2.2],
            [9.0, 2.4, 2.2],
            [12.4, 2.0, 1.9],
        ],
    );
    // Port: the cabin, shorter and rounder.
    y.skin(
        (-4.6, 0.6),
        EDGE,
        &[
            [-10.6, 0.9, 0.8],
            [-7.6, 2.1, 1.9],
            [-3.0, 2.3, 2.1],
            [4.0, 2.3, 2.1],
            [8.0, 1.6, 1.5],
        ],
    );
    y.visor(v(-4.6, 2.3, -6.6), v(0.9, 0.26, 0.8));
    y.ports(v(-6.8, 0.8, -1.6), Vec3::NEG_X, 5);
    for z in [-5.0f32, 0.6, 6.0] {
        y.plate(
            &[
                v(-2.8, 0.4, z - 1.2),
                v(1.0, 0.0, z - 1.6),
                v(1.0, 0.0, z + 1.2),
                v(-2.8, 0.4, z + 0.8),
            ],
            1.0,
            p.second,
        );
    }
    shroud(y, O, [8.6, 21.0], 5.0, 2.9);
    y.plate(
        &[
            v(3.0, 2.0, -14.0),
            v(3.0, 2.0, 2.0),
            v(3.0, 3.4, 1.0),
            v(3.0, 3.0, -8.0),
        ],
        0.7,
        p.accent,
    );
    y.lamps(5.3, 0.0, 12.0);
    y.flag(4.6, 0.9, 14.4, 1.5);
    y.outfit(6.0);
}

pub(super) fn diana(y: &mut Kit) {
    let p = y.p;
    // Arrow: thin shaft over a thinner barrel.
    y.skin(
        O,
        FINE,
        &[
            [-56.0, 0.9, 0.8],
            [-46.0, 2.6, 2.2],
            [-28.0, 3.6, 3.2],
            [14.0, 3.6, 3.2],
            [23.0, 4.6, 4.0],
        ],
    );
    // Bow: limbs curve out, forward and back to a point.
    y.plates(
        &[
            v(2.8, 0.0, 0.0),
            v(10.0, 0.0, -1.0),
            v(10.4, 0.0, 9.0),
            v(2.8, 0.0, 14.0),
        ],
        2.8,
        p.main,
    );
    y.plates(
        &[
            v(9.6, 0.0, -1.2),
            v(17.4, 0.0, -9.0),
            v(18.6, 0.0, 1.0),
            v(10.0, 0.0, 9.2),
        ],
        2.6,
        p.main,
    );
    y.plates(
        &[
            v(17.0, 0.0, -8.8),
            v(21.6, 0.0, -21.6),
            v(22.4, 0.0, -13.0),
            v(18.6, 0.0, 1.0),
        ],
        2.2,
        p.second,
    );
    y.plates(
        &[
            v(4.0, 1.5, 2.0),
            v(10.0, 1.5, 0.8),
            v(17.0, 1.5, -6.6),
            v(17.4, 1.5, -4.0),
            v(10.0, 1.5, 4.0),
            v(4.0, 1.5, 6.0),
        ],
        0.3,
        p.accent,
    );
    for x in SIDES {
        // Bowstring: a power line from each tip to the breech.
        y.pipe(
            v(x * 21.6, 0.0, -20.0),
            v(x * 3.4, 0.0, 16.0),
            0.26,
            p.metal,
        );
    }
    chines(
        y,
        &[(-40.0, 3.0), (-28.0, 3.6), (-14.0, 3.6), (-2.0, 3.6)],
        2.2,
        1.6,
    );
    shroud(y, O, [22.0, 46.0], 7.0, 5.4);
    y.visor(v(0.0, 3.0, -3.0), v(1.5, 0.4, 1.4));
    y.lamps(22.5, 0.0, -14.6);
    y.flag(6.5, 1.6, 33.0, 3.0);
    y.outfit(14.0);
}

pub(super) fn latona(y: &mut Kit) {
    let p = y.p;
    // Twin prows, flat on the inside where the field runs.
    let right = Form::Outline(&[
        (1.0, -0.36),
        (1.0, 0.36),
        (0.3, 1.0),
        (-1.0, 1.0),
        (-1.0, -1.0),
        (0.3, -1.0),
    ]);
    let left = Form::Outline(&[
        (1.0, -1.0),
        (1.0, 1.0),
        (-0.3, 1.0),
        (-1.0, 0.36),
        (-1.0, -0.36),
        (-0.3, -1.0),
    ]);
    for x in SIDES {
        let form = if x > 0.0 { right } else { left };
        y.skin(
            (x * 8.6, 0.0),
            form,
            &[
                [-69.0, 0.8, 1.4],
                [-60.0, 2.6, 4.0],
                [-46.0, 3.4, 5.0],
                [-14.0, 3.4, 5.0],
                [-2.0, 3.4, 5.4],
            ],
        );
        for step in 0..7 {
            let z = -60.0 + step as f32 * 8.4;
            y.block(
                v(x * 4.7, 0.0, z),
                v(0.7, 2.6, 1.1),
                if step % 2 == 0 { p.accent } else { p.dark },
            );
        }
    }
    y.skin(
        O,
        EDGE,
        &[
            [-5.0, 9.0, 4.0],
            [2.0, 12.0, 6.0],
            [26.0, 12.0, 6.0],
            [27.0, 11.8, 5.9],
            [33.0, 9.0, 5.6],
        ],
    );
    // Clamps that hold the barrel between the prows.
    for z in [-51.6f32, -34.8, -18.0] {
        y.block(v(0.0, 0.0, z), v(5.2, 0.7, 0.8), p.metal);
    }
    y.visor(v(0.0, 4.6, -1.6), v(3.0, 0.6, 1.2));
    shroud(y, O, [31.0, 57.0], 8.6, 7.0);
    y.plates(
        &[
            v(10.0, 0.0, 4.0),
            v(15.4, 0.0, 12.0),
            v(15.4, 0.0, 24.0),
            v(10.0, 0.0, 30.0),
        ],
        1.2,
        p.second,
    );
    y.lamps(12.1, 0.0, -52.0);
    y.flag(8.0, 3.0, 42.0, 3.4);
    y.outfit(56.0);
}

pub(super) fn sekhmet(y: &mut Kit) {
    let p = y.p;
    let tall = Form::Upright(0.5);
    // A blade on its edge, broadening into the hull.
    y.skin(
        O,
        tall,
        &[
            [-78.0, 0.8, 3.0],
            [-68.0, 2.8, 8.0],
            [-54.0, 4.6, 11.0],
            [-14.0, 4.6, 11.0],
            [-10.0, 5.6, 12.6],
        ],
    );
    y.skin(
        O,
        tall,
        &[
            [-11.0, 5.6, 12.6],
            [0.0, 8.0, 16.0],
            [30.0, 8.0, 16.0],
            [31.4, 7.9, 15.8],
            [41.0, 7.0, 11.0],
        ],
    );
    // Cutting edges, dark, above and below.
    for up in SIDES {
        y.plate(
            &[
                v(0.0, up * 2.0, -80.0),
                v(0.0, up * 10.6, -58.0),
                v(0.0, up * 12.2, -44.0),
                v(0.0, up * 9.0, -44.0),
            ],
            1.4,
            p.second,
        );
        for x in SIDES {
            y.plate(
                &[
                    v(x * 5.2, up * 5.6, -48.0),
                    v(x * 5.2, up * 5.6, -16.0),
                    v(x * 2.6, up * 9.4, -18.0),
                    v(x * 2.6, up * 9.4, -46.0),
                ],
                0.7,
                p.main,
            );
            y.plate(
                &[
                    v(x * 8.6, up * 7.6, -2.0),
                    v(x * 8.6, up * 7.6, 30.0),
                    v(x * 4.4, up * 13.4, 28.0),
                    v(x * 4.4, up * 13.4, 1.0),
                ],
                0.8,
                p.main,
            );
        }
    }
    for x in SIDES {
        y.ports(v(x * 4.7, 0.0, -40.0), Vec3::X * x, 14);
        y.block(v(x * 7.9, 0.0, 12.0), v(0.5, 3.0, 13.0), p.accent);
    }
    y.visor(v(0.0, 9.6, -27.0), v(1.4, 0.8, 1.6));
    y.skin(
        O,
        Form::Box(0.36),
        &[
            [38.0, 7.6, 9.0],
            [42.0, 9.6, 11.0],
            [58.0, 9.6, 11.0],
            [65.0, 7.0, 10.0],
        ],
    );
    y.lamps(8.6, 5.0, 28.0);
    y.flag(8.5, -3.8, 20.0, 4.0);
    y.outfit(9.0);
}

pub(super) fn aphrodite(y: &mut Kit) {
    let p = y.p;
    let shaft = Form::Round(8);
    y.skin(
        O,
        shaft,
        &[
            [-96.0, 1.6, 1.6],
            [-84.0, 4.0, 4.0],
            [-66.0, 5.4, 5.4],
            [-16.0, 5.4, 5.4],
            [-4.0, 7.0, 7.0],
        ],
    );
    // Petals: two rows, the outer ones between the inner.
    for (count, reach, z, thick, tone) in [
        (8, 19.0f32, -17.0f32, 1.3f32, p.main),
        (8, 15.0, -22.0, 1.1, p.second),
    ] {
        let shift = if reach > 17.0 { 0.5 } else { 0.0 };
        for spot in 0..count {
            let turn = (spot as f32 + shift) * TAU / count as f32;
            let out = Vec2::from_angle(turn).extend(0.0);
            let along = out.cross(Vec3::Z);
            let wide = reach * 0.4;
            y.plate(
                &[
                    out * 6.0 + along * wide * 0.5 + Vec3::Z * (z + 14.0),
                    out * 6.0 - along * wide * 0.5 + Vec3::Z * (z + 14.0),
                    out * reach * 0.92 - along * wide + Vec3::Z * (z + 4.4),
                    out * reach + Vec3::Z * (z - 1.0),
                    out * reach * 0.92 + along * wide + Vec3::Z * (z + 4.4),
                ],
                thick,
                tone,
            );
            if shift > 0.0 {
                y.pipe(
                    out * 9.0 + Vec3::Z * -2.0,
                    out * 17.4 + Vec3::Z * -10.0,
                    0.6,
                    p.accent,
                );
            }
        }
    }
    y.hoop(O, [-12.0, -6.0], [14.0, 18.0], 40, p.main);
    y.skin(
        O,
        EDGE,
        &[
            [-5.0, 7.0, 6.0],
            [2.0, 11.0, 9.0],
            [38.0, 11.0, 9.0],
            [39.0, 10.8, 8.9],
            [48.0, 10.0, 9.0],
        ],
    );
    y.skin(
        O,
        EDGE,
        &[
            [46.0, 11.0, 10.0],
            [52.0, 14.0, 12.0],
            [66.0, 14.0, 12.0],
            [67.0, 13.8, 11.9],
            [77.0, 11.0, 9.0],
        ],
    );
    chines(
        y,
        &[(4.0, 11.0), (15.0, 11.0), (27.0, 11.0), (38.0, 11.0)],
        6.0,
        4.6,
    );
    for z in [-80.0f32, -62.0, -44.0] {
        y.band(
            O,
            shaft,
            [
                z,
                if z < -70.0 { 4.4 } else { 5.4 },
                if z < -70.0 { 4.4 } else { 5.4 },
            ],
            p.accent,
        );
    }
    y.visor(v(0.0, 8.0, 2.0), v(3.0, 0.8, 1.4));
    y.lamps(18.4, 1.0, -9.0);
    y.flag(13.4, 3.0, 58.0, 5.0);
    y.outfit(20.0);
}

pub(super) fn kali(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        EDGE,
        &[
            [-15.6, 0.6, 0.5],
            [-11.0, 1.6, 1.3],
            [-4.0, 2.0, 1.7],
            [8.0, 2.0, 1.7],
            [9.6, 2.4, 2.0],
        ],
    );
    for (x, u) in CORNERS {
        // Upper arms reach forward, lower ones back.
        let sweep = u * -1.4;
        y.plate(
            &[
                v(x * 1.4, u * 0.9, -1.0 + sweep),
                v(x * 4.4, u * 2.6, -2.4),
                v(x * 4.4, u * 2.6, 2.0),
                v(x * 1.4, u * 0.9, 4.2 + sweep),
            ],
            0.6,
            p.second,
        );
        y.skin(
            (x * 4.6, u * 2.8),
            EDGE,
            &[
                [-5.0, 0.9, 0.8],
                [-3.6, 1.3, 1.1],
                [3.4, 1.3, 1.1],
                [3.8, 1.25, 1.05],
                [5.4, 0.6, 0.5],
            ],
        );
    }
    shroud(y, O, [8.0, 15.0], 2.8, 2.4);
    y.visor(v(0.0, 1.35, -9.4), v(0.75, 0.2, 0.8));
    y.lamps(6.0, 2.8, -1.0);
    y.flag(1.75, 0.9, 5.4, 1.1);
    y.outfit(3.0);
}

pub(super) fn innini(y: &mut Kit) {
    let p = y.p;
    // Lower valve.
    let valve = Form::Outline(&[
        (1.0, 0.7),
        (0.7, 1.0),
        (-0.7, 1.0),
        (-1.0, 0.7),
        (-0.8, -0.3),
        (-0.3, -1.0),
        (0.3, -1.0),
        (0.8, -0.3),
    ]);
    y.skin(
        (0.0, -0.8),
        valve,
        &[
            [-20.8, 1.2, 0.8],
            [-17.0, 3.8, 1.7],
            [-8.0, 5.0, 2.0],
            [8.0, 5.0, 2.0],
            [13.0, 3.8, 1.8],
        ],
    );
    // Upper valve, hinged aft and split down the middle by the launchers.
    y.plates(
        &[
            v(1.3, 1.6, -9.0),
            v(4.4, 1.0, -7.0),
            v(4.4, 2.0, 11.0),
            v(1.3, 5.0, 11.6),
        ],
        0.8,
        p.main,
    );
    y.plates(
        &[
            v(1.5, 2.4, -6.0),
            v(3.4, 1.9, -4.8),
            v(3.4, 2.7, 8.0),
            v(1.5, 4.9, 8.4),
        ],
        1.0,
        p.accent,
    );
    y.skin(
        (0.0, 2.4),
        Form::Box(0.3),
        &[
            [-7.4, 0.9, 0.6],
            [-5.6, 1.2, 1.6],
            [10.0, 1.2, 1.8],
            [12.0, 0.9, 1.0],
        ],
    );
    for z in [-5.0f32, -0.6, 3.8, 8.2] {
        y.block(v(0.0, 3.9, z + 0.8), v(1.0, 0.5, 1.6), p.second);
    }
    shroud(y, O, [10.6, 21.4], 3.8, 3.0);
    y.visor(v(0.0, 1.2, -15.6), v(1.5, 0.3, 0.9));
    y.ports(v(4.7, -0.4, -3.0), Vec3::X, 9);
    y.ports(v(-4.7, -0.4, -3.0), Vec3::NEG_X, 9);
    y.lamps(5.1, -0.2, -13.0);
    y.flag(3.55, 0.8, 15.4, 1.7);
    y.outfit(4.0);
}

pub(super) fn hecate(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        EDGE,
        &[
            [-36.4, 0.9, 0.9],
            [-32.0, 2.8, 2.6],
            [-26.0, 3.4, 3.4],
            [-19.0, 3.4, 3.4],
        ],
    );
    // Three-sided prism with trimmed corners.
    let prism = Form::Outline(&[
        (1.0, -0.78),
        (0.94, -0.46),
        (0.16, 1.0),
        (-0.16, 1.0),
        (-0.94, -0.46),
        (-1.0, -0.78),
        (-0.86, -1.0),
        (0.86, -1.0),
    ]);
    y.bare(
        (0.0, -0.8),
        prism,
        &[
            [-20.0, 4.0, 3.8],
            [-17.0, 7.4, 6.8],
            [17.0, 7.4, 6.8],
            [20.0, 5.0, 4.8],
        ],
        p.main,
    );
    for z in [-14.4f32, 0.0, 14.4] {
        y.band(
            (0.0, -0.8),
            prism,
            [z, 7.4, 6.8],
            if z == 0.0 { p.accent } else { p.second },
        );
    }
    // Edge armour.
    y.plate(
        &[
            v(0.0, 5.2, -16.0),
            v(0.0, 5.2, 16.0),
            v(0.0, 7.0, 14.0),
            v(0.0, 7.0, -12.0),
        ],
        1.8,
        p.second,
    );
    y.plates(
        &[
            v(6.4, -5.4, -16.0),
            v(6.4, -5.4, 16.0),
            v(8.4, -6.6, 13.6),
            v(8.4, -6.6, -11.6),
        ],
        1.8,
        p.second,
    );
    shroud(y, O, [18.0, 32.0], 5.0, 4.8);
    y.visor(v(0.0, 2.9, -29.0), v(1.3, 0.34, 1.0));
    y.lamps(8.6, -6.6, -9.0);
    y.flag(4.7, 1.0, 24.4, 2.2);
    y.outfit(3.0);
}

pub(super) fn lavinia(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        EDGE,
        &[
            [-45.6, 0.9, 0.9],
            [-40.0, 2.8, 2.6],
            [-32.0, 3.6, 3.4],
            [22.0, 3.6, 3.4],
            [27.0, 4.6, 4.4],
        ],
    );
    // Harp frames: each rib is five straight pieces bent into a curve.
    for up in SIDES {
        let curve = [
            (-34.0f32, 3.0f32),
            (-29.0, 8.0),
            (-20.0, 10.8),
            (-2.0, 11.6),
            (14.0, 10.6),
            (23.0, 7.4),
            (27.0, 4.4),
        ];
        for pair in curve.windows(2) {
            let [(z0, h0), (z1, h1)] = [pair[0], pair[1]];
            y.plate(
                &[
                    v(-2.3, up * h0, z0),
                    v(-2.3, up * h1, z1 + 0.3),
                    v(2.3, up * h1, z1 + 0.3),
                    v(2.3, up * h0, z0),
                ],
                1.6,
                p.main,
            );
        }
        for z in [-18.0f32, -9.0, 0.0, 9.0] {
            // Strings: a rack arm holds each missile between the rib and the hull.
            y.pipe(
                v(0.0, up * 3.2, z + 3.0),
                v(0.0, up * 10.6, z + 3.0),
                0.34,
                p.metal,
            );
            y.block(
                v(0.0, up * 6.9, z + 1.6),
                v(1.2, 1.2, 3.2),
                if z < -10.0 || z > 5.0 {
                    p.second
                } else {
                    p.accent
                },
            );
        }
    }
    shroud(y, O, [25.0, 43.0], 6.6, 6.0);
    y.visor(v(0.0, 3.0, -36.6), v(1.5, 0.36, 1.2));
    y.ports(v(3.5, 0.4, -23.0), Vec3::X, 9);
    y.ports(v(-3.5, 0.4, -23.0), Vec3::NEG_X, 9);
    y.lamps(6.8, 0.0, 30.0);
    y.flag(6.1, 1.6, 34.0, 2.8);
    y.outfit(3.0);
}

pub(super) fn sedna(y: &mut Kit) {
    let p = y.p;
    // Back like a whale's, belly full of doors.
    let back = Form::Outline(&[
        (1.0, -0.2),
        (0.86, 0.5),
        (0.4, 1.0),
        (-0.4, 1.0),
        (-0.86, 0.5),
        (-1.0, -0.2),
        (-0.7, -1.0),
        (0.7, -1.0),
    ]);
    y.skin(
        (0.0, 3.0),
        back,
        &[
            [-55.6, 1.0, 0.9],
            [-49.0, 4.6, 2.8],
            [-38.0, 7.0, 4.0],
            [14.0, 7.0, 4.0],
            [28.0, 7.4, 4.6],
        ],
    );
    let belly = Form::Outline(&[
        (1.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.1),
        (-0.72, -1.0),
        (0.72, -1.0),
        (1.0, 0.1),
    ]);
    y.bare(
        (0.0, -5.0),
        belly,
        &[
            [-38.0, 1.4, 1.4],
            [-28.0, 4.6, 5.0],
            [-22.0, 5.4, 5.6],
            [16.0, 5.4, 5.6],
            [24.0, 4.0, 4.0],
        ],
        p.second,
    );
    for z in [-22.0f32, -13.0, -4.0, 5.0, 14.0] {
        for x in SIDES {
            y.block(v(x * 2.6, -10.5, z), v(1.7, 0.4, 3.4), scaled(p.main, 0.8));
        }
    }
    y.plates(
        &[
            v(6.4, 2.0, -30.0),
            v(10.0, 1.2, -18.0),
            v(9.4, 1.2, -10.0),
            v(6.4, 2.0, -8.0),
        ],
        0.8,
        p.main,
    );
    fin(y, 0.0, [16.0, 34.0], 6.0, [26.0, 36.0], 12.0, p.main);
    shroud(y, O, [26.0, 53.4], 8.4, 7.0);
    y.visor(v(0.0, 5.7, -43.0), v(2.4, 0.5, 1.6));
    y.lamps(7.9, 2.4, -30.0);
    y.flag(7.9, 1.8, 38.0, 3.4);
    y.outfit(3.0);
}

pub(super) fn fortuna(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        EDGE,
        &[
            [-65.4, 1.2, 1.0],
            [-58.0, 4.4, 3.8],
            [-46.0, 6.0, 5.4],
            [-10.0, 6.0, 5.4],
            [0.0, 7.6, 6.6],
        ],
    );
    // The wheel.
    y.hoop(O, [-4.0, 11.0], [15.0, 22.0], 24, p.main);
    y.hoop(O, [-4.4, -2.0], [15.6, 21.4], 24, p.second);
    y.hoop(O, [2.6, 4.6], [21.6, 22.5], 24, p.accent);
    for spot in 0..6 {
        let out = Vec2::from_angle(spot as f32 * TAU / 6.0 + FRAC_PI_6).extend(0.0);
        let at = |r: f32, z: f32| out * r + Vec3::Z * z;
        y.plate(
            &[at(5.6, -6.0), at(15.6, -2.0), at(15.6, 9.0), at(5.6, 18.0)],
            2.0,
            p.second,
        );
    }
    y.skin(
        O,
        EDGE,
        &[
            [-1.0, 7.6, 6.6],
            [6.0, 9.4, 8.0],
            [38.0, 9.4, 8.0],
            [39.0, 9.2, 7.9],
            [51.0, 7.4, 7.4],
        ],
    );
    chines(
        y,
        &[(-52.0, 5.4), (-40.0, 6.0), (-26.0, 6.0), (-12.0, 6.0)],
        3.4,
        2.4,
    );
    y.visor(v(0.0, 4.9, -50.0), v(2.2, 0.5, 1.6));
    y.lamps(22.7, 1.4, 1.0);
    y.flag(9.0, 2.4, 33.0, 4.0);
    y.outfit(3.0);
}

pub(super) fn tellus(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        EDGE,
        &[
            [-77.6, 1.4, 1.2],
            [-71.0, 5.0, 4.6],
            [-60.0, 6.4, 6.0],
            [32.0, 6.4, 6.0],
            [38.0, 8.0, 7.4],
        ],
    );
    for z in [-46.0f32, -16.0, 14.0] {
        for x in SIDES {
            let at = (x * 14.0, 0.0);
            y.skin(
                at,
                Form::Blade(0.5),
                &[
                    [z - 11.4, 3.6, 4.2],
                    [z - 8.0, 6.0, 6.4],
                    [z + 5.0, 6.0, 6.4],
                    [z + 6.0, 5.8, 6.2],
                    [z + 11.0, 2.0, 2.4],
                ],
            );
            y.plate(
                &[
                    v(x * 5.6, 0.0, z - 7.0),
                    v(x * 9.4, 0.0, z - 5.0),
                    v(x * 9.4, 0.0, z + 5.0),
                    v(x * 5.6, 0.0, z + 9.0),
                ],
                3.4,
                p.second,
            );
            y.plate(
                &[
                    v(x * 17.6, 3.6, z - 7.0),
                    v(x * 19.8, 0.6, z - 6.0),
                    v(x * 19.8, 0.6, z + 4.0),
                    v(x * 17.6, 3.6, z + 4.0),
                ],
                0.6,
                p.accent,
            );
        }
        y.band(O, EDGE, [z + 1.0, 6.4, 6.0], p.metal);
    }
    shroud(y, O, [35.0, 65.4], 10.0, 9.0);
    y.visor(v(0.0, 5.4, -66.0), v(2.4, 0.6, 1.8));
    y.ports(v(6.3, 0.6, -31.0), Vec3::X, 8);
    y.ports(v(-6.3, 0.6, -31.0), Vec3::NEG_X, 8);
    y.lamps(20.2, 0.0, -49.0);
    y.flag(9.5, 2.6, 48.0, 4.4);
    y.outfit(3.0);
}

pub(super) fn lada(y: &mut Kit) {
    let p = y.p;
    let tier = Form::Blade(0.62);
    y.skin(
        O,
        tier,
        &[
            [-92.0, 9.0, 2.0],
            [-84.0, 13.6, 5.0],
            [-76.0, 15.0, 6.0],
            [30.0, 15.0, 6.0],
            [37.0, 16.0, 8.0],
        ],
    );
    y.skin(
        (0.0, 9.4),
        tier,
        &[
            [-50.0, 7.0, 1.8],
            [-45.0, 11.0, 3.6],
            [24.0, 11.0, 3.6],
            [30.0, 9.0, 2.4],
        ],
    );
    y.skin(
        (0.0, 16.4),
        tier,
        &[
            [-15.0, 3.6, 1.8],
            [-11.0, 7.0, 3.6],
            [20.0, 7.0, 3.6],
            [26.0, 4.4, 2.0],
        ],
    );
    y.skin(
        (0.0, -9.0),
        tier,
        &[
            [-42.0, 6.0, 1.6],
            [-37.0, 10.0, 3.4],
            [22.0, 10.0, 3.4],
            [28.0, 8.0, 2.2],
        ],
    );
    // Buttresses between the tiers.
    for z in [-38.0f32, -20.0, -2.0, 16.0] {
        y.plates(
            &[
                v(13.4, 2.0, z - 1.0),
                v(13.4, 2.0, z + 5.0),
                v(9.4, 9.6, z + 4.0),
                v(9.4, 9.6, z),
            ],
            0.9,
            p.accent,
        );
        y.plates(
            &[
                v(13.4, -2.0, z - 1.0),
                v(13.4, -2.0, z + 5.0),
                v(8.6, -9.4, z + 4.0),
                v(8.6, -9.4, z),
            ],
            0.9,
            p.second,
        );
    }
    for z in [-42.0f32, -30.0, -18.0] {
        for x in SIDES {
            y.block(v(x * 7.0, 13.0, z), v(2.6, 0.5, 4.0), scaled(p.main, 0.84));
            y.block(
                v(x * 6.0, -12.4, z + 6.0),
                v(2.4, 0.5, 4.0),
                scaled(p.second, 1.3),
            );
        }
    }
    y.visor(v(0.0, 17.4, -13.6), v(3.6, 0.8, 0.8));
    y.ports(v(6.6, 17.0, 2.0), Vec3::X, 14);
    y.ports(v(-6.6, 17.0, 2.0), Vec3::NEG_X, 14);
    y.skin(
        O,
        tier,
        &[
            [35.0, 14.0, 9.0],
            [41.0, 17.0, 12.0],
            [66.0, 17.0, 12.0],
            [67.4, 16.8, 11.8],
            [76.0, 14.0, 9.0],
        ],
    );
    y.lamps(15.4, 0.0, -70.0);
    y.flag(15.4, 5.4, 54.0, 5.6);
    y.outfit(3.0);
}

pub(super) fn eistla(y: &mut Kit) {
    let p = y.p;
    // One triangle in plan, folded along the spine.
    y.skin(
        O,
        FINE,
        &[
            [-32.6, 0.8, 0.6],
            [-24.0, 2.8, 2.0],
            [-10.0, 4.4, 2.6],
            [4.0, 7.4, 3.2],
            [18.0, 10.4, 3.4],
            [19.0, 10.4, 3.35],
            [25.4, 9.0, 2.6],
        ],
    );
    y.plates(
        &[
            v(4.8, 0.0, -8.0),
            v(11.6, 0.0, 16.0),
            v(11.6, 0.0, 23.0),
            v(6.0, 0.0, 24.0),
        ],
        1.0,
        p.accent,
    );
    y.plate(
        &[
            v(0.0, 2.2, -14.0),
            v(0.0, 3.2, 14.0),
            v(0.0, 5.0, 12.0),
            v(0.0, 3.8, -4.0),
        ],
        1.8,
        p.second,
    );
    y.visor(v(0.0, 2.4, -15.6), v(1.2, 0.3, 1.4));
    for x in SIDES {
        y.skin(
            (x * 4.2, 0.0),
            EDGE,
            &[[18.0, 2.4, 2.4], [21.0, 3.4, 3.4], [25.0, 2.8, 2.8]],
        );
        fin(y, x * 6.0, [10.0, 24.0], 2.0, [15.0, 24.6], 4.4, p.main);
    }
    y.lamps(11.8, 0.0, 19.4);
    y.flag(6.4, 3.4, 20.6, 1.7);
    y.outfit(6.0);
}

pub(super) fn thetis(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        EDGE,
        &[
            [-39.6, 0.9, 0.7],
            [-34.0, 3.2, 2.5],
            [-24.0, 4.8, 3.8],
            [8.0, 4.8, 3.8],
            [15.0, 5.8, 4.4],
        ],
    );
    for x in SIDES {
        let at = (x * 12.0, -1.0);
        y.skin(
            at,
            EDGE,
            &[
                [-18.0, 1.6, 1.6],
                [-14.0, 2.3, 2.3],
                [6.0, 2.3, 2.3],
                [7.0, 2.2, 2.2],
                [11.6, 0.5, 0.5],
            ],
        );
        // Two curved wings to each outrigger.
        for z in [-11.0f32, 2.0] {
            y.plate(
                &[
                    v(x * 4.0, 0.8, z - 2.0),
                    v(x * 8.0, 0.9, z - 1.4),
                    v(x * 8.0, 0.9, z + 2.6),
                    v(x * 4.0, 0.8, z + 4.0),
                ],
                0.9,
                p.main,
            );
            y.plate(
                &[
                    v(x * 7.8, 0.9, z - 1.4),
                    v(x * 10.8, -0.4, z - 1.0),
                    v(x * 10.8, -0.4, z + 2.0),
                    v(x * 7.8, 0.9, z + 2.6),
                ],
                0.9,
                p.main,
            );
        }
        y.plate(
            &[
                v(x * 12.0, 1.0, -2.0),
                v(x * 12.0, 1.0, 8.0),
                v(x * 12.0, 3.4, 8.4),
                v(x * 12.0, 3.0, 4.0),
            ],
            0.6,
            p.accent,
        );
    }
    chines(y, &[(-28.0, 4.4), (-19.0, 4.8), (-14.0, 4.8)], 2.4, 1.9);
    shroud(y, O, [13.0, 34.0], 7.0, 5.0);
    y.visor(v(0.0, 3.3, -25.0), v(1.7, 0.4, 1.2));
    y.lamps(14.5, -1.0, -10.0);
    y.flag(6.5, 1.4, 23.0, 2.4);
    y.outfit(3.0);
}

pub(super) fn guinevere(y: &mut Kit) {
    let p = y.p;
    // Fullered blade: a dark groove runs down the middle of each face.
    y.skin(
        O,
        FINE,
        &[
            [-55.6, 0.8, 0.6],
            [-47.0, 3.6, 2.6],
            [-34.0, 5.6, 4.0],
            [16.0, 5.6, 4.0],
            [24.0, 6.4, 4.0],
            [33.0, 5.0, 3.6],
        ],
    );
    for up in SIDES {
        y.block(v(0.0, up * 3.9, 2.0), v(0.9, 0.26, 13.0), p.second);
    }
    chines(
        y,
        &[
            (-42.0, 4.6),
            (-30.0, 5.6),
            (-16.0, 5.6),
            (-2.0, 5.6),
            (12.0, 5.6),
        ],
        2.8,
        2.4,
    );
    // Crossguard, turned down at the tips.
    y.plates(
        &[
            v(4.0, 0.0, 22.0),
            v(18.0, 0.0, 23.4),
            v(21.4, 0.0, 28.0),
            v(18.0, 0.0, 33.0),
            v(4.0, 0.0, 34.0),
        ],
        5.2,
        p.main,
    );
    y.plates(
        &[
            v(5.0, 2.9, 25.0),
            v(17.6, 2.9, 25.6),
            v(19.0, 2.9, 28.0),
            v(17.6, 2.9, 30.6),
            v(5.0, 2.9, 31.0),
        ],
        0.5,
        p.accent,
    );
    for x in SIDES {
        y.skin(
            (x * 16.0, 0.0),
            EDGE,
            &[[26.0, 2.4, 2.4], [29.0, 3.2, 3.2], [34.4, 2.6, 2.6]],
        );
    }
    shroud(y, O, [31.0, 48.0], 5.4, 5.0);
    y.ball(v(0.0, 0.0, 34.0), 4.6, p.second);
    y.visor(v(0.0, 3.6, -26.0), v(1.7, 0.4, 1.6));
    y.lamps(21.7, 0.0, 26.4);
    y.flag(5.1, 1.6, 40.0, 2.6);
    y.outfit(3.0);
}

pub(super) fn ovda(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        EDGE,
        &[
            [-103.6, 1.4, 1.2],
            [-92.0, 5.6, 4.8],
            [-74.0, 8.0, 7.0],
            [-12.0, 8.0, 7.0],
            [-3.0, 12.0, 8.4],
        ],
    );
    y.skin(
        O,
        Form::Blade(0.56),
        &[
            [-4.6, 12.0, 8.4],
            [4.0, 18.0, 9.0],
            [50.0, 18.0, 9.0],
            [51.4, 17.8, 8.9],
            [62.0, 13.0, 9.0],
        ],
    );
    for x in SIDES {
        let at = (x * 24.0, 0.0);
        y.skin(
            at,
            EDGE,
            &[
                [-72.0, 1.4, 1.2],
                [-62.0, 4.8, 4.2],
                [-46.0, 6.0, 5.4],
                [8.0, 6.0, 5.4],
                [14.0, 6.4, 6.0],
                [50.0, 6.4, 6.0],
                [51.4, 6.3, 5.9],
                [61.0, 4.8, 5.0],
            ],
        );
        // Swept bridges to the side prows.
        y.plate(
            &[
                v(x * 7.0, 0.0, -26.0),
                v(x * 19.6, 0.0, -10.0),
                v(x * 19.6, 0.0, 6.0),
                v(x * 9.0, 0.0, -4.0),
            ],
            4.4,
            p.main,
        );
        y.plate(
            &[
                v(x * 15.0, 0.0, 14.0),
                v(x * 19.6, 0.0, 18.0),
                v(x * 19.6, 0.0, 42.0),
                v(x * 15.0, 0.0, 48.0),
            ],
            5.0,
            p.second,
        );
        y.plate(
            &[
                v(x * 9.0, 2.5, -20.0),
                v(x * 19.0, 2.5, -7.6),
                v(x * 19.0, 2.5, -2.0),
                v(x * 9.0, 2.5, -13.0),
            ],
            0.6,
            p.accent,
        );
        y.plate(
            &[
                v(x * 29.0, 0.0, 18.0),
                v(x * 32.6, 0.0, 28.0),
                v(x * 32.6, 0.0, 42.0),
                v(x * 29.0, 0.0, 50.0),
            ],
            1.0,
            p.accent,
        );
    }
    y.skin(
        (0.0, 12.4),
        Form::Blade(0.56),
        &[
            [4.0, 3.6, 2.0],
            [8.0, 7.0, 4.0],
            [32.0, 7.0, 4.0],
            [33.0, 6.9, 3.9],
            [40.0, 4.0, 2.0],
        ],
    );
    y.visor(v(0.0, 14.4, 6.6), v(3.6, 0.8, 1.0));
    y.ports(v(6.0, 13.6, 20.0), Vec3::X, 14);
    y.ports(v(-6.0, 13.6, 20.0), Vec3::NEG_X, 14);
    chines(
        y,
        &[(-78.0, 7.2), (-62.0, 8.0), (-45.0, 8.0), (-28.0, 8.0)],
        4.6,
        3.4,
    );
    shroud(y, O, [58.0, 87.0], 13.0, 11.0);
    for z in [28.0f32, 42.0] {
        for x in SIDES {
            y.block(
                v(x * 10.0, -9.2, z),
                v(3.0, 0.5, 4.6),
                scaled(p.second, 1.3),
            );
        }
    }
    y.lamps(32.8, 0.0, 36.0);
    y.flag(12.3, 4.0, 72.0, 5.6);
    y.outfit(12.0);
}

pub(super) fn gula(y: &mut Kit) {
    let p = y.p;
    // Axe: thin edge ahead, thick cheek behind.
    y.bare(
        O,
        Form::Upright(0.66),
        &[
            [-16.2, 0.4, 5.2],
            [-13.0, 1.6, 6.0],
            [-9.0, 2.0, 6.0],
            [-6.2, 1.6, 3.4],
        ],
        p.second,
    );
    for x in SIDES {
        y.plate(
            &[
                v(x * 0.7, 5.0, -15.6),
                v(x * 2.2, 4.8, -9.6),
                v(x * 2.2, -4.8, -9.6),
                v(x * 0.7, -5.0, -15.6),
            ],
            0.5,
            p.main,
        );
        y.plate(
            &[
                v(x * 1.1, 1.0, -14.6),
                v(x * 2.6, 0.8, -8.6),
                v(x * 2.6, -0.8, -8.6),
                v(x * 1.1, -1.0, -14.6),
            ],
            0.6,
            p.accent,
        );
    }
    y.skin(
        O,
        EDGE,
        &[
            [-7.6, 2.0, 2.0],
            [-4.0, 2.6, 2.4],
            [6.0, 2.6, 2.4],
            [8.6, 2.9, 2.6],
        ],
    );
    shroud(y, O, [8.0, 15.8], 3.2, 2.8);
    y.visor(v(0.0, 2.3, -4.4), v(1.0, 0.26, 0.9));
    for up in SIDES {
        y.pipe(
            v(0.0, up * 3.6, -16.2),
            v(0.0, up * 3.6, -9.0),
            0.72,
            p.metal,
        );
        y.plate(
            &[
                v(0.0, up * 5.4, -8.6),
                v(0.0, up * 2.0, -8.6),
                v(0.0, up * 2.0, 1.4),
            ],
            0.6,
            p.second,
        );
    }
    y.lamps(3.3, 0.0, 10.6);
    y.flag(2.6, 0.8, 3.6, 1.4);
    y.outfit(4.0);
}

pub(super) fn maat(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        EDGE,
        &[
            [-20.8, 1.0, 0.9],
            [-16.0, 2.6, 2.2],
            [-8.0, 3.4, 2.8],
            [10.0, 3.4, 2.8],
            [13.0, 4.0, 3.2],
        ],
    );
    // Wings like cupped hands: four feathers each.
    for x in SIDES {
        for feather in 0..4 {
            let f = feather as f32;
            let z = -23.6 + f * 4.4;
            let lift = 5.0 - f * 0.5;
            let tone = if feather % 2 == 0 { p.main } else { p.second };
            y.plate(
                &[
                    v(x * (6.4 + f * 0.24), lift, z + 1.0),
                    v(x * (7.4 + f * 0.24), 0.0, z - 0.4),
                    v(x * (7.6 + f * 0.24), 0.0, z + 5.2),
                    v(x * (6.6 + f * 0.24), lift, z + 5.4),
                ],
                0.9,
                tone,
            );
            y.plate(
                &[
                    v(x * (6.4 + f * 0.24), -lift, z + 1.0),
                    v(x * (7.4 + f * 0.24), 0.0, z - 0.4),
                    v(x * (7.6 + f * 0.24), 0.0, z + 5.2),
                    v(x * (6.6 + f * 0.24), -lift, z + 5.4),
                ],
                0.9,
                tone,
            );
        }
        for z in [-12.0f32, -5.0] {
            y.beam(
                v(x * 2.8, 0.0, z + 2.0),
                v(x * 7.0, 0.0, z),
                Vec2::new(0.9, 1.1),
                p.accent,
            );
        }
        y.block(v(x * 7.2, 0.0, -13.6), v(0.8, 1.0, 9.0), p.second);
    }
    shroud(y, O, [11.8, 22.6], 4.6, 3.8);
    y.visor(v(0.0, 2.5, -10.0), v(1.2, 0.3, 1.0));
    y.lamps(8.6, 0.0, -20.0);
    y.flag(4.2, 1.2, 16.0, 1.9);
    y.outfit(4.0);
}

pub(super) fn anat(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        EDGE,
        &[
            [-7.0, 5.0, 2.4],
            [-3.0, 9.6, 3.6],
            [8.0, 9.6, 3.6],
            [10.0, 9.0, 3.5],
            [13.0, 6.0, 3.4],
        ],
    );
    // Claws: hooked inwards at the tips.
    let claw = Form::Upright(0.45);
    for x in SIDES {
        y.skin(
            (x * 7.4, 0.0),
            claw,
            &[
                [-34.6, 0.6, 1.0],
                [-29.0, 1.8, 3.0],
                [-18.0, 2.3, 3.6],
                [-3.0, 2.3, 3.6],
                [0.0, 1.8, 3.0],
            ],
        );
        y.plate(
            &[
                v(x * 6.0, 0.0, -36.0),
                v(x * 9.2, 0.0, -28.0),
                v(x * 9.8, 0.0, -10.0),
                v(x * 8.6, 0.0, -10.0),
            ],
            0.9,
            p.accent,
        );
        for up in SIDES {
            y.plate(
                &[
                    v(x * 8.0, up * 3.4, -26.0),
                    v(x * 9.8, up * 1.4, -26.0),
                    v(x * 9.8, up * 1.4, -6.0),
                    v(x * 8.0, up * 3.4, -6.0),
                ],
                0.5,
                p.second,
            );
        }
    }
    y.skin(
        O,
        EDGE,
        &[[-14.0, 0.9, 0.8], [-9.0, 2.8, 2.2], [-3.0, 3.6, 2.9]],
    );
    y.visor(v(0.0, 2.6, -7.4), v(1.5, 0.34, 1.2));
    shroud(y, O, [9.6, 30.0], 6.0, 4.4);
    y.lamps(9.8, 0.0, 4.0);
    y.flag(5.6, 1.4, 19.0, 2.2);
    y.outfit(5.0);
}

pub(super) fn hathor(y: &mut Kit) {
    let p = y.p;
    // Disc: dished, with a boss in the middle.
    y.drum(
        O,
        &[
            (-31.0, 0.0),
            (-31.4, 4.0),
            (-31.6, 8.0),
            (-32.6, 11.6),
            (-31.6, 12.2),
            (-29.0, 12.2),
            (-28.0, 11.0),
            (-27.4, 4.0),
            (-27.4, 0.0),
        ],
        |s| match s {
            0 | 1 => p.second,
            2 | 3 => p.main,
            4 => p.accent,
            _ => p.dark,
        },
    );
    for spot in 0..12 {
        let out = Vec2::from_angle(spot as f32 * FRAC_PI_6).extend(0.0);
        y.plate(
            &[
                out * 4.4 + Vec3::Z * -31.8,
                out * 10.8 + Vec3::Z * -32.8,
                out * 10.8 + Vec3::Z * -31.6,
                out * 4.4 + Vec3::Z * -30.8,
            ],
            0.5,
            p.main,
        );
    }
    // Horns, rising from behind the disc.
    for x in SIDES {
        let at = (x * 14.0, 6.0);
        y.skin(
            at,
            EDGE,
            &[
                [-47.6, 0.9, 0.9],
                [-42.0, 2.0, 2.0],
                [-32.0, 2.4, 2.4],
                [-18.0, 2.4, 2.4],
                [-14.0, 1.6, 1.6],
            ],
        );
        y.plate(
            &[
                v(x * 4.4, 2.0, -18.0),
                v(x * 13.0, 5.4, -28.0),
                v(x * 13.0, 5.4, -18.0),
                v(x * 4.4, 2.0, -4.0),
            ],
            1.8,
            p.second,
        );
    }
    y.skin(
        O,
        EDGE,
        &[
            [-28.0, 4.4, 3.6],
            [-24.0, 5.6, 4.6],
            [8.0, 5.6, 4.6],
            [12.0, 6.4, 5.2],
        ],
    );
    chines(y, &[(-20.0, 5.6), (-10.0, 5.6), (2.0, 5.6)], 3.0, 2.2);
    shroud(y, O, [10.6, 40.0], 7.4, 6.0);
    y.visor(v(0.0, 4.4, -12.0), v(1.9, 0.44, 1.2));
    y.lamps(16.6, 6.0, -36.0);
    y.flag(6.9, 2.0, 26.0, 3.0);
    y.outfit(8.0);
}

pub(super) fn ozza(y: &mut Kit) {
    let p = y.p;
    y.skin(
        (0.0, -1.0),
        EDGE,
        &[
            [-55.0, 6.0, 2.8],
            [-51.0, 9.0, 6.0],
            [-39.0, 9.0, 6.0],
            [-36.0, 9.6, 6.0],
        ],
    );
    y.skin(
        O,
        EDGE,
        &[
            [-38.0, 9.6, 5.4],
            [-34.0, 11.0, 6.0],
            [8.0, 11.0, 6.0],
            [12.0, 9.6, 6.6],
        ],
    );
    // Overlapping shells; each hides the hinge of the next.
    let shell = Form::Outline(&[
        (1.0, -1.0),
        (1.0, -0.4),
        (0.66, 0.7),
        (0.24, 1.0),
        (-0.24, 1.0),
        (-0.66, 0.7),
        (-1.0, -0.4),
        (-1.0, -1.0),
    ]);
    for plate in 0..5 {
        let z = -36.0 + plate as f32 * 10.2;
        let tone = if plate % 2 == 0 {
            p.main
        } else {
            scaled(p.main, 0.86)
        };
        y.bare(
            (0.0, 7.6),
            shell,
            &[
                [z, 10.4, 1.9],
                [z + 0.8, 12.0, 2.6],
                [z + 10.0, 11.6, 2.3],
                [z + 11.4, 10.6, 1.8],
            ],
            tone,
        );
        y.band((0.0, 7.6), shell, [z + 1.4, 11.8, 2.5], p.accent);
    }
    y.plate(
        &[
            v(0.0, 9.6, -30.0),
            v(0.0, 9.6, 13.0),
            v(0.0, 11.4, 10.0),
            v(0.0, 11.0, -20.0),
        ],
        1.0,
        p.second,
    );
    y.skin(
        O,
        EDGE,
        &[
            [9.6, 8.0, 6.6],
            [14.0, 9.6, 7.4],
            [36.0, 9.6, 7.4],
            [37.0, 9.5, 7.3],
            [46.6, 8.6, 5.6],
        ],
    );
    y.visor(v(0.0, 3.4, -52.8), v(3.0, 0.6, 1.0));
    y.ports(v(10.4, -0.6, -14.0), Vec3::X, 14);
    y.ports(v(-10.4, -0.6, -14.0), Vec3::NEG_X, 14);
    y.lamps(12.2, 6.6, -30.0);
    y.flag(9.2, 1.8, 26.0, 3.4);
    y.outfit(3.0);
}

pub(super) fn theia(y: &mut Kit) {
    let p = y.p;
    // Visor: swept wings of armour with a slit along the front.
    y.plates(
        &[
            v(0.0, 3.0, -61.0),
            v(20.0, 3.0, -58.0),
            v(28.0, 3.0, -50.0),
            v(26.0, 3.0, -43.4),
            v(0.0, 3.0, -43.4),
        ],
        4.6,
        p.main,
    );
    y.plates(
        &[
            v(0.0, -3.0, -61.0),
            v(20.0, -3.0, -58.0),
            v(28.0, -3.0, -50.0),
            v(26.0, -3.0, -43.4),
            v(0.0, -3.0, -43.4),
        ],
        4.6,
        p.second,
    );
    y.plates(
        &[
            v(0.0, 0.0, -59.6),
            v(19.4, 0.0, -56.8),
            v(26.8, 0.0, -49.8),
            v(25.4, 0.0, -44.4),
            v(0.0, 0.0, -44.4),
        ],
        2.0,
        p.dark,
    );
    y.plates(
        &[
            v(2.0, 5.4, -58.6),
            v(19.0, 5.4, -56.0),
            v(24.0, 5.4, -51.0),
            v(2.0, 5.4, -54.6),
        ],
        0.4,
        p.accent,
    );
    for spot in 0..9 {
        let x = -16.0 + spot as f32 * 4.0;
        y.ports(v(x, 0.0, -59.9 + x.abs() * 0.15), Vec3::NEG_Z, 2);
    }
    y.skin(
        O,
        EDGE,
        &[
            [-46.0, 9.0, 5.4],
            [-40.0, 8.0, 6.4],
            [4.0, 8.0, 6.4],
            [10.0, 10.0, 7.0],
        ],
    );
    y.skin(
        O,
        EDGE,
        &[
            [8.0, 10.0, 6.6],
            [13.0, 12.0, 7.4],
            [40.0, 12.0, 7.4],
            [41.4, 11.8, 7.3],
            [51.0, 10.0, 6.0],
        ],
    );
    y.plates(
        &[
            v(7.0, 0.0, -40.0),
            v(17.0, 0.0, -44.0),
            v(17.0, 0.0, -38.0),
            v(7.4, 0.0, -18.0),
        ],
        3.0,
        p.second,
    );
    chines(y, &[(-28.0, 8.0), (-16.0, 8.0), (-2.0, 8.0)], 4.2, 3.2);
    y.visor(v(0.0, 6.0, -21.0), v(2.6, 0.6, 1.4));
    y.lamps(28.2, 3.0, -48.0);
    y.flag(11.4, 2.0, 28.0, 4.0);
    y.outfit(3.0);
}

pub(super) fn nike(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        EDGE,
        &[
            [-75.6, 2.4, 1.8],
            [-68.0, 6.4, 5.2],
            [-54.0, 8.4, 7.0],
            [12.0, 8.4, 7.0],
            [18.0, 9.6, 8.0],
        ],
    );
    // Wings folded upwards in three feathers, each a slab of armour.
    for x in SIDES {
        let mut last = (7.0f32, 0.0f32);
        for (feather, (reach, lift, z)) in [
            (14.0f32, 4.0f32, -24.0f32),
            (20.6, 9.0, -14.0),
            (25.4, 16.4, -4.0),
        ]
        .into_iter()
        .enumerate()
        {
            let tone = [p.main, scaled(p.main, 0.88), p.second][feather];
            let length = 58.0 - feather as f32 * 9.0;
            let (a, b) = (last, (reach, lift));
            y.plate(
                &[
                    v(x * a.0, a.1, z - 4.0),
                    v(x * b.0, b.1, z + 3.0),
                    v(x * b.0, b.1, z + length * 0.86),
                    v(x * a.0, a.1, z + length),
                ],
                3.8,
                tone,
            );
            y.plate(
                &[
                    v(x * b.0, b.1, z + 3.0),
                    v(x * (b.0 + 1.2), b.1 + 1.0, z + 5.0),
                    v(x * (b.0 + 1.2), b.1 + 1.0, z + length * 0.8),
                    v(x * b.0, b.1, z + length * 0.86),
                ],
                4.2,
                p.accent,
            );
            last = b;
        }
    }
    shroud(y, O, [15.6, 63.0], 11.0, 9.0);
    y.visor(v(0.0, 6.3, -42.0), v(2.8, 0.7, 1.6));
    chines(y, &[(-60.0, 7.6), (-47.0, 8.4), (-32.0, 8.4)], 4.6, 3.4);
    y.lamps(26.8, 17.2, 10.0);
    y.flag(10.5, -2.6, 38.0, 4.4);
    y.outfit(3.0);
}

pub(super) fn atla(y: &mut Kit) {
    let p = y.p;
    // Square keep standing on its corner.
    let keep = Form::Outline(&[
        (1.0, -0.14),
        (1.0, 0.14),
        (0.14, 1.0),
        (-0.14, 1.0),
        (-1.0, 0.14),
        (-1.0, -0.14),
        (-0.14, -1.0),
        (0.14, -1.0),
    ]);
    y.skin(
        O,
        keep,
        &[
            [-88.0, 5.0, 5.0],
            [-80.0, 10.0, 10.0],
            [-74.0, 11.4, 11.4],
            [-40.0, 11.4, 11.4],
            [-34.0, 15.0, 15.0],
        ],
    );
    y.skin(
        O,
        keep,
        &[
            [-36.0, 14.0, 14.0],
            [-32.0, 15.6, 15.6],
            [32.0, 15.6, 15.6],
            [38.0, 13.4, 13.4],
        ],
    );
    // Blades along the four edges, in overlapping lengths.
    for spot in 0..4 {
        let out = Vec2::from_angle(spot as f32 * FRAC_PI_2).extend(0.0);
        for piece in 0..4 {
            let z = -48.0 + piece as f32 * 20.0;
            let at = |r: f32, dz: f32| out * r + Vec3::Z * (z + dz);
            let tone = if piece % 2 == 0 { p.main } else { p.second };
            y.plate(
                &[
                    at(14.0, 1.0),
                    at(23.0, 0.0),
                    at(27.0, 6.0),
                    at(27.0, 20.4),
                    at(14.0, 21.0),
                ],
                5.4,
                tone,
            );
            y.plate(
                &[at(23.4, 1.0), at(27.4, 6.4), at(27.4, 18.6), at(25.6, 18.6)],
                6.0,
                p.accent,
            );
        }
        let side = Vec2::from_angle(spot as f32 * FRAC_PI_2 + FRAC_PI_4).extend(0.0);
        y.gear(
            side * 10.9 + Vec3::Z * -8.0,
            side,
            Vec2::new(18.0, 7.0),
            1.0,
            14,
        );
    }
    shroud(y, O, [36.0, 74.0], 13.0, 13.0);
    y.visor(v(0.0, 10.6, -76.0), v(1.8, 0.9, 1.4));
    for x in SIDES {
        y.ports(v(x * 5.6, 5.8, -58.0), v(x, 1.0, 0.0).normalize(), 12);
    }
    y.lamps(27.8, 2.0, -40.0);
    y.flag(12.2, 3.0, 52.0, 5.0);
    y.outfit(3.0);
}
