//! Tools of the shipyards. Each class is still drawn on its own; this is what the welders
//! share: skins over cross-sections, plates, girders, tanks and gun barrels, each with the
//! habits of its nation.

use super::super::meshes::{Paint, Ring};
use super::super::noise::hash;
use super::{
    Colors, Dice, Flag, LAMP_COLD, LAMP_GREEN, LAMP_RED, LAMP_WARM, Section, greebles, keel_gun,
    nav_lamp, scaled, side_flags, v, windows,
};
use crate::sim::spec::{Faction, ModuleKind, ShipSpec};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Cross-section of a skin, drawn inside a rectangle.
#[derive(Debug, Clone, Copy)]
pub(super) enum Form {
    /// Eight flats, the Coalition's pressure hull.
    Octagon,
    /// Rectangle with its corners cut by this share.
    Box(f32),
    /// Sharp edges on the beam, flat top and bottom of this share.
    Blade(f32),
    /// The same blade standing on its edge.
    Upright(f32),
    /// As round as this many sides allow.
    Round(usize),
    /// Counter-clockwise outline, each axis in -1..=1.
    Outline(&'static [(f32, f32)]),
}

impl Form {
    fn points(self) -> Vec<Vec2> {
        let list = |points: &[(f32, f32)]| points.iter().map(|&(x, y)| Vec2::new(x, y)).collect();
        let round = |sides: usize| -> Vec<Vec2> {
            let step = TAU / sides as f32;
            let reach = 1.0 / (step / 2.0).cos();
            (0..sides)
                .map(|side| Vec2::from_angle((side as f32 + 0.5) * step) * reach)
                .collect()
        };
        match self {
            Self::Octagon => round(8),
            Self::Round(sides) => round(sides),
            Self::Box(cut) => {
                let c = 1.0 - cut;
                list(&[
                    (1.0, -c),
                    (1.0, c),
                    (c, 1.0),
                    (-c, 1.0),
                    (-1.0, c),
                    (-1.0, -c),
                    (-c, -1.0),
                    (c, -1.0),
                ])
            }
            Self::Blade(flat) => list(&[
                (1.0, 0.0),
                (flat, 1.0),
                (-flat, 1.0),
                (-1.0, 0.0),
                (-flat, -1.0),
                (flat, -1.0),
            ]),
            Self::Upright(flat) => list(&[
                (1.0, -flat),
                (1.0, flat),
                (0.0, 1.0),
                (-1.0, flat),
                (-1.0, -flat),
                (0.0, -1.0),
            ]),
            Self::Outline(points) => list(points),
        }
    }
}

pub(super) struct Kit<'a> {
    pub ship: &'a ShipSpec,
    pub p: &'a Colors,
    pub s: Section,
    pub dice: Dice,
    /// Size of details: 1 on a corvette, more on a battleship.
    pub k: f32,
    flags: Vec<Flag>,
}

/// Both sides of the ship.
pub(super) const SIDES: [f32; 2] = [1.0, -1.0];
/// The four diagonal corners.
pub(super) const CORNERS: [(f32, f32); 4] = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)];

impl<'a> Kit<'a> {
    pub fn new(ship: &'a ShipSpec, p: &'a Colors) -> Self {
        Self {
            ship,
            p,
            s: Section::new(),
            dice: Dice(ship.class.serial() * 7 + 211, 0),
            k: (ship.length as f32 / 66.0)
                .powf(0.45)
                .clamp(0.7, if ship.length > 220.0 { 2.4 } else { 1.7 }),
            flags: Vec::new(),
        }
    }

    pub fn done(self, sections: &mut [Section; 3]) -> Vec<Flag> {
        sections[1] = self.s;
        self.flags
    }

    /// Draws in a frame of its own.
    pub fn at(&mut self, transform: Transform, build: impl FnOnce(&mut Self)) {
        let mut held = std::mem::replace(&mut self.s, Section::new());
        held.at(transform, |inner| {
            std::mem::swap(inner, &mut self.s);
            build(self);
            std::mem::swap(inner, &mut self.s);
        });
        self.s = held;
    }

