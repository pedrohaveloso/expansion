//! Small craft: they wait in the hangar of a carrier, fly where its captain sends them, and
//! come back to load, refuel and be patched up.

use super::ai::Pilot;
use super::math::look_rotation;
use super::mission::FARTHEST;
use super::packing::short;
use super::ship::{Core, Health, Ship};
use super::spec::{ModuleKind, Mount, spec};
use super::stores::Loadout;
use super::{Battle, DT, Event, ShipId};
use bevy::math::DVec3;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Seconds between two craft leaving by the same door.
const LAUNCH_GAP: f64 = 0.9;
/// Seconds a craft spends being served, and how many more for everything that broke.
pub const TURNAROUND: f64 = 14.0;
const PATCHING: f64 = 40.0;
/// Speed the catapult adds, m/s.
const CATAPULT: f64 = 55.0;
/// Distance from a door and speed past it at which the arm of the hangar can catch a craft.
const CATCH_RANGE: f64 = 60.0;
const CATCH_SPEED: f64 = 70.0;
/// Speed at which the arm brings it in, m/s.
const REEL: f64 = 32.0;
/// Skill of the people who fly them.
const NERVE: f64 = 0.6;

/// Place of a craft aboard its carrier.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Berth {
    pub carrier: ShipId,
    /// 0 or 1.
    pub flight: u8,
    /// Number of the craft aboard, from 0: where its own orders are kept.
    pub place: u8,
    pub docked: bool,
    /// Seconds until it can fly again.
    pub turnaround: f64,
}

/// What a flight was told to do.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum Sortie {
    /// Stay in the hangar, or come back to it.
    #[default]
    Hold,
    Strike(ShipId),
    Escort(ShipId),
    /// Go to a place and fight whoever comes near it.
    Patrol(#[serde(with = "short")] DVec3),
}

impl Sortie {
    /// The same order, or `Hold` when it names a ship or a place that does not exist.
    #[must_use]
    pub fn checked(self, ships: usize) -> Self {
        match self {
            Self::Strike(ship) | Self::Escort(ship) if ship.0 >= ships => Self::Hold,
            Self::Patrol(place) if !place.is_finite() || place.length() > FARTHEST => Self::Hold,
            other => other,
        }
    }
}

/// How a flight stands, for whoever commands it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Muster {
    pub ready: usize,
    /// Being served in the hangar.
    pub turning: usize,
    pub out: usize,
    pub lost: usize,
}

/// Craft of the largest wing there is.
pub const MOST_CRAFT: usize = 12;

pub const FLIGHTS: [&str; 2] = ["Alfa", "Bravo"];

impl Ship {
    /// Whether losing it would matter to who holds the field: craft without a carrier do not.
    pub fn holds_field(&self) -> bool {
        self.berth.is_none() && self.is_effective()
    }

    /// Craft that live off their cannons.
    pub fn is_interceptor(&self) -> bool {
        self.spec.class.is_craft() && self.spec.pdcs.len() > 1
    }

    /// Whether a craft should go home: out of weapons, out of propellant or hurt.
    pub fn is_spent(&self) -> bool {
        let armed = self.torpedoes.total() > 0
            || self.special_rounds() > 0
            || self.is_interceptor() && self.pdcs.iter().any(|pdc| pdc.ammo > 300);
        let fuel = self.delta_v > self.spec.delta_v * 0.28;
        let sound = self.output(ModuleKind::Drive) > 0.7
            && self.core == Core::Online
            && self.crew.iter().all(|c| c.health == Health::Fit);
        !(armed && fuel && sound)
    }

    /// Place and velocity of a hangar door, with the way out of it.
    pub fn doorway(&self, door: &Mount) -> (DVec3, DVec3, DVec3) {
        let arm = self.rot * door.position;
        let turning = (self.rot * self.spin).cross(arm);
        (self.pos + arm, self.vel + turning, self.rot * door.axis)
    }

