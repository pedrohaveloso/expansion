//! Weapons only some ships carry: lasers, howitzers, rocket pods and mines.

use super::arms::{Method, Missile, SpecialSpec};
use super::damage::{Weapon, strike};
use super::fit::Plating;
use super::math::{closest_approach, lead_direction, rotate_toward};
use super::ordnance::{Course, Round, Seek, Torpedo, within_arc};
use super::ship::{PdcMode, Ship};
use super::spec::Mount;
use super::{Battle, DT, Event, ShipId};
use bevy::math::DVec3;

/// Seconds between two rounds of the same pod.
const RIPPLE: f64 = 0.09;
/// How often a laser on a hull is counted as a hit, seconds.
const PULSE: f64 = 0.2;
/// Seconds a mine waits before it gives up.
pub const VIGIL: f64 = 240.0;
/// Push of the jets of a guided slug, m/s².
const JETS: f64 = 130.0;
/// Heat at which lasers shut down by themselves.
const TOO_HOT: f64 = 0.92;

/// Light on its way, for whoever draws the battle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Beam {
    pub ship: ShipId,
    pub from: DVec3,
    pub to: DVec3,
    /// Velocity of each end, to draw it between two steps.
    pub drift: [DVec3; 2],
}

/// Where a special weapon has to point to hit its target, and whether it could.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Firing {
    pub dir: DVec3,
    /// Seconds the round takes to arrive; light takes none.
    pub flight: f64,
    pub within: bool,
    pub reach: f64,
    /// Some working mount can turn that way.
    pub bears: bool,
}

impl Battle {
    /// Aim of the special weapon at the target of a ship. Mines are not aimed.
    pub fn special_solution(&self, id: ShipId) -> Option<Firing> {
        let ship = self.ship(id);
        let weapon = ship.spec.arms.special?.spec();
        let prey = self.ships.get(ship.controls.target?.0)?;
        if prey.team == ship.team || prey.destroyed || !prey.is_present() {
            return None;
        }
        let offset = prey.part_position(ship.controls.aim_part) - ship.pos;
        let (dir, flight) = match weapon.method {
            Method::Mines(_) => return None,
            Method::Laser | Method::Jammer => (offset.try_normalize()?, 0.0),
            Method::Howitzer | Method::Rockets | Method::Coilgun => {
                lead_direction(offset, prey.vel - ship.vel, prey.acc, weapon.speed)?
            }
        };
        // Each mount looks from where it stands, so part of the hull may hide the target from
        // one and not from the other.
        let point = ship.pos + dir * offset.length();
        let bears = ship.spec.specials.iter().any(|mount| {
            let way = ship.to_local(point) - mount.position;
            let local = way.normalize_or(DVec3::NEG_Z);
            ship.modules[mount.module].output() > 0.0
                && within_arc(mount, local)
                && !ship.spec.is_in_the_way(mount, local)
        });
        let reach = weapon.range + prey.spec.radius;
        Some(Firing {
            dir,
            flight,
            within: offset.length() <= reach,
            reach: weapon.range,
            bears,
        })
    }

    pub(super) fn step_special(&mut self, index: usize) {
        let ship = &self.ships[index];
        let Some(weapon) = ship.spec.arms.special else {
            return;
        };
        let weapon = weapon.spec();
        let crewed = ship.power() > 0.0 && ship.alive_crew() > 0;
        for gun in 0..self.ships[index].gadgets.len() {
            let ship = &mut self.ships[index];
            let output = ship.modules[ship.spec.specials[gun].module].output();
            let state = &mut ship.gadgets[gun];
            state.cooldown = (state.cooldown - DT).max(0.0);
            state.active = false;
            if !crewed || output <= 0.0 {
                state.volley = 0;
                continue;
            }
            match weapon.method {
                Method::Laser => self.shine(index, gun, weapon, output),
                Method::Howitzer => self.shell(index, gun, weapon, output, Weapon::Shell),
                Method::Coilgun => self.shell(index, gun, weapon, output, Weapon::Coil),
                Method::Rockets => self.ripple(index, gun, weapon, output),
                Method::Mines(kind) => self.lay(index, gun, weapon, kind),
                Method::Jammer => self.jam(index, gun, weapon, output),
            }
        }
    }

