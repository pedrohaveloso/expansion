//! Small craft: they wait in the hangar of a carrier, fly where its captain sends them, and
//! come back to load, refuel and be patched up.

use super::ai::Pilot;
use super::ship::{Core, Health, Ship};
use super::spec::ModuleKind;
use super::{Battle, DT, Event, ShipId};
use serde::{Deserialize, Serialize};

/// Seconds between two craft leaving the same ship.
const LAUNCH_GAP: f64 = 0.9;
/// Seconds a craft spends being served, and how many more for everything that broke.
const TURNAROUND: f64 = 14.0;
const PATCHING: f64 = 40.0;
/// Speed the catapult adds, m/s.
const CATAPULT: f64 = 55.0;
/// Distance from the hull and speed at which the clamps can catch a craft.
const CATCH_RANGE: f64 = 70.0;
const CATCH_SPEED: f64 = 75.0;
/// Skill of the people who fly them.
const NERVE: f64 = 0.6;

/// Place of a craft aboard its carrier.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Berth {
    pub carrier: ShipId,
    /// 0 or 1.
    pub flight: u8,
    pub docked: bool,
    /// Seconds until it can fly again.
    pub turnaround: f64,
}

/// What a flight was told to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Sortie {
    /// Stay in the hangar, or come back to it.
    #[default]
    Hold,
    Strike(ShipId),
    Escort(ShipId),
}

impl Sortie {
    /// The same order, or `Hold` when it names a ship that does not exist.
    #[must_use]
    pub fn checked(self, ships: usize) -> Self {
        match self {
            Self::Strike(ship) | Self::Escort(ship) if ship.0 >= ships => Self::Hold,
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

pub const FLIGHTS: [&str; 2] = ["Alfa", "Bravo"];

impl Ship {
    /// Whether losing it would matter to who holds the field: craft without a carrier do not.
    pub fn holds_field(&self) -> bool {
        self.berth.is_none() && self.is_effective()
    }

    /// Whether a craft should go home: out of weapons, out of propellant or hurt.
    pub fn is_spent(&self) -> bool {
        let armed = self.torpedoes.total() > 0 || self.special_rounds() > 0;
        let fuel = self.delta_v > self.spec.delta_v * 0.28;
        let sound = self.output(ModuleKind::Drive) > 0.7
            && self.core == Core::Online
            && self.crew.iter().all(|c| c.health == Health::Fit);
        !(armed && fuel && sound)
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
            let Some(wing) = carrier.spec.wing else {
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
            for place in 0..wing.count {
                let flight = place * 2 / wing.count;
                let number = place - flight * wing.count.div_ceil(2) + 1;
                let name = format!("{} {} {number}", wing.class.name(), FLIGHTS[flight]);
                let pilot = Pilot::new(NERVE, self.rng.next_u64());
                let craft = self.add_ship(wing.class, name, team, pos, Some(pilot));
                let ship = &mut self.ships[craft.0];
                ship.vel = vel;
                ship.safety = safety;
                ship.berth = Some(Berth {
                    carrier: id,
                    flight: flight as u8,
                    docked: true,
                    turnaround: 0.0,
                });
            }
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
        let ship = self.ship(carrier);
        let there = |id: ShipId| self.ships.get(id.0).is_some_and(Ship::is_effective);
        match ship.controls.flights[usize::from(flight % 2)] {
            Sortie::Escort(ward) if there(ward) => Sortie::Escort(ward),
            Sortie::Escort(_) | Sortie::Hold => Sortie::Hold,
            Sortie::Strike(mark) if there(mark) => Sortie::Strike(mark),
            Sortie::Strike(_) => self
                .ships
                .iter()
                .filter(|other| other.team != ship.team && other.holds_field())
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
                if self.ships[index].spec.wing.is_some() {
                    self.launch_craft(index);
                }
            }
        }
    }

    fn try_landing(&mut self, index: usize, mut berth: Berth) {
        let (ship, carrier) = (&self.ships[index], &self.ships[berth.carrier.0]);
        let open =
            !carrier.destroyed && carrier.is_present() && carrier.output(ModuleKind::Hangar) > 0.0;
        let recalled = self.errand(berth.carrier, berth.flight) == Sortie::Hold;
        let close = ship.pos.distance(carrier.pos) < carrier.spec.radius + CATCH_RANGE;
        let slow = ship.vel.distance(carrier.vel) < CATCH_SPEED;
        let alive = !ship.destroyed && ship.is_present() && ship.alive_crew() > 0;
        if !(open && close && slow && alive && (recalled || ship.is_spent())) {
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
        let away = [0, 1].map(|flight| self.errand(id, flight) != Sortie::Hold);
        let next = self.ships.iter().position(|ship| {
            ship.berth.is_some_and(|berth| {
                berth.carrier == id
                    && berth.docked
                    && berth.turnaround <= 0.0
                    && away[usize::from(berth.flight % 2)]
            }) && !ship.destroyed
        });
        let Some(next) = next else { return };
        let carrier = &self.ships[index];
        let bays = &carrier.spec.bays;
        // Doors take turns, and one whose hangar is gone stays shut.
        let door = (0..bays.len())
            .map(|shift| bays[(next + shift) % bays.len()])
            .find(|bay| carrier.modules[bay.module].output() > 0.0);
        let Some(door) = door else { return };
        let (pos, out) = (carrier.to_world(door.position), carrier.rot * door.axis);
        let (vel, rot, spin, safety) = (carrier.vel, carrier.rot, carrier.spin, carrier.safety);
        self.ships[index].catapult = LAUNCH_GAP / output;
        let ship = &mut self.ships[next];
        ship.pos = pos + out * ship.spec.length;
        ship.vel = vel + out * CATAPULT;
        ship.rot = rot;
        ship.spin = spin;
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
    use bevy::math::DVec3;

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
