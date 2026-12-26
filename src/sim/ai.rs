//! Automatic captain: holds a preferred range, burns, dodges, and shares the player's limits.

use super::arms::Envelope;
use super::damage::Weapon;
use super::math::Rng;
use super::navigation;
use super::ordnance::{missile_reach, rail_solution};
use super::ship::{Controls, Core, PdcMode, Ship};
use super::spec::{Branch, ModuleKind};
use super::{Battle, ShipId};
use bevy::math::DVec3;
use serde::{Deserialize, Serialize};

/// Standing instruction from the squadron leader.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum Order {
    /// Pick targets and distance freely.
    #[default]
    Free,
    Focus(ShipId),
    /// Stay close to a ship and engage whatever threatens it.
    Cover(ShipId),
    /// Leave the fight.
    Withdraw,
    /// Fly along a direction and leave when possible; for cargo ships.
    Transit(DVec3),
}

#[derive(Debug, Clone)]
pub struct Pilot {
    pub order: Order,
    /// Never gives up, whatever the damage; for ships defending their home.
    pub stands_ground: bool,
    /// System this captain likes to shoot at.
    favourite: Option<ModuleKind>,
    /// 0 is a conscript, 1 is a veteran.
    skill: f64,
    rng: Rng,
    target: Option<ShipId>,
    burning: bool,
    jink: DVec3,
    jink_left: f64,
    side: DVec3,
    salvo_wait: f64,
    salvo_left: f64,
    aim_error: DVec3,
    aim_left: f64,
}

impl Pilot {
    /// Captains with the same seed make the same choices.
    pub fn new(skill: f64, seed: u64) -> Self {
        Self {
            skill,
            rng: Rng::new(seed),
            order: Order::Free,
            stands_ground: false,
            favourite: preferred_part(skill, seed),
            target: None,
            burning: false,
            jink: DVec3::ZERO,
            jink_left: 0.0,
            side: DVec3::ZERO,
            salvo_wait: 0.0,
            salvo_left: 0.0,
            aim_error: DVec3::ZERO,
            aim_left: 0.0,
        }
    }

    pub fn is_civilian(&self) -> bool {
        matches!(self.order, Order::Transit(_))
    }

    pub fn think(&mut self, battle: &Battle, id: ShipId, dt: f64) -> Controls {
        let me = battle.ship(id);
        // Taken out while deciding, so the rest of the captain can be borrowed too.
        let mut rng = std::mem::replace(&mut self.rng, Rng::new(0));
        let controls = self.decide(battle, me, dt, &mut rng);
        self.rng = rng;
        controls
    }