    /// Ship the special weapon is pointed at, if it was told to fire at one.
    fn quarry(&self, index: usize, reach: f64) -> Option<usize> {
        let ship = &self.ships[index];
        let target = ship.controls.target?;
        let prey = self.ships.get(target.0)?;
        let near = prey.pos.distance(ship.pos) <= reach + prey.spec.radius;
        (prey.team != ship.team && prey.is_present() && !prey.destroyed && near).then_some(target.0)
    }

    /// Turns a mount towards a world direction; true once it points there and may fire.
    fn train(&mut self, index: usize, gun: usize, goal: Option<DVec3>, slew: f64) -> bool {
        let ship = &mut self.ships[index];
        let mount = ship.spec.specials[gun];
        let local = goal
            .map(|dir| ship.rot.inverse() * dir)
            .filter(|local| within_arc(&mount, *local) && !ship.spec.is_in_the_way(&mount, *local));
        let aim = &mut ship.gadgets[gun].aim;
        *aim = rotate_toward(*aim, local.unwrap_or(mount.axis), slew * DT);
        local.is_some_and(|local| aim.angle_between(local) < 0.02)
    }

    fn muzzle(ship: &Ship, mount: &Mount, aim: DVec3) -> DVec3 {
        ship.to_world(mount.position + mount.axis * 0.9 * mount.scale + aim * mount.reach * 0.6)
    }

    fn lead(&self, index: usize, gun: usize, prey: usize, speed: f64) -> Option<DVec3> {
        let (ship, prey) = (&self.ships[index], &self.ships[prey]);
        let muzzle = ship.to_world(ship.spec.specials[gun].position);
        lead_direction(
            prey.part_position(ship.controls.aim_part) - muzzle,
            prey.vel - ship.vel,
            prey.acc,
            speed,
        )
        .map(|(dir, _)| dir)
    }

    /// Lasers burn whatever comes in; on the trigger, they turn on the target instead.
    fn shine(&mut self, index: usize, gun: usize, weapon: &SpecialSpec, output: f64) {
        let ship = &self.ships[index];
        let mount = ship.spec.specials[gun];
        let from = ship.to_world(mount.position);
        let lit = ship.main_power() > 0.0 && ship.heat < TOO_HOT;
        let prey = if ship.controls.fire_special {
            self.quarry(index, weapon.range)
        } else {
            None
        };
        let mut incoming = None;
        if prey.is_none() && ship.controls.pdc_mode != PdcMode::Hold {
            incoming = self
                .inbound(ShipId(index))
                .into_iter()
                .map(|(torpedo, _)| torpedo)
                .find(|&torpedo| {
                    let torpedo = &self.torpedoes[torpedo];
                    let way = torpedo.pos - from;
                    let local = ship.rot.inverse() * way.normalize_or(DVec3::X);
                    torpedo.integrity > 0.0
                        && way.length() < weapon.range * (0.4 + 0.6 * torpedo.signature())
                        && within_arc(&mount, local)
                        && !ship.spec.is_in_the_way(&mount, local)
                });
        }
        let mark = match (prey, incoming) {
            (Some(prey), _) => {
                let prey = &self.ships[prey];
                Some((prey.part_position(ship.controls.aim_part), prey.vel))
            }
            (None, Some(torpedo)) => {
                let torpedo = &self.torpedoes[torpedo];
                Some((torpedo.pos, torpedo.vel))
            }
            (None, None) => None,
        };
        let sight = ship.fire_control().clamp(0.3, 1.0) / self.haze(index).sqrt();
        let dir = mark.and_then(|(point, _)| (point - from).try_normalize());
        let steady = self.train(index, gun, dir, 4.0 * output);
        let Some((point, drift)) = mark.filter(|_| steady && lit) else {
            return;
        };
        if self.blocked_by(from, point).is_some() {
            return;
        }
        let ship = &mut self.ships[index];
        let aim = ship.gadgets[gun].aim;
        let start = Self::muzzle(ship, &mount, aim);
        ship.gadgets[gun].active = true;
        ship.heat += weapon.heat * DT;
        self.beams.push(Beam {
            ship: ShipId(index),
            from: start,
            to: point,
            drift: [self.ships[index].vel, drift],
        });
        // Light spreads: half as strong at the end of its reach.
        let strength = weapon.damage
            * self.ships[index].controls.power.defence()
            * output
            * sight
            * (1.0 - 0.5 * (start.distance(point) / weapon.range).min(1.0));
        if self.replica.is_some() {
            return;
        }
        if let Some(torpedo) = incoming {
            let torpedo = &mut self.torpedoes[torpedo];
            torpedo.integrity -= strength * DT;
            if torpedo.integrity <= 0.0 {
                let leader = self.leader(ShipId(index));
                self.tallies[leader.0].torpedoes_stopped += 1;
            }
        } else if let Some(prey) = prey
            && self.ships[index].gadgets[gun].cooldown <= 0.0
        {
            self.ships[index].gadgets[gun].cooldown = PULSE;
            self.scorch(index, prey, weapon, start, point, strength);
        }
    }

