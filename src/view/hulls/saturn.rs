//! Free Front hulls: girders, spheres and other people's machinery under mismatched paint.
//! Nothing is symmetrical unless it had to be. Stations follow the hull volumes in
//! `sim::yards::saturn`.

use super::kit::{CORNERS, Form, Kit, SIDES};
use super::{scaled, v};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_4, FRAC_PI_6, TAU};

const O: (f32, f32) = (0.0, 0.0);
const BOX: Form = Form::Box(0.2);

/// Crew cab: a box of salvaged plates with a lit front.
pub(super) fn cab(y: &mut Kit, center: Vec3, half: Vec3) {
    let (p, k) = (y.p, y.k);
    y.block(center, half * 0.94, scaled(p.main, 0.9));
    for axis in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y] {
        let along = Vec3::Z.cross(axis);
        let wide = half.dot(along.abs());
        let columns = ((half.z / (1.1 * k)) as usize).clamp(2, 6);
        for column in 0..columns {
            for row in SIDES {
                if y.dice.roll() < 0.2 {
                    continue;
                }
                let width = half.z * 2.0 / columns as f32;
                let z = -half.z + width * (column as f32 + 0.5);
                let thick = y.dice.range(0.05, 0.16) * k;
                let at = center
                    + axis * (half.dot(axis.abs()) * 0.95 + thick)
                    + along * row * wide * 0.45
                    + Vec3::Z * z;
                let size =
                    axis.abs() * thick * 1.6 + along.abs() * wide * 0.4 + Vec3::Z * width * 0.46;
                let tone = y.patch();
                y.block(at, size, tone);
            }
        }
    }
    for x in SIDES {
        y.gear(
            center + Vec3::X * x * half.x,
            Vec3::X * x,
            Vec2::new(half.z * 1.5, half.y * 1.3),
            0.7 * k,
            5,
        );
    }
    let front = center - Vec3::Z * half.z;
    y.visor(
        front + v(0.0, half.y * 0.34, 0.1),
        v(half.x * 0.7, half.y * 0.2, 0.2),
    );
    y.block(
        front - v(0.0, half.y * 0.4, 0.0),
        v(half.x * 0.6, half.y * 0.24, 0.5 * k),
        p.dark,
    );
    // Docking collar on the roof.
    y.s.machinery.at(
        super::on_surface(center + v(-half.x * 0.4, half.y, half.z * 0.5), Vec3::Y),
        |b| {
            b.lathe(
                &[
                    (0.0, 1.1 * k),
                    (0.7 * k, 1.1 * k),
                    (0.7 * k, 0.76 * k),
                    (0.3 * k, 0.76 * k),
                    (0.3 * k, 0.0),
                ],
                20,
                |s| {
                    if s > 2 { p.dark } else { p.metal }
                },
            );
        },
    );
}

/// Lattice spine with its bundle of pipes.
pub(super) fn spine(y: &mut Kit, (x, u): (f32, f32), z: [f32; 2], half: f32) {
    let (p, k) = (y.p, y.k);
    y.girder(v(x, u, z[0]), v(x, u, z[1]), half, scaled(p.accent, 0.8));
    for (index, angle) in [0.4f32, 1.9, 3.3, 4.9].into_iter().enumerate() {
        let at = Vec2::from_angle(angle) * half * 0.5;
        let tone = [p.metal, p.second, p.accent, p.dark][index];
        y.pipe(
            v(x + at.x, u + at.y, z[0]),
            v(x + at.x, u + at.y, z[1]),
            0.22 * k,
            tone,
        );
    }
}

/// Engine block: a cube of machinery with plates wherever somebody had time to fit one.
pub(super) fn engine(y: &mut Kit, center: Vec3, half: Vec3) {
    let (p, k) = (y.p, y.k);
    y.s.machinery.block(center, half * 0.92, 0.8 * k, p.metal);
    for axis in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y] {
        let along = Vec3::Z.cross(axis);
        let (deep, wide) = (half.dot(axis.abs()), half.dot(along.abs()));
        for (a, b) in CORNERS {
            if y.dice.roll() < 0.26 {
                continue;
            }
            let at =
                center + axis * deep * 0.95 + along * a * wide * 0.46 + Vec3::Z * b * half.z * 0.46;
            let size = axis.abs() * 0.2 * k + along.abs() * wide * 0.42 + Vec3::Z * half.z * 0.42;
            let tone = y.patch();
            y.block(at, size, tone);
        }
        y.gear(
            center + axis * deep * 0.93,
            axis,
            Vec2::new(half.z * 1.7, wide * 1.5),
            0.8 * k,
            10,
        );
    }
}

/// Engine in a round pressure shell, the kind chemical plants throw away.
pub(super) fn boiler(y: &mut Kit, center: Vec3, half: Vec3) {
    let (p, k) = (y.p, y.k);
    let (r, tone) = (half.x, y.patch());
    let (front, back) = (center.z - half.z, center.z + half.z);
    y.drum(
        (center.x, center.y),
        &[
            (front, 0.0),
            (front, r * 0.62),
            (front + r * 0.3, r * 0.94),
            (back - r * 0.24, r * 0.94),
            (back, r * 0.7),
            (back, 0.0),
        ],
        |segment| if segment == 2 { tone } else { p.dark },
    );
    for share in [-0.56f32, 0.0, 0.56] {
        let z = center.z + half.z * share;
        y.hoop(
            (center.x, center.y),
            [z - 0.5 * k, z + 0.5 * k],
            [r * 0.9, r * 1.02],
            28,
            p.metal,
        );
    }
    for spot in 0..10 {
        let out = Vec2::from_angle((spot as f32 + 0.5) * TAU / 10.0).extend(0.0);
        let along = Vec3::Z.cross(out);
        if y.dice.roll() < 0.3 {
            let at = center.with_z(0.0) + out * r * 0.98;
            y.pipe(
                at + Vec3::Z * (front + r * 0.3),
                at + Vec3::Z * (back - r * 0.3),
                0.26 * k,
                p.accent,
            );
        } else {
            let tone = y.patch();
            let z = center.z + half.z * y.dice.range(-0.36, 0.36);
            let at = |a: f32, b: f32| {
                center.with_z(z)
                    + out * r * 0.95
                    + along * a * r * 0.24
                    + Vec3::Z * b * half.z * 0.3
            };
            y.plate(
                &[at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)],
                0.34 * k,
                tone,
            );
        }
    }
}

/// Engine under eight sloped plates, somebody's idea of armour.
fn faceted(y: &mut Kit, center: Vec3, half: Vec3) {
    let (p, k) = (y.p, y.k);
    let (w, h, z) = (half.x, half.y, center.z);
    y.skin(
        (center.x, center.y),
        Form::Octagon,
        &[
            [z - half.z, w * 0.66, h * 0.66],
            [z - half.z * 0.62, w * 0.96, h * 0.96],
            [z + half.z * 0.5, w * 0.96, h * 0.96],
            [z + half.z, w * 0.74, h * 0.74],
        ],
    );
    for share in [-0.56f32, 0.44] {
        y.band(
            (center.x, center.y),
            Form::Octagon,
            [z + half.z * share, w * 0.95, h * 0.95],
            p.metal,
        );
    }
    for (x, u) in CORNERS {
        let edge = v(center.x + x * w * 0.7, center.y + u * h * 0.7, 0.0);
        y.pipe(
            edge + Vec3::Z * (z - half.z * 0.6),
            edge + Vec3::Z * (z + half.z * 0.5),
            0.3 * k,
            p.accent,
        );
    }
}

/// Cargo box with ribs, in whatever colour it was bought.
pub(super) fn container(y: &mut Kit, center: Vec3, half: Vec3) {
    let tone = y.patch();
    y.block(center, half * 0.96, tone);
    let ribs = (half.z / (0.9 * y.k)).max(2.0) as usize;
    for rib in 0..=ribs {
        let z = -half.z + half.z * 2.0 * rib as f32 / ribs as f32;
        y.block(
            center + Vec3::Z * z * 0.97,
            v(half.x, half.y, 0.13 * y.k),
            scaled(tone, 0.7),
        );
    }
}

