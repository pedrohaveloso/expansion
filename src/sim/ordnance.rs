//! Rounds, torpedoes, decoys and the fire control that launches them.

use super::arms::{EJECTION, Envelope, IGNITION, Missile, MissileSpec, Slug};
use super::damage::{Impact, Weapon};
use super::math::{G, closest_approach, lead_direction, rotate_toward};
use super::share::among_cores;
use super::ship::{PdcMode, Ship};
use super::spec::{ModuleKind, Mount, Role};
use super::{Battle, DT, Event, ShipId, first_contact};
use bevy::math::DVec3;
use serde::{Deserialize, Serialize};

pub const TORPEDO_RADIUS: f64 = 1.7;
/// Longest flight at which defence cannons still open fire, seconds.
pub const PDC_TORPEDO_REACH: f64 = 1.1;

/// Seconds between two decoys.
pub const DECOY_REST: f64 = 3.0;
const PDC_LIFE: f64 = 3.0;
const RAIL_SLEW: f64 = 0.9;
/// Distance from the target at which a carrier lets its load go, metres.
const RELEASE: f64 = 5_200.0;

#[derive(Debug, Clone)]
pub struct Round {
    pub id: u64,
    pub weapon: Weapon,
    /// What a railgun round is made of.
    pub slug: Slug,
    pub owner: ShipId,
    pub team: u8,
    pub pos: DVec3,
    pub prev_pos: DVec3,
    pub vel: DVec3,
    /// Seconds in flight.
    pub age: f64,
    pub life: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Seek {
    Ship(ShipId),
    Decoy(u64),
    Lost,
    /// A mine nobody has woken up yet.
    Waiting,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Torpedo {
    pub id: u64,
    pub model: Missile,
    pub owner: ShipId,
    pub team: u8,
    pub seek: Seek,
    pub pos: DVec3,
    pub prev_pos: DVec3,
    pub vel: DVec3,
    pub acc: DVec3,
    /// Direction the body points along.
    pub nose: DVec3,
    pub age: f64,
    pub delta_v: f64,
    /// Defence cannon damage left before it breaks up.
    pub integrity: f64,
}

impl Torpedo {
    pub fn is_burning(&self) -> bool {
        self.acc.length_squared() > 1.0
    }

    /// A mine nobody has come close to yet.
    pub fn is_waiting(&self) -> bool {
        self.seek == Seek::Waiting
    }

    /// Whether it is somewhere and every ship it mentions is one of the `ships` present.
    pub fn is_sound(&self, ships: usize) -> bool {
        let known = match self.seek {
            Seek::Ship(target) => target.0 < ships,
            Seek::Decoy(_) | Seek::Lost | Seek::Waiting => true,
        };
        known && self.owner.0 < ships && self.pos.is_finite() && self.vel.is_finite()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Decoy {
    pub id: u64,
    pub team: u8,
    pub pos: DVec3,
    pub prev_pos: DVec3,
    pub vel: DVec3,
    pub age: f64,
}

impl Decoy {
    pub const LIFE: f64 = 10.0;

    pub fn is_hot(&self) -> bool {
        self.age < Self::LIFE
    }
}

impl Impact {
    /// Folds a fragment's effects into the warhead hit that produced it.
    pub fn absorb(&mut self, other: Self) {
        self.spall
            .push((other.entry - other.dir * 6.0, other.path_end));
        for entry in other.modules {
            self.modules.retain(|(module, _)| *module != entry.0);
            self.modules.push(entry);
        }
        for entry in other.crew {
            self.crew.retain(|(member, _)| *member != entry.0);
            self.crew.push(entry);
        }
    }
}

/// Proportional navigation with a closing-speed limit. Arguments are the target relative to
/// the torpedo; the result is the commanded acceleration.
pub fn guide(missile: &MissileSpec, rel_pos: DVec3, rel_vel: DVec3, target_acc: DVec3) -> DVec3 {
    let (limit, top) = (missile.acceleration, missile.closing);
    let distance = rel_pos.length();
    let Some(sight) = rel_pos.try_normalize() else {
        return DVec3::ZERO;
    };
    let closing = -rel_vel.dot(sight);
    let expected = (distance * limit).sqrt() * 0.7;
    let time = distance / closing.max(expected.min(top)).max(50.0);
    let miss = rel_vel * time + target_acc * (0.5 * time * time);
    let sideways = miss - sight * miss.dot(sight);
    let steer = (sideways * (3.5 / (time * time))).clamp_length_max(limit * 0.96);
    let spare = (limit.powi(2) - steer.length_squared()).max(0.0).sqrt();
    let push = if closing < top { spare } else { 0.0 };
    steer + sight * push
}

/// Lead for a railgun shot at a system of the target, in world space: direction and time of
/// flight.
pub fn rail_solution(
    shooter: &Ship,
    muzzle: DVec3,
    target: &Ship,
    part: Option<ModuleKind>,
) -> Option<(DVec3, f64)> {
    lead_direction(
        target.part_position(part) - muzzle,
        target.vel - shooter.vel,
        target.acc,
        shooter.spec.arms.rail.spec().speed,
    )
}

/// Reach of a ship's missiles against a target, as both are moving now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reach {
    pub envelope: Envelope,
    pub distance: f64,
    /// Farthest hit if the target keeps going as it is, metres.
    pub most: f64,
    /// Farthest hit if it turns and runs, metres.
    pub sure: f64,
}

pub fn missile_reach(shooter: &Ship, target: &Ship) -> Reach {
    let missile = shooter.missile().spec();
    let offset = target.pos - shooter.pos;
    let distance = offset.length();
    let sight = offset.normalize_or(DVec3::NEG_Z);
    let closing = (shooter.vel - target.vel).dot(sight);
    // Judged at the edge of the hull and with something to spare for steering.
    let most = missile.reach(closing, 0.0) * 0.94 + target.spec.radius;
    let run = if target.output(ModuleKind::Drive) > 0.0 && target.main_power() > 0.0 {
        target.spec.cruise_g * G
    } else {
        0.0
    };
    let sure = missile.reach(closing, run) * 0.94 + target.spec.radius;
    let envelope = if distance <= sure {
        Envelope::Sure
    } else if distance <= most {
        Envelope::Marginal
    } else {
        Envelope::Beyond
    };
    Reach {
        envelope,
        distance,
        most,
        sure,
    }
}

pub fn within_arc(mount: &Mount, local_dir: DVec3) -> bool {
    mount.axis.angle_between(local_dir) <= mount.arc
}

fn clamp_to_arc(mount: &Mount, local_dir: DVec3) -> DVec3 {
    rotate_toward(mount.axis, local_dir, mount.arc)
}

impl Battle {
    /// Hostile torpedoes homing on a ship, soonest first, with seconds to impact.
    pub fn inbound(&self, ship: ShipId) -> Vec<(usize, f64)> {
        let me = &self.ships[ship.0];
        let mut threats = Vec::new();
        for (index, torpedo) in self.torpedoes.iter().enumerate() {
            if torpedo.team == me.team {
                continue;
            }
            let offset = me.pos - torpedo.pos;
            let distance = offset.length();
            let closing = (torpedo.vel - me.vel).dot(offset) / distance.max(1.0);
            let homing = torpedo.seek == Seek::Ship(ship);
            // A sleeping mine is a cold speck: it shows up when it is almost too late.
            if torpedo.seek == Seek::Waiting && distance > 2_600.0 * torpedo.model.spec().signature
            {
                continue;
            }
            if homing || (distance < 6000.0 && closing > 0.0) {
                threats.push((index, distance / closing.max(120.0)));
            }
        }
        threats.sort_by(|a, b| a.1.total_cmp(&b.1));
        threats
    }

    /// Direction, in ship space, in which every cannon of every ship wants to fire.
    pub(super) fn pdc_marks(&self) -> Vec<Vec<Option<DVec3>>> {
        let mut ships: Vec<ShipId> = (0..self.ships.len()).map(ShipId).collect();
        among_cores(&mut ships, 8, |index, _| self.ship_marks(index))
    }

    fn ship_marks(&self, index: usize) -> Vec<Option<DVec3>> {
        let ship = &self.ships[index];
        let powered = ship.power() > 0.0 && ship.alive_crew() > 0;
        if !powered || ship.destroyed || !ship.is_present() {
            return vec![None; ship.pdcs.len()];
        }
        let threats = if ship.controls.pdc_mode == PdcMode::Hold {
            Vec::new()
        } else {
            self.inbound(ShipId(index))
        };
        let mut engaged = vec![0u32; threats.len()];
        let mut marks = Vec::with_capacity(ship.pdcs.len());
        for (mount, pdc) in ship.spec.pdcs.iter().zip(&ship.pdcs) {
            marks.push(
                if ship.modules[mount.module].output() <= 0.0 || pdc.ammo == 0 {
                    None
                } else if let Some(dir) = ship.controls.pdc_aim {
                    let local = ship.rot.inverse() * dir;
                    (within_arc(mount, local) && !ship.spec.is_in_the_way(mount, local))
                        .then_some(local)
                } else {
                    self.pick_pdc_target(ship, mount, &threats, &mut engaged)
                },
            );
        }
        marks
    }

    pub(super) fn aim_pdcs(&mut self, index: usize, marks: &[Option<DVec3>]) {
        let ship = &self.ships[index];
        let cannon = ship.spec.arms.cannon.spec();
        let spread = cannon.spread / ship.fire_control().max(0.25);
        for gun in 0..self.ships[index].pdcs.len() {
            let ship = &self.ships[index];
            let mount = ship.spec.pdcs[gun];
            let output = ship.modules[mount.module].output();
            let aim = marks.get(gun).copied().flatten();
            let ship = &mut self.ships[index];
            let state = &mut ship.pdcs[gun];
            state.cooldown -= DT;
            state.firing = false;
            let Some(goal) = aim else {
                state.aim = rotate_toward(state.aim, mount.axis, cannon.slew * 0.3 * DT);
                state.cooldown = state.cooldown.max(0.0);
                continue;
            };
            state.aim = rotate_toward(state.aim, goal, cannon.slew * output * DT);
            if state.aim.angle_between(goal) > 0.02 {
                state.cooldown = state.cooldown.max(0.0);
                continue;
            }
            state.firing = true;
            let aim = state.aim;
            while self.ships[index].pdcs[gun].cooldown <= 0.0 {
                let ship = &mut self.ships[index];
                ship.pdcs[gun].cooldown += cannon.interval / output;
                ship.pdcs[gun].ammo = ship.pdcs[gun].ammo.saturating_sub(1);
                let dir = ship.rot * self.rng.scatter(aim, spread);
                let pos = ship.to_world(mount.position + mount.axis * 1.6 + aim * 2.0);
                self.next_round += 1;
                self.rounds.push(Round {
                    id: self.next_round,
                    weapon: Weapon::Pdc,
                    slug: Slug::Dart,
                    owner: ShipId(index),
                    team: ship.team,
                    pos,
                    prev_pos: pos - ship.vel * DT,
                    vel: ship.vel + dir * cannon.speed,
                    age: 0.0,
                    life: PDC_LIFE.max(cannon.range * 1.4 / cannon.speed),
                });
            }
        }
    }

    /// Best target for one turret, as a ship-space lead direction.
    fn pick_pdc_target(
        &self,
        ship: &Ship,
        mount: &Mount,
        threats: &[(usize, f64)],
        engaged: &mut [u32],
    ) -> Option<DVec3> {
        let cannon = ship.spec.arms.cannon.spec();
        let muzzle = ship.to_world(mount.position);
        let mut best: Option<(f64, usize, DVec3)> = None;
        for (slot, &(torpedo, time)) in threats.iter().enumerate() {
            // Whether it wins costs nothing to know; whether this gun could hit it does.
            let score = time + f64::from(engaged[slot]) * 0.6;
            if best.is_some_and(|(other, ..)| score >= other) {
                continue;
            }
            let torpedo = &self.torpedoes[torpedo];
            let Some((dir, flight)) = lead_direction(
                torpedo.pos - muzzle,
                torpedo.vel - ship.vel,
                torpedo.acc,
                cannon.speed,
            ) else {
                continue;
            };
            let local = ship.rot.inverse() * dir;
            // A quiet missile is noticed late.
            let warning = PDC_TORPEDO_REACH * torpedo.model.spec().signature;
            if flight > warning
                || !within_arc(mount, local)
                || ship.spec.is_in_the_way(mount, local)
            {
                continue;
            }
            best = Some((score, slot, local));
        }
        if let Some((_, slot, local)) = best {
            engaged[slot] += 1;
            return Some(local);
        }
        // Holding fire on ships does not mean letting craft come close.
        let every = ship.controls.pdc_mode == PdcMode::Free;
        if ship.controls.pdc_mode == PdcMode::Hold {
            return None;
        }
        let mut nearest: Option<(f64, DVec3)> = None;
        for enemy in &self.ships {
            if enemy.team == ship.team || !(every || enemy.berth.is_some()) {
                continue;
            }
            let distance = enemy.pos.distance(ship.pos);
            if distance > cannon.range
                || nearest.is_some_and(|(other, _)| distance >= other)
                || !enemy.is_effective()
            {
                continue;
            }
            if !self.clear_line(muzzle, enemy.pos) {
                continue;
            }
            let lead = lead_direction(
                enemy.pos - muzzle,
                enemy.vel - ship.vel,
                enemy.acc,
                cannon.speed,
            );
            if let Some((dir, _)) = lead {
                let local = ship.rot.inverse() * dir;
                if within_arc(mount, local) && !ship.spec.is_in_the_way(mount, local) {
                    nearest = Some((distance, local));
                }
            }
        }
        nearest.map(|(_, local)| local)
    }

    pub(super) fn fire_railguns(&mut self, index: usize) {
        // On a copy, only our own trigger answers at once; the others arrive as news.
        let ours = self.replica.is_none_or(|own| own.0 == index);
        let ship = &mut self.ships[index];
        let power = ship.main_power() * ship.controls.power.guns();
        let gunners = 0.4 + 0.6 * ship.role_strength(Role::Gunner);
        let rail = ship.spec.arms.rail.spec();
        let spread = rail.spread / ship.fire_control().max(0.2);
        for gun in 0..ship.railguns.len() {
            let mount = ship.spec.railguns[gun];
            let output = ship.modules[mount.module].output();
            let state = &mut ship.railguns[gun];
            state.cooldown = (state.cooldown - DT * power * output * gunners).max(0.0);
            let wanted = ship.controls.rail_aim.map(|dir| ship.rot.inverse() * dir);
            let goal = clamp_to_arc(&mount, wanted.unwrap_or(mount.axis));
            state.aim = rotate_toward(state.aim, goal, RAIL_SLEW * output * DT);
            let on_target = wanted.is_some_and(|dir| state.aim.angle_between(dir) < 0.004);
            let ready = state.cooldown <= 0.0
                && power > 0.0
                && output > 0.0
                && ship.slugs.total() > 0
                && ship.safety <= 0.0;
            if !(ours && ship.controls.fire_rail && on_target && ready)
                || mount.is_turret() && ship.spec.is_in_the_way(&mount, state.aim)
            {
                continue;
            }
            let aim = state.aim;
            state.cooldown = ship.spec.rail_reload;
            let slug = ship.slugs.draw(ship.controls.slug).unwrap_or_default();
            self.tallies[index].slugs_fired += 1;
            ship.heat += rail.heat;
            let pos = ship.to_world(mount.muzzle(aim));
            // Recoil of a few kilos of slug on a hull of thousands of tonnes.
            ship.vel -= ship.rot * aim * 0.12;
            for _ in 0..rail.pellets {
                let dir = ship.rot * self.rng.scatter(aim, spread);
                self.next_round += 1;
                self.rounds.push(Round {
                    id: self.next_round,
                    weapon: Weapon::Slug,
                    slug,
                    owner: ShipId(index),
                    team: ship.team,
                    pos,
                    prev_pos: pos - ship.vel * DT,
                    vel: ship.vel + dir * rail.speed,
                    age: 0.0,
                    life: 6.0,
                });
            }
            if self.replica.is_some() {
                self.unconfirmed_shots += 1;
                self.guns_ahead = self.ticks;
            }
            self.events.push(Event::RailFired {
                ship: ShipId(index),
                gun,
                round: self.next_round,
            });
        }
    }

    pub(super) fn launch_torpedoes(&mut self, index: usize) {
        let ship = &mut self.ships[index];
        let gunners = 0.4 + 0.6 * ship.role_strength(Role::Gunner);
        for cooldown in &mut ship.tubes {
            *cooldown = (*cooldown - DT * gunners).max(0.0);
        }
        ship.launch_delay = (ship.launch_delay - DT).max(0.0);
        let Some(target) = ship.controls.target else {
            return;
        };
        let ready = ship.controls.fire_torpedo
            && ship.launch_delay <= 0.0
            && ship.safety <= 0.0
            && ship.torpedoes.total() > 0
            && ship.power() > 0.0
            && ship.output(ModuleKind::Magazine) > 0.0;
        if !ready {
            return;
        }
        let tube = (0..ship.tubes.len()).find(|&tube| {
            ship.tubes[tube] <= 0.0 && ship.modules[ship.spec.tubes[tube].module].output() > 0.0
        });
        let Some(tube) = tube else {
            return;
        };
        let mount = ship.spec.tubes[tube];
        ship.tubes[tube] = ship.spec.tube_reload;
        ship.launch_delay = 0.45;
        let Some(model) = ship.torpedoes.draw(ship.controls.missile) else {
            return;
        };
        let nose = ship.rot * mount.axis;
        let pos = ship.to_world(mount.position);
        let team = ship.team;
        let vel = ship.vel;
        let leader = self.leader(ShipId(index));
        self.tallies[leader.0].torpedoes_fired += 1;
        self.torpedoes.push(Torpedo {
            id: self.next_torpedo,
            model,
            owner: ShipId(index),
            team,
            seek: Seek::Ship(target),
            pos,
            prev_pos: pos - vel * DT,
            vel: vel + nose * EJECTION,
            acc: DVec3::ZERO,
            nose,
            age: 0.0,
            delta_v: model.spec().delta_v,
            integrity: model.spec().hardness,
        });
        self.next_torpedo += 1;
        self.events.push(Event::TorpedoLaunched {
            ship: ShipId(index),
            target,
        });
    }

    pub(super) fn drop_decoys(&mut self, index: usize) {
        let ship = &mut self.ships[index];
        ship.decoy_cooldown = (ship.decoy_cooldown - DT).max(0.0);
        if !ship.controls.drop_decoy || ship.decoys == 0 || ship.decoy_cooldown > 0.0 {
            return;
        }
        ship.decoys -= 1;
        ship.decoy_cooldown = DECOY_REST;
        let (team, pos, vel) = (ship.team, ship.pos, ship.vel);
        // The larger the ship, the harder it is to look like a flare.
        let guise = (95.0 / ship.spec.length).clamp(0.55, 1.0);
        let mut last = 0;
        for _ in 0..4 {
            last = self.rng.next_u64();
            self.decoys.push(Decoy {
                id: last,
                team,
                pos,
                prev_pos: pos,
                vel: vel + self.rng.direction() * self.rng.range(90.0, 170.0),
                age: 0.0,
            });
        }
        for torpedo in &mut self.torpedoes {
            if torpedo.seek == Seek::Ship(ShipId(index))
                && torpedo.pos.distance(pos) < 12_000.0
                && self
                    .rng
                    .chance(0.42 * guise * (1.0 - torpedo.model.spec().wits))
            {
                torpedo.seek = Seek::Decoy(last);
            }
        }
        self.events.push(Event::DecoyDropped {
            ship: ShipId(index),
        });
    }

    pub(super) fn step_torpedoes(&mut self) {
        let mut torpedoes = std::mem::take(&mut self.torpedoes);
        torpedoes.retain_mut(|torpedo| {
            if torpedo.integrity <= 0.0 {
                self.events.push(Event::TorpedoKilled {
                    pos: torpedo.pos,
                    vel: torpedo.vel,
                });
                return false;
            }
            self.fly_torpedo(torpedo);
            let life = if torpedo.seek == Seek::Waiting {
                super::special::VIGIL
            } else {
                torpedo.model.spec().life
            };
            if torpedo.age > life {
                // Out of battery: it destroys itself instead of drifting among the ships.
                self.events.push(Event::TorpedoKilled {
                    pos: torpedo.pos,
                    vel: torpedo.vel,
                });
                return false;
            }
            !self.torpedo_arrives(torpedo) && !self.releases(torpedo)
        });
        // Whatever carriers released meanwhile.
        torpedoes.append(&mut self.torpedoes);
        self.torpedoes = torpedoes;
    }

    /// Opens a carrier close to its target. The load keeps its speed and spreads out.
    fn releases(&mut self, carrier: &Torpedo) -> bool {
        let Some((model, count)) = carrier.model.spec().splits else {
            return false;
        };
        let Seek::Ship(target) = carrier.seek else {
            return false;
        };
        let distance = self.ships[target.0].pos.distance(carrier.pos);
        if carrier.age < IGNITION * 2.0 || distance > RELEASE {
            return false;
        }
        let side = carrier.nose.any_orthonormal_vector();
        let up = carrier.nose.cross(side);
        for slot in 0..count {
            let turn = std::f64::consts::TAU * slot as f64 / count as f64;
            let out = side * turn.cos() + up * turn.sin();
            let vel = carrier.vel + out * 110.0;
            let pos = carrier.pos + out * 6.0;
            self.torpedoes.push(Torpedo {
                id: self.next_torpedo,
                model,
                pos,
                prev_pos: pos - vel * DT,
                vel,
                acc: DVec3::ZERO,
                age: IGNITION,
                delta_v: model.spec().delta_v,
                integrity: model.spec().hardness,
                ..carrier.clone()
            });
            self.next_torpedo += 1;
        }
        true
    }

    pub(super) fn fly_torpedo(&mut self, torpedo: &mut Torpedo) {
        let missile = torpedo.model.spec();
        torpedo.age += DT;
        torpedo.prev_pos = torpedo.pos;
        if torpedo.seek == Seek::Waiting {
            torpedo.seek = self.trip(torpedo, missile.ambush);
            if torpedo.seek != Seek::Waiting {
                torpedo.age = IGNITION;
            }
        }
        if torpedo.seek == Seek::Lost {
            torpedo.seek = self
                .ships
                .iter()
                .filter(|ship| ship.team != torpedo.team && !ship.destroyed && ship.is_present())
                .filter(|ship| ship.pos.distance(torpedo.pos) < 25_000.0)
                .min_by(|a, b| {
                    let a = a.pos.distance_squared(torpedo.pos);
                    a.total_cmp(&b.pos.distance_squared(torpedo.pos))
                })
                .map_or(Seek::Lost, |ship| Seek::Ship(ship.id));
        }
        let target = match torpedo.seek {
            Seek::Ship(id) => {
                let ship = &self.ships[id.0];
                if ship.destroyed || !ship.is_present() {
                    torpedo.seek = Seek::Lost;
                    None
                } else {
                    Some((ship.pos, ship.vel, ship.acc))
                }
            }
            Seek::Decoy(id) => self
                .decoys
                .iter()
                .find(|d| d.id == id)
                .map(|d| (d.pos, d.vel, DVec3::ZERO)),
            Seek::Lost | Seek::Waiting => None,
        };
        torpedo.acc = DVec3::ZERO;
        if let Some((pos, vel, acc)) = target
            && torpedo.age > IGNITION
            && torpedo.delta_v > 0.0
        {
            let distance = pos.distance(torpedo.pos);
            // Rocks in the way are skirted before the terminal run.
            let mut command = match self.detour(torpedo.pos, pos, 60.0) {
                Some(way) => guide(
                    missile,
                    way - torpedo.pos,
                    vel * 0.2 - torpedo.vel * 0.9,
                    DVec3::ZERO,
                ),
                None => guide(missile, pos - torpedo.pos, vel - torpedo.vel, acc),
            };
            if (900.0..8000.0).contains(&distance) {
                // Weave to spoil the defenders' lead.
                let side = torpedo.nose.any_orthonormal_vector();
                let phase = torpedo.age * 3.4 + (torpedo.id % 7) as f64;
                let up = torpedo.nose.cross(side);
                command += (side * phase.cos() + up * phase.sin()) * missile.weave;
            }
            torpedo.acc = command.clamp_length_max(missile.acceleration);
            torpedo.delta_v -= torpedo.acc.length() * DT;
            if let Some(dir) = torpedo.acc.try_normalize() {
                torpedo.nose = rotate_toward(torpedo.nose, dir, 3.5 * DT);
            }
        }
        torpedo.vel += torpedo.acc * DT;
        torpedo.pos += torpedo.vel * DT;
    }

    /// What a mine does next: go for the closest enemy within reach, or keep waiting.
    fn trip(&self, mine: &Torpedo, reach: f64) -> Seek {
        self.ships
            .iter()
            .filter(|ship| ship.team != mine.team && ship.is_effective())
            .map(|ship| (ship.pos.distance(mine.pos), ship.id))
            .filter(|(distance, _)| *distance < reach && mine.age > IGNITION * 3.0)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(Seek::Waiting, |(_, id)| Seek::Ship(id))
    }

    /// Fuses the warhead on contact, or at the point of closest approach on a near miss.
    fn torpedo_arrives(&mut self, torpedo: &Torpedo) -> bool {
        if torpedo.age < IGNITION {
            return false;
        }
        if let Some((_, at)) = self.blocked_by(torpedo.prev_pos, torpedo.pos) {
            self.events.push(Event::Detonation {
                pos: torpedo.prev_pos.lerp(torpedo.pos, at),
                vel: DVec3::ZERO,
            });
            return true;
        }
        for index in 0..self.ships.len() {
            let ship = &self.ships[index];
            if ship.team == torpedo.team || !ship.is_present() {
                continue;
            }
            let from = torpedo.prev_pos - ship.prev_pos;
            let to = torpedo.pos - ship.pos;
            let (fraction, distance) = closest_approach(from, to);
            if distance > ship.spec.radius + torpedo.model.spec().fuse {
                continue;
            }
            let unrotate = ship.rot.inverse();
            let (origin, step) = (unrotate * from, unrotate * (to - from));
            let length = step.length();
            let Some(dir) = step.try_normalize() else {
                continue;
            };
            if let Some(at) = first_contact(ship, origin, dir)
                && at <= length
            {
                let pos = ship.pos + ship.rot * (origin + dir * at);
                self.warhead(index, torpedo, pos, true);
                return true;
            }
            if fraction < 1.0 {
                let pos = ship.pos + from.lerp(to, fraction);
                self.warhead(index, torpedo, pos, false);
                return true;
            }
        }
        if let Seek::Decoy(id) = torpedo.seek
            && let Some(decoy) = self.decoys.iter().find(|d| d.id == id)
            && closest_approach(torpedo.prev_pos - decoy.prev_pos, torpedo.pos - decoy.pos).1 < 30.0
        {
            self.events.push(Event::Detonation {
                pos: torpedo.pos,
                vel: torpedo.vel,
            });
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::super::spec::ShipClass;
    use super::*;
    use std::fmt::Write;

    fn duel(defender: ShipClass) -> (Battle, ShipId) {
        let mut battle = Battle::new(5);
        let id = battle.add_ship(defender, "Defesa".into(), 0, DVec3::ZERO, None);
        (battle, id)
    }

    fn incoming(battle: &mut Battle, target: ShipId, pos: DVec3, count: usize) {
        for index in 0..count {
            let pos = pos + DVec3::new(0.0, index as f64 * 60.0, index as f64 * 25.0);
            battle.torpedoes.push(Torpedo {
                id: index as u64,
                model: Missile::Minuano,
                owner: ShipId(1),
                team: 1,
                seek: Seek::Ship(target),
                pos,
                prev_pos: pos,
                vel: DVec3::ZERO,
                acc: DVec3::ZERO,
                nose: DVec3::NEG_X,
                age: 5.0,
                delta_v: Missile::Minuano.spec().delta_v,
                integrity: Missile::Minuano.spec().hardness,
            });
        }
    }

    fn arrivals(battle: &mut Battle) -> usize {
        for _ in 0..(60.0 / DT) as usize {
            battle.step();
        }
        battle
            .events
            .iter()
            .filter(|event| matches!(event, Event::Detonation { .. }))
            .count()
    }

    #[test]
    fn torpedo_reaches_a_ship_running_away() {
        let (mut battle, id) = duel(ShipClass::Artemis);
        battle.ships[id.0].controls.pdc_mode = PdcMode::Hold;
        battle.ships[id.0].controls.heading = DVec3::Y;
        battle.ships[id.0].controls.throttle = 1.0;
        incoming(&mut battle, id, DVec3::X * 9_000.0, 1);
        assert_eq!(arrivals(&mut battle), 1);
        let hit = battle
            .events
            .iter()
            .any(|e| matches!(e, Event::Impact { .. }));
        assert!(hit);
    }

    /// Whether one missile fired from `distance` at a drifting or fleeing ship gets there.
    fn gets_there(missile: Missile, distance: f64, flees: bool) -> bool {
        let (mut battle, id) = duel(ShipClass::Artemis);
        // Whoever fired has to exist to be credited with a kill.
        battle.add_ship(
            ShipClass::Artemis,
            "Ataque".into(),
            1,
            DVec3::Y * 9.0e5,
            None,
        );
        let ship = &mut battle.ships[id.0];
        ship.controls.pdc_mode = PdcMode::Hold;
        if flees {
            ship.face(DVec3::NEG_X);
            ship.controls.throttle = 1.0;
        }
        incoming(&mut battle, id, DVec3::X * distance, 1);
        let torpedo = &mut battle.torpedoes[0];
        torpedo.model = missile;
        torpedo.delta_v = missile.spec().delta_v;
        torpedo.age = 0.0;
        torpedo.vel = DVec3::NEG_X * EJECTION;
        arrivals(&mut battle) > 0
    }

    #[test]
    fn the_reach_on_screen_is_the_reach_in_battle() {
        for missile in Missile::ALL {
            let spec = missile.spec();
            if spec.splits.is_some() {
                continue;
            }
            let (most, sure) = (spec.reach(0.0, 0.0), {
                let run = super::super::spec::spec(ShipClass::Artemis).cruise_g * G;
                spec.reach(0.0, run)
            });
            assert!(gets_there(missile, most * 0.93, false), "{}", spec.name);
            assert!(!gets_there(missile, most * 1.12, false), "{}", spec.name);
            assert!(gets_there(missile, sure * 0.93, true), "{}", spec.name);
        }
    }

    #[test]
    fn a_carrier_opens_into_its_load() {
        let (mut battle, id) = duel(ShipClass::Gibraltar);
        incoming(&mut battle, id, DVec3::X * 9_000.0, 1);
        battle.torpedoes[0].model = Missile::Cascalho;
        let mut most = 0;
        for _ in 0..600 {
            battle.step();
            most = most.max(battle.torpedoes.len());
        }
        assert_eq!(most, 6);
    }

    #[test]
    fn point_defense_stops_one_torpedo_but_not_a_salvo() {
        let (mut battle, id) = duel(ShipClass::Gibraltar);
        incoming(&mut battle, id, DVec3::X * 9_000.0, 1);
        assert_eq!(arrivals(&mut battle), 0);
        let (mut battle, id) = duel(ShipClass::Gibraltar);
        incoming(&mut battle, id, DVec3::X * 9_000.0, 16);
        assert!(arrivals(&mut battle) > 0);
    }

    /// `cargo test --release leakage -- --ignored --nocapture`.
    #[test]
    #[ignore = "balance report, not a check"]
    #[expect(clippy::print_stdout, reason = "the report is the point")]
    fn leakage_report() {
        use crate::sim::spec::{Branch, RANKS};
        const SALVO: usize = 8;
        const TRIES: u64 = 8;
        let leaked = |class: ShipClass| {
            let total: usize = (0..TRIES)
                .map(|seed| {
                    let mut battle = Battle::new(seed);
                    let id = battle.add_ship(class, "Defesa".into(), 0, DVec3::ZERO, None);
                    // Whoever fired them has to exist to be credited with a kill.
                    battle.add_ship(class, "Ataque".into(), 1, DVec3::X * 9.0e5, None);
                    let from = battle.rng.direction() * 9_000.0;
                    incoming(&mut battle, id, from, SALVO);
                    arrivals(&mut battle)
                })
                .sum();
            total as f64 / TRIES as f64
        };
        println!("missiles that get through, out of {SALVO}, by rank");
        for branch in Branch::ALL {
            let mut row = format!("{:10}", branch.name());
            let of_rank = |rank: usize| -> Vec<ShipClass> {
                ShipClass::ALL
                    .into_iter()
                    .filter(|class| class.branch() == branch && class.rank() == rank)
                    .collect()
            };
            let cells: Vec<Option<f64>> = std::thread::scope(|scope| {
                let jobs: Vec<_> = (1..=RANKS)
                    .map(|rank| {
                        scope.spawn(move || {
                            let classes = of_rank(rank);
                            let total: f64 = classes.iter().map(|class| leaked(*class)).sum();
                            (!classes.is_empty()).then(|| total / classes.len() as f64)
                        })
                    })
                    .collect();
                jobs.into_iter()
                    .map(|job| job.join().expect("measured"))
                    .collect()
            });
            for cell in cells {
                let cell = cell.map_or("  -".into(), |cell| format!("{cell:.1}"));
                let _ = write!(row, "  {cell}");
            }
            println!("{row}");
        }
    }

    #[test]
    fn empty_cannons_do_not_fire() {
        let (mut battle, id) = duel(ShipClass::Gibraltar);
        for pdc in &mut battle.ships[id.0].pdcs {
            pdc.ammo = 0;
        }
        incoming(&mut battle, id, DVec3::X * 9000.0, 1);
        assert_eq!(arrivals(&mut battle), 1);
    }

    #[test]
    fn decoys_draw_off_some_torpedoes() {
        let (mut battle, id) = duel(ShipClass::Gibraltar);
        incoming(&mut battle, id, DVec3::X * 9000.0, 20);
        battle.ships[id.0].controls.drop_decoy = true;
        battle.step();
        let fooled = battle
            .torpedoes
            .iter()
            .filter(|t| matches!(t.seek, Seek::Decoy(_)))
            .count();
        assert!((3..17).contains(&fooled), "{fooled} of 20 fooled");
        assert_eq!(
            battle.ships[id.0].decoys,
            battle.ships[id.0].spec.decoys - 1
        );
    }

    #[test]
    fn holding_the_trigger_empties_every_loaded_tube() {
        let (mut battle, id) = duel(ShipClass::Gibraltar);
        let far = DVec3::X * 40_000.0;
        let enemy = battle.add_ship(ShipClass::Iapetus, "Alvo".into(), 1, far, None);
        let ship = &mut battle.ships[id.0];
        let full = ship.torpedoes.total();
        ship.controls.target = Some(enemy);
        ship.controls.fire_torpedo = true;
        for _ in 0..90 {
            battle.step();
        }
        assert_eq!(battle.torpedoes.len(), 2);
        assert_eq!(battle.ships[id.0].torpedoes.total(), full - 2);
    }

    #[test]
    fn slugs_leave_from_the_muzzle_of_a_moving_ship() {
        for class in ShipClass::ALL {
            let (mut battle, id) = duel(class);
            let ship = &mut battle.ships[id.0];
            ship.vel = DVec3::new(900.0, -400.0, 250.0);
            ship.controls.fire_rail = true;
            ship.controls.rail_aim = Some(DVec3::NEG_Z);
            battle.step();
            let ship = &battle.ships[id.0];
            let round = battle.rounds.first().expect("fired");
            // At both ends of the step the slug sits on the barrel, wherever the ship is.
            for (hull, slug) in [(ship.pos, round.pos), (ship.prev_pos, round.prev_pos)] {
                let gap = (0..ship.railguns.len())
                    .map(|gun| ship.spec.railguns[gun].muzzle(DVec3::NEG_Z))
                    .map(|muzzle| (slug - hull - ship.rot * muzzle).length())
                    .fold(f64::INFINITY, f64::min);
                assert!(gap < 0.2, "{class:?}: {gap} m off the muzzle");
            }
        }
    }

    #[test]
    fn railgun_respects_arc_ammo_and_reload() {
        let (mut battle, id) = duel(ShipClass::Artemis);
        let ship = &mut battle.ships[id.0];
        ship.controls.fire_rail = true;
        ship.controls.rail_aim = Some(DVec3::Z);
        for _ in 0..60 {
            battle.step();
        }
        assert!(battle.rounds.is_empty(), "fired outside the arc");
        let ship = &mut battle.ships[id.0];
        ship.controls.rail_aim = Some(DVec3::NEG_Z);
        ship.slugs.set_total(2);
        for _ in 0..(20.0 / DT) as usize {
            battle.step();
        }
        let shots = battle
            .events
            .iter()
            .filter(|e| matches!(e, Event::RailFired { .. }))
            .count();
        assert_eq!(shots, 2);
    }
}
