//! What happens after something hits a hull: armour, over-penetration, spall and casualties.

use super::Event;
use super::math::{Box3, Rng};
use super::ship::{Health, ModuleState, Ship};
use bevy::math::DVec3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weapon {
    Pdc,
    Slug,
    Torpedo,
    Fragment,
}

impl Weapon {
    pub fn name(self) -> &'static str {
        match self {
            Self::Pdc => "Projétil de 40 mm",
            Self::Slug => "Projétil de railgun",
            Self::Torpedo => "Torpedo",
            Self::Fragment => "Estilhaço",
        }
    }
}

/// A projectile at the moment it reaches a ship, in that ship's space.
#[derive(Debug, Clone, Copy)]
pub struct Penetrator {
    pub weapon: Weapon,
    pub origin: DVec3,
    pub dir: DVec3,
    /// Millimetres of armour it can still defeat.
    pub penetration: f64,
    /// Damage dealt to a module it crosses.
    pub damage: f64,
    /// Radius around the path that kills crew, metres.
    pub radius: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Ricochet,
    Stopped,
    Penetrated,
    ThroughAndThrough,
}

/// Everything the hit camera needs to replay a hit.
#[derive(Debug, Clone)]
pub struct Impact {
    pub weapon: Weapon,
    pub outcome: Outcome,
    pub entry: DVec3,
    pub normal: DVec3,
    pub dir: DVec3,
    pub exit: Option<DVec3>,
    pub path_end: DVec3,
    pub spall: Vec<(DVec3, DVec3)>,
    /// Modules touched and the state they were left in.
    pub modules: Vec<(usize, ModuleState)>,
    /// Crew touched and the condition they were left in.
    pub crew: Vec<(usize, Health)>,
}

enum Boundary {
    Hull { armor_mm: f64, normal: DVec3 },
    HullExit { armor_mm: f64, normal: DVec3 },
    Module { index: usize, length: f64 },
}

const RICOCHET_ANGLE_COS: f64 = 0.26;
const SPALL_RANGE: f64 = 9.0;

/// Runs a projectile through a ship. `None` when it misses every solid part.
pub fn strike(
    ship: &mut Ship,
    shot: &Penetrator,
    rng: &mut Rng,
    events: &mut Vec<Event>,
) -> Option<Impact> {
    let mut boundaries = Vec::new();
    for volume in &ship.spec.hull {
        if let Some(span) = volume.shape.intersect(shot.origin, shot.dir) {
            let armor_mm = volume.armor_mm;
            let normal = span.enter_normal;
            boundaries.push((span.enter, Boundary::Hull { armor_mm, normal }));
            let normal = span.exit_normal;
            boundaries.push((span.exit, Boundary::HullExit { armor_mm, normal }));
        }
    }
    for (index, module) in ship.spec.modules.iter().enumerate() {
        let gone = module.kind.is_external() && ship.modules[index].integrity <= 0.0;
        let folded = module.kind == super::spec::ModuleKind::Radiator && ship.radiators < 0.5;
        if gone || folded {
            continue;
        }
        if let Some(span) = module.shape.intersect(shot.origin, shot.dir) {
            let length = span.exit - span.enter;
            boundaries.push((span.enter, Boundary::Module { index, length }));
        }
    }
    if boundaries.is_empty() {
        return None;
    }
    boundaries.sort_by(|a, b| a.0.total_cmp(&b.0));

    let first = &boundaries[0];
    let normal = match &first.1 {
        Boundary::Hull { normal, .. } | Boundary::HullExit { normal, .. } => *normal,
        Boundary::Module { index, .. } => {
            let shape = ship.spec.modules[*index].shape;
            face_normal(&shape, shot.origin + shot.dir * first.0)
        }
    };
    let mut impact = Impact {
        weapon: shot.weapon,
        outcome: Outcome::Penetrated,
        entry: shot.origin + shot.dir * first.0,
        normal,
        dir: shot.dir,
        exit: None,
        path_end: shot.origin + shot.dir * first.0,
        spall: Vec::new(),
        modules: Vec::new(),
        crew: Vec::new(),
    };

    let mut penetration = shot.penetration;
    let mut depth = 0u32;
    let mut inside_from = first.0;
    for (at, boundary) in boundaries {
        let point = shot.origin + shot.dir * at;
        impact.path_end = point;
        match boundary {
            Boundary::Hull { armor_mm, normal } => {
                depth += 1;
                if depth > 1 {
                    continue;
                }
                let slope = -shot.dir.dot(normal);
                if slope < RICOCHET_ANGLE_COS && penetration < armor_mm * 4.0 {
                    impact.outcome = Outcome::Ricochet;
                    return Some(impact);
                }
                penetration -= armor_mm / slope.max(0.1);
                if penetration <= 0.0 {
                    impact.outcome = Outcome::Stopped;
                    return Some(impact);
                }
                inside_from = at;
                let pieces = spall_count(shot.weapon);
                spall(ship, point, shot, pieces, rng, events, &mut impact);
            }
            Boundary::HullExit { armor_mm, normal } => {
                depth = depth.saturating_sub(1);
                if depth > 0 {
                    continue;
                }
                let start = shot.origin + shot.dir * inside_from;
                sweep_crew(
                    ship,
                    start,
                    point,
                    shot.radius,
                    true,
                    rng,
                    events,
                    &mut impact,
                );
                let slope = shot.dir.dot(normal);
                penetration -= armor_mm / slope.max(0.1);
                if penetration <= 0.0 {
                    return Some(impact);
                }
                impact.exit = Some(point);
                impact.outcome = Outcome::ThroughAndThrough;
            }
            Boundary::Module { index, length } => {
                // Slugs dump more energy in dense machinery; everything loses speed there.
                let share = (length / 3.0).clamp(0.35, 1.3);
                ship.damage_module(index, shot.damage * share, rng, events);
                note_module(ship, index, &mut impact);
                ignite(ship, index, shot.damage, rng, events);
                penetration -= ship.spec.modules[index].kind.density() * length;
                if depth > 0 {
                    let pieces = spall_count(shot.weapon) / 2;
                    spall(ship, point, shot, pieces, rng, events, &mut impact);
                }
                if penetration <= 0.0 {
                    if depth > 0 {
                        let start = shot.origin + shot.dir * inside_from;
                        let end = point + shot.dir * (length * 0.5);
                        impact.path_end = end;
                        sweep_crew(
                            ship,
                            start,
                            end,
                            shot.radius,
                            true,
                            rng,
                            events,
                            &mut impact,
                        );
                    }
                    return Some(impact);
                }
            }
        }
        if ship.destroyed {
            return Some(impact);
        }
    }
    Some(impact)
}