    /// Paint of a facet, by the custom of the nation: the Coalition paints decks in bands,
    /// the Directorate keeps the belly dark, and the Front uses whatever was left.
    fn livery(&mut self, segment: usize, last: usize, normal: Vec3, stripe: bool) -> Paint {
        let p = self.p;
        match self.ship.faction {
            Faction::Earth if segment == 0 || segment == last => {
                if last > 0 {
                    p.second
                } else {
                    p.main
                }
            }
            Faction::Earth if normal.x.abs() > 0.5 && normal.y.abs() > 0.5 => scaled(p.main, 0.84),
            Faction::Venus if normal.y < -0.2 => p.second,
            Faction::Venus if stripe && segment > 0 => p.accent,
            Faction::Earth | Faction::Venus => p.main,
            Faction::Saturn => self.patch(),
        }
    }

    /// A plate from the scrap heap.
    pub fn patch(&mut self) -> Paint {
        let p = self.p;
        match self.dice.roll() {
            r if r < 0.46 => scaled(p.main, self.dice.range(0.75, 1.15)),
            r if r < 0.68 => scaled(p.second, self.dice.range(0.8, 1.3)),
            r if r < 0.88 => scaled(p.accent, self.dice.range(0.7, 1.05)),
            _ => p.dark,
        }
    }

    /// Skin over the stations `[z, half width, half height]`, centred on `(x, y)`, in the
    /// colours of the nation and with equipment on the flats.
    pub fn skin(&mut self, at: (f32, f32), form: Form, stations: &[[f32; 3]]) {
        self.clad(at, form, stations, None, 0.55);
    }

    /// The same in a single colour, without equipment.
    pub fn bare(&mut self, at: (f32, f32), form: Form, stations: &[[f32; 3]], paint: Paint) {
        self.clad(at, form, stations, Some(paint), 0.0);
    }

    fn clad(
        &mut self,
        (x, y): (f32, f32),
        form: Form,
        stations: &[[f32; 3]],
        paint: Option<Paint>,
        equipment: f32,
    ) {
        let outline = form.points();
        let rings: Vec<Ring> = stations
            .iter()
            .map(|&[z, w, h]| Ring {
                z,
                points: outline
                    .iter()
                    .map(|p| Vec2::new(x + p.x * w, y + p.y * h))
                    .collect(),
            })
            .collect();
        let last = rings.len().saturating_sub(2);
        let mut tones = Vec::new();
        let mut flats = Vec::new();
        for (segment, pair) in rings.windows(2).enumerate() {
            for side in 0..outline.len() {
                let next = (side + 1) % outline.len();
                let [a, b] =
                    [pair[0].points[side], pair[0].points[next]].map(|p| p.extend(pair[0].z));
                let [d, c] =
                    [pair[1].points[side], pair[1].points[next]].map(|p| p.extend(pair[1].z));
                let normal = ((b - a).cross(d - a) + (d - c).cross(b - c)).normalize_or(Vec3::Z);
                let stripe = pair[1].z - pair[0].z < 1.8 * self.k;
                tones.push(paint.unwrap_or_else(|| self.livery(segment, last, normal, stripe)));
                flats.push(([a, b, c, d], normal));
            }
        }
        let sides = outline.len();
        self.s
            .hull
            .loft(&rings, |segment, side| tones[segment * sides + side]);
        if equipment > 0.0 {
            for (corners, normal) in flats {
                self.equip(corners, normal, equipment);
            }
        }
    }

    /// Ports, ducts or hatches on a flat, if it is big enough to be worth it.
    fn equip(&mut self, [a, b, c, d]: [Vec3; 4], normal: Vec3, chance: f32) {
        if normal.z.abs() > 0.5 {
            return;
        }
        let width = (b - a).length().min((c - d).length());
        let along = (d + c - a - b) * 0.5;
        let length = along.length();
        if width < 1.5 * self.k || length < 2.6 * self.k {
            return;
        }
        let along = along / length;
        let turn = Quat::from_mat3(&Mat3::from_cols(along, normal.cross(along), normal));
        let center = (a + b + c + d) * 0.25;
        // Long flats are worked in bays, so the detail stays the same size.
        let bays = (length / (9.0 * self.k)).ceil().max(1.0);
        for bay in 0..bays as usize {
            if self.dice.roll() > chance {
                continue;
            }
            let shift = ((bay as f32 + 0.5) / bays - 0.5) * length;
            let place = Transform::from_translation(center + along * shift).with_rotation(turn);
            let room = Vec2::new(length / bays * 0.8, width * 0.72);
            let (k, p) = (self.k, self.p);
            let lamp = if self.ship.faction == Faction::Venus {
                LAMP_COLD
            } else {
                LAMP_WARM
            };
            let kind = self.dice.roll();
            let dice = &mut self.dice;
            self.s.at(place, |s| {
                if kind < 0.34 && normal.x.abs() > 0.35 {
                    let size = Vec2::new(0.55, 0.28) * k.sqrt();
                    let pitch = size.x * 1.9;
                    let count = ((room.x / pitch) as usize).clamp(2, 9);
                    windows(s, count, pitch, size, lamp, dice);
                } else if kind < 0.86 {
                    let count = ((room.x * room.y / (k * k * 2.4)) as usize).clamp(3, 14);
                    greebles(s, room, 0.55 * k, count, p, dice);
                } else {
                    let half = v(room.x * 0.36, room.y * 0.34, 0.1 * k);
                    s.hull
                        .block(Vec3::ZERO, half, 0.06 * k, scaled(p.second, 1.15));
                    for x in SIDES {
                        s.machinery.block(
                            v(x * half.x * 0.86, 0.0, half.z),
                            v(0.14 * k, half.y * 0.7, 0.09 * k),
                            0.03,
                            p.accent,
                        );
                    }
                }
            });
        }
    }

