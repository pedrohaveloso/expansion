//! What happens after something hits a hull: armour, over-penetration, spall and casualties.

use super::crew::Toll;
use super::fit::{Plating, resistance};
use super::math::{Box3, Rng};
use super::packing::short;
use super::ship::{BREACH_SECONDS, Core, ModuleState, Ship};
use super::spec::ModuleKind;
use super::train::is_volatile;
use super::{Event, Loss};
use bevy::math::DVec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Weapon {
    Pdc,
    Slug,
    Torpedo,
    Fragment,
    Shell,
    Rocket,
    Laser,
    /// The heavy guided slug of a coilgun.
    Coil,
}

impl Weapon {
    /// Enough energy to break whatever it meets, and not just to damage it.
    pub fn is_heavy(self) -> bool {
        match self {
            Self::Slug | Self::Torpedo | Self::Coil => true,
            Self::Pdc | Self::Fragment | Self::Shell | Self::Rocket | Self::Laser => false,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Pdc => "Projétil de 40 mm",
            Self::Slug => "Projétil de railgun",
            Self::Torpedo => "Míssil",
            Self::Fragment => "Estilhaço",
            Self::Shell => "Granada",
            Self::Rocket => "Foguete",
            Self::Laser => "Laser",
            Self::Coil => "Projétil guiado",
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
    /// Splinters knocked loose, relative to a plain projectile.
    pub spall: f64,
    /// Chance of setting fire to a part, on top of what the air on board allows.
    pub fire: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Ricochet,
    Stopped,
    Penetrated,
    ThroughAndThrough,
}

impl Outcome {
    /// Whether the shot got past the armour.
    pub fn pierced(self) -> bool {
        match self {
            Self::Penetrated | Self::ThroughAndThrough => true,
            Self::Ricochet | Self::Stopped => false,
        }
    }
}

/// Everything the hit camera needs to replay a hit.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Impact {
    pub weapon: Weapon,
    pub outcome: Outcome,
    #[serde(with = "short")]
    pub entry: DVec3,
    #[serde(with = "short")]
    pub normal: DVec3,
    #[serde(with = "short")]
    pub dir: DVec3,
    pub exit: Option<DVec3>,
    #[serde(with = "short")]
    pub path_end: DVec3,
    /// Splinters, from where to where. Only the ships involved are told about them.
    pub spall: Vec<(DVec3, DVec3)>,
    /// Modules touched and the state they were left in.
    pub modules: Vec<(usize, ModuleState)>,
    /// People lost in each squad it went through.
    pub crew: Vec<(usize, Toll)>,
    /// What this hit set off, when it is the one that blew the ship up.
    pub fatal: Option<Loss>,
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
    let whole = !ship.destroyed;
    let before = ship.crew.clone();
    let mut impact = run_through(ship, shot, rng, events)?;
    // Everybody it cost, on its way and in what it broke.
    for (squad, (now, then)) in ship.crew.iter().zip(&before).enumerate() {
        let toll = Toll {
            dead: now.dead.saturating_sub(then.dead),
            wounded: now.wounded.saturating_sub(then.wounded),
        };
        if !toll.is_empty() {
            impact.count(squad, toll);
        }
    }
    impact.fatal = ship.lost_to.filter(|_| whole && ship.destroyed);
    Some(impact)
}

fn run_through(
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
        let folded = module.kind == ModuleKind::Radiator && ship.radiators < 0.5;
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
        fatal: None,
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
                let sound = ship.plating_at(point);
                let resistance = resistance(ship.spec.fit.plating, shot.weapon);
                let met = armor_mm * sound * resistance / slope.max(0.1);
                scar(ship, point, shot, (penetration / met.max(1.0)).min(1.0));
                penetration -= met;
                if penetration <= 0.0 {
                    impact.outcome = Outcome::Stopped;
                    return Some(impact);
                }
                inside_from = at;
                let pieces = splinters(shot, 1.0);
                spall(ship, point, shot, pieces, rng, events, &mut impact);
            }
            Boundary::HullExit { armor_mm, normal } => {
                depth = depth.saturating_sub(1);
                if depth > 0 {
                    continue;
                }
                let start = shot.origin + shot.dir * inside_from;
                ship.sweep((start, point), shot.radius, 1.0, rng, events);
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
                let shape = ship.spec.modules[index].shape;
                let offset = off_centre(&shape, shot);
                let share = (length / 3.0).clamp(0.35, 1.3) * (1.25 - 0.6 * offset.min(1.0));
                // First what the shot meets, then the general damage around it.
                if shot.weapon.is_heavy() {
                    pierce(ship, index, offset, length, rng, events);
                }
                if !ship.destroyed {
                    ship.damage_module(index, shot.damage * share, rng, events);
                }
                note_module(ship, index, &mut impact);
                ignite(ship, index, shot, rng, events);
                penetration -= ship.spec.modules[index].kind.density() * length;
                if depth > 0 {
                    let pieces = splinters(shot, 0.5);
                    spall(ship, point, shot, pieces, rng, events, &mut impact);
                }
                if penetration <= 0.0 {
                    if depth > 0 {
                        let start = shot.origin + shot.dir * inside_from;
                        let end = point + shot.dir * (length * 0.5);
                        impact.path_end = end;
                        ship.sweep((start, end), shot.radius, 1.0, rng, events);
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

/// What a shot leaves in the plating. `through` is how much of it the shot could cut.
fn scar(ship: &mut Ship, at: DVec3, shot: &Penetrator, through: f64) {
    let (radius, depth) = match shot.weapon {
        Weapon::Slug => (2.6, 0.85),
        Weapon::Coil => (2.8, 0.70),
        Weapon::Torpedo => (3.0, 0.80),
        Weapon::Rocket => (1.8, 0.45),
        Weapon::Shell => (1.6, 0.30),
        // One round is a dent; a long burst opens a way.
        Weapon::Pdc => (1.4, 0.05),
        Weapon::Fragment | Weapon::Laser => return,
    };
    // Sheets with a gap behind them tear instead of denting.
    let tear = if ship.spec.fit.plating == Plating::Spaced {
        1.7
    } else {
        1.0
    };
    ship.wear(at, radius * tear, (depth * through * tear).min(0.92));
}

/// How far from the middle of a part a shot passes: 0 is dead centre, 1 the edge.
fn off_centre(shape: &Box3, shot: &Penetrator) -> f64 {
    let toward = shape.center - shot.origin;
    let aside = toward - shot.dir * toward.dot(shot.dir);
    // Only the directions across the shot matter; the one along it was spent getting here.
    (aside / shape.half).length()
}

/// Half size of the largest reactor whose core grows with it, metres.
const LARGEST_CORE: f64 = 10.0;
/// Share of a reactor's cross-section taken by the plasma core.
const CORE: f64 = 0.24;
/// Share taken by the vessel and magnets that keep it contained.
const VESSEL: f64 = 0.46;
/// Chance per metre, with full racks, of a heavy projectile meeting a warhead.
const WARHEADS_PER_METRE: f64 = 0.16;

/// What a slug or a warhead jet does to the two parts that can take the ship with them.
/// It all depends on where it passes: through the core, through the racks, or past them.
fn pierce(
    ship: &mut Ship,
    index: usize,
    offset: f64,
    length: f64,
    rng: &mut Rng,
    events: &mut Vec<Event>,
) {
    if ship.destroyed {
        return;
    }
    match ship.spec.modules[index].kind {
        ModuleKind::Reactor if ship.core == Core::Online => {
            // The largest plants grow in pumps and shielding, and the plasma stays as it is.
            let half = ship.spec.modules[index].shape.half;
            let offset = offset * (half.max_element() / LARGEST_CORE).max(1.0);
            if offset < CORE {
                ship.modules[index].integrity = 0.0;
                ship.blow_up(Loss::Reactor, events);
            } else if offset < VESSEL {
                ship.modules[index].integrity = 0.0;
                ship.core = Core::Breaching(BREACH_SECONDS);
                events.push(Event::CoreBreaching { ship: ship.id });
            }
        }
        ModuleKind::Magazine => {
            let loaded = ship.racks() * ship.spec.exposure(index);
            if rng.chance(1.0 - (-length * WARHEADS_PER_METRE * loaded).exp()) {
                ship.modules[index].integrity = 0.0;
                ship.blow_up(Loss::Magazine, events);
            }
        }
        // Eight spheres of propellant and oxidiser: one is enough.
        ModuleKind::Tank
            if is_volatile(ship.spec.class)
                && rng.chance(1.0 - (-length * WARHEADS_PER_METRE).exp()) =>
        {
            ship.modules[index].integrity = 0.0;
            ship.blow_up(Loss::Cargo, events);
        }
        _ => {}
    }
}

fn splinters(shot: &Penetrator, share: f64) -> usize {
    let whole = match shot.weapon {
        Weapon::Pdc => 3,
        Weapon::Slug | Weapon::Coil => 16,
        Weapon::Torpedo => 14,
        Weapon::Shell => 9,
        Weapon::Rocket => 7,
        Weapon::Fragment => 1,
        Weapon::Laser => 0,
    };
    (f64::from(whole) * shot.spall * share) as usize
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
        ship.sweep((from, end), 0.25, 0.35, rng, events);
    }
}

impl Impact {
    /// Adds people of a squad to what the shot did.
    pub fn count(&mut self, squad: usize, toll: Toll) {
        match self.crew.iter_mut().find(|(at, _)| *at == squad) {
            Some((_, before)) => *before = before.plus(toll),
            None => self.crew.push((squad, toll)),
        }
    }

    /// Everybody it hurt, whatever their squad.
    pub fn toll(&self) -> Toll {
        let tolls = self.crew.iter().map(|(_, toll)| *toll);
        tolls.fold(Toll::default(), Toll::plus)
    }
}

fn note_module(ship: &Ship, index: usize, impact: &mut Impact) {
    let state = ship.modules[index].state();
    impact.modules.retain(|(module, _)| *module != index);
    impact.modules.push((index, state));
}

fn ignite(
    ship: &mut Ship,
    index: usize,
    shot: &Penetrator,
    rng: &mut Rng,
    events: &mut Vec<Event>,
) {
    let module = &ship.modules[index];
    if module.kind.is_external() || module.fire > 0.0 {
        return;
    }
    let air = if ship.atmosphere > 0.25 {
        (shot.damage * 0.03).min(0.6) * ship.atmosphere
    } else {
        0.0
    };
    // Tanks and magazines bring their own oxidizer: an incendiary needs no air there.
    let fed = matches!(module.kind, ModuleKind::Tank | ModuleKind::Magazine);
    let burns = shot.fire * if fed { 1.0 } else { ship.atmosphere };
    let chance = 1.0 - (1.0 - air) * (1.0 - burns);
    if chance > 0.0 && rng.chance(chance) {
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
    use super::super::spec::{ShipClass, spec};
    use super::*;
    use std::sync::Arc;

    fn ship() -> Ship {
        let spec = Arc::new(spec(ShipClass::Gibraltar).clone());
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
            spall: 1.0,
            fire: 0.0,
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
    fn where_a_slug_crosses_the_reactor_decides_what_happens() {
        // The reactor is centred at z 22.6 and reaches 3.6 m either way.
        for (z, exploded, breached) in [
            (22.6, true, false),
            (24.0, false, true),
            (25.8, false, false),
        ] {
            let mut ship = ship();
            let (impact, _) = hit(&mut ship, &slug(DVec3::new(100.0, 0.0, z), DVec3::NEG_X));
            let reactor = ship
                .spec
                .modules_of(ModuleKind::Reactor)
                .next()
                .expect("reactor");
            assert_eq!(ship.destroyed, exploded, "at {z}");
            assert_eq!(matches!(ship.core, Core::Breaching(_)), breached, "at {z}");
            assert!(ship.modules[reactor].integrity < 1.0, "at {z}");
            assert!(
                impact
                    .expect("hit")
                    .modules
                    .iter()
                    .any(|(index, _)| *index == reactor)
            );
        }
    }

    #[test]
    fn small_rounds_cannot_set_off_the_reactor() {
        let mut ship = ship();
        ship.radiators = 0.0;
        for _ in 0..12 {
            let shot = Penetrator {
                weapon: Weapon::Pdc,
                penetration: 90.0,
                damage: 1.0,
                radius: 0.1,
                ..slug(DVec3::new(100.0, 0.0, 22.6), DVec3::NEG_X)
            };
            hit(&mut ship, &shot);
        }
        assert!(!ship.destroyed && ship.core == Core::Online);
    }

    #[test]
    fn a_magazine_explodes_only_as_far_as_it_is_loaded() {
        let lost = |torpedoes: u32| {
            (0..200)
                .filter(|&seed| {
                    let mut ship = ship();
                    ship.torpedoes.set_total(torpedoes);
                    let shot = slug(DVec3::new(100.0, -2.4, -16.5), DVec3::NEG_X);
                    strike(&mut ship, &shot, &mut Rng::new(seed), &mut Vec::new());
                    ship.destroyed
                })
                .count()
        };
        let (full, half, empty) = (lost(8), lost(4), lost(0));
        assert!(full > 100, "{full} of 200");
        assert!(
            half < full && half > empty,
            "{half} half loaded, {full} full"
        );
        assert_eq!(empty, 0);
    }

    #[test]
    fn the_shot_that_sets_off_the_magazine_says_so() {
        let shot = slug(DVec3::new(100.0, -2.4, -16.5), DVec3::NEG_X);
        let mut told = 0;
        for seed in 0..40 {
            let mut ship = ship();
            let mut rng = Rng::new(seed);
            let first = strike(&mut ship, &shot, &mut rng, &mut Vec::new()).expect("hit");
            assert_eq!(first.fatal.is_some(), ship.destroyed);
            if !ship.destroyed {
                continue;
            }
            told += 1;
            assert_eq!(first.fatal, Some(Loss::Magazine));
            let broken = |(module, state): &(usize, ModuleState)| {
                ship.spec.modules[*module].kind == ModuleKind::Magazine
                    && *state == ModuleState::Destroyed
            };
            assert!(first.modules.iter().any(broken), "the plan shows it whole");
            // The next one finds a wreck.
            let next = strike(&mut ship, &shot, &mut rng, &mut Vec::new()).expect("hit");
            assert_eq!(next.fatal, None);
        }
        assert!(told > 10, "{told} of 40");
    }

    #[test]
    fn slug_kills_people_in_its_path() {
        let mut ship = ship();
        let bridge = ship.spec.modules_of(ModuleKind::Bridge).next();
        let seat = ship.spec.modules[bridge.expect("bridge")].shape.center;
        let origin = DVec3::new(seat.x, 80.0, seat.z);
        let mut told = 0;
        for seed in 0..20 {
            let mut ship = ship.clone();
            let shot = slug(origin, DVec3::NEG_Y);
            let impact = strike(&mut ship, &shot, &mut Rng::new(seed), &mut Vec::new());
            let toll = impact.expect("hit").toll();
            assert_eq!(u32::from(toll.dead), ship.dead());
            told += u32::from(toll.dead);
        }
        assert!(told > 10, "{told} in 20 shots");
        hit(&mut ship, &slug(origin + DVec3::Z * 300.0, DVec3::NEG_Y));
        assert_eq!(ship.dead(), 0);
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
            assert_eq!(ship.torpedoes.total(), 0);
            lost += usize::from(ship.destroyed);
        }
        assert!((30..65).contains(&lost), "{lost} of 100");
    }
}
