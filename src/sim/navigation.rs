//! Flight computer: turns "go there" and "stop" into heading, thrust and thrusters.
//!
//! Speeds are measured against the battlefield, the frame the rocks sit in.

use super::Battle;
use super::math::G;
use super::ship::Ship;
use super::spec::ModuleKind;
use bevy::math::DVec3;

/// What the helm should do right now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Maneuver {
    /// World direction for the nose; `None` keeps the current one.
    pub heading: Option<DVec3>,
    /// Same scale as `Controls::throttle`.
    pub throttle: f64,
    /// World-space thruster push, each axis in -1..=1.
    pub push: DVec3,
}

impl Maneuver {
    /// Drift along with everything as it is.
    pub const IDLE: Self = Self {
        heading: None,
        throttle: 0.0,
        push: DVec3::ZERO,
    };
}

/// Below this the ship counts as stopped, m/s.
pub const AT_REST: f64 = 1.5;
/// Distance from the destination at which a trip is over, metres.
pub const ARRIVED: f64 = 120.0;
/// Speed the assisted throttle settles at with power at 100%, m/s.
pub const ASSISTED_SPEED: f64 = 420.0;
/// Speed changes thrusters handle on their own, without turning the ship, m/s.
const FINE: f64 = 9.0;
/// Share of the drive's braking power that plans may count on. The rest covers the turn.
const MARGIN: f64 = 0.62;

/// Acceleration of the main drive at 100% power, m/s².
pub fn thrust(ship: &Ship) -> f64 {
    ship.spec.cruise_g * G * ship.output(ModuleKind::Drive) * ship.main_power()
}

/// Seconds to swing the ship end for end.
fn flip_time(ship: &Ship) -> f64 {
    let (rate, acc) = (ship.spec.turn_rate, ship.spec.turn_acceleration);
    std::f64::consts::PI / rate + rate / acc
}

/// Distance covered before coming to rest from the current speed, turn included.
pub fn stopping_distance(ship: &Ship) -> f64 {
    let speed = ship.vel.length();
    speed * speed / (2.0 * thrust(ship).max(0.1)) + speed * flip_time(ship) * 0.6
}

/// Works the velocity toward `wanted`, using no more than `power`.
pub fn seek_velocity(ship: &Ship, wanted: DVec3, power: f64) -> Maneuver {
    let change = wanted - ship.vel;
    let size = change.length();
    let reach = ship.spec.strafe_g * G;
    // Thrusters always help; for small corrections they do all the work.
    let push = (change / (reach * 0.7)).clamp_length_max(1.0);
    if size < FINE {
        return Maneuver {
            heading: None,
            throttle: 0.0,
            push,
        };
    }
    let heading = change / size;
    let aligned = ship.forward().dot(heading);
    let throttle = if aligned > 0.96 {
        // Ease off near the end so the drive does not overshoot.
        power.min((size / thrust(ship).max(0.1)).max(0.08))
    } else {
        0.0
    };
    Maneuver {
        heading: Some(heading),
        throttle,
        push,
    }
}

/// Brings the ship to rest and holds it there.
pub fn halt(ship: &Ship) -> Maneuver {
    seek_velocity(ship, DVec3::ZERO, 1.0)
}

/// Assisted acceleration along `course`: gains speed that way and kills sideways drift, so
/// the ship ends up going where the pilot points instead of where it was already going.
pub fn follow(ship: &Ship, course: DVec3, power: f64) -> Maneuver {
    let along = ship.vel.dot(course);
    let drift = ship.vel - course * along;
    let limit = ASSISTED_SPEED * power;
    let gain = if along < limit {
        // Drift is worked off while accelerating, never instead of it.
        (limit - along).min(drift.length().max(90.0))
    } else {
        0.0
    };
    seek_velocity(ship, course * (along + gain), power)
}