pub(super) fn atlas(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 0.6, -14.0), v(3.0, 2.6, 4.4));
    spine(y, O, [-10.0, 8.6], 1.5);
    // Roll cage around the tanks, with rubber fenders at the corners.
    for z in [-3.0f32, 5.0] {
        let ring = [
            (7.4f32, 3.0f32),
            (3.4, 4.6),
            (-3.4, 4.6),
            (-7.4, 3.0),
            (-7.4, -3.0),
            (-3.4, -4.6),
            (3.4, -4.6),
            (7.4, -3.0),
        ];
        for spot in 0..ring.len() {
            let (a, b) = (ring[spot], ring[(spot + 1) % ring.len()]);
            y.pipe(v(a.0, a.1, z), v(b.0, b.1, z), 0.22, p.accent);
            y.pipe(v(a.0, a.1, -3.0), v(a.0, a.1, 5.0), 0.2, p.accent);
        }
    }
    for (x, u) in CORNERS {
        y.block(v(x * 7.2, u * 3.2, 1.0), v(0.5, 0.7, 2.6), p.dark);
        y.pipe(
            v(x * 1.4, u * 1.4, -3.0),
            v(x * 3.4, u * 4.6, -3.0),
            0.18,
            p.metal,
        );
        y.pipe(
            v(x * 1.4, u * 1.4, 5.0),
            v(x * 3.4, u * 4.6, 5.0),
            0.18,
            p.metal,
        );
    }
    engine(y, v(0.0, 0.0, 12.0), v(4.2, 4.2, 4.4));
    y.beam(
        v(-1.6, -1.8, -13.0),
        v(-1.6, -2.8, -13.0),
        Vec2::new(0.4, 2.0),
        p.second,
    );
    y.block(v(1.6, -2.6, -14.4), v(0.9, 0.7, 2.4), p.second);
    y.lamps(3.2, 2.2, -16.0);
    y.flag(3.1, 0.7, -11.0, 1.7);
    y.outfit(8.0);
}

pub(super) fn telesto(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 0.0, -17.0), v(3.4, 3.0, 6.4));
    spine(y, O, [-11.0, 11.0], 1.6);
    // The dish: open mesh on eight ribs, aimed ahead.
    let hub = v(8.4, 3.0, -4.6);
    y.girder(v(1.0, 0.6, -3.0), hub, 0.6, p.metal);
    for rib in 0..8 {
        let out = Vec2::from_angle(rib as f32 * FRAC_PI_4).extend(0.0);
        let next = Vec2::from_angle((rib + 1) as f32 * FRAC_PI_4).extend(0.0);
        let curve = |dir: Vec3, t: f32| hub + dir * 4.4 * t + Vec3::Z * (-0.4 - 2.0 * t * t);
        for step in 0..4 {
            let (a, b) = (step as f32 / 4.0, (step + 1) as f32 / 4.0);
            y.pipe(curve(out, a), curve(out, b), 0.09, p.accent);
            y.plate(
                &[
                    curve(out, a + 0.02),
                    curve(out, b),
                    curve(next, b),
                    curve(next, a + 0.02),
                ],
                0.06,
                scaled(p.main, 1.1),
            );
        }
        y.pipe(curve(out, 1.0), curve(next, 1.0), 0.12, p.second);
    }
    y.pipe(hub, hub - Vec3::Z * 4.6, 0.12, p.metal);
    y.ball(hub - Vec3::Z * 4.6, 0.42, p.accent);
    container(y, v(-6.0, 1.0, -3.0), v(2.4, 2.4, 5.0));
    y.beam(
        v(-1.4, 0.0, -3.0),
        v(-4.0, 0.6, -3.0),
        Vec2::new(0.7, 1.8),
        p.metal,
    );
    boiler(y, v(0.0, 0.0, 15.6), v(4.6, 4.6, 5.0));
    y.block(v(0.0, 3.2, -18.0), v(0.8, 0.6, 3.0), p.second);
    y.lamps(3.7, 1.6, -21.0);
    y.flag(3.55, -0.8, -14.0, 1.9);
    y.outfit(9.0);
}

pub(super) fn helene(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 0.8, -28.0), v(4.2, 3.6, 5.4));
    spine(y, O, [-23.0, -3.0], 1.9);
    // Spin drum: a wheel of eight cabins with a cannon on every roof.
    y.hoop(O, [-2.6, 6.6], [2.4, 6.6], 32, p.metal);
    for spot in 0..8 {
        let out = Vec2::from_angle((spot as f32 + 0.5) * FRAC_PI_4).extend(0.0);
        let along = Vec3::Z.cross(out);
        let tone = y.patch();
        let at = |r: f32, a: f32, z: f32| out * r + along * a + Vec3::Z * z;
        y.plate(
            &[
                at(7.6, -3.0, -3.4),
                at(7.6, 3.0, -3.4),
                at(7.6, 3.0, 7.4),
                at(7.6, -3.0, 7.4),
            ],
            1.5,
            tone,
        );
        y.ports(out * 8.4 + Vec3::Z * 5.0, out, 5);
        y.ports(out * 8.4 + Vec3::Z * -1.2, out, 5);
        y.pipe(at(6.8, 3.2, -3.0), at(6.8, 3.2, 7.0), 0.26, p.accent);
    }
    y.pipe(v(0.0, 0.0, 6.0), v(0.0, 0.0, 14.0), 2.0, p.metal);
    boiler(y, v(0.0, 0.0, 20.0), v(5.6, 5.6, 7.0));
    y.lamps(4.5, 3.0, -31.0);
    y.flag(4.35, 0.6, -25.0, 2.1);
    y.outfit(4.0);
}

pub(super) fn polydeuces(y: &mut Kit) {
    let p = y.p;
    for x in [10.0f32, -10.0] {
        cab(y, v(x, 0.6, -28.0), v(4.4, 3.8, 8.0));
        spine(y, (x, 0.0), [-20.6, 13.6], 2.1);
        faceted(y, v(x, 0.0, 22.0), v(5.4, 5.4, 9.0));
    }
    // The weld: one box beam, one lattice, and a walkway somebody lit.
    container(y, v(0.0, 0.0, -10.0), v(8.0, 2.4, 3.4));
    for z in [6.0f32, 24.0] {
        y.girder(v(-8.6, 0.0, z), v(8.6, 0.0, z), 1.3, p.accent);
    }
    y.pipe(v(-6.0, 1.0, -28.0), v(6.0, 1.0, -28.0), 1.0, p.second);
    y.ports(v(0.0, 1.0, -29.05), Vec3::NEG_Z, 7);
    y.lamps(14.7, 3.0, -33.0);
    y.flag(14.55, -0.6, -24.0, 2.4);
    y.outfit(4.0);
}

pub(super) fn calypso(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 0.8, -44.0), v(5.4, 4.6, 7.4));
    spine(y, O, [-37.0, 27.0], 2.5);
    // Gun belts in the gaps between the spheres.
    for z in [-17.0f32, 1.0] {
        y.hoop(O, [z - 1.9, z + 1.9], [7.6, 9.2], 24, p.second);
        y.hoop(O, [z - 0.5, z + 0.5], [9.0, 9.5], 24, p.accent);
        for spot in 0..6 {
            let out = Vec2::from_angle(spot as f32 * FRAC_PI_3 + FRAC_PI_6).extend(0.0);
            y.beam(
                out * 2.6 + Vec3::Z * z,
                out * 7.8 + Vec3::Z * z,
                Vec2::new(0.6, 0.9),
                p.metal,
            );
            let tone = y.patch();
            y.block(out * 9.2 + Vec3::Z * z, v(1.0, 1.0, 1.6), tone);
        }
    }
    // Transfer lines along the top.
    for x in [-1.6f32, 0.0, 1.6] {
        y.pipe(
            v(x, 3.4, -36.0),
            v(x, 3.4, 28.0),
            0.34,
            if x == 0.0 { p.accent } else { p.metal },
        );
    }
    boiler(y, v(0.0, 0.0, 35.0), v(7.4, 7.4, 9.0));
    y.lamps(5.7, 3.6, -48.0);
    y.flag(5.55, 0.4, -40.0, 2.7);
    y.outfit(4.0);
}

pub(super) fn janus(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 0.0, -54.0), v(7.0, 6.0, 9.0));
    // The same cab, turned around and bolted to the other end.
    y.block(v(0.0, 0.0, 54.0), v(6.7, 5.7, 8.6), scaled(p.second, 1.1));
    for x in SIDES {
        for row in SIDES {
            for column in 0..3 {
                let tone = y.patch();
                y.block(
                    v(x * 6.8, row * 2.8, 48.6 + column as f32 * 5.4),
                    v(0.3, 2.4, 2.4),
                    tone,
                );
            }
        }
        y.ports(v(x * 7.15, 0.0, 54.0), Vec3::X * x, 9);
    }
    y.visor(v(0.0, 2.2, 63.0), v(4.8, 1.0, 0.2));
    spine(y, O, [-45.6, 45.6], 3.0);
    container(y, v(0.0, 0.0, 10.0), v(12.0, 3.0, 4.0));
    for x in [17.0f32, -17.0] {
        faceted(y, v(x, 0.0, 12.0), v(5.6, 5.6, 11.0));
        for z in [4.0f32, 18.0] {
            y.girder(
                v(x.signum() * 2.6, 0.0, z - 6.0),
                v(x.signum() * 12.0, 0.0, z),
                1.0,
                p.accent,
            );
        }
    }
    y.lamps(7.3, 4.6, -60.0);
    y.flag(7.2, 0.4, -50.0, 3.4);
    y.outfit(4.0);
}