    /// Open door closest to a point.
    pub fn door_near(&self, point: DVec3) -> Option<&Mount> {
        let open = |door: &&Mount| self.modules[door.module].output() > 0.0;
        self.spec.bays.iter().filter(open).min_by(|a, b| {
            let gap = |door: &Mount| self.to_world(door.position).distance_squared(point);
            gap(a).total_cmp(&gap(b))
        })
    }

    /// Everything a hangar crew can put back.
    fn overhaul(&mut self) {
        self.resupply(1.0);
        for module in &mut self.modules {
            (module.integrity, module.fire) = (1.0, 0.0);
        }
        for member in &mut self.crew {
            member.health = Health::Fit;
        }
        self.core = Core::Online;
        self.battery = super::ship::BATTERY_SECONDS;
        (self.heat, self.strain) = (0.1, 0.0);
    }
}

impl Battle {
    /// Puts craft in the hangars that have none yet. Every carrier has to be on the field
    /// before this, so that ships keep the numbers they were given.
    pub fn man_hangars(&mut self) {
        for index in 0..self.ships.len() {
            let carrier = &self.ships[index];
            let wing = carrier.spec.wing;
            let Some(flights) = carrier.loadout.flights else {
                continue;
            };
            let id = carrier.id;
            if self
                .ships
                .iter()
                .any(|ship| ship.berth.is_some_and(|berth| berth.carrier == id))
            {
                continue;
            }
            let (team, pos, vel, safety) = (carrier.team, carrier.pos, carrier.vel, carrier.safety);
            for place in 0..wing {
                let flight = place * 2 / wing;
                let number = place - flight * wing.div_ceil(2) + 1;
                let class = flights[flight];
                let name = format!("{} {} {number}", class.name(), FLIGHTS[flight]);
                let pilot = Pilot::new(NERVE, self.rng.next_u64());
                let craft = self.add_ship(class, name, team, pos, Some(pilot));
                let ship = &mut self.ships[craft.0];
                ship.vel = vel;
                ship.safety = safety;
                ship.berth = Some(Berth {
                    carrier: id,
                    flight: flight as u8,
                    place: place as u8,
                    docked: true,
                    turnaround: 0.0,
                });
            }
        }
    }

    /// Loads a ship the way its captain wants, craft in the hangars included.
    pub fn equip(&mut self, id: ShipId, loadout: &Loadout) {
        let ship = &self.ships[id.0];
        if ship.spec.fit != loadout.fit {
            let spec = Arc::new(loadout.fit.build(ship.spec.class));
            let mut fresh = Ship::new(id, spec, ship.name.clone(), ship.team, ship.pos);
            (fresh.vel, fresh.rot, fresh.prev_rot) = (ship.vel, ship.rot, ship.prev_rot);
            fresh.controls = ship.controls.clone();
            (fresh.safety, fresh.berth) = (ship.safety, ship.berth);
            self.ships[id.0] = fresh;
        }
        self.ships[id.0].load(loadout);
        if id == ShipId(0)
            && let Some(missile) = self.gift
        {
            self.ships[0].torpedoes.lots.push((missile, 1));
        }
        let Some(flights) = loadout.flights else {
            return;
        };
        for index in 0..self.ships.len() {
            let ship = &self.ships[index];
            let Some(berth) = ship.berth.filter(|berth| berth.carrier == id) else {
                continue;
            };
            let class = flights[usize::from(berth.flight % 2)];
            if ship.spec.class == class {
                continue;
            }
            let name = ship.name.replacen(ship.spec.name, class.name(), 1);
            let mut craft = Ship::new(
                ship.id,
                Arc::new(spec(class).clone()),
                name,
                ship.team,
                ship.pos,
            );
            (craft.vel, craft.safety, craft.berth) = (ship.vel, ship.safety, ship.berth);
            self.ships[index] = craft;
        }
    }

