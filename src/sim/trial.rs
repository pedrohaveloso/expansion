//! A shot at a ship that is not in any battle: what it would go through, and how often it would
//! be the end of it. It uses the very rules of the battle.

use super::arms::{Belt, Cannon, IGNITION, Missile, Rail, Slug, Special};
use super::damage::{Impact, strike};
use super::math::Rng;
use super::mission::Tally;
use super::ordnance::{Course, Seek, Torpedo};
use super::ship::{Core, Health, Ship};
use super::spec::ShipSpec;
use super::{Battle, Event, ShipId};
use bevy::math::DVec3;
use std::sync::Arc;

/// What is fired at the ship.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Threat {
    Rail(Rail, Slug),
    Cannon(Cannon, Belt),
    Missile(Missile),
    Special(Special),
}

impl Threat {
    pub fn name(self) -> &'static str {
        match self {
            Self::Rail(rail, _) => rail.spec().name,
            Self::Cannon(cannon, _) => cannon.spec().name,
            Self::Missile(missile) => missile.spec().name,
            Self::Special(special) => special.spec().name,
        }
    }

    /// Radius of the circle that holds most of the shots at a distance, and the time they take
    /// to get there. Missiles steer, so neither says anything about them.
    pub fn flight(self, distance: f64) -> Option<(f64, f64)> {
        let (spread, speed) = match self {
            Self::Rail(rail, _) => (rail.spec().spread, rail.spec().speed),
            Self::Cannon(cannon, _) => (cannon.spec().spread, cannon.spec().speed),
            Self::Special(special) => (special.spec().spread, special.spec().speed),
            Self::Missile(_) => return None,
        };
        Some((spread * distance, distance / speed))
    }
}

/// How a shot along one line usually ends.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Odds {
    /// Share of the shots that blow the ship up.
    pub lost: f64,
    /// Share that leave the reactor failing.
    pub failing: f64,
    /// People killed or wounded by each, on average.
    pub hurt: f64,
}

#[derive(Debug, Clone)]
pub struct Trial {
    /// The ship after one of the shots.
    pub ship: Ship,
    pub impact: Impact,
    pub odds: Odds,
    /// Plate where it went in, in millimetres, and what it amounts to at this angle.
    pub plate: Option<(f64, f64)>,
}

/// Shots tried along each line.
const SHOTS: u64 = 40;

/// Fires along a line in ship space. `None` when it meets nothing.
pub fn shoot(spec: &Arc<ShipSpec>, threat: Threat, origin: DVec3, dir: DVec3) -> Option<Trial> {
    let whole = Ship::new(ShipId(0), spec.clone(), String::new(), 1, DVec3::ZERO);
    let at = super::first_contact(&whole, origin, dir)?;
    // From close by, so no line ends before the ship.
    let origin = origin + dir * (at - 40.0);
    let mut first = None;
    let mut odds = Odds::default();
    for seed in 0..SHOTS {
        let Some((ship, impact)) = once(&whole, threat, origin, dir, seed) else {
            continue;
        };
        let share = 1.0 / SHOTS as f64;
        if ship.destroyed {
            odds.lost += share;
        } else if ship.core != Core::Online {
            odds.failing += share;
        }
        let hurt = ship.crew.iter().filter(|c| c.health != Health::Fit).count();
        odds.hurt += hurt as f64 * share;
        first.get_or_insert((ship, impact));
    }
    let (ship, impact) = first?;
    Some(Trial {
        ship,
        impact,
        odds,
        plate: plate(spec, origin, dir),
    })
}

fn once(
    whole: &Ship,
    threat: Threat,
    origin: DVec3,
    dir: DVec3,
    seed: u64,
) -> Option<(Ship, Impact)> {
    let shot = match threat {
        Threat::Rail(rail, slug) => rail.spec().penetrator(slug, origin, dir),
        Threat::Cannon(cannon, belt) => cannon.spec().penetrator(belt, origin, dir),
        Threat::Special(special) => special.spec().penetrator(origin, dir),
        Threat::Missile(model) => return warhead(whole, model, origin, dir, seed),
    };
    let mut ship = whole.clone();
    let impact = strike(&mut ship, &shot, &mut Rng::new(seed), &mut Vec::new())?;
    Some((ship, impact))
}