pub(super) fn epimetheus(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 0.0, -60.0), v(8.4, 7.0, 10.0));
    spine(y, O, [-50.6, 37.0], 3.8);
    // Four galleries in a square, corner towers, spokes to the spine.
    for spot in 0..4 {
        let out = Vec2::from_angle(spot as f32 * FRAC_PI_2).extend(0.0);
        let along = Vec3::Z.cross(out);
        for bay in 0..6 {
            let a = (bay as f32 - 2.5) * 6.6;
            let tone = y.patch();
            y.block(
                out * 24.0 + along * a - Vec3::Z * 10.0,
                out.abs() * 3.4 + along.abs() * 3.1 + Vec3::Z * 6.2,
                tone,
            );
        }
        y.ports(out * 27.5 + along * 7.4 - Vec3::Z * 13.4, out, 9);
        y.ports(out * 27.5 - along * 7.4 - Vec3::Z * 13.4, out, 9);
        y.pipe(
            out * 3.4 - Vec3::Z * 10.0,
            out * 21.0 - Vec3::Z * 10.0,
            1.5,
            p.metal,
        );
        y.girder(
            out * 3.4 + Vec3::Z * 6.0,
            out * 21.0 - Vec3::Z * 6.0,
            0.8,
            p.accent,
        );
        let corner = (out + along) * 22.4 - Vec3::Z * 10.0;
        y.ball(corner, 4.6, scaled(p.second, 1.1));
        y.hoop(
            (corner.x, corner.y),
            [-11.2, -8.8],
            [4.0, 5.0],
            24,
            p.accent,
        );
    }
    engine(y, v(0.0, 0.0, 48.0), v(11.0, 11.0, 12.0));
    y.lamps(8.7, 5.4, -66.0);
    y.flag(8.6, 0.6, -55.0, 4.0);
    y.outfit(4.0);
}

pub(super) fn methone(y: &mut Kit) {
    let p = y.p;
    // The gun is the ship; the rest hangs from it.
    engine(y, v(0.0, 0.0, 10.4), v(3.6, 3.6, 4.4));
    cab(y, v(0.0, -2.4, -4.0), v(2.4, 2.0, 6.0));
    for z in [-8.0f32, -3.0, 1.6] {
        for x in SIDES {
            y.pipe(v(x * 1.7, -0.6, z), v(x * 0.7, 1.4, z + 0.6), 0.2, p.accent);
        }
        y.block(v(0.0, 1.8, z), v(1.5, 1.5, 0.5), p.second);
    }
    y.block(v(0.0, 3.3, -1.0), v(0.7, 0.4, 5.0), p.dark);
    y.pipe(v(0.9, 2.6, -14.0), v(0.9, 2.6, 7.0), 0.18, p.metal);
    y.block(v(0.0, -3.4, -8.6), v(0.9, 0.7, 1.8), p.second);
    y.lamps(2.6, -1.6, -9.0);
    y.flag(3.7, 0.2, 10.2, 1.7);
    y.outfit(28.0);
}

pub(super) fn anthe(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 0.0, -19.0), v(3.4, 2.8, 5.4));
    spine(y, O, [-13.8, 9.6], 1.9);
    // Derrick: four legs, two rings of bracing, a drilling table that became a gun table.
    for (x, z) in [(1.0f32, 1.0f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        y.pipe(
            v(x * 3.8, 0.4, -4.0 + z * 6.0),
            v(x * 1.9, 6.6, -4.0 + z * 2.8),
            0.28,
            p.accent,
        );
        y.pipe(
            v(x * 1.6, 0.4, -4.0 + z * 5.0),
            v(x * 3.8, 0.4, -4.0 + z * 6.0),
            0.24,
            p.metal,
        );
    }
    for (u, w, d) in [(2.4f32, 3.2f32, 5.0f32), (4.6, 2.5, 3.8)] {
        for (a, b) in [
            ((1.0f32, 1.0f32), (-1.0f32, 1.0f32)),
            ((-1.0, 1.0), (-1.0, -1.0)),
            ((-1.0, -1.0), (1.0, -1.0)),
            ((1.0, -1.0), (1.0, 1.0)),
        ] {
            y.pipe(
                v(a.0 * w, u, -4.0 + a.1 * d),
                v(b.0 * w, u, -4.0 + b.1 * d),
                0.18,
                p.metal,
            );
        }
    }
    y.pipe(v(0.0, 1.0, -4.0), v(0.0, 7.0, -4.0), 0.9, p.second);
    y.block(v(0.0, 7.4, -4.0), v(2.4, 1.1, 3.6), p.main);
    faceted(y, v(0.0, 0.0, 15.0), v(4.8, 4.8, 5.8));
    y.lamps(3.65, 1.6, -22.0);
    y.flag(3.5, -0.8, -16.6, 1.9);
    y.outfit(4.0);
}

pub(super) fn pallene(y: &mut Kit) {
    let p = y.p;
    // Four rails, wide apart, tied by square frames.
    for (x, u) in CORNERS {
        y.pipe(
            v(x * 2.4, u * 2.4, -40.4),
            v(x * 2.4, u * 2.4, 14.0),
            0.4,
            p.metal,
        );
    }
    for frame in 0..10 {
        let z = -39.0 + frame as f32 * 5.6;
        let tone = if frame % 3 == 0 { p.accent } else { p.second };
        for (x, u) in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            y.block(
                v(x * 2.5, u * 2.5, z),
                v(
                    if x == 0.0 { 2.9 } else { 0.36 },
                    if u == 0.0 { 2.9 } else { 0.36 },
                    0.5,
                ),
                tone,
            );
        }
    }
    cab(y, v(0.0, -6.0, -4.0), v(4.0, 2.8, 8.0));
    for z in [-9.0f32, 1.0] {
        y.block(v(0.0, -3.2, z), v(2.4, 0.6, 1.4), p.metal);
    }
    boiler(y, v(0.0, 0.0, 20.0), v(6.0, 6.0, 7.0));
    y.lamps(4.2, -4.6, -10.8);
    y.flag(4.15, -6.4, -0.6, 2.2);
    y.outfit(44.0);
}

pub(super) fn narvi(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 0.0, -38.0), v(5.4, 4.6, 8.0));
    spine(y, O, [-30.4, 22.0], 2.9);
    // Jibs, one each way, with a counterweight tank on the far side.
    for (x, u, z) in [(-1.0f32, 1.0f32, -12.0f32), (1.0, -1.0, 4.0)] {
        let head = v(x * 10.6, u * 6.0, z);
        y.girder(
            v(x * 2.0, u * 1.0, z),
            v(x * 7.6, u * 4.8, z),
            1.2,
            p.accent,
        );
        y.pipe(
            v(0.0, u * 6.0, z + 6.0),
            head + v(0.0, u * 1.6, 2.0),
            0.22,
            p.metal,
        );
        y.pipe(
            v(0.0, u * 6.0, z - 6.0),
            head + v(0.0, u * 1.6, -2.0),
            0.22,
            p.metal,
        );
        y.girder(
            v(0.0, u * 2.6, z + 6.0),
            v(0.0, u * 6.4, z + 6.0),
            0.5,
            p.accent,
        );
        y.girder(
            v(0.0, u * 2.6, z - 6.0),
            v(0.0, u * 6.4, z - 6.0),
            0.5,
            p.accent,
        );
        let tone = y.patch();
        y.block(head, v(3.4, 2.5, 5.4), tone);
        y.gear(
            head - Vec3::Y * u * 2.5,
            Vec3::NEG_Y * u,
            Vec2::new(8.0, 5.0),
            0.8,
            9,
        );
    }
    faceted(y, v(0.0, 0.0, 30.0), v(7.4, 7.4, 8.4));
    y.lamps(5.7, 3.4, -43.0);
    y.flag(5.55, -1.0, -33.0, 2.8);
    y.outfit(4.0);
}

