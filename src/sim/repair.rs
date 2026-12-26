//! Damage control: engineers walk to what is broken, put out fires and work on it with
//! whatever is left of the workshop.

use super::Event;
use super::math::{G, Rng};
use super::ship::{Health, ModuleState, RepairFocus, Ship};
use super::spec::{ModuleKind, Role};
use bevy::math::DVec3;

/// People who can get their hands into one part at a time.
const CREW_PER_JOB: usize = 3;
/// Pace along the passages of a ship under way, m/s.
const PACE: f64 = 5.0;
/// Integrity at which a part works like new, and where engineers stop by themselves.
pub const SOUND: f64 = 0.7;
/// Where they stop when they were sent to it.
const THOROUGH: f64 = 0.95;
/// Distance from the edge of a part at which work starts, metres.
const ARM: f64 = 1.2;

/// Reading for the damage control board.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Work {
    pub module: usize,
    /// People there, and on the way.
    pub present: usize,
    pub coming: usize,
}

impl Ship {
    /// Whether hands and tools can still do something for a part.
    pub fn is_repairable(&self, index: usize) -> bool {
        let module = &self.modules[index];
        if module.fire > 0.0 {
            return true;
        }
        let limit = if self.controls.repair_first == Some(index) {
            THOROUGH
        } else {
            SOUND
        };
        let lost = module.integrity <= 0.0
            && (module.kind.is_external() || module.kind == ModuleKind::Reactor);
        module.integrity < limit && !lost
    }

    /// Every part being worked on, in the order of the hull.
    pub fn works(&self) -> Vec<Work> {
        let mut works: Vec<Work> = Vec::new();
        for member in self.crew.iter().filter(|c| c.health != Health::Dead) {
            let Some(module) = member.job else { continue };
            let there = self.is_at(member.position, module);
            let slot = works.iter().position(|work| work.module == module);
            let slot = slot.unwrap_or_else(|| {
                works.push(Work {
                    module,
                    present: 0,
                    coming: 0,
                });
                works.len() - 1
            });
            if there {
                works[slot].present += 1;
            } else {
                works[slot].coming += 1;
            }
        }
        works
    }

    /// Jobs worth doing, most urgent first.
    fn jobs(&self) -> Vec<usize> {
        let mut jobs: Vec<usize> = (0..self.modules.len())
            .filter(|&index| self.is_repairable(index))
            .collect();
        jobs.sort_by_key(|&index| {
            let module = &self.modules[index];
            let asked = self.controls.repair_first == Some(index);
            (
                !asked,
                module.fire <= 0.0,
                priority(module.kind, self.controls.repair_focus),
                index,
            )
        });
        jobs
    }

    fn is_at(&self, position: DVec3, module: usize) -> bool {
        let shape = self.spec.modules[module].shape;
        let gap = ((position - shape.center).abs() - shape.half).max(DVec3::ZERO);
        gap.length() <= ARM
    }

    /// Hands out the jobs: whoever is closest takes the most urgent one with room left.
    fn assign_engineers(&mut self) {
        let jobs = self.jobs();
        let mut idle: Vec<usize> = (0..self.crew.len())
            .filter(|&index| {
                let member = &self.crew[index];
                member.role == Role::Engineer && member.health != Health::Dead
            })
            .collect();
        for index in 0..self.crew.len() {
            // Somebody else may have taken the helm, or the part may be done.
            if !idle.contains(&index) {
                self.crew[index].job = None;
            }
        }
        for job in jobs {
            let place = self.spec.modules[job].shape.center;
            for _ in 0..CREW_PER_JOB {
                let next = idle
                    .iter()
                    .enumerate()
                    .min_by(|(_, a), (_, b)| {
                        let cost = |index: usize| {
                            let member = &self.crew[index];
                            // Nobody drops their tools for a job just as far away.
                            let loyal = if member.job == Some(job) { 0.4 } else { 1.0 };
                            member.position.distance(place) * loyal
                        };
                        cost(**a).total_cmp(&cost(**b))
                    })
                    .map(|(slot, _)| slot);
                let Some(slot) = next else { return };
                let member = idle.swap_remove(slot);
                self.crew[member].job = Some(job);
                // Large ships split their people up; small ones have nobody to split.
                if idle.len() <= 1 {
                    break;
                }
            }
        }
        for member in idle {
            self.crew[member].job = None;
        }
    }