    /// The ship a deed counts for: craft fight in the name of their carrier.
    pub fn leader(&self, id: ShipId) -> ShipId {
        let berth = self.ships.get(id.0).and_then(|ship| ship.berth);
        berth.map_or(id, |berth| berth.carrier)
    }

    /// What a flight is really after: the order it was given, or the next enemy once the one
    /// it was sent against is out, or home when nothing is left to do.
    pub fn errand(&self, carrier: ShipId, flight: u8) -> Sortie {
        let order = self.ship(carrier).controls.flights[usize::from(flight % 2)];
        self.settled(carrier, order)
    }

    /// The same for one craft, which may have orders of its own.
    pub fn duty(&self, berth: Berth) -> Sortie {
        let controls = &self.ship(berth.carrier).controls;
        let own = controls.solo.get(usize::from(berth.place));
        match own.copied().flatten() {
            Some(order) => self.settled(berth.carrier, order),
            None => self.errand(berth.carrier, berth.flight),
        }
    }

    fn settled(&self, carrier: ShipId, order: Sortie) -> Sortie {
        let ship = self.ship(carrier);
        let there = |id: ShipId| self.ships.get(id.0).is_some_and(Ship::is_effective);
        match order {
            Sortie::Escort(ward) if there(ward) => Sortie::Escort(ward),
            Sortie::Escort(_) | Sortie::Hold => Sortie::Hold,
            Sortie::Patrol(place) => Sortie::Patrol(place),
            Sortie::Strike(mark) if there(mark) => Sortie::Strike(mark),
            Sortie::Strike(_) => self
                .ships
                .iter()
                .filter(|other| other.is_foe_of(ship.team) && other.holds_field())
                .min_by(|a, b| {
                    let gap = |other: &Ship| other.pos.distance_squared(ship.pos);
                    gap(a).total_cmp(&gap(b))
                })
                .map_or(Sortie::Hold, |next| Sortie::Strike(next.id)),
        }
    }

    pub fn muster(&self, carrier: ShipId, flight: usize) -> Muster {
        let mut muster = Muster::default();
        for ship in &self.ships {
            let Some(berth) = ship.berth else { continue };
            if berth.carrier != carrier || usize::from(berth.flight) != flight {
                continue;
            }
            if ship.destroyed || ship.withdrawn || ship.alive_crew() == 0 {
                muster.lost += 1;
            } else if !berth.docked {
                muster.out += 1;
            } else if berth.turnaround > 0.0 {
                muster.turning += 1;
            } else {
                muster.ready += 1;
            }
        }
        muster
    }

    /// Carries what is docked along, and on the original also launches and lands.
    pub(super) fn step_hangars(&mut self) {
        for index in 0..self.ships.len() {
            let Some(mut berth) = self.ships[index].berth else {
                continue;
            };
            let carrier = &self.ships[berth.carrier.0];
            if berth.docked {
                let (pos, vel, rot) = (carrier.pos, carrier.vel, carrier.rot);
                let (prev_pos, prev_rot, lost) =
                    (carrier.prev_pos, carrier.prev_rot, carrier.destroyed);
                let safety = carrier.safety;
                let ship = &mut self.ships[index];
                (ship.pos, ship.vel, ship.rot) = (pos, vel, rot);
                (ship.prev_pos, ship.prev_rot) = (prev_pos, prev_rot);
                ship.safety = safety;
                ship.destroyed |= lost;
                if berth.turnaround > 0.0 {
                    berth.turnaround = (berth.turnaround - DT).max(0.0);
                    if berth.turnaround <= 0.0 {
                        ship.overhaul();
                    }
                }
                ship.berth = Some(berth);
            } else if self.replica.is_none() {
                self.try_landing(index, berth);
            }
        }
        if self.replica.is_none() {
            for index in 0..self.ships.len() {
                if self.ships[index].spec.wing > 0 {
                    self.launch_craft(index);
                }
            }
        }
    }