pub(super) fn kiviuq(y: &mut Kit) {
    let p = y.p;
    // Coilgun: thirteen drums on a tube.
    y.bare(
        (0.0, 3.0),
        Form::Round(12),
        &[[-58.0, 1.9, 1.9], [20.0, 1.9, 1.9]],
        p.metal,
    );
    for coil in 0..13 {
        let z = -57.0 + coil as f32 * 6.0;
        let tone = match coil % 4 {
            0 => p.accent,
            2 => p.second,
            _ => scaled(p.main, 0.85),
        };
        y.hoop((0.0, 3.0), [z - 1.6, z + 1.6], [1.8, 3.4], 24, tone);
        y.block(v(0.0, 6.5, z), v(0.7, 0.5, 1.3), p.dark);
    }
    y.pipe(v(1.2, 7.0, -57.0), v(1.2, 7.0, 20.0), 0.3, p.accent);
    cab(y, v(0.0, -5.0, -26.0), v(5.0, 3.8, 11.0));
    for z in [-34.0f32, -26.0, -18.0] {
        y.block(v(0.0, -1.0, z), v(1.8, 1.1, 1.0), p.metal);
    }
    spine(y, O, [2.0, 28.0], 3.0);
    // Ore hopper: a funnel with its mouth up, feeding sideways.
    y.plate(
        &[
            v(5.6, -7.0, -2.6),
            v(14.8, -7.0, -2.6),
            v(14.8, 5.6, -2.6),
            v(5.6, 5.6, -2.6),
        ],
        0.7,
        p.main,
    );
    y.plate(
        &[
            v(5.6, -7.0, 14.6),
            v(14.8, -7.0, 14.6),
            v(14.8, 5.6, 14.6),
            v(5.6, 5.6, 14.6),
        ],
        0.7,
        p.second,
    );
    y.block(v(10.0, -0.8, 6.0), v(4.8, 6.2, 8.6), scaled(p.main, 0.84));
    for z in [0.0f32, 6.0, 12.0] {
        y.block(v(14.9, -0.8, z), v(0.3, 6.0, 0.5), p.accent);
    }
    y.pipe(v(6.0, 1.0, 6.0), v(1.0, 2.0, 6.0), 1.3, p.metal);
    faceted(y, v(0.0, 0.0, 37.0), v(9.0, 9.0, 10.0));
    y.lamps(5.3, -2.6, -35.0);
    y.flag(5.2, -5.0, -19.6, 3.0);
    y.outfit(6.0);
}

pub(super) fn skathi(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 0.0, -60.0), v(8.0, 7.0, 13.0));
    spine(y, O, [-47.4, 33.6], 4.6);
    container(y, v(0.0, 0.0, -4.0), v(22.0, 3.0, 4.6));
    for x in SIDES {
        // Prongs: gun platform, girder, and a tie back to the bow.
        let head = v(x * 20.0, 0.0, -32.0);
        y.girder(v(x * 20.0, 0.0, -4.0), head, 2.6, p.accent);
        let tone = y.patch();
        y.block(head, v(5.3, 4.9, 10.8), tone);
        for column in 0..3 {
            let tone = y.patch();
            y.block(
                head + v(x * 5.4, 0.0, -7.0 + column as f32 * 7.0),
                v(0.5, 4.0, 3.2),
                tone,
            );
        }
        y.gear(
            head - Vec3::Y * 4.9,
            Vec3::NEG_Y,
            Vec2::new(18.0, 8.0),
            1.0,
            14,
        );
        y.pipe(
            v(x * 7.0, 2.0, -52.0),
            head + v(-x * 3.0, 1.0, -8.0),
            0.5,
            p.metal,
        );
        y.pipe(
            v(x * 7.0, -2.0, -52.0),
            head + v(-x * 3.0, -1.0, -8.0),
            0.5,
            p.metal,
        );
    }
    faceted(y, v(0.0, 0.0, 48.0), v(12.0, 12.0, 15.0));
    y.lamps(25.8, 3.0, -40.0);
    y.flag(8.2, 1.0, -52.0, 4.2);
    y.outfit(4.0);
}

pub(super) fn fornjot(y: &mut Kit) {
    let p = y.p;
    // Barrel in stepped sleeves, thickest at the breech.
    y.drum(
        O,
        &[
            (-94.0, 0.0),
            (-94.0, 4.4),
            (-90.0, 5.0),
            (-66.0, 5.0),
            (-65.0, 5.7),
            (-40.0, 5.7),
            (-39.0, 6.4),
            (13.0, 6.4),
            (15.0, 5.0),
            (15.0, 0.0),
        ],
        |s| match s {
            2 => p.metal,
            4 => p.main,
            6 => p.second,
            _ => p.accent,
        },
    );
    for ring in 0..8 {
        let z = -86.0 + ring as f32 * 10.0;
        let r = if z < -65.0 {
            5.0
        } else if z < -39.0 {
            5.7
        } else {
            6.4
        };
        y.hoop(O, [z - 1.0, z + 1.0], [r - 0.3, r + 0.8], 30, p.dark);
    }
    // Captain's gallery on the barrel's back.
    cab(y, v(0.0, 12.4, -36.0), v(9.0, 5.6, 18.0));
    for z in [-46.0f32, -26.0] {
        y.block(v(0.0, 6.6, z), v(4.0, 1.4, 2.6), p.metal);
    }
    // Trunnion ring that takes the recoil.
    y.hoop(O, [-11.0, -1.0], [6.0, 16.4], 28, scaled(p.main, 0.9));
    y.hoop(O, [-7.6, -4.4], [16.0, 17.0], 28, p.accent);
    for spot in 0..8 {
        let out = Vec2::from_angle((spot as f32 + 0.5) * FRAC_PI_4).extend(0.0);
        let tone = y.patch();
        y.plate(
            &[
                out * 6.0 + Vec3::Z * -1.0,
                out * 15.0 + Vec3::Z * -1.0,
                out * 6.6 + Vec3::Z * 14.0,
            ],
            1.0,
            tone,
        );
    }
    spine(y, O, [10.0, 53.0], 6.4);
    engine(y, v(0.0, 0.0, 66.0), v(14.0, 14.0, 14.0));
    y.lamps(9.4, 14.0, -50.0);
    y.flag(9.2, 11.6, -26.0, 5.0);
    y.outfit(4.0);
}

pub(super) fn paaliaq(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 0.8, -32.0), v(4.6, 4.0, 6.0));
    spine(y, O, [-26.4, 16.6], 2.1);
    for z in [-15.0f32, 2.0] {
        for x in [7.0f32, -7.0] {
            for u in [3.7f32, 0.0, -3.7] {
                container(y, v(x, u, z), v(3.3, 1.7, 7.3));
            }
            for corner in SIDES {
                y.pipe(
                    v(x + corner * 3.4, -5.8, z - 6.4),
                    v(x + corner * 3.4, 5.8, z - 6.4),
                    0.2,
                    p.metal,
                );
                y.pipe(
                    v(x + corner * 3.4, -5.8, z + 6.4),
                    v(x + corner * 3.4, 5.8, z + 6.4),
                    0.2,
                    p.metal,
                );
            }
            y.beam(
                v(x.signum() * 1.8, 0.0, z),
                v(x.signum() * 4.0, 0.0, z),
                Vec2::new(1.0, 2.4),
                p.metal,
            );
        }
    }
    // Launch rails in front of the first stack.
    for x in [7.0f32, -7.0] {
        y.block(v(x, 0.0, -22.6), v(2.2, 5.4, 0.4), p.dark);
    }
    engine(y, v(0.0, 0.0, 24.0), v(6.0, 6.0, 7.6));
    y.lamps(4.85, 3.4, -36.0);
    y.flag(4.75, 0.2, -28.4, 2.3);
    y.outfit(3.0);
}

pub(super) fn tarvos(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 1.0, -50.0), v(6.4, 5.4, 9.0));
    spine(y, O, [-41.6, 25.6], 3.2);
    for (index, (x, u)) in [(13.0f32, 0.0f32), (-13.0, 0.0), (0.0, -12.0)]
        .into_iter()
        .enumerate()
    {
        let tone = [p.main, p.second, p.accent][index];
        y.drum(
            (x, u),
            &[
                (-26.0, 0.0),
                (-27.0, 2.0),
                (-27.0, 5.4),
                (-26.0, 6.0),
                (1.6, 6.0),
                (3.0, 5.0),
                (3.0, 0.0),
            ],
            |s| {
                if s == 3 { tone } else { p.metal }
            },
        );
        for spot in 0..8 {
            let at = Vec2::from_angle(spot as f32 * FRAC_PI_4) * 6.0;
            y.pipe(
                v(x + at.x, u + at.y, -25.0),
                v(x + at.x, u + at.y, 1.0),
                0.3,
                p.dark,
            );
        }
        for z in [-23.0f32, -12.0, -1.0] {
            y.hoop((x, u), [z - 0.6, z + 0.6], [5.6, 6.5], 28, p.metal);
        }
        let inward = v(-x, -u, 0.0).normalize();
        for z in [-20.0f32, -4.0] {
            y.beam(
                v(x, u, z) + inward * 5.6,
                inward * -2.6 + Vec3::Z * z,
                Vec2::new(1.0, 1.6),
                p.accent,
            );
        }
    }
    boiler(y, v(0.0, 0.0, 36.0), v(9.0, 9.0, 11.0));
    y.lamps(6.7, 4.0, -56.0);
    y.flag(6.55, 0.2, -44.6, 3.2);
    y.outfit(4.0);
}