    /// Moves everyone who has somewhere to be, along the spine and then across.
    pub(super) fn walk(&mut self, dt: f64) {
        let load = self.acc.length() / G;
        // Above a few g nobody walks: they climb, and then they hold on.
        let grip = (1.0 - (load - 1.5).max(0.0) * 0.14).clamp(0.12, 1.0);
        for index in 0..self.crew.len() {
            let member = &self.crew[index];
            if member.role != Role::Engineer || member.health == Health::Dead {
                continue;
            }
            let goal = match member.job {
                Some(job) if self.is_at(member.position, job) => continue,
                Some(job) => self.spec.modules[job].shape.center,
                None => self.spec.crew[index].position,
            };
            let from = member.position;
            let along = goal.z - from.z;
            let aside = DVec3::new(from.x, from.y, 0.0).length();
            let next = if along.abs() > 2.5 && aside > 2.0 {
                // To the passage in the middle of the ship first.
                DVec3::new(0.0, 0.0, from.z)
            } else if along.abs() > 0.5 {
                DVec3::new(from.x, from.y, goal.z)
            } else {
                goal
            };
            let hurt = if member.health == Health::Wounded {
                0.5
            } else {
                1.0
            };
            let step = PACE * grip * hurt * dt;
            let way = next - from;
            let moved = if way.length() <= step {
                next
            } else {
                from + way.normalize() * step
            };
            self.crew[index].position = moved;
        }
    }

    pub(super) fn step_damage_control(&mut self, dt: f64, rng: &mut Rng, events: &mut Vec<Event>) {
        self.assign_engineers();
        self.walk(dt);
        let workshop = 0.4 + 0.6 * self.output(ModuleKind::Engineering);
        let pressure = 0.6 + 0.4 * self.atmosphere;
        let load = (1.0 - (self.acc.length() / G - 4.0).max(0.0) * 0.25).max(0.0);
        let craft = workshop * pressure * load * self.workshop;
        let mut effort = vec![0.0f64; self.modules.len()];
        for member in &self.crew {
            if let Some(job) = member.job
                && self.is_at(member.position, job)
            {
                effort[job] += match member.health {
                    Health::Fit => craft,
                    Health::Wounded => craft * 0.4,
                    Health::Dead => 0.0,
                };
            }
        }
        for index in 0..self.modules.len() {
            if self.modules[index].fire > 0.0 {
                self.burn_on(index, effort[index], dt, rng, events);
            } else if effort[index] > 0.0 && self.is_repairable(index) {
                self.mend(index, effort[index], dt, events);
            }
        }
    }

    fn burn_on(
        &mut self,
        index: usize,
        effort: f64,
        dt: f64,
        rng: &mut Rng,
        events: &mut Vec<Event>,
    ) {
        let module = &mut self.modules[index];
        // Propellant and warheads burn without any air; the rest goes out in vacuum.
        let fed = matches!(module.kind, ModuleKind::Tank | ModuleKind::Magazine);
        let growth = match (self.atmosphere > 0.25, fed) {
            (true, _) => 0.07,
            (false, true) => -0.05,
            (false, false) => -0.5,
        };
        module.fire = (module.fire + (growth - 0.10 * effort.min(2.0)) * dt).clamp(0.0, 1.0);
        let burning = module.fire;
        self.damage_module(index, burning * 1.6 * dt, rng, events);
        for member in 0..self.crew.len() {
            let here =
                self.crew[member].station == index || self.is_at(self.crew[member].position, index);
            if here && rng.chance(burning * 0.03 * dt) {
                self.hurt(member, false, events);
            }
        }
    }

    fn mend(&mut self, index: usize, effort: f64, dt: f64, events: &mut Vec<Event>) {
        let before = self.modules[index].state();
        let toughness = self.modules[index].kind.toughness();
        let module = &mut self.modules[index];
        module.integrity = (module.integrity + effort * 0.42 / toughness * dt).min(1.0);
        let after = module.state();
        if before != after && after != ModuleState::Destroyed {
            events.push(Event::ModuleRepaired {
                ship: self.id,
                module: index,
                state: after,
            });
        }
    }
}

