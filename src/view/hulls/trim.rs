//! What the workshop bolts on a hull: plates over the plating, other radiators and the pod of
//! the service bay. The same rules dress every class, following the surface of its own model.

use super::{Colors, Dice, Section, bake, coated, colors, scaled, v};
use crate::sim::fit::{Bay, Cooling, Plating};
use crate::sim::spec::{Faction, ModuleKind, ShipSpec};
use crate::view::meshes::{Builder, Bvh, Paint};
use bevy::prelude::*;
use std::f32::consts::PI;

/// A place on the hull flat and free enough for a plate.
struct Seat {
    place: Transform,
    /// Half length along the ship and half width across it.
    half: Vec2,
}

/// Turns so that Y points out of the hull and Z runs along the ship.
fn upright(at: Vec3, out: Vec3) -> Transform {
    let along = (Vec3::Z - out * out.z).normalize_or(Vec3::X);
    let across = out.cross(along);
    Transform::from_translation(at)
        .with_rotation(Quat::from_mat3(&Mat3::from_cols(across, out, along)))
}

/// Whether a part that has to stay clear is within `reach` of a point.
fn is_taken(ship: &ShipSpec, at: Vec3, reach: f32) -> bool {
    let near = |center: Vec3, half: Vec3| ((at - center).abs() - half).max_element() < reach;
    let parts = ship.modules.iter().any(|module| {
        let half = module.shape.half.as_vec3();
        let center = module.shape.center.as_vec3();
        let outside = module.kind.is_external() || module.kind == ModuleKind::Tank;
        let gun = module.kind == ModuleKind::Railgun && ship.has_turrets();
        (outside || gun) && near(center, half)
    });
    let mouths = ship.tubes.iter().chain(&ship.bays);
    parts
        || mouths.into_iter().any(|mount| {
            let mouth = mount.position.as_vec3();
            // Nothing in front of a door either.
            let ahead = mouth + mount.axis.as_vec3() * 4.0;
            mouth.distance(at) < reach + 2.4 || ahead.distance(at) < reach + 2.4
        })
}

/// Plates that already make a ship look armoured, and the most one takes.
const ENOUGH: usize = 70;
const MOST: usize = 200;

/// Finds the places for the plates of a ship.
struct Survey<'a> {
    ship: &'a ShipSpec,
    surface: &'a Bvh,
    /// Share of its cell a plate takes.
    fill: f32,
    /// Half size below which a plate is not worth the trouble.
    least: f32,
    seats: Vec<Seat>,
}

/// Part of the hull, seen from the axis: middle and half size, along it and around it.
#[derive(Clone, Copy)]
struct Cell {
    z: f32,
    turn: f32,
    reach: f32,
    sweep: f32,
}

impl Survey<'_> {
    /// One plate for the whole cell where the hull is flat and free, or smaller ones.
    fn cover(&mut self, cell: Cell, finer: u32) {
        if let Some(seat) = self.seat(cell) {
            self.seats.push(seat);
        } else if finer > 0 {
            let (reach, sweep) = (cell.reach / 2.0, cell.sweep / 2.0);
            for (along, across) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let part = Cell {
                    z: cell.z + reach * along,
                    turn: cell.turn + sweep * across,
                    reach,
                    sweep,
                };
                self.cover(part, finer - 1);
            }
        }
    }

    fn seat(&self, cell: Cell) -> Option<Seat> {
        let far = self.ship.radius as f32 * 2.0;
        let dir = v(cell.turn.cos(), cell.turn.sin(), 0.0);
        let from = dir * far + Vec3::Z * cell.z;
        let (distance, normal) = self.surface.cast(from, -dir, far)?;
        if normal.dot(dir) < 0.5 || normal.z.abs() > 0.5 {
            return None;
        }
        let at = from - dir * distance;
        let across = ((far - distance) * cell.sweep).min(3.4);
        let half = Vec2::new(cell.reach, across) * self.fill;
        if half.min_element() < self.least || is_taken(self.ship, at, half.max_element() + 0.3) {
            return None;
        }
        let place = upright(at, normal);
        // Flat under all four corners, or it would hang in the air.
        let slack = 0.12 + half.max_element() * 0.09;
        let flat = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
            .iter()
            .all(|&(x, z)| {
                let corner = place.transform_point(v(x * half.y * 0.92, 1.1, z * half.x * 0.92));
                self.surface
                    .cast(corner, -normal, 2.2)
                    .is_some_and(|(depth, _)| (depth - 1.1).abs() < slack)
            });
        flat.then_some(Seat { place, half })
    }
}

