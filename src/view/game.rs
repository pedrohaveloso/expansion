//! Bridges the simulation and the renderer: owns the battle, steps it, and exposes poses.

use super::textures::Planet;
use crate::sim::ai::Pilot;
use crate::sim::ship::Ship;
use crate::sim::spec::{Faction, ShipClass};
use crate::sim::{Battle, DT, Event, ShipId, Verdict};
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Screen {
    /// Startup systems are still building assets.
    #[default]
    Loading,
    Menu,
    Battle,
}

/// Choices made in the menu.
#[derive(Resource, Debug, Clone)]
pub struct Setup {
    pub faction: Faction,
    pub heavy: bool,
    pub enemy: Faction,
    pub allies: usize,
    pub enemies: usize,
    pub skill: f64,
    pub planet: Planet,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            faction: Faction::Meridian,
            heavy: false,
            enemy: Faction::Rings,
            allies: 0,
            enemies: 1,
            skill: 0.2,
            planet: Planet::Saturn,
        }
    }
}

impl Setup {
    pub fn class(&self) -> ShipClass {
        ShipClass::of(self.faction)[usize::from(self.heavy)]
    }

    pub fn battle(&self, seed: u64) -> Battle {
        // Everyone fields the same mix: the player's weight first, then alternating.
        let line = |faction: Faction, count: usize| -> Vec<ShipClass> {
            let [light, heavy] = ShipClass::of(faction);
            (0..count)
                .map(|slot| {
                    if self.heavy ^ (slot % 2 == 1) {
                        heavy
                    } else {
                        light
                    }
                })
                .collect()
        };
        let friends = line(self.faction, self.allies + 1);
        let enemies = line(self.enemy, self.enemies);
        Battle::skirmish(seed, [&friends, &enemies], 26_000.0, self.skill)
    }
}

#[derive(Resource)]
pub struct Game {
    pub battle: Battle,
    pub player: ShipId,
    pub target: Option<ShipId>,
    pub paused: bool,
    /// No human at the helm.
    pub demo: bool,
    /// Fraction of a step elapsed since the last one.
    alpha: f64,
    debt: f64,
    /// Events of the current frame.
    pub events: Vec<Event>,
    pub verdict: Option<Verdict>,
    /// Render-space origin, in simulation coordinates.
    pub origin: DVec3,
}

impl Game {
    pub fn new(setup: &Setup, seed: u64, demo: bool) -> Self {
        let mut battle = setup.battle(seed);
        let player = ShipId(0);
        if !demo {
            battle.set_pilot(player, None);
        }
        let origin = battle.ship(player).pos;
        Self {
            battle,
            player,
            target: None,
            paused: false,
            demo,
            alpha: 0.0,
            debt: 0.0,
            events: Vec::new(),
            verdict: None,
            origin,
        }
    }

    pub fn me(&self) -> &Ship {
        self.battle.ship(self.player)
    }

    /// Interpolates between the last two simulation steps.
    pub fn blend(&self, previous: DVec3, current: DVec3) -> DVec3 {
        previous.lerp(current, self.alpha)
    }

    pub fn position(&self, ship: &Ship) -> DVec3 {
        self.blend(ship.prev_pos, ship.pos)
    }

    pub fn rotation(&self, ship: &Ship) -> DQuat {
        ship.prev_rot.slerp(ship.rot, self.alpha)
    }

    /// Simulation position to render space.
    pub fn place(&self, position: DVec3) -> Vec3 {
        (position - self.origin).as_vec3()
    }

    pub fn ship_transform(&self, ship: &Ship) -> Transform {
        Transform::from_translation(self.place(self.position(ship)))
            .with_rotation(self.rotation(ship).as_quat())
    }

    /// Hands the helm to the computer or back.
    pub fn toggle_autopilot(&mut self) {
        self.demo = !self.demo;
        let pilot = self.demo.then(|| Pilot::new(0.8));
        self.battle.set_pilot(self.player, pilot);
    }
}

pub fn step_battle(time: Res<Time>, mut game: ResMut<Game>) {
    let game = &mut *game;
    game.events.clear();
    if game.paused {
        return;
    }
    // Drop time instead of spiralling when a frame takes too long.
    game.debt = (game.debt + time.delta_secs_f64()).min(DT * 6.0);
    while game.debt >= DT {
        game.battle.step();
        game.debt -= DT;
    }
    game.alpha = game.debt / DT;
    game.events.append(&mut game.battle.events);
    let me = game.battle.ship(game.player);
    game.origin = me.prev_pos.lerp(me.pos, game.alpha);
    if game.verdict.is_none() {
        match game.battle.verdict() {
            Verdict::Ongoing => {}
            verdict @ (Verdict::Won(_) | Verdict::Draw) => game.verdict = Some(verdict),
        }
    }
    let lost = game
        .target
        .is_none_or(|target| !game.battle.ship(target).is_effective());
    if lost {
        game.target = nearest_enemy(game);
    }
}

fn nearest_enemy(game: &Game) -> Option<ShipId> {
    let me = game.me();
    game.battle
        .ships
        .iter()
        .filter(|ship| ship.team != me.team && ship.is_effective())
        .min_by(|a, b| {
            let distance = |ship: &Ship| ship.pos.distance_squared(me.pos);
            distance(a).total_cmp(&distance(b))
        })
        .map(|ship| ship.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setup_fields_the_requested_ships() {
        let setup = Setup {
            allies: 2,
            enemies: 3,
            heavy: true,
            ..default()
        };
        let battle = setup.battle(1);
        assert_eq!(battle.ships.iter().filter(|s| s.team == 0).count(), 3);
        assert_eq!(battle.ships.iter().filter(|s| s.team == 1).count(), 3);
        assert_eq!(battle.ships[0].spec.class, ShipClass::Solstice);
    }
}