    /// One pulse of a laser on a hull: it cannot cut armour, but it blinds and warps whatever
    /// is bolted outside.
    fn scorch(
        &mut self,
        by: usize,
        prey: usize,
        weapon: &SpecialSpec,
        from: DVec3,
        to: DVec3,
        strength: f64,
    ) {
        let ship = &self.ships[prey];
        let (origin, end) = (ship.to_local(from), ship.to_local(to));
        let Some(dir) = (end - origin).try_normalize() else {
            return;
        };
        let mut shot = weapon.penetrator(origin, dir);
        shot.damage = strength * PULSE * 1.6;
        if ship.spec.fit.plating == Plating::Carbon {
            shot.damage *= 0.35;
        }
        let hit = strike(
            &mut self.ships[prey],
            &shot,
            &mut self.rng,
            &mut self.events,
        );
        if let Some(impact) = hit {
            self.ships[prey].last_hit = Some((ShipId(by), Weapon::Laser));
            self.events.push(Event::Impact {
                ship: ShipId(prey),
                by: ShipId(by),
                impact: Box::new(impact),
            });
        }
    }

    /// Turns the antenna to the target, or ahead without one, and makes noise while it is told
    /// to and the ship can take the heat. `Battle::clarity` is what the noise does.
    fn jam(&mut self, index: usize, gun: usize, weapon: &SpecialSpec, output: f64) {
        let ship = &self.ships[index];
        let toward = |prey: usize| (self.ships[prey].pos - ship.pos).try_normalize();
        let goal = ship.controls.special_aim.or_else(|| {
            let prey = self.quarry(index, weapon.range * 4.0);
            prey.and_then(toward)
        });
        // The hull does not stop radio, so the array turns to any side.
        let ship = &mut self.ships[index];
        let local = goal.map_or(DVec3::NEG_Z, |dir| ship.rot.inverse() * dir);
        let aim = &mut ship.gadgets[gun].aim;
        *aim = rotate_toward(*aim, local, 1.4 * output * DT);
        let lit = ship.controls.fire_special && ship.main_power() > 0.0 && ship.heat < TOO_HOT;
        ship.gadgets[gun].active = lit;
        if lit {
            ship.heat += weapon.heat * DT / ship.gadgets.len() as f64;
        }
    }

    fn shell(&mut self, index: usize, gun: usize, weapon: &SpecialSpec, output: f64, kind: Weapon) {
        let ship = &self.ships[index];
        let wanted = ship.controls.fire_special;
        let goal = match ship.controls.special_aim {
            Some(dir) => Some(dir),
            None => self
                .quarry(index, weapon.range)
                .and_then(|prey| self.lead(index, gun, prey, weapon.speed)),
        };
        let steady = self.train(index, gun, goal, 1.6 * output);
        let state = &self.ships[index].gadgets[gun];
        let ready = state.cooldown <= 0.0 && state.rounds > 0 && self.ships[index].safety <= 0.0;
        if wanted && steady && ready {
            self.ships[index].gadgets[gun].cooldown = weapon.reload / output;
            self.throw(index, gun, weapon, kind);
        }
    }