fn spall_count(weapon: Weapon) -> usize {
    match weapon {
        Weapon::Pdc => 3,
        Weapon::Slug => 16,
        Weapon::Torpedo => 14,
        Weapon::Fragment => 1,
    }
}

/// Fragments knocked loose behind armour or machinery, spreading in a cone.
fn spall(
    ship: &mut Ship,
    from: DVec3,
    shot: &Penetrator,
    pieces: usize,
    rng: &mut Rng,
    events: &mut Vec<Event>,
    impact: &mut Impact,
) {
    for _ in 0..pieces {
        let dir = rng.cone(shot.dir, 0.6);
        let mut reach = SPALL_RANGE * rng.range(0.4, 1.0);
        let mut struck = None;
        for (index, module) in ship.spec.modules.iter().enumerate() {
            if let Some(span) = module.shape.intersect(from, dir)
                && span.enter > 0.05
                && span.enter < reach
            {
                reach = span.enter;
                struck = Some(index);
            }
        }
        if let Some(index) = struck {
            ship.damage_module(index, (shot.damage * 0.06).min(1.6), rng, events);
            note_module(ship, index, impact);
            // Fragments that enter a manned module keep going a little way.
            reach += 2.0;
        }
        let end = from + dir * reach;
        impact.spall.push((from, end));
        sweep_crew(ship, from, end, 0.25, false, rng, events, impact);
    }
}

fn sweep_crew(
    ship: &mut Ship,
    from: DVec3,
    to: DVec3,
    radius: f64,
    lethal: bool,
    rng: &mut Rng,
    events: &mut Vec<Event>,
    impact: &mut Impact,
) {
    const BODY_RADIUS: f64 = 0.4;
    for index in 0..ship.crew.len() {
        if ship.crew[index].health == Health::Dead {
            continue;
        }
        let position = ship.crew[index].position;
        let (_, distance) = super::math::closest_approach(from - position, to - position);
        if distance > radius + BODY_RADIUS {
            continue;
        }
        let kills = lethal || rng.chance(0.35);
        ship.hurt(index, kills, events);
        let health = ship.crew[index].health;
        impact.crew.retain(|(member, _)| *member != index);
        impact.crew.push((index, health));
    }
}

fn note_module(ship: &Ship, index: usize, impact: &mut Impact) {
    let state = ship.modules[index].state();
    impact.modules.retain(|(module, _)| *module != index);
    impact.modules.push((index, state));
}

fn ignite(ship: &mut Ship, index: usize, damage: f64, rng: &mut Rng, events: &mut Vec<Event>) {
    if ship.atmosphere > 0.25
        && !ship.modules[index].kind.is_external()
        && ship.modules[index].fire <= 0.0
        && rng.chance((damage * 0.03).min(0.6) * ship.atmosphere)
    {
        ship.modules[index].fire = 0.3;
        events.push(Event::FireStarted {
            ship: ship.id,
            module: index,
        });
    }
}