pub(super) fn ymir(y: &mut Kit) {
    let p = y.p;
    // The rock itself: grey-brown, lumpy, wider than anything a yard would build.
    y.boulder(
        v(0.0, 0.0, -38.0),
        v(24.6, 21.6, 33.0),
        0.2,
        [0.34, 0.31, 0.27],
    );
    // Machinery set into it: portal in front, a belt, a lookout and a dock.
    y.hoop(O, [-73.0, -58.0], [16.0, 19.6], 26, p.metal);
    y.block(v(0.0, 0.0, -66.0), v(17.0, 9.0, 6.4), scaled(p.main, 0.86));
    for x in [-15.0f32, -5.0, 5.0, 15.0] {
        for u in [6.0f32, -6.0] {
            y.hoop((x, u), [-72.8, -70.0], [1.6, 2.7], 18, p.accent);
        }
    }
    for angle in [0.35f32, 1.2, 2.3, 3.5, 4.4, 5.6] {
        let out = Vec2::from_angle(angle);
        let at = (out * Vec2::new(23.6, 20.8)).extend(-38.0);
        let tone = y.patch();
        y.block(at, v(3.4, 3.0, 6.4), tone);
        y.ports(at + (out * 3.2).extend(-1.0), out.extend(0.0), 5);
    }
    for (x, u) in [(-8.0f32, 1.0f32), (4.0, -1.0)] {
        y.block(
            v(x, u * 20.6, if u > 0.0 { -44.0 } else { -40.0 }),
            v(5.4, 3.0, 6.0),
            p.second,
        );
    }
    y.block(v(6.0, 21.0, -30.0), v(3.0, 3.4, 3.0), p.main);
    for x in SIDES {
        y.block(v(x * 24.0, 4.0, -34.0), v(2.8, 2.4, 4.0), p.second);
        y.block(v(x * 23.6, 0.0, -44.0), v(2.6, 2.4, 3.0), p.main);
        y.block(v(x * 22.4, -8.0, -20.0), v(2.8, 2.4, 3.0), p.main);
        y.block(v(x * 14.0, 18.2, -20.0), v(2.6, 3.0, 3.0), p.main);
        y.block(v(x * 14.0, -18.2, -56.0), v(2.6, 3.0, 3.0), p.main);
    }
    spine(y, O, [-10.0, 34.6], 6.4);
    engine(y, v(0.0, 0.0, 52.0), v(14.0, 14.0, 18.0));
    y.lamps(27.4, 4.6, -40.0);
    y.flag(13.7, 2.0, 50.0, 5.0);
    y.outfit(3.0);
}

pub(super) fn fenrir(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 2.0, -86.0), v(10.0, 8.0, 14.0));
    // Jaw: two swept plates under the cab.
    for x in SIDES {
        y.plate(
            &[
                v(x * 3.0, -6.0, -104.0),
                v(x * 9.0, -4.0, -96.0),
                v(x * 9.0, -6.0, -74.0),
                v(x * 5.0, -8.4, -74.0),
            ],
            1.4,
            p.second,
        );
    }
    spine(y, (0.0, 4.0), [-73.0, 45.6], 5.2);
    // Ribs: arched arms, and from each hangs a rack.
    for z in [-56.0f32, -34.0, -12.0, 10.0] {
        for x in SIDES {
            let arch = [v(x * 4.0, 8.0, z), v(x * 11.0, 9.6, z), v(x * 17.0, 7.0, z)];
            y.beam(arch[0], arch[1], Vec2::new(1.1, 1.8), p.accent);
            y.beam(arch[1], arch[2], Vec2::new(1.1, 1.8), p.accent);
            y.beam(
                v(x * 5.0, 1.0, z),
                v(x * 11.0, -1.0, z),
                Vec2::new(0.8, 1.2),
                p.metal,
            );
            container(y, v(x * 16.0, -3.0, z), v(6.0, 9.0, 7.4));
            y.block(v(x * 22.2, -3.0, z), v(0.4, 8.2, 6.6), p.dark);
        }
    }
    faceted(y, v(0.0, 0.0, 62.0), v(15.0, 15.0, 17.0));
    y.lamps(10.4, 7.0, -96.0);
    y.flag(10.2, 1.6, -78.0, 5.4);
    y.outfit(4.0);
}

pub(super) fn pandora(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 0.4, -15.0), v(3.0, 2.8, 4.8));
    // Two ladders instead of one spine.
    for x in [2.6f32, -2.6] {
        y.girder(v(x, 0.0, -10.6), v(x, 0.0, 8.4), 1.0, p.accent);
        let tone = y.patch();
        y.block(v(x * 1.36, 0.0, 1.0), v(0.3, 1.8, 6.0), tone);
    }
    for z in [-6.0f32, 0.0, 6.0] {
        y.beam(
            v(-2.4, 0.0, z),
            v(2.4, 0.0, z),
            Vec2::new(0.4, 0.5),
            p.metal,
        );
    }
    engine(y, v(0.0, 0.0, 12.6), v(4.6, 3.8, 4.6));
    y.block(v(1.6, -2.7, -13.6), v(0.8, 0.5, 2.6), p.second);
    y.block(v(-1.6, -2.7, -15.0), v(0.9, 0.6, 2.8), p.metal);
    y.lamps(3.25, 1.8, -17.4);
    y.flag(3.1, -0.2, -12.4, 1.7);
    y.outfit(8.0);
}

pub(super) fn albiorix(y: &mut Kit) {
    let p = y.p;
    // Pressure sphere in gores, one repainted.
    y.ball(v(0.0, 0.0, -20.0), 6.5, scaled(p.main, 1.05));
    for gore in 0..6 {
        let turn = Quat::from_rotation_z(gore as f32 * FRAC_PI_3);
        let tone = if gore == 2 { p.accent } else { p.dark };
        y.s.machinery.at(
            Transform::from_xyz(0.0, 0.0, -20.0)
                .with_rotation(turn * Quat::from_rotation_y(FRAC_PI_2)),
            |b| {
                b.lathe(
                    &[(-0.24, 6.4), (-0.24, 6.72), (0.24, 6.72), (0.24, 6.4)],
                    36,
                    |_| tone,
                );
            },
        );
    }
    y.hoop(O, [-20.7, -19.3], [6.3, 7.0], 32, p.second);
    y.hoop(O, [-26.4, -24.6], [3.0, 4.6], 24, p.metal);
    y.visor(v(0.0, 2.6, -25.7), v(2.0, 0.7, 0.4));
    for (x, u) in CORNERS {
        y.block(v(x * 4.4, u * 4.4, -20.0), v(1.3, 1.3, 1.8), p.second);
        y.pipe(
            v(x * 4.0, u * 2.0, -15.0),
            v(x * 2.0, u * 1.8, -8.0),
            0.3,
            p.accent,
        );
    }
    spine(y, O, [-14.4, 10.0], 2.3);
    y.beam(
        v(0.0, -5.6, -18.0),
        v(0.0, -7.4, -18.0),
        Vec2::new(0.6, 3.0),
        p.accent,
    );
    y.block(v(0.0, -4.0, -8.0), v(0.7, 3.0, 1.0), p.metal);
    boiler(y, v(0.0, 0.0, 16.4), v(5.2, 5.2, 6.8));
    y.block(v(0.0, 6.4, -19.0), v(1.0, 0.6, 1.0), p.metal);
    y.lamps(7.2, 1.2, -20.0);
    y.flag(5.35, 0.8, 16.4, 2.1);
    y.outfit(20.0);
}

pub(super) fn siarnaq(y: &mut Kit) {
    let p = y.p;
    cab(y, v(0.0, 0.0, -33.0), v(5.4, 4.6, 6.4));
    spine(y, O, [-26.8, 18.4], 2.9);
    // Fractionating columns, each a different height, webbed with pipe.
    for (index, (x, z)) in [(6.4f32, -13.0f32), (-6.4, -13.0), (6.4, 3.0), (-6.4, 3.0)]
        .into_iter()
        .enumerate()
    {
        let (low, high) = [(-7.4f32, 10.2f32), (-8.2, 8.4), (-8.0, 9.8), (-6.6, 10.4)][index];
        let tone = [p.main, p.second, p.accent, p.main][index];
        let place = Transform::from_xyz(x, 0.0, z).with_rotation(Quat::from_rotation_x(-FRAC_PI_2));
        y.s.hull.at(place, |b| {
            b.lathe(
                &[
                    (low, 0.0),
                    (low, 1.9),
                    (low + 1.0, 2.6),
                    (high - 1.0, 2.6),
                    (high, 1.7),
                    (high, 0.0),
                ],
                24,
                |s| {
                    if s == 2 { tone } else { p.dark }
                },
            );
        });
        for step in 0..4 {
            let u = low + 2.6 + step as f32 * (high - low - 4.0) / 3.0;
            y.s.machinery.at(place, |b| {
                b.lathe(
                    &[
                        (u - 0.24, 2.5),
                        (u - 0.24, 2.95),
                        (u + 0.24, 2.95),
                        (u + 0.24, 2.5),
                    ],
                    24,
                    |_| p.metal,
                );
            });
        }
        y.beam(
            v(x.signum() * 2.6, 0.0, z),
            v(x.signum() * 4.4, 0.0, z),
            Vec2::new(1.0, 1.4),
            p.metal,
        );
    }
    for (a, b, u) in [
        (v(6.4, 0.0, -13.0), v(6.4, 0.0, 3.0), 6.6f32),
        (v(-6.4, 0.0, -13.0), v(-6.4, 0.0, 3.0), -5.4),
        (v(6.4, 0.0, -13.0), v(-6.4, 0.0, -13.0), 7.2),
        (v(-6.4, 0.0, 3.0), v(6.4, 0.0, 3.0), -6.8),
    ] {
        y.pipe(a + Vec3::Y * u, b + Vec3::Y * u, 0.42, p.accent);
        y.pipe(
            a + Vec3::Y * (u - 1.2),
            b + Vec3::Y * (u - 1.2),
            0.3,
            p.metal,
        );
    }
    boiler(y, v(0.0, 0.0, 26.0), v(7.0, 7.0, 8.0));
    y.lamps(5.7, 3.2, -37.0);
    y.flag(5.55, -0.8, -29.0, 2.6);
    y.outfit(3.0);
}