    /// Metal band around a hull at `z`, standing out by a few percent.
    pub fn band(&mut self, at: (f32, f32), form: Form, [z, w, h]: [f32; 3], paint: Paint) {
        let thick = 0.32 * self.k;
        let proud = 0.16 * self.k;
        let ring = |z: f32| Ring {
            z,
            points: form
                .points()
                .iter()
                .map(|p| Vec2::new(at.0 + p.x * (w + proud), at.1 + p.y * (h + proud)))
                .collect(),
        };
        self.s
            .machinery
            .loft(&[ring(z - thick), ring(z + thick)], |_, _| paint);
    }

    pub fn block(&mut self, center: Vec3, half: Vec3, paint: Paint) {
        let chamfer = half.min_element() * 0.28;
        self.s
            .hull
            .block(center, half, chamfer.min(0.8 * self.k), paint);
    }

    /// Flat plate of any convex outline, `thick` metres deep, centred on the outline.
    pub fn plate(&mut self, outline: &[Vec3], thick: f32, paint: Paint) {
        let normal = (outline[1] - outline[0])
            .cross(outline[2] - outline[0])
            .normalize_or(Vec3::Y);
        let half = normal * thick * 0.5;
        let front: Vec<Vec3> = outline.iter().map(|p| *p + half).collect();
        let back: Vec<Vec3> = outline.iter().rev().map(|p| *p - half).collect();
        self.s.hull.polygon(&front, paint);
        self.s.hull.polygon(&back, paint);
        for (index, a) in outline.iter().enumerate() {
            let b = outline[(index + 1) % outline.len()];
            self.s.hull.quad(
                [*a - half, b - half, b + half, *a + half],
                scaled(paint, 0.8),
            );
        }
    }

    /// The same plate on both sides of the ship. Written for starboard.
    pub fn plates(&mut self, outline: &[Vec3], thick: f32, paint: Paint) {
        self.plate(outline, thick, paint);
        let mirrored: Vec<Vec3> = outline.iter().rev().map(|p| v(-p.x, p.y, p.z)).collect();
        self.plate(&mirrored, thick, paint);
    }

    pub fn pipe(&mut self, from: Vec3, to: Vec3, radius: f32, paint: Paint) {
        self.s.machinery.pipe(from, to, radius, 10, paint);
    }

    /// Solid beam, `half` thick across and along the hull.
    pub fn beam(&mut self, from: Vec3, to: Vec3, half: Vec2, paint: Paint) {
        super::yards::arm(&mut self.s, from, to, half, paint);
    }

    /// Lattice girder between any two points.
    pub fn girder(&mut self, from: Vec3, to: Vec3, half: f32, paint: Paint) {
        let along = to - from;
        let turn = Quat::from_rotation_arc(Vec3::Z, along.normalize_or(Vec3::Z));
        let place = Transform::from_translation(from).with_rotation(turn);
        self.s.machinery.at(place, |b| {
            b.truss([0.0, along.length()], half, half * 2.0, half * 0.11, paint);
        });
    }

    /// Cylinder wall around the ship's axis or a parallel one.
    pub fn hoop(
        &mut self,
        (x, y): (f32, f32),
        z: [f32; 2],
        radius: [f32; 2],
        sides: u32,
        paint: Paint,
    ) {
        let (inner, outer) = (radius[0], radius[1]);
        let ease = (outer - inner).min(z[1] - z[0]) * 0.2;
        self.s.hull.at(Transform::from_xyz(x, y, 0.0), |b| {
            b.lathe(
                &[
                    (z[0], inner),
                    (z[0], outer - ease),
                    (z[0] + ease, outer),
                    (z[1] - ease, outer),
                    (z[1], outer - ease),
                    (z[1], inner),
                    (z[0], inner),
                ],
                sides,
                |_| paint,
            );
        });
    }