    fn try_landing(&mut self, index: usize, mut berth: Berth) {
        let (ship, carrier) = (&self.ships[index], &self.ships[berth.carrier.0]);
        let open =
            !carrier.destroyed && carrier.is_present() && carrier.output(ModuleKind::Hangar) > 0.0;
        let recalled = self.duty(berth) == Sortie::Hold;
        let alive = !ship.destroyed && ship.is_present() && ship.alive_crew() > 0;
        if !(open && alive && (recalled || ship.is_spent())) {
            return;
        }
        let Some(door) = carrier.door_near(ship.pos) else {
            return;
        };
        let (place, drift, out) = carrier.doorway(door);
        let outside = (ship.pos - place).dot(out) > -ship.spec.length;
        let close = ship.pos.distance(place) < CATCH_RANGE;
        let slow = ship.vel.distance(drift) < CATCH_SPEED;
        if !(outside && close && slow) {
            return;
        }
        // The arm has it: nose to the door and in, until the hull hides it.
        let inside = place - out * ship.spec.length * 0.6;
        let left = inside - ship.pos;
        if left.length() > REEL * DT * 2.0 {
            let nose = look_rotation(-out, carrier.rot * DVec3::Y);
            let ship = &mut self.ships[index];
            ship.vel = drift + left.normalize() * REEL;
            ship.rot = ship.rot.slerp(nose, 0.06);
            ship.spin = DVec3::ZERO;
            return;
        }
        let broken: f64 = ship.modules.iter().map(|m| 1.0 - m.integrity).sum();
        let share = broken / ship.modules.len() as f64;
        berth.docked = true;
        berth.turnaround = TURNAROUND + PATCHING * share;
        let (id, carrier) = (ship.id, berth.carrier);
        self.ships[index].berth = Some(berth);
        self.torpedoes_lose(id);
        self.events.push(Event::CraftLanded {
            ship: carrier,
            craft: id,
        });
    }

    /// Whatever was homing on something that is no longer there has to look elsewhere.
    fn torpedoes_lose(&mut self, gone: ShipId) {
        for torpedo in &mut self.torpedoes {
            if torpedo.seek == super::ordnance::Seek::Ship(gone) {
                torpedo.seek = super::ordnance::Seek::Lost;
            }
        }
    }

    fn launch_craft(&mut self, index: usize) {
        let carrier = &mut self.ships[index];
        carrier.catapult = (carrier.catapult - DT).max(0.0);
        let output = carrier.output(ModuleKind::Hangar);
        let able = !carrier.destroyed
            && carrier.is_present()
            && carrier.alive_crew() > 0
            && carrier.power() > 0.0;
        if !able || carrier.catapult > 0.0 || output <= 0.0 {
            return;
        }
        let id = carrier.id;
        let waiting = |ship: &&Ship| {
            ship.berth.is_some_and(|berth| {
                berth.carrier == id
                    && berth.docked
                    && berth.turnaround <= 0.0
                    && self.duty(berth) != Sortie::Hold
            }) && !ship.destroyed
        };
        let carrier = &self.ships[index];
        // One by each door at a time; a door whose hangar is gone stays shut.
        let open = |door: &&Mount| carrier.modules[door.module].output() > 0.0;
        let doors = carrier.spec.bays.iter().filter(open).copied();
        let next = self.ships.iter().filter(waiting).map(|ship| ship.id.0);
        let leaving: Vec<(usize, Mount)> = next.zip(doors).collect();
        if leaving.is_empty() {
            return;
        }
        self.ships[index].catapult = LAUNCH_GAP / output;
        for (craft, door) in leaving {
            self.catapult_craft(index, craft, &door);
        }
    }