/// Places for plates of up to `long` metres, all over the hull.
fn seats(ship: &ShipSpec, surface: &Bvh, long: f32, fill: f32) -> Vec<Seat> {
    let girth = (ship.hull.iter())
        .map(|volume| volume.shape.half.truncate().max_element() as f32)
        .fold(0.0, f32::max);
    // Narrow hulls take fewer plates around, or each would be a mere strip.
    let around = ((girth * 2.8) as usize).clamp(8, 16);
    let sweep = PI / around as f32;
    let count = (ship.length as f32 * 0.96 / long) as i32;
    let mut survey = Survey {
        ship,
        surface,
        fill,
        least: 0.0,
        seats: Vec::new(),
    };
    // Broken hulls have no room for large plates: try again with smaller ones.
    for share in [0.013, 0.007, 0.003] {
        survey.least = (ship.length as f32 * share).max(0.2);
        survey.seats.clear();
        for station in 0..count {
            for spoke in 0..around {
                let cell = Cell {
                    z: (station as f32 + 0.5 - count as f32 / 2.0) * long,
                    turn: (spoke as f32 * 2.0 + 1.0) * sweep,
                    reach: long / 2.0,
                    sweep,
                };
                survey.cover(cell, 2);
            }
        }
        if survey.seats.len() >= ENOUGH {
            break;
        }
    }
    let mut seats = survey.seats;
    seats.sort_by(|a, b| {
        b.half
            .element_product()
            .total_cmp(&a.half.element_product())
    });
    seats.truncate(MOST);
    seats
}

/// Dark tiles of the carbon shield.
const TILE: Paint = [0.045, 0.047, 0.055];

/// Everything the workshop adds to the outside of a ship.
pub fn trim(ship: &ShipSpec, surface: &Bvh) -> Section {
    let paint = coated(ship.faction, ship.fit.paint);
    let mut s = Section::new();
    let mut dice = Dice(ship.class.serial() * 11 + 3, 0);
    let long = (ship.length as f32 / 20.0).clamp(2.4, 7.0);
    match ship.fit.plating {
        Plating::Plain => {}
        Plating::Thick => {
            for seat in seats(ship, surface, long, 0.86) {
                let tone = match dice.roll() {
                    r if r < 0.12 => paint.accent,
                    r if r < 0.55 => scaled(paint.main, 0.74),
                    _ => scaled(paint.main, 0.62),
                };
                slab(&mut s, &seat, 0.34, tone, &paint);
            }
        }
        Plating::Spaced => {
            for seat in seats(ship, surface, long * 1.15, 0.95) {
                sheet(&mut s, &seat, &paint, dice.roll() < 0.18);
            }
        }
        Plating::Carbon => {
            for seat in seats(ship, surface, long * 0.62, 0.96) {
                let tone = scaled(TILE, dice.range(0.7, 1.7));
                let half = v(seat.half.y, 0.07, seat.half.x);
                s.hull.at(seat.place, |b| {
                    b.block(v(0.0, 0.05, 0.0), half, 0.05, tone);
                });
            }
        }
    }
    let size = (ship.length as f32 / 100.0).powf(0.5).clamp(0.6, 1.5);
    if ship.fit.bay != Bay::Empty
        && let Some(place) = berth(ship, surface, size)
    {
        s.at(place.with_scale(Vec3::splat(size)), |s| {
            pod(s, ship.fit.bay, &paint);
        });
    }
    if !s.hull.is_empty() || !s.machinery.is_empty() {
        bake(&mut s);
    }
    s
}

