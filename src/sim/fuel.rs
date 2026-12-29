//! Propellant: each tank keeps its own, a holed one only loses what it held, and a ship that
//! runs dry scrapes together a little from lines and stores.

use super::ship::Ship;
use super::spec::ModuleKind;

/// Integrity below which a tank leaks.
pub(super) const TIGHT: f64 = 0.7;
/// Share of the whole load a second that a ruined tank loses, for each unit of integrity.
const LEAK: f64 = 0.012;
/// Most that can be scraped together, as a share of the whole load, and the time it takes.
const RESERVE: f64 = 0.05;
const SCRAPING: f64 = 120.0;
/// Share needed to light the drive again once it has run dry.
const RELIGHT: f64 = 0.02;

/// How the propellant stands, for whoever has to do something about it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fuel {
    Fine,
    /// Seconds until the leaking tanks have nothing left.
    Leaking(f64),
    /// Nothing to burn, and the seconds until there is. `None` until a tank is mended and the
    /// reactor runs.
    Dry(Option<f64>),
}

impl Ship {
    /// What each tank holds when full, in m/s for the whole ship.
    fn tank_room(&self) -> Vec<f64> {
        let volume = |index: usize| {
            let half = self.spec.modules[index].shape.half;
            half.x * half.y * half.z
        };
        let tanks: Vec<f64> = self.spec.modules_of(ModuleKind::Tank).map(volume).collect();
        let all: f64 = tanks.iter().sum();
        let share = |tank: f64| tank / all * self.spec.delta_v;
        tanks.into_iter().map(share).collect()
    }

    fn leak_of(&self, module: usize) -> f64 {
        (TIGHT - self.modules[module].integrity).max(0.0) * LEAK * self.spec.delta_v
    }

    /// Shares among the tanks what was burnt or taken aboard since the last step.
    fn settle_tanks(&mut self, modules: &[usize]) {
        let room = self.tank_room();
        if self.tanks.len() != room.len() {
            self.tanks = vec![0.0; room.len()];
        }
        let held: f64 = self.tanks.iter().sum();
        let change = self.delta_v - held;
        if change < 0.0 {
            for tank in &mut self.tanks {
                *tank *= self.delta_v / held;
            }
        }
        // What comes aboard goes to the sound tanks first.
        let mut left = change.max(0.0);
        for sound in [true, false] {
            for (tank, module) in modules.iter().enumerate() {
                if (self.modules[*module].integrity >= TIGHT) == sound {
                    let taken = left.min((room[tank] - self.tanks[tank]).max(0.0));
                    self.tanks[tank] += taken;
                    left -= taken;
                }
            }
        }
    }

    pub(super) fn step_fuel(&mut self, dt: f64) {
        if self.delta_v <= 0.0 {
            self.dry = true;
        }
        if self.scrapes() && self.burn <= 0.0 && self.delta_v < self.spec.delta_v * RESERVE {
            self.delta_v += self.spec.delta_v * RESERVE / SCRAPING * dt;
        }
        if self.delta_v >= self.spec.delta_v * RELIGHT {
            self.dry = false;
        }
        let modules: Vec<usize> = self.spec.modules_of(ModuleKind::Tank).collect();
        if modules.is_empty() {
            return;
        }
        self.settle_tanks(&modules);
        for (tank, module) in modules.into_iter().enumerate() {
            let lost = (self.leak_of(module) * dt).min(self.tanks[tank]);
            self.tanks[tank] -= lost;
            self.delta_v = (self.delta_v - lost).max(0.0);
        }
    }

    /// Whether there is power to gather propellant and a tank to put it in.
    pub(super) fn scrapes(&self) -> bool {
        self.main_power() > 0.0
            && self
                .spec
                .modules_of(ModuleKind::Tank)
                .any(|tank| self.modules[tank].integrity >= TIGHT)
    }

    /// Whether the ship has something to burn, or may yet have.
    pub(super) fn may_move(&self) -> bool {
        self.delta_v > 0.0 || self.scrapes()
    }