    /// Body of revolution on an axis parallel to the hull.
    pub fn drum(
        &mut self,
        (x, y): (f32, f32),
        profile: &[(f32, f32)],
        paint: impl Fn(usize) -> Paint,
    ) {
        self.s.hull.at(Transform::from_xyz(x, y, 0.0), |b| {
            b.lathe(profile, 28, paint);
        });
    }

    pub fn ball(&mut self, center: Vec3, radius: f32, paint: Paint) {
        self.s.hull.sphere(center, radius, 18, |_| paint);
    }

    /// Equipment on a chosen spot of the hull.
    pub fn gear(&mut self, position: Vec3, out: Vec3, size: Vec2, height: f32, count: usize) {
        let (p, dice) = (self.p, &mut self.dice);
        self.s.at(super::facing_out(position, out), |s| {
            greebles(s, size, height, count, p, dice);
        });
    }

    /// Row of lit ports.
    pub fn ports(&mut self, position: Vec3, out: Vec3, count: usize) {
        let lamp = if self.ship.faction == Faction::Venus {
            LAMP_COLD
        } else {
            LAMP_WARM
        };
        let size = Vec2::new(0.6, 0.32) * self.k.sqrt();
        let dice = &mut self.dice;
        self.s.at(super::facing_out(position, out), |s| {
            windows(s, count, size.x * 1.8, size, lamp, dice);
        });
    }

    /// Lit slit of a command post.
    pub fn visor(&mut self, center: Vec3, half: Vec3) {
        let k = self.k;
        self.s
            .machinery
            .block(center, half + Vec3::splat(0.12 * k), 0.08 * k, self.p.dark);
        let lamp = scaled(
            if self.ship.faction == Faction::Venus {
                LAMP_COLD
            } else {
                LAMP_WARM
            },
            0.55,
        );
        self.s
            .glow
            .block(center, half + v(-0.1, 0.0, 0.16) * k, 0.02, lamp);
    }

    pub fn lamps(&mut self, x: f32, y: f32, z: f32) {
        nav_lamp(&mut self.s, v(x, y, z), LAMP_GREEN);
        nav_lamp(&mut self.s, v(-x, y, z), LAMP_RED);
    }

    pub fn flag(&mut self, x: f32, y: f32, z: f32, width: f32) {
        self.flags.extend(side_flags(x + 0.2, y, z, width));
    }

    /// Whether a point lies inside some hull volume.
    fn is_inside(&self, point: Vec3) -> bool {
        self.ship.hull.iter().any(|volume| {
            let offset = (point.as_dvec3() - volume.shape.center).abs();
            offset.cmple(volume.shape.half).all()
        })
    }

    /// Closest point of the armoured hull, for things that have to hang from something.
    fn anchor(&self, point: Vec3) -> Vec3 {
        let point = point.as_dvec3();
        self.ship
            .hull
            .iter()
            .map(|volume| {
                let shape = volume.shape;
                let reach = shape.half * 0.7;
                shape.center + (point - shape.center).clamp(-reach, reach)
            })
            .min_by(|a, b| {
                a.distance_squared(point)
                    .total_cmp(&b.distance_squared(point))
            })
            .unwrap_or_default()
            .as_vec3()
    }