pub(super) fn erriapus(y: &mut Kit) {
    let p = y.p;
    // Flat deck of planks, bow ramp folded up.
    y.block(v(0.0, 0.0, -10.0), v(14.4, 2.2, 27.6), p.metal);
    for column in 0..5 {
        for row in 0..7 {
            if y.dice.roll() < 0.12 {
                continue;
            }
            let at = v((column as f32 - 2.0) * 5.8, 0.0, -34.0 + row as f32 * 8.0);
            for up in SIDES {
                let tone = y.patch();
                y.block(at + Vec3::Y * up * 2.35, v(2.7, 0.28, 3.7), tone);
            }
        }
    }
    y.plate(
        &[
            v(-13.0, -1.6, -38.2),
            v(13.0, -1.6, -38.2),
            v(11.6, 2.2, -39.0),
            v(-11.6, 2.2, -39.0),
        ],
        0.9,
        p.accent,
    );
    for x in SIDES {
        y.block(v(x * 14.7, 0.0, -10.0), v(0.5, 1.2, 27.0), p.second);
        for spot in 0..6 {
            y.block(
                v(x * 15.1, 0.0, -32.0 + spot as f32 * 9.0),
                v(0.4, 1.7, 1.2),
                p.dark,
            );
        }
    }
    cab(y, v(0.0, 5.4, -28.0), v(6.0, 2.9, 6.0));
    container(y, v(0.0, -5.0, -9.0), v(6.8, 2.5, 7.0));
    container(y, v(0.0, -5.0, 5.0), v(6.8, 2.5, 6.6));
    // Neck between the deck and the engine room.
    y.block(v(0.0, 0.0, 17.8), v(7.6, 2.0, 2.6), p.dark);
    engine(y, v(0.0, 0.0, 30.0), v(9.4, 6.4, 12.0));
    y.lamps(15.4, 1.6, -36.0);
    y.flag(9.6, 1.0, 29.0, 3.4);
    y.outfit(3.0);
}

pub(super) fn dione(y: &mut Kit) {
    let p = y.p;
    // Liner: smooth once, white once, now patched along the waterline.
    let hull = Form::Round(16);
    y.bare(
        O,
        hull,
        &[
            [-61.6, 2.4, 2.4],
            [-59.0, 5.8, 5.8],
            [-54.0, 8.0, 8.0],
            [18.0, 8.0, 8.0],
            [22.0, 5.2, 5.2],
        ],
        scaled(p.accent, 1.1),
    );
    for z in [-48.0f32, -30.0, -12.0, 6.0] {
        y.band(O, hull, [z, 8.0, 8.0], p.second);
    }
    for x in SIDES {
        for (row, u) in [2.4f32, 0.0, -2.4].into_iter().enumerate() {
            let out = v(x, u * 0.13, 0.0).normalize();
            for bay in 0..4 {
                y.ports(
                    out * 7.85 + v(0.0, u * 0.84, -39.0 + bay as f32 * 18.0),
                    out,
                    if row == 1 { 12 } else { 10 },
                );
            }
        }
        for patch in 0..5 {
            let z = -50.0 + patch as f32 * 15.0 + y.dice.range(-3.0, 3.0);
            let tone = y.patch();
            let out = v(x, -0.8, 0.0).normalize();
            let along = Vec3::Z.cross(out);
            let at = |a: f32, b: f32| out * 8.0 + along * a * 2.4 + Vec3::Z * (z + b * 4.6);
            y.plate(
                &[at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)],
                0.5,
                tone,
            );
        }
    }
    // Promenade deck, armoured over.
    y.skin(
        (0.0, 9.6),
        BOX,
        &[
            [-44.0, 2.6, 1.2],
            [-41.0, 4.0, 2.4],
            [-7.0, 4.0, 2.4],
            [-4.0, 2.6, 1.2],
        ],
    );
    y.visor(v(0.0, 10.4, -43.6), v(2.4, 0.6, 0.6));
    spine(y, O, [20.0, 37.6], 4.6);
    faceted(y, v(0.0, 0.0, 45.0), v(9.6, 9.6, 8.0));
    y.lamps(8.6, 2.0, -53.0);
    y.flag(9.8, 1.4, 45.0, 4.0);
    y.outfit(3.0);
}

pub(super) fn ijiraq(y: &mut Kit) {
    let p = y.p;
    // The hull on the slip: plated at the bow, still bare aft.
    y.skin(
        O,
        Form::Octagon,
        &[
            [-68.0, 3.4, 3.2],
            [-63.0, 7.6, 7.0],
            [-58.0, 8.6, 8.0],
            [-14.0, 8.6, 8.0],
            [-12.0, 8.2, 7.6],
        ],
    );
    for rib in 0..8 {
        y.hoop(
            O,
            [-10.0 + rib as f32 * 5.0, -8.8 + rib as f32 * 5.0],
            [6.8, 8.4],
            8,
            p.accent,
        );
    }
    y.pipe(v(0.0, 0.0, -13.0), v(0.0, 0.0, 33.0), 5.6, p.metal);
    y.visor(v(0.0, 5.4, -63.0), v(3.0, 0.8, 1.0));
    y.ports(v(8.5, 0.0, -40.0), Vec3::X, 16);
    y.ports(v(-8.5, 0.0, -40.0), Vec3::NEG_X, 16);
    // The dock around it: four box beams, five frames, and gantry cranes left where they were.
    for (x, u) in CORNERS {
        y.girder(
            v(x * 18.0, u * 16.0, -58.0),
            v(x * 18.0, u * 16.0, 34.0),
            2.1,
            p.accent,
        );
        for z in [-48.0f32, -14.0, 16.0] {
            let tone = y.patch();
            y.block(v(x * 18.6, u * 16.0, z), v(1.9, 2.3, 4.0), tone);
        }
    }
    for z in [-56.0f32, -34.0, -12.0, 10.0, 32.0] {
        for s in SIDES {
            y.beam(
                v(-16.0, s * 16.0, z),
                v(16.0, s * 16.0, z),
                Vec2::splat(0.7),
                p.metal,
            );
            y.beam(
                v(s * 18.0, -14.0, z),
                v(s * 18.0, 14.0, z),
                Vec2::splat(0.7),
                p.metal,
            );
            y.beam(
                v(s * 8.0, 0.0, z),
                v(s * 17.0, 0.0, z),
                Vec2::new(0.7, 0.9),
                p.second,
            );
        }
    }
    for (z, x) in [(-22.0f32, 6.0f32), (4.0, -7.0)] {
        y.block(v(x, 13.6, z), v(2.6, 1.8, 2.2), p.accent);
        y.pipe(v(x, 12.0, z), v(x, 8.4, z), 0.2, p.dark);
    }
    engine(y, v(0.0, 0.0, 46.0), v(14.0, 13.0, 14.0));
    y.lamps(20.4, 17.6, -56.0);
    y.flag(14.2, 1.6, 45.0, 5.0);
    y.outfit(3.0);
}

