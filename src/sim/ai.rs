//! Automatic captain: holds a preferred range, burns, dodges, and shares the player's limits.

use super::damage::Weapon;
use super::math::Rng;
use super::ordnance::rail_solution;
use super::ship::{Controls, Core, PdcMode, Ship};
use super::spec::ModuleKind;
use super::{Battle, ShipId};
use bevy::math::DVec3;

#[derive(Debug, Clone)]
pub struct Pilot {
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
        self.target = pick_target(battle, me, self.target);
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
        let preferred = (me.spec.length * 52.0).clamp(2_600.0, 9_000.0);
        let approach = ((distance - preferred) * 0.055).clamp(-220.0, 520.0);
        let tangent = (self.side - sight * self.side.dot(sight)).normalize_or(DVec3::Y);
        let wanted = sight * approach + tangent * 140.0;
        let correction = wanted - (me.vel - enemy.vel);
        let error = correction.length();
        // Ships with a fixed gun must stop burning and face the enemy when it is loaded.
        let loaded = me.railguns.first().is_some_and(|gun| gun.cooldown < 1.6);
        let fixed = !me.spec.has_turrets() && me.output(ModuleKind::Railgun) > 0.0;
        let gun_run = fixed && loaded && me.slugs > 0 && distance < 26_000.0 && error < 420.0;
        self.burning = !gun_run && error > if self.burning { 35.0 } else { 130.0 };

        let aim = me.spec.railguns.first().and_then(|mount| {
            let muzzle = me.to_world(mount.position);
            rail_solution(me, muzzle, enemy)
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
            controls.rail_aim = Some((dir + self.aim_error).normalize());
            // Green crews hold fire until the shot is easy.
            controls.fire_rail = flight < 0.9 + 1.5 * self.skill && me.heat < 0.9;
        }
        let in_reach = distance < 45_000.0 && enemy.is_effective();
        if self.salvo_wait <= 0.0 && in_reach && me.torpedoes > 0 {
            self.salvo_left = rng.range(4.0, 9.0);
            self.salvo_wait = rng.range(28.0, 50.0) - 10.0 * self.skill;
        }
        controls.fire_torpedo = self.salvo_left > 0.0;
        controls.drop_decoy = danger < 3.0 + 3.0 * self.skill && threats.len() > 1;
        let exposed = danger < 6.0 || distance < 4000.0;
        controls.radiators_out = !exposed || me.heat > 0.75;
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