    /// A pod empties itself once triggered, wherever it is pointing by then.
    fn ripple(&mut self, index: usize, gun: usize, weapon: &SpecialSpec, output: f64) {
        let ship = &self.ships[index];
        let wanted = ship.controls.fire_special;
        let goal = match ship.controls.special_aim {
            Some(dir) => Some(dir),
            None => self
                .quarry(index, weapon.range * 1.3)
                .and_then(|prey| self.lead(index, gun, prey, weapon.speed)),
        };
        let steady = self.train(index, gun, goal, 1.8 * output);
        let armed = self.ships[index].safety <= 0.0;
        let state = &mut self.ships[index].gadgets[gun];
        if state.volley == 0 && wanted && steady && armed && state.cooldown <= 0.0 {
            state.volley = weapon.volley.min(state.rounds);
        }
        if state.volley == 0 || state.cooldown > 0.0 {
            return;
        }
        state.volley -= 1;
        state.cooldown = if state.volley == 0 {
            weapon.reload / output
        } else {
            RIPPLE
        };
        self.throw(index, gun, weapon, Weapon::Rocket);
    }

    fn throw(&mut self, index: usize, gun: usize, weapon: &SpecialSpec, kind: Weapon) {
        let spread = weapon.spread * self.haze(index) / self.ships[index].fire_control().max(0.3);
        let aim = self.ships[index].gadgets[gun].aim;
        let scattered = self.rng.scatter(aim, spread);
        let ship = &mut self.ships[index];
        let state = &mut ship.gadgets[gun];
        state.rounds = state.rounds.saturating_sub(1);
        state.active = true;
        ship.heat += weapon.heat;
        let dir = ship.rot * scattered;
        let pos = Self::muzzle(ship, &ship.spec.specials[gun], aim);
        self.next_round += 1;
        let round = Round {
            id: self.next_round,
            weapon: kind,
            slug: super::arms::Slug::Dart,
            owner: ShipId(index),
            team: ship.team,
            pos,
            prev_pos: pos - ship.vel * DT,
            vel: ship.vel + dir * weapon.speed,
            age: 0.0,
            life: weapon.range * 1.4 / weapon.speed,
            seek: ship.controls.target.filter(|_| weapon.steer > 0.0),
            steer: weapon.steer,
        };
        self.rounds.push(round);
        self.events.push(Event::SpecialFired {
            ship: ShipId(index),
            gun,
        });
    }

    fn lay(&mut self, index: usize, gun: usize, weapon: &SpecialSpec, kind: Missile) {
        let ship = &self.ships[index];
        let state = &ship.gadgets[gun];
        let ready = ship.controls.fire_special
            && ship.safety <= 0.0
            && state.cooldown <= 0.0
            && state.rounds > 0;
        // On a copy the mine arrives with the next report.
        if !ready || self.replica.is_some() {
            return;
        }
        let ship = &mut self.ships[index];
        let mount = ship.spec.specials[gun];
        ship.gadgets[gun].rounds -= 1;
        ship.gadgets[gun].cooldown = weapon.reload;
        ship.gadgets[gun].active = true;
        let out = ship.rot * mount.axis;
        let pos = ship.to_world(mount.position + mount.axis * 4.0);
        let vel = ship.vel + out * weapon.speed;
        self.torpedoes.push(Torpedo {
            id: self.next_torpedo,
            model: kind,
            owner: ShipId(index),
            team: ship.team,
            course: Course::Direct,
            seek: Seek::Waiting,
            pos,
            prev_pos: pos - vel * DT,
            vel,
            acc: DVec3::ZERO,
            nose: out,
            age: 0.0,
            delta_v: kind.spec().delta_v,
            integrity: kind.spec().hardness,
        });
        self.next_torpedo += 1;
        self.events.push(Event::SpecialFired {
            ship: ShipId(index),
            gun,
        });
    }