fn warhead(
    whole: &Ship,
    model: Missile,
    origin: DVec3,
    dir: DVec3,
    seed: u64,
) -> Option<(Ship, Impact)> {
    let mut battle = Battle::new(seed);
    battle.ships.push(whole.clone());
    battle.tallies.push(Tally::default());
    let pos = origin + dir * super::first_contact(whole, origin, dir)?;
    let vel = dir * model.spec().closing;
    let torpedo = Torpedo {
        id: 0,
        model,
        owner: ShipId(0),
        team: 0,
        course: Course::Direct,
        seek: Seek::Ship(ShipId(0)),
        pos,
        prev_pos: pos,
        vel,
        acc: DVec3::ZERO,
        nose: dir,
        age: IGNITION * 2.0,
        delta_v: 0.0,
        integrity: 1.0,
    };
    battle.warhead(0, &torpedo, pos, true);
    let impact = battle.events.drain(..).find_map(|event| match event {
        Event::Impact { impact, .. } => Some(*impact),
        _ => None,
    })?;
    Some((battle.ships.swap_remove(0), impact))
}

/// Thickness of the first plate on a line, straight through and along the line.
fn plate(spec: &ShipSpec, origin: DVec3, dir: DVec3) -> Option<(f64, f64)> {
    let volumes = spec.hull.iter();
    let entries = volumes.filter_map(|volume| {
        let span = volume.shape.intersect(origin, dir)?;
        let slope = -dir.dot(span.enter_normal);
        (span.enter > 0.0).then_some((span.enter, volume.armor_mm, slope))
    });
    let (_, plate, slope) = entries.min_by(|a, b| a.0.total_cmp(&b.0))?;
    Some((plate, plate / slope.max(0.1)))
}

#[cfg(test)]
mod tests {
    use super::super::spec::{ModuleKind, ShipClass, spec};
    use super::*;

    fn at(class: ShipClass, kind: ModuleKind, dir: DVec3, threat: Threat) -> Option<Trial> {
        let ship = Arc::new(spec(class).clone());
        let part = ship.modules_of(kind).next()?;
        let goal = ship.modules[part].shape.center;
        shoot(&ship, threat, goal - dir * 500.0, dir)
    }

    const HEAVY: Threat = Threat::Rail(Rail::Cidadela, Slug::Dart);

    #[test]
    fn a_slug_through_the_core_ends_the_ship_every_time() {
        let trial = at(ShipClass::Gibraltar, ModuleKind::Reactor, DVec3::X, HEAVY);
        let trial = trial.expect("it cannot miss");
        assert!(trial.odds.lost > 0.99, "{:?}", trial.odds);
        assert!(trial.ship.destroyed);
    }

    #[test]
    fn cannons_do_not_blow_ships_up() {
        let threat = Threat::Cannon(Cannon::Guarda, Belt::Mixed);
        let trial = at(ShipClass::Barents, ModuleKind::Reactor, DVec3::X, threat);
        assert!(trial.expect("it cannot miss").odds.lost < 0.01);
    }

    #[test]
    fn warheads_are_tried_with_their_splinters() {
        let threat = Threat::Missile(Missile::Siroco);
        let trial = at(ShipClass::Gibraltar, ModuleKind::Bridge, DVec3::X, threat);
        let trial = trial.expect("it cannot miss");
        assert!(trial.impact.spall.len() > 5);
        assert!(trial.odds.hurt > 0.5, "{:?}", trial.odds);
    }

    #[test]
    fn empty_space_gives_no_result() {
        let ship = Arc::new(spec(ShipClass::Gibraltar).clone());
        let far = DVec3::new(900.0, 900.0, 900.0);
        assert!(shoot(&ship, HEAVY, far, DVec3::X).is_none());
    }

    #[test]
    fn a_plate_is_thicker_along_a_slanted_line() {
        let ship = spec(ShipClass::Gibraltar);
        let straight = plate(ship, DVec3::X * 200.0, DVec3::NEG_X).expect("hull");
        assert!((straight.0 - straight.1).abs() < 1e-6);
        let way = DVec3::new(-1.0, 0.0, 0.6).normalize();
        let slanted = plate(ship, -way * 200.0, way).expect("hull");
        assert!(slanted.1 > slanted.0 * 1.05);
    }
}