    /// Every propellant tank that hangs outside the hull, built the way each nation does:
    /// banded cylinders, faired pods or spheres in cages.
    pub fn tanks(&mut self) {
        let (p, k) = (self.p, self.k);
        let tanks: Vec<_> = self
            .ship
            .modules
            .iter()
            .filter(|module| module.kind == ModuleKind::Tank)
            .map(|module| (module.shape.center.as_vec3(), module.shape.half.as_vec3()))
            .filter(|(center, _)| !self.is_inside(*center))
            .collect();
        for (index, (center, half)) in tanks.into_iter().enumerate() {
            let place = Transform::from_translation(center);
            match self.ship.faction {
                Faction::Earth => {
                    let radius = 1.04;
                    let cap = (half.x.min(half.y) * 0.8).min(half.z * 0.5) / half.z;
                    let mut profile = vec![(-1.0, 0.0)];
                    for step in 1..=5 {
                        let (sin, cos) = (step as f32 / 5.0 * FRAC_PI_2).sin_cos();
                        profile.push((-1.0 + cap * (1.0 - cos), radius * sin));
                    }
                    for step in 0..=5 {
                        let (sin, cos) = (step as f32 / 5.0 * FRAC_PI_2).sin_cos();
                        profile.push((1.0 - cap * (1.0 - sin), radius * cos));
                    }
                    let stretch = place.with_scale(half);
                    self.s.hull.at(stretch, |b| {
                        b.lathe(&profile, 28, |segment| match segment {
                            5 => p.main,
                            4 | 6 => p.accent,
                            _ => p.second,
                        });
                    });
                    self.s.machinery.at(stretch, |b| {
                        for band in [-0.62f32, -0.2, 0.2, 0.62] {
                            let z = band * (1.0 - cap);
                            let wide = 0.14 * k / half.z;
                            b.lathe(
                                &[
                                    (z - wide, 1.0),
                                    (z - wide, 1.09),
                                    (z + wide, 1.09),
                                    (z + wide, 1.0),
                                ],
                                28,
                                |_| p.dark,
                            );
                        }
                    });
                }
                Faction::Venus => {
                    let profile: Vec<(f32, f32)> = (0..=14)
                        .map(|step| {
                            let t = step as f32 / 14.0;
                            (
                                t * 2.0 - 1.0,
                                1.05 * (t * std::f32::consts::PI).sin().max(0.0).powf(0.42),
                            )
                        })
                        .collect();
                    self.s.hull.at(place.with_scale(half), |b| {
                        b.lathe(&profile, 28, |segment| match segment {
                            9 => p.accent,
                            10..=13 => p.second,
                            _ => p.main,
                        });
                    });
                }
                Faction::Saturn => {
                    let tone = [p.accent, p.main, p.second, scaled(p.main, 0.8)][index % 4];
                    self.s.hull.sphere(center, half.x * 1.03, 20, |row| {
                        if row == 6 || row == 13 { p.dark } else { tone }
                    });
                    for hoop in 0..3 {
                        let turn = Quat::from_rotation_y(FRAC_PI_2)
                            * Quat::from_rotation_x(hoop as f32 * TAU / 6.0);
                        self.s.machinery.at(place.with_rotation(turn), |b| {
                            let (w, r) = (0.18 * k, half.x * 1.05);
                            b.lathe(
                                &[(-w, r * 0.97), (-w, r), (w, r), (w, r * 0.97)],
                                32,
                                |_| p.metal,
                            );
                        });
                    }
                }
            }
            for share in [-0.6f32, 0.0, 0.6] {
                let from = center + Vec3::Z * share * half.z;
                let to = self.anchor(from);
                self.pipe(from, to, 0.24 * k, p.metal);
            }
        }
    }

    /// Booms that carry the radiators, from the hull to the root of each panel.
    pub fn radiator_roots(&mut self) {
        let radiators: Vec<_> = self
            .ship
            .modules
            .iter()
            .filter(|module| module.kind == ModuleKind::Radiator)
            .map(|module| (module.shape.center.as_vec3(), module.shape.half.as_vec3()))
            .collect();
        let (p, k) = (self.p, self.k);
        for (center, half) in radiators {
            // The root is the long edge that faces the hull.
            let thin = usize::from(half.x >= half.y);
            let across = 1 - thin;
            let inward = -(center - self.anchor(center))[across].signum();
            let mut root = center;
            root[across] += inward * half[across];
            let mut rail = Vec3::splat(0.36 * k);
            rail.z = half.z * 0.96;
            self.s.machinery.block(root, rail, 0.08 * k, p.metal);
            for share in [-0.9f32, 0.9] {
                let from = root + Vec3::Z * share * half.z;
                let to = self.anchor(from);
                self.pipe(from, to, 0.5 * k, p.dark);
            }
            // Braces under the panel, or the wide ones look as if they followed the ship.
            for share in [-0.9f32, 0.9] {
                let mut from = root + Vec3::Z * share * half.z;
                from[across] -= inward * half[across] * 0.7;
                let to = self.anchor(from);
                self.pipe(from, to, 0.34 * k, p.metal);
            }
        }
    }