    fn decide(&mut self, battle: &Battle, me: &Ship, dt: f64, rng: &mut Rng) -> Controls {
        let mut controls = Controls {
            pdc_mode: PdcMode::Free,
            heading: me.controls.heading,
            up: me.controls.up,
            ..Controls::default()
        };
        self.update_timers(me, dt, rng);
        if let Core::Breaching(left) = me.core {
            controls.eject_core = left < 9.0 - 5.0 * self.skill;
        }
        match self.order {
            Order::Withdraw => return self.flee(battle, me, controls),
            Order::Transit(way) => {
                controls.pdc_mode = PdcMode::Defend;
                controls.heading = steer_clear(battle, me, way);
                controls.throttle = if me.forward().dot(controls.heading) > 0.9 {
                    1.0
                } else {
                    0.0
                };
                controls.retreat = true;
                let danger = battle
                    .inbound(me.id)
                    .first()
                    .map_or(f64::INFINITY, |(_, t)| *t);
                controls.drop_decoy = danger < 5.0;
                return controls;
            }
            Order::Free | Order::Focus(_) | Order::Cover(_) => {}
        }
        if me.is_broken() && !self.stands_ground && me.output(ModuleKind::Drive) > 0.0 {
            return self.flee(battle, me, controls);
        }
        self.target = match self.order {
            Order::Focus(target) if battle.ship(target).is_effective() => Some(target),
            Order::Cover(ward) => nearest_threat(battle, battle.ship(ward)),
            Order::Free | Order::Focus(_) | Order::Withdraw | Order::Transit(_) => {
                pick_target(battle, me, self.target)
            }
        };
        let Some(target) = self.target else {
            return controls;
        };
        controls.target = Some(target);
        let enemy = battle.ship(target);

        let offset = enemy.pos - me.pos;
        let distance = offset.length();
        let sight = offset.normalize_or(DVec3::NEG_Z);
        let threats = battle.inbound(me.id);
        let danger = threats.first().map_or(f64::INFINITY, |(_, time)| *time);

        // Velocity we would like to have relative to the enemy.
        // Long hulls shoot from further out; small ones have to get close.
        let habit = match me.spec.class.branch() {
            // Buckshot opens like a fan: worth nothing from afar.
            _ if me.spec.arms.rail.spec().pellets > 1 => 0.5,
            Branch::Assault => 0.8,
            Branch::Escort => 0.85,
            Branch::Line => 1.0,
            Branch::Gunnery => 1.15,
            Branch::Missiles => 1.1,
        };
        let preferred = (me.spec.length * 52.0).clamp(2_600.0, 9_000.0) * habit;
        let approach = ((distance - preferred) * 0.055).clamp(-220.0, 520.0);
        let tangent = (self.side - sight * self.side.dot(sight)).normalize_or(DVec3::Y);
        let mut wanted = sight * approach + tangent * 140.0;
        let mut frame = enemy.vel;
        if let Order::Cover(ward) = self.order {
            let ward = battle.ship(ward);
            let gap = ward.pos - me.pos;
            if gap.length() > 2200.0 {
                // Closing up comes before position against the enemy.
                wanted = gap * 0.09;
                wanted = wanted.clamp_length_max(420.0);
                frame = ward.vel;
            }
        }
        // Without a line of fire, go around whatever is in the way.
        if let Some(way) = battle.detour(me.pos, enemy.pos, me.spec.radius + 160.0) {
            wanted = (way - me.pos).normalize_or(sight) * 260.0;
            frame = DVec3::ZERO;
        }
        let correction = wanted - (me.vel - frame);
        let error = correction.length();
        // Ships with a fixed gun must stop burning and face the enemy when it is loaded.
        let loaded = me.railguns.first().is_some_and(|gun| gun.cooldown < 1.6);
        let fixed = !me.spec.has_turrets() && me.output(ModuleKind::Railgun) > 0.0;
        let gun_run = fixed && loaded && me.slugs > 0 && distance < 26_000.0 && error < 420.0;
        self.burning = !gun_run && error > if self.burning { 35.0 } else { 130.0 };

        let aim = me.spec.railguns.first().and_then(|mount| {
            let muzzle = me.to_world(mount.position);
            rail_solution(me, muzzle, enemy, self.favourite)
        });
        if self.burning {
            controls.heading = correction / error;
            let aligned = me.forward().dot(controls.heading) > 0.96;
            controls.throttle = if aligned {
                (error / 90.0).clamp(0.3, 1.0)
            } else {
                0.0
            };
            if aligned && me.strain < 0.55 && error > 300.0 {
                controls.throttle = 2.0;
            }
        } else if let Some((dir, _)) = aim {
            controls.heading = dir;
            controls.throttle = if gun_run && approach > 0.0 { 0.35 } else { 0.0 };
        }
        // A torpedo about to arrive outranks everything: burn across its path.
        if danger < 5.0 && me.strain < 0.8 {
            controls.heading = tangent;
            controls.throttle = if me.forward().dot(tangent) > 0.8 {
                2.0
            } else {
                0.0
            };
        }
        controls.strafe = if slug_incoming(battle, me) {
            self.jink.signum()
        } else {
            self.jink * (0.3 + 0.7 * self.skill)
        };

        if let Some((dir, flight)) = aim {
            // The first shots of a battle are ranging shots.
            let settling = 1.0 + ((40.0 - battle.time) / 12.0).clamp(0.0, 2.0);
            controls.rail_aim = Some((dir + self.aim_error * settling).normalize());
            if let Some(up) = navigation::bank(me, controls.heading, dir) {
                controls.up = up;
            }
            // Green crews hold fire until the shot is easy.
            controls.aim_part = self.favourite;
            // A cartridge of pellets is wasted from afar.
            let patience = if me.spec.arms.rail.spec().pellets > 1 {
                0.45
            } else {
                0.9 + 1.5 * self.skill
            };
            controls.fire_rail =
                flight < patience && me.heat < 0.9 && battle.clear_line(me.pos, enemy.pos);
        }
        // Veterans wait until running away would not save the target.
        let reach = missile_reach(me, enemy);
        let in_reach = enemy.is_effective()
            && match reach.envelope {
                Envelope::Sure => true,
                Envelope::Marginal => rng.chance((1.0 - self.skill) * 0.01),
                Envelope::Beyond => false,
            };
        if self.salvo_wait <= 0.0 && in_reach && me.torpedoes > 0 {
            self.salvo_left = rng.range(4.0, 9.0);
            // Missile ships live by saturating the defence, and carry enough to insist.
            let haste = match me.spec.class.branch() {
                Branch::Missiles => 0.3,
                _ => 1.0,
            };
            self.salvo_wait = (rng.range(28.0, 50.0) - 10.0 * self.skill) * haste;
        }
        controls.fire_torpedo = self.salvo_left > 0.0;
        controls.drop_decoy = danger < 3.0 + 3.0 * self.skill && threats.len() > 1;
        // Terrain beats everything: nothing else matters after hitting a rock.
        let clear = steer_clear(battle, me, controls.heading);
        if clear != controls.heading {
            controls.heading = clear;
            controls.throttle = if me.forward().dot(clear) > 0.8 {
                1.0
            } else {
                0.0
            };
        }
        let exposed = danger < 6.0 || distance < 4000.0;
        controls.radiators_out = !exposed || me.heat > 0.75;
        controls
    }