fn face_normal(shape: &Box3, point: DVec3) -> DVec3 {
    let local = (point - shape.center) / shape.half;
    let size = local.abs();
    if size.x >= size.y && size.x >= size.z {
        DVec3::X * local.x.signum()
    } else if size.y >= size.z {
        DVec3::Y * local.y.signum()
    } else {
        DVec3::Z * local.z.signum()
    }
}

#[cfg(test)]
mod tests {
    use super::super::ShipId;
    use super::super::spec::{ModuleKind, ShipClass, spec};
    use super::*;
    use std::sync::Arc;

    fn ship() -> Ship {
        let spec = Arc::new(spec(ShipClass::Equinox));
        Ship::new(ShipId(0), spec, "Alvo".into(), 0, DVec3::ZERO)
    }

    fn slug(origin: DVec3, dir: DVec3) -> Penetrator {
        Penetrator {
            weapon: Weapon::Slug,
            origin,
            dir,
            penetration: 900.0,
            damage: 30.0,
            radius: 0.7,
        }
    }

    fn hit(ship: &mut Ship, shot: &Penetrator) -> (Option<Impact>, Vec<Event>) {
        let mut events = Vec::new();
        let impact = strike(ship, shot, &mut Rng::new(3), &mut events);
        (impact, events)
    }

    #[test]
    fn a_shot_past_the_hull_does_nothing() {
        let mut ship = ship();
        let (impact, events) = hit(&mut ship, &slug(DVec3::new(50.0, 60.0, 0.0), DVec3::NEG_X));
        assert!(impact.is_none() && events.is_empty());
    }

    #[test]
    fn slug_through_the_reactor_damages_it_and_exits() {
        let mut ship = ship();
        let (impact, _) = hit(&mut ship, &slug(DVec3::new(100.0, 0.0, 22.6), DVec3::NEG_X));
        let impact = impact.expect("hit");
        let reactor = ship
            .spec
            .modules_of(ModuleKind::Reactor)
            .next()
            .expect("reactor");
        assert!(ship.modules[reactor].integrity < 0.7);
        assert!(impact.modules.iter().any(|(index, _)| *index == reactor));
        assert_eq!(impact.outcome, Outcome::ThroughAndThrough);
    }

    #[test]
    fn slug_kills_the_crew_member_in_its_path() {
        let mut ship = ship();
        let seat = ship.crew[0].position;
        let origin = DVec3::new(seat.x, 80.0, seat.z);
        let (impact, _) = hit(&mut ship, &slug(origin, DVec3::NEG_Y));
        assert_eq!(ship.crew[0].health, Health::Dead);
        let crew = impact.expect("hit").crew;
        assert!(crew.contains(&(0, Health::Dead)));
    }

    #[test]
    fn small_rounds_stop_at_the_bow_shield() {
        let mut ship = ship();
        let shot = Penetrator {
            weapon: Weapon::Pdc,
            penetration: 60.0,
            damage: 1.0,
            radius: 0.1,
            ..slug(DVec3::new(6.0, 6.0, -100.0), DVec3::Z)
        };
        let (impact, events) = hit(&mut ship, &shot);
        assert_eq!(impact.expect("hit").outcome, Outcome::Stopped);
        assert!(events.is_empty());
    }

    #[test]
    fn grazing_small_rounds_ricochet() {
        let mut ship = ship();
        let shot = Penetrator {
            weapon: Weapon::Pdc,
            penetration: 60.0,
            damage: 1.0,
            radius: 0.1,
            ..slug(
                DVec3::new(5.0, 7.5, -20.0),
                DVec3::new(0.0, -0.15, 1.0).normalize(),
            )
        };
        let (impact, _) = hit(&mut ship, &shot);
        assert_eq!(impact.expect("hit").outcome, Outcome::Ricochet);
    }

    #[test]
    fn folded_radiators_cannot_be_hit() {
        for (deployed, touched) in [(1.0, true), (0.0, false)] {
            let mut ship = ship();
            ship.radiators = deployed;
            let (impact, _) = hit(&mut ship, &slug(DVec3::new(18.0, 50.0, 9.0), DVec3::NEG_Y));
            assert_eq!(impact.is_some(), touched);
        }
    }

    #[test]
    fn full_magazine_can_take_the_ship_with_it() {
        let mut lost = 0;
        for seed in 0..100 {
            let mut ship = ship();
            let magazine = ship
                .spec
                .modules_of(ModuleKind::Magazine)
                .next()
                .expect("magazine");
            ship.damage_module(magazine, 1000.0, &mut Rng::new(seed), &mut Vec::new());
            assert_eq!(ship.torpedoes, 0);
            lost += usize::from(ship.destroyed);
        }
        assert!((45..85).contains(&lost), "{lost} of 100");
    }
}