    /// Gas jets nudge a guided slug towards where its target is going to be. It spends little, so
    /// whoever keeps changing course outruns it.
    pub(super) fn guide(&self, round: &mut Round) {
        let Some(prey) = round.seek.and_then(|id| self.ships.get(id.0)) else {
            return;
        };
        if round.steer <= 0.0 || prey.destroyed || !prey.is_present() {
            return;
        }
        let owner = &self.ships[round.owner.0];
        let part = prey.part_position(owner.controls.aim_part);
        let (offset, closing) = (part - round.pos, prey.vel - round.vel);
        let left = -offset.dot(closing) / closing.length_squared().max(1.0);
        if left <= DT {
            return;
        }
        // How far off it would pass if nobody did anything else.
        let miss = offset + closing * left;
        let push = (miss * 3.0 / (left * left)).clamp_length_max(JETS * self.clarity(owner));
        let spent = push.length() * DT;
        if spent > 0.0 {
            round.vel += push * DT * (round.steer / spent).min(1.0);
            round.steer -= spent;
        }
    }

    /// Shells burst beside what they were fired at; anything small nearby goes with it.
    pub(super) fn shell_bursts(&mut self, round: &Round, weapon: &SpecialSpec) -> bool {
        let copy = self.replica.is_some();
        for target in 0..self.ships.len() {
            let ship = &self.ships[target];
            if ship.team == round.team || !ship.is_present() {
                continue;
            }
            let from = round.prev_pos - ship.prev_pos;
            let to = round.pos - ship.pos;
            let (fraction, distance) = closest_approach(from, to);
            // Long hulls are mostly empty sphere: near means near the beam of the ship.
            if distance > ship.spec.radius * 0.45 + weapon.fuse || fraction >= 1.0 {
                continue;
            }
            if copy {
                return true;
            }
            let pos = ship.pos + from.lerp(to, fraction);
            self.burst(
                target,
                round.owner,
                pos,
                round.vel,
                None,
                weapon.fragments,
                Weapon::Shell,
            );
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::super::arms::{Slug, Special};
    use super::super::math::look_rotation;
    use super::super::navigation::bank;
    use super::super::spec::ShipClass;
    use super::*;

    fn armed(class: ShipClass, prey: ShipClass, gap: f64) -> (Battle, ShipId, ShipId) {
        let mut battle = Battle::new(11);
        let me = battle.add_ship(class, "Nós".into(), 0, DVec3::ZERO, None);
        let at = DVec3::NEG_Z * gap;
        let foe = battle.add_ship(prey, "Eles".into(), 1, at, None);
        battle.ships[me.0].controls.target = Some(foe);
        battle.ships[me.0].controls.pdc_mode = PdcMode::Hold;
        battle.ships[foe.0].controls.pdc_mode = PdcMode::Hold;
        (battle, me, foe)
    }

    fn run(battle: &mut Battle, seconds: f64) {
        for _ in 0..(seconds / DT) as usize {
            battle.step();
        }
    }

    #[test]
    fn a_laser_burns_missiles_and_pays_in_heat() {
        let (mut battle, me, foe) = armed(ShipClass::Tasman, ShipClass::Adriatic, 60_000.0);
        // Cannons alone would do; leave only the light.
        for pdc in &mut battle.ships[me.0].pdcs {
            pdc.ammo = 0;
        }
        battle.ships[me.0].controls.pdc_mode = PdcMode::Defend;
        battle.ships[me.0].controls.radiators_out = false;
        let cold = battle.ships[me.0].heat;
        for slot in 0..3 {
            let pos = DVec3::new(200.0 * f64::from(slot), 6_000.0, 0.0);
            battle.torpedoes.push(Torpedo {
                id: slot as u64,
                model: Missile::Minuano,
                owner: foe,
                team: 1,
                course: Course::Direct,
                seek: Seek::Ship(me),
                pos,
                prev_pos: pos,
                vel: DVec3::NEG_Y * 900.0,
                acc: DVec3::ZERO,
                nose: DVec3::NEG_Y,
                age: 2.0,
                delta_v: 6_000.0,
                integrity: Missile::Minuano.spec().hardness,
            });
        }
        run(&mut battle, 2.0);
        assert!(!battle.beams.is_empty() || battle.torpedoes.len() < 3);
        run(&mut battle, 4.0);
        assert!(battle.tallies[me.0].torpedoes_stopped >= 2);
        assert!(battle.ships[me.0].heat > cold + 0.03);
    }

    /// Hits of a coilgun on somebody who burns sideways, changing sides every `beat` seconds.
    fn coil_hits(beat: f64, guided: bool) -> usize {
        let (mut battle, me, foe) = armed(ShipClass::Tasman, ShipClass::Gibraltar, 9_000.0);
        let mut spec = (*battle.ships[me.0].spec).clone();
        spec.arms.special = Some(Special::Balestra);
        battle.ships[me.0].spec = spec.into();
        for gadget in &mut battle.ships[me.0].gadgets {
            (gadget.rounds, gadget.cooldown) = (20, 0.0);
        }
        battle.ships[me.0].controls.fire_special = true;
        let mut hits = 0;
        for step in 0..(60.0 / DT) as usize {
            let side = if ((step as f64 * DT / beat) as usize).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            battle.ships[foe.0].vel += DVec3::X * side * 30.0 * DT;
            battle.ships[me.0].heat = 0.0;
            battle.step();
            if !guided {
                for round in &mut battle.rounds {
                    round.steer = 0.0;
                }
            }
            let struck = |event: &&Event| matches!(event, Event::Impact { impact, .. } if impact.weapon == Weapon::Coil);
            hits += battle.events.iter().filter(struck).count();
            battle.events.clear();
        }
        hits
    }

    #[test]
    fn a_guided_slug_follows_a_turn_that_a_blind_one_misses() {
        let (guided, blind) = (coil_hits(4.0, true), coil_hits(4.0, false));
        assert!(
            guided >= 4 && guided > blind * 2,
            "{guided} against {blind}"
        );
    }

    #[test]
    fn a_guided_slug_runs_out_of_gas() {
        let (mut battle, me, foe) = armed(ShipClass::Tasman, ShipClass::Gibraltar, 9_000.0);
        let mut round = Round {
            id: 1,
            weapon: Weapon::Coil,
            slug: Slug::Dart,
            owner: me,
            team: 0,
            pos: DVec3::ZERO,
            prev_pos: DVec3::ZERO,
            vel: DVec3::NEG_Z * 3_000.0,
            age: 0.0,
            life: 9.0,
            seek: Some(foe),
            steer: 100.0,
        };
        battle.ships[foe.0].pos = DVec3::new(4_000.0, 0.0, -9_000.0);
        for _ in 0..180 {
            battle.guide(&mut round);
        }
        let turned = (round.vel - DVec3::NEG_Z * 3_000.0).length();
        assert!((95.0..101.0).contains(&turned), "{turned}");
        assert!(round.steer <= 0.0);
    }

    #[test]
    fn rolling_is_enough_to_point_any_special_weapon_ahead() {
        let mut blind = Vec::new();
        for class in ShipClass::EVERY {
            let (mut battle, me, foe) = armed(class, ShipClass::Adriatic, 2_500.0);
            if class.is_craft() || battle.special_solution(me).is_none() {
                continue;
            }
            for off in [0.0f64, 15.0, 30.0, 45.0, 60.0] {
                for around in 0..8 {
                    let around = f64::from(around) * std::f64::consts::FRAC_PI_4;
                    let (out, ahead) = off.to_radians().sin_cos();
                    let sight = DVec3::new(out * around.cos(), out * around.sin(), -ahead);
                    battle.ships[foe.0].pos = sight * 2_500.0;
                    let ship = &mut battle.ships[me.0];
                    ship.face(DVec3::NEG_Z);
                    let heading = DVec3::NEG_Z;
                    let decks = ship.spec.special_decks();
                    if let Some(up) = bank(ship, heading, sight, decks) {
                        ship.rot = look_rotation(heading, up);
                    }
                    if !battle
                        .special_solution(me)
                        .is_some_and(|firing| firing.bears)
                    {
                        blind.push(format!("{class:?} {off}°"));
                    }
                }
            }
        }
        blind.dedup();
        assert!(blind.is_empty(), "cannot fire: {blind:?}");
    }

    #[test]
    fn the_aim_of_a_howitzer_leads_the_target_and_knows_its_limits() {
        let (mut battle, me, foe) = armed(ShipClass::Austral, ShipClass::Adriatic, 5_000.0);
        battle.ships[foe.0].vel = DVec3::X * 300.0;
        let firing = battle.special_solution(me).expect("a target in front");
        assert!(firing.within && firing.bears && firing.flight > 1.0);
        assert!(firing.dir.x > 0.05, "no lead: {}", firing.dir);
        // The same line, given by hand, is where the gun would point by itself.
        let weapon = battle.ship(me).spec.arms.special.expect("armed").spec();
        let met = firing.dir * weapon.speed * firing.flight;
        let there = battle.ship(foe).pos + battle.ship(foe).vel * firing.flight;
        assert!(met.distance(there) < 30.0);
        battle.ships[foe.0].pos = DVec3::NEG_Z * 40_000.0;
        assert!(!battle.special_solution(me).expect("still aimed").within);
        for mount in battle.ship(me).spec.specials.clone() {
            battle.ships[me.0].modules[mount.module].integrity = 0.0;
        }
        assert!(!battle.special_solution(me).expect("still aimed").bears);
        battle.ships[me.0].controls.target = None;
        assert_eq!(battle.special_solution(me), None);
    }

    #[test]
    fn shells_reach_what_is_bolted_outside() {
        let (mut battle, me, foe) = armed(ShipClass::Austral, ShipClass::Adriatic, 5_000.0);
        battle.ships[me.0].controls.fire_special = true;
        run(&mut battle, 40.0);
        let target = battle.ship(foe);
        let hurt = target.modules.iter().filter(|m| m.integrity < 1.0).count();
        assert!(hurt > 2, "only {hurt} parts touched");
        assert!(battle.ship(me).special_rounds() < 72);
    }

    #[test]
    fn a_pod_empties_in_one_go_and_then_reloads() {
        let (mut battle, me, _) = armed(ShipClass::Suez, ShipClass::Adriatic, 2_000.0);
        let full = battle.ship(me).special_rounds();
        battle.ships[me.0].controls.fire_special = true;
        run(&mut battle, 3.0);
        assert_eq!(
            full - battle.ship(me).special_rounds(),
            12,
            "two pods of six"
        );
        run(&mut battle, 12.0);
        assert_eq!(full - battle.ship(me).special_rounds(), 24);
    }

    #[test]
    fn a_mine_waits_and_then_hunts() {
        let (mut battle, me, foe) = armed(ShipClass::Baltic, ShipClass::Adriatic, 20_000.0);
        battle.ships[me.0].controls.fire_special = true;
        run(&mut battle, 1.0);
        battle.ships[me.0].controls.fire_special = false;
        run(&mut battle, 20.0);
        assert_eq!(battle.torpedoes.len(), 1);
        assert_eq!(battle.torpedoes[0].seek, Seek::Waiting);
        // Our own ship does not wake it; theirs does.
        let mine = battle.torpedoes[0].pos;
        battle.ships[foe.0].pos = mine + DVec3::X * 3_000.0;
        battle.ships[foe.0].prev_pos = battle.ships[foe.0].pos;
        run(&mut battle, 12.0);
        let hit = |event: &Event| matches!(event, Event::Impact { ship, .. } if *ship == foe);
        assert!(battle.events.iter().any(hit), "it slept through");
    }
}