    /// Barrel of each fixed gun, drawn back from its muzzle for `length` metres.
    pub fn barrels(&mut self, length: f32) {
        let (p, k) = (self.p, self.k);
        let mounts: Vec<_> = self
            .ship
            .railguns
            .iter()
            .filter(|mount| !mount.is_turret())
            .map(|mount| (mount.position.as_vec3(), mount.module))
            .collect();
        for (muzzle, module) in mounts {
            let bore = self.ship.modules[module].shape.half.x as f32;
            match self.ship.faction {
                Faction::Earth => {
                    let r = bore * 0.8;
                    self.s
                        .machinery
                        .at(Transform::from_translation(muzzle), |b| {
                            b.lathe(
                                &[
                                    (0.0, r * 0.45),
                                    (0.0, r * 1.25),
                                    (r * 2.4, r * 1.25),
                                    (r * 2.6, r),
                                    (length, r * 1.1),
                                    (length, 0.0),
                                ],
                                20,
                                |segment| if segment == 1 { p.dark } else { p.metal },
                            );
                            b.lathe(&[(0.05, r * 0.45), (r, r * 0.4), (r, 0.0)], 16, |_| {
                                [0.02; 3]
                            });
                            let sleeves = (length / (r * 5.0)).floor() as usize;
                            for sleeve in 1..=sleeves {
                                let z = sleeve as f32 * r * 5.0;
                                b.lathe(
                                    &[
                                        (z - r * 0.5, r),
                                        (z - r * 0.5, r * 1.35),
                                        (z + r * 0.5, r * 1.35),
                                        (z + r * 0.5, r),
                                    ],
                                    20,
                                    |_| if sleeve % 3 == 1 { p.accent } else { p.dark },
                                );
                            }
                        });
                }
                Faction::Venus => keel_gun(&mut self.s, muzzle, length, bore * 1.15, p),
                Faction::Saturn => {
                    // Four bars and a lot of clamps: a mass driver with nothing to hide it.
                    let r = bore * 0.9;
                    for (x, y) in CORNERS {
                        let bar = v(x * r * 0.62, y * r * 0.62, length * 0.5);
                        self.s.machinery.block(
                            muzzle + bar,
                            v(r * 0.2, r * 0.2, length * 0.5),
                            0.05 * k,
                            p.metal,
                        );
                    }
                    let clamps = (length / (r * 2.6)).max(2.0) as usize;
                    for clamp in 0..clamps {
                        let z = r * 0.6 + clamp as f32 * r * 2.6;
                        let tone = if clamp % 4 == 0 { p.accent } else { p.dark };
                        for (x, y) in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                            let half = v(
                                if x == 0.0 { r } else { r * 0.2 },
                                if y == 0.0 { r } else { r * 0.2 },
                                r * 0.42,
                            );
                            self.s.machinery.block(
                                muzzle + v(x * r * 0.9, y * r * 0.9, z),
                                half,
                                0.05 * k,
                                tone,
                            );
                        }
                    }
                }
            }
        }
    }

    /// Lump of rock or ice filling an ellipsoid, all facets.
    pub fn boulder(&mut self, center: Vec3, half: Vec3, rough: f32, paint: Paint) {
        const COLUMNS: usize = 22;
        const ROWS: usize = 14;
        let seed = self.dice.1 as u32 + 900;
        self.dice.roll();
        let point = |row: usize, column: usize| {
            let polar = row as f32 / ROWS as f32 * std::f32::consts::PI;
            let turn = (column % COLUMNS) as f32 / COLUMNS as f32 * TAU;
            let dir = v(
                polar.sin() * turn.cos(),
                polar.sin() * turn.sin(),
                -polar.cos(),
            );
            let column = if row == 0 || row == ROWS {
                0
            } else {
                column % COLUMNS
            };
            // Squared off a little, so slabs read as slabs.
            let boxy = 1.0 / dir.abs().max_element().max(0.72);
            let lump = 1.0 - rough * hash(row as i32, column as i32, seed);
            center + dir * boxy.min(1.24) * lump * half
        };
        for row in 0..ROWS {
            for column in 0..COLUMNS {
                let tone = scaled(
                    paint,
                    0.8 + 0.35 * hash(row as i32 + 50, column as i32, seed),
                );
                self.s.hull.quad(
                    [
                        point(row, column),
                        point(row, column + 1),
                        point(row + 1, column + 1),
                        point(row + 1, column),
                    ],
                    tone,
                );
            }
        }
    }

    /// What every ship needs once its own shape is done.
    pub fn outfit(&mut self, barrel: f32) {
        self.tanks();
        self.radiator_roots();
        self.barrels(barrel);
    }
}