/// Drive along `course` with the thrusters working off whatever pulls to the side. Speed
/// already gained that way is kept, so there is still a ship with inertia underneath.
pub fn steady(ship: &Ship, course: DVec3, power: f64) -> Maneuver {
    let lined_up = ship.forward().dot(course) > 0.95;
    let mut push = trim(ship, course);
    if !lined_up {
        // The thrusters answer at once; the drive waits for the nose.
        push = (push + course).clamp_length_max(1.0);
    }
    Maneuver {
        heading: Some(course),
        throttle: if lined_up { power } else { 0.0 },
        push,
    }
}

/// Hands off the controls: keeps the speed along the nose and lets the rest die out.
pub fn settle(ship: &Ship) -> Maneuver {
    Maneuver {
        push: trim(ship, ship.forward()),
        ..Maneuver::IDLE
    }
}

/// Thruster push against any motion across `course`.
fn trim(ship: &Ship, course: DVec3) -> DVec3 {
    let drift = ship.vel - course * ship.vel.dot(course);
    (-drift / (ship.spec.strafe_g * G).max(0.1)).clamp_length_max(1.0)
}

/// Dorsal direction that lets the most turrets see along `sight`: guns on one side are
/// turned to it, and guns on both sides share it from the beam.
pub fn bank(ship: &Ship, heading: DVec3, sight: DVec3) -> Option<DVec3> {
    let decks: f64 = ship
        .spec
        .railguns
        .iter()
        .filter(|mount| mount.is_turret())
        .map(|mount| mount.position.y.signum())
        .sum();
    if !ship.spec.has_turrets() {
        return None;
    }
    let across = (sight - heading * sight.dot(heading)).try_normalize()?;
    // Dead ahead every deck sees the target; there is nothing to gain from rolling.
    if sight.angle_between(heading) < 0.12 {
        return None;
    }
    Some(if decks.abs() < 0.5 {
        let up = heading.cross(across);
        // Of the two ways to lie flat, the one closer to how the ship lies now.
        if up.dot(ship.rot * DVec3::Y) < 0.0 {
            -up
        } else {
            up
        }
    } else {
        across * decks.signum()
    })
}

/// Flies to `goal` and stops there, going around rocks. `None` once it has arrived.
pub fn travel(battle: &Battle, ship: &Ship, goal: DVec3) -> Option<Maneuver> {
    let speed = ship.vel.length();
    if ship.pos.distance(goal) < ARRIVED && speed < AT_REST * 3.0 {
        return None;
    }
    let margin = ship.spec.radius + 170.0;
    let leg = battle.detour(ship.pos, goal, margin).unwrap_or(goal);
    let offset = leg - ship.pos;
    let distance = offset.length();
    let way = offset.normalize_or(ship.forward());
    // Fastest approach that still leaves room to turn around and brake. On the way past a
    // rock there is no need to stop, only to be able to turn the corner.
    let room = if leg == goal {
        distance
    } else {
        distance + ship.pos.distance(goal) * 0.4
    };
    let brake = thrust(ship) * MARGIN;
    let turn = brake * flip_time(ship) * 0.8;
    let fastest =
        ((turn * turn + 2.0 * brake * (room - ARRIVED * 0.4).max(0.0)).sqrt() - turn).max(0.0);
    let mut plan = seek_velocity(ship, way * fastest.min(900.0), 1.0);
    // While coasting toward the turning point, face the way the brakes will be needed.
    if plan.throttle <= 0.0 && plan.heading.is_none() && speed > 60.0 {
        plan.heading = Some(-ship.vel / speed);
    }
    Some(plan)
}

#[cfg(test)]
mod tests {
    use super::super::field::{Rock, Terrain};
    use super::super::spec::ShipClass;
    use super::super::{DT, ShipId};
    use super::*;

    fn alone(class: ShipClass) -> Battle {
        let mut battle = Battle::new(1);
        battle.add_ship(class, "Nave".into(), 0, DVec3::ZERO, None);
        battle
    }