    /// Whether a part is a tank with something left to lose.
    pub(super) fn is_leaking(&self, module: usize) -> bool {
        let mut tanks = self.spec.modules_of(ModuleKind::Tank);
        self.leak_of(module) > 0.0
            && tanks
                .position(|tank| tank == module)
                .and_then(|tank| self.tanks.get(tank))
                .is_some_and(|held| *held > 1.0)
    }

    pub fn fuel(&self) -> Fuel {
        if self.dry {
            let missing = RELIGHT - self.delta_v / self.spec.delta_v;
            let wait = missing.max(0.0) / RESERVE * SCRAPING;
            return Fuel::Dry(self.scrapes().then_some(wait));
        }
        let tanks = self.spec.modules_of(ModuleKind::Tank).zip(&self.tanks);
        let left = tanks
            .filter(|(module, _)| self.is_leaking(*module))
            .map(|(module, held)| held / self.leak_of(module))
            .fold(0.0, f64::max);
        if left > 0.0 {
            Fuel::Leaking(left)
        } else {
            Fuel::Fine
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::ship::Core;
    use super::super::spec::{ShipClass, spec};
    use super::super::{DT, ShipId};
    use super::*;
    use bevy::math::DVec3;
    use std::sync::Arc;

    fn ship(class: ShipClass) -> Ship {
        let spec = Arc::new(spec(class).clone());
        Ship::new(ShipId(0), spec, "Tanque".into(), 0, DVec3::ZERO)
    }

    fn run(ship: &mut Ship, seconds: f64) {
        for _ in 0..(seconds / DT) as usize {
            ship.coast(DT);
        }
    }

    fn tanks(ship: &Ship) -> Vec<usize> {
        ship.spec.modules_of(ModuleKind::Tank).collect()
    }

    #[test]
    fn a_holed_tank_loses_its_own_share_and_no_more() {
        let mut ship = ship(ShipClass::Adriatic);
        run(&mut ship, DT * 2.0);
        assert_eq!(ship.fuel(), Fuel::Fine);
        let (full, tanks) = (ship.delta_v, tanks(&ship));
        let share = 1.0 / tanks.len() as f64;
        ship.modules[tanks[0]].integrity = 0.0;
        assert!(matches!(ship.fuel(), Fuel::Leaking(left) if (10.0..130.0).contains(&left)));
        run(&mut ship, 200.0);
        let left = ship.delta_v / full;
        assert!(
            (left - (1.0 - share)).abs() < 0.02,
            "{left} with {share} lost"
        );
        assert_eq!(ship.fuel(), Fuel::Fine, "nothing more to lose");
    }

    #[test]
    fn a_dry_ship_gets_going_again_once_a_tank_is_mended() {
        let mut ship = ship(ShipClass::Adriatic);
        for tank in tanks(&ship) {
            ship.modules[tank].integrity = 0.0;
        }
        ship.delta_v = 0.0;
        ship.controls.throttle = 1.0;
        run(&mut ship, 60.0);
        assert!(ship.vel.length() < 1e-9);
        assert_eq!(ship.fuel(), Fuel::Dry(None));
        let tank = tanks(&ship)[0];
        ship.modules[tank].integrity = 0.7;
        assert!(matches!(ship.fuel(), Fuel::Dry(Some(wait)) if (40.0..50.0).contains(&wait)));
        run(&mut ship, 49.0);
        assert!(!ship.dry);
        run(&mut ship, 4.0);
        assert!(ship.vel.length() > 50.0, "{}", ship.vel.length());
    }

    #[test]
    fn the_reserve_is_small_and_needs_the_reactor() {
        let mut idle = ship(ShipClass::Adriatic);
        idle.delta_v = 0.0;
        run(&mut idle, 400.0);
        assert!((idle.delta_v / idle.spec.delta_v - RESERVE).abs() < 0.001);
        let mut dark = ship(ShipClass::Adriatic);
        (dark.delta_v, dark.core) = (0.0, Core::Offline);
        run(&mut dark, 100.0);
        assert_eq!((dark.delta_v, dark.fuel()), (0.0, Fuel::Dry(None)));
    }
}