    /// Runs from the closest enemy, still shooting down whatever follows.
    fn flee(&mut self, battle: &Battle, me: &Ship, mut controls: Controls) -> Controls {
        let Some(hunter) = nearest_threat(battle, me) else {
            controls.retreat = true;
            return controls;
        };
        let away = (me.pos - battle.ship(hunter).pos).normalize_or(DVec3::Y);
        controls.target = Some(hunter);
        controls.retreat = true;
        controls.heading = steer_clear(battle, me, away);
        let aligned = me.forward().dot(controls.heading) > 0.9;
        controls.throttle = match (aligned, me.strain < 0.6) {
            (true, true) => 2.0,
            (true, false) => 1.0,
            (false, _) => 0.0,
        };
        controls.strafe = self.jink;
        let danger = battle
            .inbound(me.id)
            .first()
            .map_or(f64::INFINITY, |(_, t)| *t);
        controls.drop_decoy = danger < 5.0;
        controls.fire_torpedo = me.torpedoes > 0
            && self.salvo_wait <= 0.0
            && missile_reach(me, battle.ship(hunter)).envelope != Envelope::Beyond;
        if self.salvo_wait <= -3.0 {
            self.salvo_wait = 20.0;
        }
        controls
    }

    fn update_timers(&mut self, me: &Ship, dt: f64, rng: &mut Rng) {
        self.salvo_wait -= dt;
        self.salvo_left -= dt;
        self.jink_left -= dt;
        self.aim_left -= dt;
        if self.side == DVec3::ZERO {
            self.side = rng.direction();
            self.salvo_wait = rng.range(4.0, 14.0);
        }
        if self.jink_left <= 0.0 {
            self.jink = rng.direction();
            self.jink_left = rng.range(0.5, 1.8);
            if rng.chance(0.03) {
                self.side = rng.direction();
            }
        }
        if self.aim_left <= 0.0 {
            let sigma = 0.0002 + (1.0 - self.skill) * 0.0016 + 0.0008 * me.strain;
            self.aim_error = rng.direction() * (sigma * rng.normal().abs());
            self.aim_left = 0.7;
        }
    }
}