    /// Sends one craft out by a door.
    fn catapult_craft(&mut self, index: usize, next: usize, door: &Mount) {
        let carrier = &self.ships[index];
        let id = carrier.id;
        let (pos, vel, out) = carrier.doorway(door);
        let rot = look_rotation(out, carrier.rot * DVec3::Y);
        let safety = carrier.safety;
        let ship = &mut self.ships[next];
        // It starts behind the door and slides out of it, nose first.
        ship.pos = pos - out * ship.spec.length * 0.6;
        ship.vel = vel + out * CATAPULT;
        ship.rot = rot;
        (ship.prev_pos, ship.prev_rot) = (ship.pos, ship.rot);
        ship.safety = safety;
        if let Some(berth) = &mut ship.berth {
            berth.docked = false;
        }
        let craft = ship.id;
        self.events.push(Event::CraftLaunched { ship: id, craft });
    }
}

#[cfg(test)]
mod tests {
    use super::super::spec::ShipClass;
    use super::*;

    fn field() -> (Battle, ShipId, ShipId) {
        let mut battle = Battle::new(3);
        let deck = battle.add_ship(ShipClass::Labrador, "Base".into(), 0, DVec3::ZERO, None);
        let far = DVec3::NEG_Z * 9_000.0;
        let prey = battle.add_ship(ShipClass::Hauler, "Alvo".into(), 1, far, None);
        battle.man_hangars();
        (battle, deck, prey)
    }

    fn run(battle: &mut Battle, seconds: f64) {
        for _ in 0..(seconds / DT) as usize {
            battle.step();
        }
    }

    #[test]
    fn craft_wait_aboard_until_they_are_sent() {
        let (mut battle, deck, prey) = field();
        assert_eq!(battle.ships.len(), 2 + 6);
        battle.man_hangars();
        assert_eq!(battle.ships.len(), 8, "manned twice");
        battle.ships[deck.0].vel = DVec3::X * 90.0;
        run(&mut battle, 3.0);
        for craft in &battle.ships[2..] {
            assert!(craft.is_docked() && !craft.is_effective());
            assert!(craft.pos.distance(battle.ship(deck).pos) < 1.0);
        }
        assert_eq!(battle.muster(deck, 0).ready, 3);
        battle.ships[deck.0].controls.flights[0] = Sortie::Strike(prey);
        run(&mut battle, 8.0);
        assert_eq!(battle.muster(deck, 0).out, 3);
        assert_eq!(battle.muster(deck, 1).ready, 3, "the other flight stayed");
    }

    #[test]
    fn every_door_lets_somebody_out_at_once() {
        let (mut battle, deck, prey) = field();
        let doors = battle.ship(deck).spec.bays.len();
        assert!(doors > 1, "{doors}");
        battle.ships[deck.0].controls.flights = [Sortie::Strike(prey); 2];
        battle.step();
        let out = |battle: &Battle| battle.muster(deck, 0).out + battle.muster(deck, 1).out;
        assert_eq!(out(&battle), doors);
        run(&mut battle, LAUNCH_GAP * (6 / doors) as f64 + 0.5);
        assert_eq!(out(&battle), 6, "the whole wing is out");
    }

    #[test]
    fn a_patrol_goes_to_its_place_and_stays_around() {
        let (mut battle, deck, prey) = field();
        battle.ships[prey.0].pos = DVec3::NEG_Z * 90_000.0;
        let post = DVec3::new(6_000.0, 0.0, 0.0);
        battle.ships[deck.0].controls.flights[0] = Sortie::Patrol(post);
        run(&mut battle, 40.0);
        let near = battle.ships[2..5]
            .iter()
            .filter(|craft| craft.pos.distance(post) < 3_000.0)
            .count();
        assert_eq!(near, 3, "nobody else to chase");
        for nowhere in [DVec3::NAN, DVec3::X * 1e12] {
            assert_eq!(Sortie::Patrol(nowhere).checked(9), Sortie::Hold);
        }
        assert_eq!(Sortie::Patrol(post).checked(1), Sortie::Patrol(post));
    }