fn priority(kind: ModuleKind, focus: RepairFocus) -> u8 {
    let favoured = match focus {
        RepairFocus::Balanced => false,
        RepairFocus::Mobility => matches!(
            kind,
            ModuleKind::Drive | ModuleKind::Thrusters | ModuleKind::Tank | ModuleKind::Bridge
        ),
        RepairFocus::Weapons => matches!(
            kind,
            ModuleKind::Railgun
                | ModuleKind::Pdc
                | ModuleKind::Tube
                | ModuleKind::Special
                | ModuleKind::Hangar
                | ModuleKind::Magazine
                | ModuleKind::Sensors
        ),
        RepairFocus::Survival => matches!(
            kind,
            ModuleKind::Reactor
                | ModuleKind::Engineering
                | ModuleKind::Quarters
                | ModuleKind::Radiator
        ),
    };
    if favoured {
        return 0;
    }
    1 + match kind {
        ModuleKind::Reactor => 0,
        ModuleKind::Engineering => 1,
        ModuleKind::Bridge => 2,
        ModuleKind::Drive => 3,
        ModuleKind::Railgun => 4,
        ModuleKind::Magazine => 5,
        ModuleKind::Tank => 6,
        ModuleKind::Quarters => 7,
        ModuleKind::Tube => 8,
        ModuleKind::Hangar => 9,
        ModuleKind::Special => 10,
        ModuleKind::Sensors => 11,
        ModuleKind::Thrusters => 12,
        ModuleKind::Pdc => 13,
        ModuleKind::Radiator => 14,
    }
}

#[cfg(test)]
mod tests {
    use super::super::spec::{ShipClass, spec};
    use super::super::{DT, ShipId};
    use super::*;
    use std::sync::Arc;

    fn ship(class: ShipClass) -> Ship {
        let spec = Arc::new(spec(class).clone());
        Ship::new(ShipId(0), spec, "Oficina".into(), 0, DVec3::ZERO)
    }

    fn wait(ship: &mut Ship, seconds: f64) {
        let mut rng = Rng::new(1);
        for _ in 0..(seconds / DT) as usize {
            ship.step_damage_control(DT, &mut rng, &mut Vec::new());
        }
    }

    fn part(ship: &Ship, kind: ModuleKind) -> usize {
        ship.spec.modules_of(kind).next().expect("part")
    }

    #[test]
    fn nothing_is_mended_before_somebody_gets_there() {
        let mut ship = ship(ShipClass::Atlantic);
        let bridge = part(&ship, ModuleKind::Bridge);
        ship.modules[bridge].integrity = 0.4;
        wait(&mut ship, 1.0);
        assert!((ship.modules[bridge].integrity - 0.4).abs() < 1e-9);
        let work = ship.works()[0];
        assert!(work.module == bridge && work.present == 0 && work.coming > 0);
        let engineer = ship
            .crew
            .iter()
            .find(|c| c.job.is_some())
            .expect("engineer");
        let home = ship.spec.crew.iter().find(|c| c.role == Role::Engineer);
        assert_ne!(engineer.position, home.expect("post").position);
        wait(&mut ship, 90.0);
        assert!(ship.modules[bridge].integrity > 0.6);
    }

    #[test]
    fn a_chosen_part_comes_first_and_is_finished_properly() {
        let mut ship = ship(ShipClass::Adriatic);
        let (reactor, tube) = (
            part(&ship, ModuleKind::Reactor),
            part(&ship, ModuleKind::Tube),
        );
        ship.modules[reactor].integrity = 0.5;
        ship.modules[tube].integrity = 0.2;
        ship.controls.repair_first = Some(tube);
        wait(&mut ship, 60.0);
        assert!(ship.modules[tube].integrity > 0.72);
        ship.controls.repair_first = None;
        wait(&mut ship, 120.0);
        assert!(ship.modules[reactor].integrity >= SOUND);
        assert!(ship.works().is_empty(), "everybody went home");
    }

    #[test]
    fn what_was_torn_off_stays_off() {
        let mut ship = ship(ShipClass::Gibraltar);
        let sensors = part(&ship, ModuleKind::Sensors);
        ship.modules[sensors].integrity = 0.0;
        ship.controls.repair_first = Some(sensors);
        wait(&mut ship, 60.0);
        assert!(ship.modules[sensors].integrity <= 0.0);
        assert!(!ship.is_repairable(sensors) && ship.works().is_empty());
    }
}