pub(super) fn surtur(y: &mut Kit) {
    let p = y.p;
    // Crucible for a bow: a thick cone of slag-stained plate with a glowing throat.
    let mouth = Form::Box(0.32);
    y.bare(
        O,
        mouth,
        &[
            [-101.6, 9.0, 7.4],
            [-98.0, 13.0, 11.0],
            [-90.0, 14.0, 12.0],
            [-68.0, 14.0, 12.0],
            [-65.0, 10.0, 9.0],
        ],
        scaled(p.main, 0.8),
    );
    for z in [-94.0f32, -82.0, -70.0] {
        y.band(O, mouth, [z, 14.0, 12.0], p.dark);
    }
    for x in SIDES {
        for spot in 0..4 {
            y.s.glow.block(
                v(x * 14.1, 0.0, -90.0 + spot as f32 * 6.0),
                v(0.1, 2.6, 1.2),
                0.05,
                [2.6, 0.7, 0.12],
            );
        }
    }
    spine(y, O, [-66.0, 7.0], 8.4);
    // Furnaces: four bell towers lying down, each with its own stack.
    for (index, (x, z)) in [
        (20.0f32, -36.0f32),
        (-20.0, -36.0),
        (20.0, 4.0),
        (-20.0, 4.0),
    ]
    .into_iter()
    .enumerate()
    {
        let tone = [p.main, p.second, p.second, p.main][index];
        y.block(v(x, 0.0, z), v(6.6, 10.4, 12.4), scaled(tone, 0.9));
        for rib in 0..5 {
            y.block(
                v(x, 0.0, z - 10.0 + rib as f32 * 5.0),
                v(7.0, 10.9, 0.8),
                p.metal,
            );
        }
        for u in [5.0f32, 0.0, -5.0] {
            y.s.glow.block(
                v(x + x.signum() * 6.7, u, z),
                v(0.1, 0.9, 3.4),
                0.05,
                [2.2, 0.55, 0.1],
            );
        }
        y.beam(
            v(x.signum() * 8.0, 0.0, z),
            v(x.signum() * 14.0, 0.0, z),
            Vec2::new(3.0, 5.0),
            p.accent,
        );
        y.pipe(
            v(x, -7.0, z + 11.0),
            v(x * 0.7, -9.0, z + 26.0),
            1.6,
            p.metal,
        );
    }
    y.skin(
        O,
        mouth,
        &[
            [6.0, 13.0, 12.0],
            [10.0, 18.0, 16.0],
            [72.0, 18.0, 16.0],
            [78.0, 15.0, 13.0],
        ],
    );
    for z in [22.0f32, 42.0, 62.0] {
        y.band(O, mouth, [z, 18.0, 16.0], p.dark);
    }
    cab(y, v(0.0, 20.0, 34.0), v(7.0, 5.0, 14.0));
    y.lamps(14.4, 8.0, -98.0);
    y.flag(17.9, 3.0, 32.0, 6.4);
    y.outfit(3.0);
}

pub(super) fn loge(y: &mut Kit) {
    let p = y.p;
    // Head of the hammer: laminated slabs on through-bolts.
    for layer in 0..4 {
        let z = -15.8 + layer as f32 * 1.8;
        let tone = [p.accent, p.main, p.second, p.main][layer];
        y.block(
            v(0.0, 0.0, z),
            v(5.0 - layer as f32 * 0.12, 4.6 - layer as f32 * 0.1, 0.82),
            tone,
        );
    }
    for (x, u) in CORNERS {
        y.pipe(
            v(x * 3.6, u * 3.2, -16.9),
            v(x * 3.6, u * 3.2, -8.6),
            0.42,
            p.dark,
        );
        y.beam(
            v(x * 3.4, u * 3.0, -9.0),
            v(x * 1.8, u * 1.6, -5.0),
            Vec2::new(0.4, 0.5),
            p.metal,
        );
    }
    cab(y, v(0.0, 0.0, -2.0), v(2.6, 2.4, 7.2));
    engine(y, v(0.0, 0.0, 9.6), v(3.8, 3.8, 4.0));
    y.lamps(5.3, 3.4, -11.0);
    y.flag(2.75, 0.4, -0.6, 1.5);
    y.outfit(2.0);
}

pub(super) fn hati(y: &mut Kit) {
    let p = y.p;
    // Plough: curved blade in five segments, scraped to bare metal along the edge.
    let curve = [
        (-10.0f32, -18.6f32),
        (-6.4, -20.8),
        (-2.4, -21.8),
        (2.4, -21.8),
        (6.4, -20.8),
        (10.0, -18.6),
    ];
    for (index, pair) in curve.windows(2).enumerate() {
        let [(x0, z0), (x1, z1)] = [pair[0], pair[1]];
        let tone = if index % 2 == 0 {
            p.main
        } else {
            scaled(p.main, 0.88)
        };
        y.plate(
            &[
                v(x0, -5.4, z0 - 1.4),
                v(x1, -5.4, z1 - 1.4),
                v(x1, 0.0, z1),
                v(x0, 0.0, z0),
            ],
            1.5,
            tone,
        );
        y.plate(
            &[
                v(x0, 0.0, z0),
                v(x1, 0.0, z1),
                v(x1, 5.4, z1 - 1.4),
                v(x0, 5.4, z0 - 1.4),
            ],
            1.5,
            tone,
        );
        for up in SIDES {
            y.plate(
                &[
                    v(x0, up * 5.0, z0 - 1.6),
                    v(x1, up * 5.0, z1 - 1.6),
                    v(x1, up * 6.0, z1 - 2.0),
                    v(x0, up * 6.0, z0 - 2.0),
                ],
                1.0,
                p.metal,
            );
        }
    }
    for x in [-7.0f32, -2.6, 2.6, 7.0] {
        for up in SIDES {
            y.beam(
                v(x, up * 3.0, -19.6),
                v(x * 0.5, up * 2.4, -14.0),
                Vec2::new(0.6, 0.6),
                p.accent,
            );
        }
        y.block(v(x, 0.0, -19.6), v(0.4, 4.4, 1.2), p.second);
    }
    cab(y, v(0.0, 0.0, -8.0), v(4.4, 3.6, 10.0));
    engine(y, v(0.0, 0.0, 12.0), v(5.6, 5.0, 8.6));
    y.lamps(10.2, 4.6, -18.4);
    y.flag(4.55, 0.2, -3.0, 2.2);
    y.outfit(3.0);
}

pub(super) fn skoll(y: &mut Kit) {
    let p = y.p;
    // Crusher drums: toothed rollers, each turned a little from the next.
    for (index, (x, u)) in [(0.0f32, 7.4f32), (7.0, -4.4), (-7.0, -4.4)]
        .into_iter()
        .enumerate()
    {
        y.drum(
            (x, u),
            &[
                (-46.0, 0.0),
                (-46.0, 3.6),
                (-44.6, 4.8),
                (-31.0, 4.8),
                (-29.8, 3.6),
                (-29.8, 0.0),
            ],
            |_| p.metal,
        );
        for ring in 0..5 {
            for tooth in 0..8 {
                let turn = (tooth as f32 + ring as f32 * 0.5 + index as f32 * 0.3) * FRAC_PI_4;
                let out = Vec2::from_angle(turn);
                let z = -43.4 + ring as f32 * 2.8;
                let base = v(x, u, z) + (out * 4.6).extend(0.0);
                y.s.hull.at(super::on_surface(base, out.extend(0.0)), |b| {
                    b.lathe(
                        &[(0.0, 0.0), (0.0, 0.95), (1.5, 0.2), (1.5, 0.0)],
                        5,
                        |_| if tooth % 3 == 0 { p.accent } else { p.main },
                    );
                });
            }
        }
        y.pipe(v(x, u, -30.0), v(x * 0.6, u * 0.6, -24.0), 2.6, p.dark);
    }
    y.block(v(0.0, 0.0, -28.4), v(8.0, 7.6, 1.6), p.second);
    cab(y, v(0.0, 0.0, -11.0), v(6.4, 6.0, 16.0));
    spine(y, O, [3.0, 13.0], 3.6);
    faceted(y, v(0.0, 0.0, 24.0), v(8.4, 8.4, 13.0));
    y.lamps(8.4, 5.0, -28.4);
    y.flag(6.55, 0.4, -2.0, 3.0);
    y.outfit(3.0);
}

pub(super) fn bestla(y: &mut Kit) {
    let p = y.p;
    y.block(v(0.0, 0.0, -50.0), v(10.8, 9.8, 4.6), p.second);
    for x in [-7.0f32, 0.0, 7.0] {
        for u in [-6.0f32, 0.0, 6.0] {
            let tone = y.patch();
            y.block(v(x, u, -54.6), v(3.2, 2.7, 0.7), tone);
        }
    }
    spine(y, O, [-46.0, 24.0], 5.8);
    y.block(v(0.0, 0.0, -13.0), v(4.8, 6.4, 22.0), scaled(p.metal, 0.9));
    // Holds: open cages heaped with rock.
    for z in [-32.0f32, -10.0, 12.0] {
        for x in SIDES {
            let center = v(x * 12.0, 0.0, z);
            y.boulder(center, v(4.4, 6.8, 7.8), 0.26, [0.36, 0.32, 0.27]);
            for (a, b) in CORNERS {
                y.pipe(
                    center + v(a * 5.2, b * 8.2, -9.2),
                    center + v(a * 5.2, b * 8.2, 9.2),
                    0.42,
                    p.accent,
                );
            }
            for end in [-9.2f32, 0.0, 9.2] {
                for s in SIDES {
                    y.pipe(
                        center + v(-5.2, s * 8.2, end),
                        center + v(5.2, s * 8.2, end),
                        0.36,
                        p.metal,
                    );
                    y.pipe(
                        center + v(s * 5.2, -8.2, end),
                        center + v(s * 5.2, 8.2, end),
                        0.36,
                        p.metal,
                    );
                }
            }
            let tone = y.patch();
            y.block(center + v(x * 5.2, 0.0, 0.0), v(0.5, 2.2, 3.0), tone);
            y.block(center + v(0.0, -8.0, 0.0), v(2.2, 0.5, 3.0), p.second);
        }
    }
    engine(y, v(0.0, 0.0, 36.0), v(10.0, 10.0, 13.0));
    y.lamps(11.2, 7.0, -49.0);
    y.flag(10.2, 1.4, 35.0, 3.8);
    y.outfit(3.0);
}