    #[test]
    fn one_craft_can_be_sent_and_called_back_alone() {
        let (mut battle, deck, prey) = field();
        let (first, second) = (2, 3);
        battle.ships[deck.0].controls.solo[0] = Some(Sortie::Escort(deck));
        run(&mut battle, 6.0);
        assert_eq!(battle.muster(deck, 0).out, 1);
        assert!(!battle.ships[first].is_docked());
        // The rest of the flight leaves, and only this one comes home.
        battle.ships[deck.0].controls.flights[0] = Sortie::Strike(prey);
        battle.ships[deck.0].controls.solo[0] = Some(Sortie::Hold);
        run(&mut battle, 12.0);
        assert!(!battle.ships[second].is_docked());
        for _ in 0..60 {
            run(&mut battle, 1.0);
            if battle.ships[first].is_docked() {
                break;
            }
        }
        assert!(battle.ships[first].is_docked(), "it never came home");
        assert!(
            ShipClass::EVERY
                .iter()
                .all(|class| spec(*class).wing <= MOST_CRAFT)
        );
    }

    #[test]
    fn each_flight_brings_the_craft_that_was_chosen() {
        let (mut battle, deck, _) = field();
        let class = ShipClass::Labrador;
        let mut loadout = Loadout::standard(class);
        loadout.flights = Some([ShipClass::Albatross, ShipClass::Petrel]);
        assert!(loadout.fits(class));
        battle.equip(deck, &loadout);
        assert_eq!(battle.ships.len(), 8);
        for craft in &battle.ships[2..] {
            let flight = craft.berth.expect("aboard").flight;
            let wanted = [ShipClass::Albatross, ShipClass::Petrel][usize::from(flight)];
            assert_eq!(craft.spec.class, wanted);
            assert!(craft.name.starts_with(wanted.name()), "{}", craft.name);
            assert_eq!(craft.torpedoes.total(), craft.spec.torpedoes);
        }
        run(&mut battle, 1.0);
        assert_eq!(battle.muster(deck, 0).ready, 3);
    }

    #[test]
    fn hangars_only_take_craft_of_their_nation() {
        let mut loadout = Loadout::standard(ShipClass::Labrador);
        for stranger in [ShipClass::Harpy, ShipClass::Atlantic, ShipClass::Labrador] {
            loadout.flights = Some([ShipClass::Petrel, stranger]);
            assert!(!loadout.fits(ShipClass::Labrador), "{stranger:?}");
        }
        let mut loadout = Loadout::standard(ShipClass::Gibraltar);
        assert_eq!(loadout.flights, None);
        loadout.flights = Some([ShipClass::Petrel; 2]);
        assert!(!loadout.fits(ShipClass::Gibraltar), "it has no hangar");
        // Saved before there was a choice: the usual flights come aboard.
        let mut old = Loadout::standard(ShipClass::Vesta);
        old.flights = None;
        let new = old.or_standard(ShipClass::Vesta);
        assert_eq!(new.flights, Some([ShipClass::Harpy, ShipClass::Sylph]));
    }

    #[test]
    fn a_flight_strikes_comes_home_and_flies_again() {
        let (mut battle, deck, prey) = field();
        battle.ships[deck.0].controls.flights = [Sortie::Strike(prey); 2];
        let mut landed = false;
        for _ in 0..(240.0 / DT) as usize {
            battle.step();
            landed |= battle
                .events
                .drain(..)
                .any(|event| matches!(event, Event::CraftLanded { .. }));
        }
        assert!(battle.tallies[deck.0].torpedoes_hit > 0, "nobody hit it");
        assert!(landed, "nobody came home to rearm");
        // Called back, they all end up inside and ready again.
        battle.ships[deck.0].controls.flights = [Sortie::Hold; 2];
        run(&mut battle, 240.0);
        let (alfa, bravo) = (battle.muster(deck, 0), battle.muster(deck, 1));
        assert_eq!(alfa.out + bravo.out, 0, "{alfa:?} {bravo:?}");
        assert_eq!(alfa.ready + bravo.ready + alfa.lost + bravo.lost, 6);
        assert!(alfa.ready + bravo.ready >= 4, "{alfa:?} {bravo:?}");
    }