    fn apply(battle: &mut Battle, plan: Maneuver) {
        let ship = &mut battle.ships[0];
        if let Some(heading) = plan.heading {
            ship.controls.heading = heading;
        }
        ship.controls.throttle = plan.throttle;
        ship.controls.strafe = ship.rot.inverse() * plan.push;
        battle.step();
    }

    #[test]
    fn every_class_stops_in_about_the_predicted_distance() {
        for class in ShipClass::ALL {
            let mut battle = alone(class);
            battle.ships[0].vel = DVec3::new(180.0, 60.0, -240.0);
            let predicted = stopping_distance(&battle.ships[0]);
            let mut time = 0.0;
            while battle.ships[0].vel.length() > AT_REST {
                let plan = halt(battle.ship(ShipId(0)));
                apply(&mut battle, plan);
                time += DT;
                assert!(time < 120.0, "{class:?} never stops");
            }
            let covered = battle.ships[0].pos.length();
            let ratio = covered / predicted;
            assert!(
                (0.55..1.35).contains(&ratio),
                "{class:?}: {covered} against {predicted}"
            );
        }
    }

    #[test]
    fn a_stopped_ship_stays_stopped() {
        let mut battle = alone(ShipClass::Gibraltar);
        battle.ships[0].vel = DVec3::X * 60.0;
        for _ in 0..60 * 30 {
            let plan = halt(battle.ship(ShipId(0)));
            apply(&mut battle, plan);
        }
        let parked = battle.ships[0].pos;
        for _ in 0..60 * 20 {
            let plan = halt(battle.ship(ShipId(0)));
            apply(&mut battle, plan);
        }
        assert!(battle.ships[0].pos.distance(parked) < 5.0);
    }

    #[test]
    fn assisted_flight_goes_where_it_points_despite_drift() {
        for class in ShipClass::ALL {
            let mut battle = alone(class);
            battle.ships[0].vel = DVec3::new(0.0, 0.0, -200.0);
            for _ in 0..60 * 45 {
                let plan = follow(battle.ship(ShipId(0)), DVec3::X, 1.0);
                apply(&mut battle, plan);
            }
            let way = battle.ships[0].vel.normalize();
            assert!(way.dot(DVec3::X) > 0.99, "{class:?} still drifts: {way}");
            assert!(battle.ships[0].vel.length() < ASSISTED_SPEED * 1.1);
        }
    }

    #[test]
    fn every_class_travels_and_parks_at_the_mark() {
        for class in ShipClass::ALL {
            let mut battle = alone(class);
            battle.ships[0].vel = DVec3::new(0.0, 40.0, 120.0);
            let goal = DVec3::new(6_000.0, 900.0, -2_500.0);
            let mut time = 0.0;
            while let Some(plan) = travel(&battle, battle.ship(ShipId(0)), goal) {
                apply(&mut battle, plan);
                time += DT;
                assert!(
                    time < 180.0,
                    "{class:?} is still {} m away",
                    battle.ships[0].pos.distance(goal)
                );
            }
        }
    }

    #[test]
    fn trips_go_around_rocks() {
        for class in [ShipClass::Artemis, ShipClass::Atlantic] {
            let mut battle = alone(class);
            battle.rocks.push(Rock {
                center: DVec3::X * 4_000.0,
                radius: 700.0,
                seed: 1,
                terrain: Terrain::Stone,
            });
            let goal = DVec3::X * 8_000.0;
            let mut time = 0.0;
            while let Some(plan) = travel(&battle, battle.ship(ShipId(0)), goal) {
                apply(&mut battle, plan);
                time += DT;
                assert!(time < 240.0, "{class:?} is stuck");
            }
            assert!(
                !battle
                    .events
                    .iter()
                    .any(|e| matches!(e, super::super::Event::Collision { .. }))
            );
        }
    }
}