pub(super) fn bergelmir(y: &mut Kit) {
    let p = y.p;
    // Cutter head: a shallow cone with spiral arms and picks.
    y.drum(
        O,
        &[
            (-65.0, 0.0),
            (-64.4, 6.0),
            (-62.0, 15.0),
            (-59.0, 20.0),
            (-53.0, 20.6),
            (-51.4, 18.0),
            (-51.4, 0.0),
        ],
        |s| match s {
            0 | 1 => p.metal,
            2 => p.second,
            3 => p.main,
            _ => p.dark,
        },
    );
    for arm in 0..6 {
        for step in 0..7 {
            let r = 3.4 + step as f32 * 2.5;
            let turn = arm as f32 * TAU / 6.0 + step as f32 * 0.13;
            let out = Vec2::from_angle(turn);
            let z = -65.2 + (r / 20.0).powi(2) * 4.4;
            y.block((out * r).extend(z), v(1.1, 1.1, 0.9), p.accent);
            if step % 2 == 1 {
                y.s.machinery.at(
                    super::on_surface((out * r).extend(z - 0.8), Vec3::NEG_Z),
                    |b| {
                        b.lathe(
                            &[(0.0, 0.0), (0.0, 0.7), (1.5, 0.16), (1.5, 0.0)],
                            8,
                            |_| p.metal,
                        );
                    },
                );
            }
        }
    }
    y.hoop(O, [-56.6, -54.8], [20.0, 21.4], 40, p.accent);
    // Thrust rams behind the head.
    for spot in 0..12 {
        let out = Vec2::from_angle((spot as f32 + 0.5) * FRAC_PI_6);
        y.pipe(
            (out * 15.4).extend(-52.0),
            (out * 11.8).extend(-38.0),
            0.9,
            if spot % 2 == 0 { p.metal } else { p.second },
        );
    }
    let shell = Form::Round(12);
    y.skin(
        O,
        shell,
        &[
            [-50.0, 9.6, 9.6],
            [-46.0, 11.0, 11.0],
            [10.0, 11.0, 11.0],
            [14.0, 9.6, 9.6],
        ],
    );
    for z in [-36.0f32, -18.0, 0.0] {
        y.band(O, shell, [z, 11.0, 11.0], p.dark);
    }
    y.visor(v(0.0, 10.4, -39.0), v(3.0, 0.9, 1.4));
    boiler(y, v(0.0, 0.0, 36.0), v(13.0, 13.0, 20.0));
    y.lamps(21.4, 3.0, -53.0);
    y.flag(13.2, 1.8, 34.0, 4.8);
    y.outfit(3.0);
}

pub(super) fn thrymr(y: &mut Kit) {
    let p = y.p;
    y.skin(
        O,
        Form::Box(0.34),
        &[
            [-75.6, 9.0, 8.0],
            [-71.0, 14.0, 12.0],
            [-52.0, 14.0, 12.0],
            [-47.0, 9.0, 9.0],
        ],
    );
    y.visor(v(0.0, 7.0, -75.0), v(5.4, 1.0, 0.8));
    spine(y, O, [-48.0, 25.0], 7.4);
    y.block(v(0.0, 0.0, -20.0), v(6.0, 6.0, 26.0), scaled(p.metal, 0.9));
    // Ice, cut in blocks and chained on.
    let ice = [0.50, 0.60, 0.66];
    for z in [-30.0f32, 4.0] {
        for spot in 0..4 {
            let out = Vec2::from_angle(spot as f32 * FRAC_PI_2).extend(0.0);
            let along = Vec3::Z.cross(out);
            let (deep, wide, mid) = if spot % 2 == 0 {
                (3.7, 8.4, 17.4)
            } else {
                (3.9, 12.2, 15.0)
            };
            y.boulder(
                out * mid + Vec3::Z * z,
                out.abs() * deep + along.abs() * wide + Vec3::Z * 13.0,
                0.13,
                ice,
            );
            for strap in [-8.0f32, 0.0, 8.0] {
                let at = |r: f32, a: f32| out * r + along * a + Vec3::Z * (z + strap);
                let (top, edge) = (mid + deep + 0.8, wide + 0.9);
                y.pipe(at(top, -edge), at(top, edge), 0.4, p.accent);
                y.pipe(at(top, -edge), at(mid - deep, -edge), 0.4, p.accent);
                y.pipe(at(top, edge), at(mid - deep, edge), 0.4, p.accent);
            }
            y.beam(
                out * 6.0 + Vec3::Z * z,
                out * (mid - deep) + Vec3::Z * z,
                Vec2::new(1.4, 2.4),
                p.metal,
            );
        }
        for u in SIDES {
            y.block(
                v(0.0, u * 18.6, if z > 0.0 { 6.0 } else { -30.0 }),
                v(4.4, 1.2, 4.6),
                p.second,
            );
        }
        for x in SIDES {
            for u in [4.0f32, -4.0] {
                y.block(v(x * 20.8, u, z - 2.0), v(1.2, 1.9, 1.9), p.second);
            }
        }
    }
    engine(y, v(0.0, 0.0, 46.0), v(14.0, 14.0, 22.0));
    y.lamps(14.3, 9.0, -66.0);
    y.flag(14.2, 2.0, 44.0, 5.0);
    y.outfit(3.0);
}

pub(super) fn aegir(y: &mut Kit) {
    let p = y.p;
    // Prow of overlapping slabs, like shingles.
    for row in 0..3 {
        let z = -88.4 + row as f32 * 7.4;
        let grow = 12.4 + row as f32 * 1.8;
        y.bare(
            O,
            Form::Box(0.26),
            &[
                [z, grow, grow * 0.875],
                [z + 2.0, grow + 0.8, (grow + 0.8) * 0.875],
                [z + 8.4, grow + 0.8, (grow + 0.8) * 0.875],
            ],
            [p.second, p.main, p.second][row],
        );
        y.band(
            O,
            Form::Box(0.26),
            [z + 2.6, grow + 0.8, (grow + 0.8) * 0.875],
            p.accent,
        );
    }
    let core = Form::Round(8);
    y.skin(
        O,
        core,
        &[
            [-67.0, 10.4, 10.4],
            [-62.0, 12.0, 12.0],
            [18.0, 12.0, 12.0],
            [25.0, 14.0, 14.0],
        ],
    );
    for z in [-48.0f32, -30.0, 4.0] {
        y.band(O, core, [z, 12.0, 12.0], p.dark);
    }
    // Arms of the cross: a tapered pier and a gun platform on each.
    for (x, u, half) in [
        (29.0f32, 0.0f32, v(9.0, 7.0, 18.0)),
        (-29.0, 0.0, v(9.0, 7.0, 18.0)),
        (0.0, 25.0, v(7.0, 7.0, 18.0)),
        (0.0, -25.0, v(7.0, 7.0, 18.0)),
    ] {
        let head = v(x, u, -16.0);
        let out = v(x, u, 0.0).normalize();
        y.beam(
            out * 10.0 - Vec3::Z * 16.0,
            out * (head.length() - 24.0 + 22.0) - Vec3::Z * 16.0,
            Vec2::new(4.6, 9.0),
            scaled(p.metal, 0.9),
        );
        y.block(head, half * v(0.96, 0.96, 0.98), scaled(p.main, 0.86));
        for piece in 0..3 {
            let z = -28.0 + piece as f32 * 12.0;
            let tone = y.patch();
            y.block(v(x, u, z), v(half.x, half.y, 5.2), tone);
        }
        let along = Vec3::Z.cross(out);
        for s in SIDES {
            y.pipe(
                out * 13.0 + along * s * 4.0 + Vec3::Z * 14.0,
                head + along * s * 4.0 - out * 4.0 + Vec3::Z * 14.0,
                0.8,
                p.accent,
            );
        }
        y.gear(
            head + out * half.dot(out.abs()),
            out,
            Vec2::new(14.0, 8.0),
            1.2,
            12,
        );
    }
    y.visor(v(0.0, 10.8, -56.0), v(3.4, 1.0, 1.6));
    faceted(y, v(0.0, 0.0, 52.0), v(17.0, 17.0, 26.0));
    y.lamps(38.4, 3.4, -30.0);
    y.flag(17.3, 2.4, 50.0, 6.4);
    y.outfit(3.0);
}