    /// How far a point is from the closest door of a ship.
    fn to_door(carrier: &Ship, point: DVec3) -> f64 {
        let door = carrier.door_near(point).expect("a door");
        carrier.to_world(door.position).distance(point)
    }

    #[test]
    fn craft_come_and_go_through_the_doors_of_every_carrier() {
        for class in ShipClass::EVERY
            .into_iter()
            .filter(|class| class.is_carrier())
        {
            let mut battle = Battle::new(7);
            let deck = battle.add_ship(class, "Base".into(), 0, DVec3::ZERO, None);
            let far = DVec3::NEG_Z * 30_000.0;
            let prey = battle.add_ship(ShipClass::Hauler, "Alvo".into(), 1, far, None);
            battle.man_hangars();
            let wing = battle.ship(deck).spec.wing;
            // Under way and turning: the doors do not wait in place for anybody.
            battle.ships[deck.0].controls.heading = DVec3::new(0.4, 0.1, -1.0).normalize();
            battle.ships[deck.0].controls.throttle = 0.4;
            battle.ships[deck.0].controls.flights = [Sortie::Strike(prey); 2];
            let (mut out, mut home) = (0, 0);
            for step in 0..(150.0 / DT) as usize {
                if step == (14.0 / DT) as usize {
                    battle.ships[deck.0].controls.flights = [Sortie::Hold; 2];
                    battle.ships[deck.0].controls.heading = DVec3::X;
                }
                let before: Vec<DVec3> = battle.ships.iter().map(|ship| ship.pos).collect();
                battle.step();
                for event in std::mem::take(&mut battle.events) {
                    match event {
                        Event::CraftLaunched { craft, .. } => {
                            let craft = battle.ship(craft);
                            let gap = to_door(battle.ship(deck), craft.pos);
                            assert!(gap < craft.spec.length, "{class:?} launched {gap:.0} m off");
                            out += 1;
                        }
                        Event::CraftLanded { craft, .. } => {
                            let gap = to_door(battle.ship(deck), before[craft.0]);
                            let length = battle.ship(craft).spec.length;
                            assert!(gap < length, "{class:?} landed {gap:.0} m off");
                            home += 1;
                        }
                        _ => {}
                    }
                }
            }
            assert_eq!((out, home), (wing, wing), "{class:?}");
        }
    }

    #[test]
    fn what_was_aboard_is_lost_with_the_carrier() {
        let (mut battle, deck, prey) = field();
        battle.ships[deck.0].controls.flights[0] = Sortie::Strike(prey);
        run(&mut battle, 8.0);
        let mut events = Vec::new();
        battle.ships[deck.0].blow_up(super::super::Loss::Reactor, &mut events);
        run(&mut battle, 1.0);
        assert_eq!(battle.muster(deck, 1).lost, 3);
        // The ones outside live, but nobody wins a battle with them alone.
        assert_eq!(battle.muster(deck, 0).out, 3);
        assert_eq!(battle.verdict(), super::super::Verdict::Won(1));
    }

    #[test]
    fn a_ruined_hangar_neither_launches_nor_lands() {
        let (mut battle, deck, prey) = field();
        let hangars: Vec<usize> = battle.ships[deck.0]
            .spec
            .modules_of(ModuleKind::Hangar)
            .collect();
        for module in hangars {
            battle.ships[deck.0].modules[module].integrity = 0.0;
        }
        battle.ships[deck.0].crew.iter_mut().for_each(|c| {
            if c.role == super::super::spec::Role::Engineer {
                c.health = Health::Dead;
            }
        });
        battle.ships[deck.0].controls.flights[0] = Sortie::Strike(prey);
        run(&mut battle, 6.0);
        assert_eq!(battle.muster(deck, 0).out, 0);
    }
}