/// Better crews go for what ends a fight; green ones shoot at the middle of the silhouette.
fn preferred_part(skill: f64, seed: u64) -> Option<ModuleKind> {
    if skill < 0.45 {
        return None;
    }
    [
        None,
        Some(ModuleKind::Drive),
        Some(ModuleKind::Railgun),
        Some(ModuleKind::Reactor),
    ][(seed % 4) as usize]
}

fn nearest_threat(battle: &Battle, me: &Ship) -> Option<ShipId> {
    battle
        .ships
        .iter()
        .filter(|ship| ship.team != me.team && ship.is_effective())
        .min_by(|a, b| {
            let range = |ship: &Ship| ship.pos.distance_squared(me.pos);
            range(a).total_cmp(&range(b))
        })
        .map(|ship| ship.id)
}

/// The heading asked for, or one that slides past a rock or ship on a collision course.
fn steer_clear(battle: &Battle, me: &Ship, heading: DVec3) -> DVec3 {
    let margin = me.spec.radius + 140.0;
    let ahead = me.pos + me.vel * 9.0;
    if let Some(way) = battle.detour(me.pos, ahead, margin) {
        // Push sideways; the speed already carries the ship forward.
        let sideways = way - me.pos;
        let along = me.vel.normalize_or(heading);
        return (sideways - along * sideways.dot(along)).normalize_or(heading);
    }
    for other in &battle.ships {
        if other.id == me.id || other.withdrawn {
            continue;
        }
        let offset = me.pos - other.pos;
        let drift = me.vel - other.vel;
        let time = -offset.dot(drift) / drift.length_squared().max(1.0);
        if !(0.0..5.0).contains(&time) {
            continue;
        }
        let miss = offset + drift * time;
        if miss.length() < me.spec.radius + other.spec.radius + 40.0 {
            return miss.normalize_or(DVec3::Y);
        }
    }
    heading
}

fn pick_target(battle: &Battle, me: &Ship, current: Option<ShipId>) -> Option<ShipId> {
    let mut best: Option<(f64, ShipId)> = None;
    for enemy in &battle.ships {
        if enemy.team == me.team || !enemy.is_effective() {
            continue;
        }
        let mut cost = enemy.pos.distance(me.pos);
        if current == Some(enemy.id) {
            cost *= 0.6;
        }
        // Spread the squadron's fire a little.
        let shared = battle
            .ships
            .iter()
            .filter(|ship| ship.team == me.team && ship.id != me.id)
            .filter(|ship| ship.controls.target == Some(enemy.id))
            .count();
        cost *= 1.0 + 0.2 * shared as f64;
        // Cargo is what raiders came for.
        if enemy.spec.is_civilian() {
            cost *= 0.55;
        }
        if enemy.controls.retreat && !enemy.spec.is_civilian() {
            cost *= 1.8;
        }
        if enemy.output(ModuleKind::Drive) <= 0.0 {
            cost *= 1.4;
        }
        if best.is_none_or(|(other, _)| cost < other) {
            best = Some((cost, enemy.id));
        }
    }
    best.map(|(_, id)| id)
}

/// Whether any railgun slug will pass close to the hull within the next moments.
fn slug_incoming(battle: &Battle, me: &Ship) -> bool {
    battle.rounds.iter().any(|round| {
        if round.weapon != Weapon::Slug || round.team == me.team {
            return false;
        }
        let offset = me.pos - round.pos;
        let closing = round.vel - me.vel;
        let time = offset.dot(closing) / closing.length_squared().max(1.0);
        (0.0..2.5).contains(&time) && (offset - closing * time).length() < me.spec.radius * 1.5
    })
}