/// Extra armour: a thick block with its bolts showing.
fn slab(s: &mut Section, seat: &Seat, thick: f32, tone: Paint, paint: &Colors) {
    let half = v(seat.half.y, thick / 2.0, seat.half.x);
    s.at(seat.place, |s| {
        s.hull.block(v(0.0, thick * 0.4, 0.0), half, 0.12, tone);
        if half.x < 0.8 {
            return;
        }
        for (x, z) in [(1.0f32, 1.0f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
            let at = v(x * (half.x - 0.24), thick * 0.92, z * (half.z - 0.24));
            s.machinery.block(at, Vec3::splat(0.09), 0.03, paint.metal);
        }
    });
}

/// One sheet of the spaced shield, on four legs.
fn sheet(s: &mut Section, seat: &Seat, paint: &Colors, marked: bool) {
    const GAP: f32 = 0.75;
    let half = v(seat.half.y, 0.05, seat.half.x);
    let tone = if marked {
        paint.accent
    } else {
        scaled(paint.main, 1.08)
    };
    s.at(seat.place, |s| {
        s.hull.block(v(0.0, GAP, 0.0), half, 0.03, tone);
        for (x, z) in [(1.0f32, 1.0f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
            let foot = v(x * half.x * 0.72, -0.2, z * half.z * 0.72);
            s.machinery
                .pipe(foot, foot.with_y(GAP), 0.07, 6, paint.metal);
        }
    });
}

/// Free place for the pod, on the back or on the belly, abaft the middle.
fn berth(ship: &ShipSpec, surface: &Bvh, size: f32) -> Option<Transform> {
    let length = ship.length as f32;
    let far = ship.radius as f32 * 2.0;
    for step in 0..24 {
        // From just abaft the middle, a little further each time, both ways.
        let shift = (step / 2) as f32 * 0.035 * if step % 4 < 2 { 1.0 } else { -1.0 };
        let z = length * (0.10 + shift);
        let dir = if step % 2 == 0 { Vec3::Y } else { Vec3::NEG_Y };
        for x in [0.0f32, 0.07, -0.07] {
            let from = dir * far + v(x * length, 0.0, z);
            let Some((distance, normal)) = surface.cast(from, -dir, far) else {
                continue;
            };
            let at = from - dir * distance;
            if normal.dot(dir) > 0.8 && !is_taken(ship, at, 2.0 * size) {
                return Some(upright(at, normal));
            }
        }
    }
    None
}

fn pod(s: &mut Section, bay: Bay, paint: &Colors) {
    s.machinery
        .block(v(0.0, 0.1, 0.0), v(1.7, 0.25, 2.6), 0.08, paint.dark);
    match bay {
        Bay::Empty => {}
        // Two flasks wrapped in foil.
        Bay::Sink => {
            for x in [-0.85f32, 0.85] {
                let profile = [
                    (-2.3, 0.0),
                    (-2.1, 0.55),
                    (-1.7, 0.78),
                    (1.7, 0.78),
                    (2.1, 0.55),
                    (2.3, 0.0),
                ];
                s.hull.at(Transform::from_xyz(x, 1.05, 0.0), |b| {
                    b.lathe(&profile, 18, |at| {
                        if at == 2 {
                            [0.86, 0.72, 0.38]
                        } else {
                            paint.metal
                        }
                    });
                });
            }
            s.machinery
                .pipe(v(-0.85, 1.9, 0.0), v(0.85, 1.9, 0.0), 0.10, 8, paint.accent);
        }
        // The drones wait in open cradles, painted like small ships.
        Bay::Phantoms => {
            for x in [-0.95f32, 0.95] {
                let profile = [
                    (-2.2, 0.0),
                    (-1.3, 0.42),
                    (0.9, 0.55),
                    (1.5, 0.34),
                    (1.9, 0.46),
                ];
                s.hull.at(Transform::from_xyz(x, 1.0, 0.0), |b| {
                    b.lathe(&profile, 12, |at| {
                        if at == 1 { paint.second } else { paint.main }
                    });
                });
                for z in [-0.9f32, 0.9] {
                    s.machinery
                        .block(v(x, 0.55, z), v(0.62, 0.32, 0.10), 0.04, paint.accent);
                }
            }
        }
        // A container with a folded crane.
        Bay::Workshop => {
            s.hull
                .block(v(0.0, 1.05, 0.5), v(1.5, 0.85, 1.9), 0.14, paint.main);
            s.hull
                .block(v(0.0, 1.05, 0.5), v(1.54, 0.18, 1.94), 0.05, paint.accent);
            s.machinery
                .pipe(v(1.0, 1.9, 1.6), v(0.9, 2.5, -0.6), 0.14, 8, paint.metal);
            s.machinery
                .pipe(v(0.9, 2.5, -0.6), v(0.2, 1.1, -2.2), 0.11, 8, paint.metal);
            s.glow.block(
                v(-1.53, 1.35, 0.2),
                v(0.03, 0.16, 0.5),
                0.01,
                super::LAMP_WARM,
            );
        }
        // Honeycomb of flares.
        Bay::Flares => {
            s.hull
                .block(v(0.0, 0.75, 0.0), v(1.5, 0.55, 2.2), 0.12, paint.second);
            for row in 0..5 {
                for column in 0..3 {
                    let at = v(column as f32 * 0.9 - 0.9, 1.28, row as f32 * 0.82 - 1.64);
                    s.machinery
                        .pipe(at, at + Vec3::Y * 0.14, 0.30, 10, paint.accent);
                    s.machinery
                        .pipe(at + Vec3::Y * 0.1, at + Vec3::Y * 0.16, 0.22, 10, [0.03; 3]);
                }
            }
        }
    }
}

/// A stretch of hull with one kind of armour on it, for the cards of the workshop.
pub fn plating(kind: Plating) -> Section {
    let paint = colors(Faction::Earth);
    let mut s = Section::new();
    let mut dice = Dice(7, 0);
    s.hull.block(
        v(0.0, -0.5, 0.0),
        v(1.9, 0.5, 5.2),
        0.2,
        scaled(paint.main, 0.9),
    );
    for (x, z) in [
        (-0.9f32, -3.4f32),
        (0.9, -3.4),
        (-0.9, 0.0),
        (0.9, 0.0),
        (-0.9, 3.4),
        (0.9, 3.4),
    ] {
        let seat = Seat {
            place: Transform::from_xyz(x, 0.0, z),
            half: Vec2::new(1.6, 0.84),
        };
        match kind {
            Plating::Plain => {
                let half = v(0.84, 0.04, 1.6);
                s.hull.block(v(x, 0.0, z), half, 0.02, paint.main);
            }
            Plating::Thick => slab(&mut s, &seat, 0.45, scaled(paint.main, 0.66), &paint),
            Plating::Spaced => sheet(&mut s, &seat, &paint, dice.roll() < 0.3),
            Plating::Carbon => {
                for part in [-0.8f32, 0.8] {
                    let tone = scaled(TILE, dice.range(0.9, 2.2));
                    let at = v(x, 0.06, z + part);
                    s.hull.block(at, v(0.82, 0.10, 0.76), 0.05, tone);
                }
            }
        }
    }
    bake(&mut s);
    s
}

/// A radiator on its own, for the cards.
pub fn cooling(kind: Cooling) -> Section {
    let mut s = Section::new();
    s.machinery
        .at(Transform::from_rotation(Quat::from_rotation_z(0.5)), |b| {
            b.append(&radiator(v(2.0, 0.2, 4.6), kind), Transform::IDENTITY);
        });
    for paint in &mut s.machinery.colors {
        *paint *= if kind == Cooling::Droplets {
            0.55
        } else {
            0.22
        };
    }
    s
}

/// The pod of a bay, for the cards.
pub fn bay(kind: Bay) -> Section {
    let mut s = Section::new();
    pod(&mut s, kind, &colors(Faction::Earth));
    bake(&mut s);
    s
}

/// Radiator of the kind on board, in its own space: spans ±`half`.
pub fn radiator(half: Vec3, cooling: Cooling) -> Builder {
    match cooling {
        Cooling::Panels => super::radiator(half),
        Cooling::Armoured => armoured(half),
        Cooling::Droplets => droplets(half),
    }
}

/// Axis across the panel and axis through it.
fn axes(half: Vec3) -> (usize, usize) {
    let thin = usize::from(half.x >= half.y);
    (1 - thin, thin)
}

/// Slats that overlap, inside a frame as thick as a door.
fn armoured(half: Vec3) -> Builder {
    let (wide, thin) = axes(half);
    let mut b = Builder::new();
    let slats = 7;
    let step = half[wide] * 2.0 / slats as f32;
    for slat in 0..slats {
        let mut center = Vec3::ZERO;
        center[wide] = -half[wide] + step * (slat as f32 + 0.5);
        let mut size = half * 0.96;
        size[wide] = step * 0.52;
        size[thin] = 0.10;
        let lean = if slat % 2 == 0 { 0.10 } else { -0.10 };
        center[thin] = lean;
        b.block(center, size, 0.04, [0.8; 3]);
    }
    for side in [-1.0f32, 1.0] {
        let mut center = Vec3::ZERO;
        center.z = side * half.z * 0.96;
        let mut size = half;
        size.z = half.z * 0.06;
        size[thin] = 0.34;
        b.block(center, size, 0.10, [0.4; 3]);
        let mut center = Vec3::ZERO;
        center[wide] = side * half[wide] * 0.97;
        let mut size = half;
        size[wide] = half[wide] * 0.05;
        size[thin] = 0.34;
        b.block(center, size, 0.10, [0.4; 3]);
    }
    b
}

/// Emitter at the root, collector at the tip, and a rain of coolant between them.
fn droplets(half: Vec3) -> Builder {
    let (wide, _) = axes(half);
    let mut b = Builder::new();
    let boom = |b: &mut Builder, at: f32, radius: f32| {
        let mut from = Vec3::ZERO;
        from[wide] = at;
        let (from, to) = (from.with_z(-half.z), from.with_z(half.z));
        b.pipe(from, to, radius, 8, [0.5; 3]);
    };
    boom(&mut b, -half[wide], 0.20);
    boom(&mut b, half[wide], 0.26);
    for z in [-1.0f32, 1.0] {
        let mut from = Vec3::Z * z * half.z;
        let mut to = from;
        (from[wide], to[wide]) = (-half[wide], half[wide]);
        b.pipe(from, to, 0.08, 6, [0.5; 3]);
    }
    let lanes = ((half.z * 2.0 / 0.42) as i32).min(24);
    for lane in 0..lanes {
        let z = (lane as f32 + 0.5) / lanes as f32 * 2.0 - 1.0;
        for drop in 0..5 {
            // Each lane is a little ahead of the last, like rain in the wind.
            let phase = (lane as f32 * 0.37 + drop as f32) / 5.0;
            let along = phase.fract() * 1.9 - 0.95;
            let mut at = Vec3::Z * z * half.z * 0.96;
            at[wide] = along * half[wide];
            let mut size = Vec3::splat(0.045);
            size[wide] = half[wide] * 0.10;
            b.block(at, size, 0.01, [1.3; 3]);
        }
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::fit::Fit;
    use crate::sim::spec::ShipClass;
    use crate::view::hulls::assemble;

    #[test]
    fn every_plating_shows_on_every_line() {
        for class in [
            ShipClass::Gibraltar,
            ShipClass::Atlantic,
            ShipClass::Sif,
            ShipClass::Diana,
            ShipClass::Ovda,
            ShipClass::Prometheus,
            ShipClass::Aegir,
        ] {
            let surface = assemble(class).surface;
            let build = |plating: Plating| {
                let fit = Fit {
                    plating,
                    ..Fit::default()
                };
                let mesh = trim(&fit.build(class), &surface);
                mesh.hull.triangles() + mesh.machinery.triangles()
            };
            assert_eq!(build(Plating::Plain), 0, "{class:?}");
            for plating in [Plating::Thick, Plating::Spaced, Plating::Carbon] {
                let triangles = build(plating);
                assert!(
                    (400..80_000).contains(&triangles),
                    "{class:?} {plating:?}: {triangles}"
                );
            }
        }
    }

    #[test]
    fn plates_stay_clear_of_guns_and_doors() {
        for class in [ShipClass::Gibraltar, ShipClass::Labrador, ShipClass::Ishtar] {
            let surface = assemble(class).surface;
            let fit = Fit {
                plating: Plating::Thick,
                ..Fit::default()
            };
            let ship = fit.build(class);
            for seat in seats(&ship, &surface, 4.0, 0.86) {
                let at = seat.place.translation;
                for mount in ship.pdcs.iter().chain(&ship.tubes) {
                    let gap = mount.position.as_vec3().distance(at);
                    assert!(gap > seat.half.max_element(), "{class:?}: {gap:.1} m");
                }
            }
        }
    }

    #[test]
    fn most_ships_have_room_for_the_bay() {
        let mut without = Vec::new();
        for class in ShipClass::ALL.into_iter().step_by(5) {
            let surface = assemble(class).surface;
            let fit = Fit {
                bay: Bay::Sink,
                ..Fit::default()
            };
            if trim(&fit.build(class), &surface).hull.is_empty() {
                without.push(class);
            }
        }
        assert!(without.is_empty(), "{without:?}");
    }

    #[test]
    fn radiators_keep_to_their_place() {
        let half = Vec3::new(0.3, 8.0, 10.0);
        for cooling in Cooling::ALL {
            let mesh = radiator(half, cooling);
            let reach = mesh
                .positions
                .iter()
                .fold(Vec3::ZERO, |far, p| far.max(p.abs()));
            assert!(reach.cmple(half + 0.45).all(), "{cooling:?}: {reach}");
            let triangles = mesh.triangles();
            assert!(triangles < 8_000, "{cooling:?}: {triangles}");
        }
    }
}
