//! Bridges the simulation and the renderer: owns the battle, steps it, and exposes poses.

use super::textures::Planet;
use crate::sim::ai::Pilot;
use crate::sim::ship::Ship;
use crate::sim::spec::{Faction, ShipClass, spec};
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

/// Ships one faction brings, besides the player's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fleet {
    /// Factions with the same side fight together.
    pub side: u8,
    /// How many of each class, in `ShipClass::of` order.
    pub counts: [u8; 4],
}

/// Choices made in the menu.
#[derive(Resource, Debug, Clone)]
pub struct Setup {
    pub player: ShipClass,
    /// In `Faction::ALL` order.
    pub fleets: [Fleet; 3],
    pub skill: f64,
    pub planet: Planet,
    /// Metres between sides at the start.
    pub distance: f64,
}

/// Limit that keeps the reference machine at 60 frames per second.
pub const MAX_SHIPS: usize = 16;

impl Default for Setup {
    fn default() -> Self {
        let mut setup = Self {
            player: ShipClass::Equinox,
            fleets: [Fleet {
                side: 0,
                counts: [0; 4],
            }; 3],
            skill: 0.2,
            planet: Planet::Saturn,
            distance: 16_000.0,
        };
        setup.apply_duel();
        setup
    }
}

impl Setup {
    pub fn faction(&self) -> Faction {
        spec(self.player).faction
    }

    pub fn total(&self) -> usize {
        let others: u32 = self
            .fleets
            .iter()
            .flat_map(|fleet| fleet.counts)
            .map(u32::from)
            .sum();
        others as usize + 1
    }

    /// One enemy of a similar size.
    pub fn apply_duel(&mut self) {
        self.clear();
        self.fleets[(self.faction() as usize + 1) % 3].counts[1] = 1;
    }

    /// Two factions, four ships each.
    pub fn apply_fleet_battle(&mut self) {
        self.clear();
        let mine = self.faction() as usize;
        self.fleets[mine].counts = [1, 1, 1, 0];
        self.fleets[(mine + 1) % 3].counts = [2, 1, 1, 0];
    }

    /// All three factions against each other.
    pub fn apply_three_way(&mut self) {
        self.clear();
        let mine = self.faction() as usize;
        for (index, fleet) in self.fleets.iter_mut().enumerate() {
            fleet.counts = if index == mine {
                [1, 1, 0, 0]
            } else {
                [2, 1, 0, 0]
            };
        }
    }

    fn clear(&mut self) {
        for (index, fleet) in self.fleets.iter_mut().enumerate() {
            *fleet = Fleet {
                side: index as u8,
                counts: [0; 4],
            };
        }
    }

    /// Ships of each side that has any, the player's side and ship first.
    fn sides(&self) -> Vec<Vec<ShipClass>> {
        let mut sides: [Vec<ShipClass>; 3] = Default::default();
        let mine = usize::from(self.fleets[self.faction() as usize].side);
        sides[mine].push(self.player);
        for (faction, fleet) in Faction::ALL.into_iter().zip(&self.fleets) {
            for (class, count) in ShipClass::of(faction).into_iter().zip(fleet.counts) {
                sides[usize::from(fleet.side)].extend((0..count).map(|_| class));
            }
        }
        sides.rotate_left(mine);
        sides.into_iter().filter(|side| !side.is_empty()).collect()
    }

    /// Why this battle cannot start, if it cannot.
    pub fn problem(&self) -> Option<String> {
        if self.sides().len() < 2 {
            return Some("Escolha ao menos uma nave em um lado adversário".into());
        }
        (self.total() > MAX_SHIPS).then(|| format!("O limite é de {MAX_SHIPS} naves"))
    }

    pub fn battle(&self, seed: u64) -> Battle {
        let sides = self.sides();
        let sides: Vec<&[ShipClass]> = sides.iter().map(Vec::as_slice).collect();
        Battle::skirmish(seed, &sides, self.distance, self.skill)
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

    /// Where something that is at `position` in the latest step appears on screen now.
    /// Frames fall between steps, and at orbital speeds a step is worth several metres.
    pub fn on_screen(&self, position: DVec3, velocity: DVec3) -> DVec3 {
        position - velocity * ((1.0 - self.alpha) * DT)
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
        let pilot = self
            .demo
            .then(|| Pilot::new(0.8, self.battle.time.to_bits()));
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
    fn player_leads_the_first_side() {
        let mut setup = Setup {
            player: ShipClass::Monsoon,
            ..default()
        };
        setup.apply_three_way();
        let battle = setup.battle(1);
        assert_eq!(battle.ships[0].spec.class, ShipClass::Monsoon);
        assert_eq!(battle.ships.len(), setup.total());
        for side in 0..3 {
            let count = battle.ships.iter().filter(|s| s.team == side).count();
            assert_eq!(count, 3, "side {side}");
        }
    }

    #[test]
    fn factions_can_share_a_side() {
        let mut setup = Setup::default();
        setup.apply_three_way();
        setup.fleets[1].side = 0;
        let battle = setup.battle(1);
        assert_eq!(battle.ships.iter().filter(|s| s.team == 0).count(), 6);
        assert!(battle.ships.iter().all(|s| s.team < 2));
    }

    #[test]
    fn battles_without_an_opponent_or_too_large_are_refused() {
        let mut setup = Setup::default();
        assert!(setup.problem().is_none());
        setup.fleets = [Fleet {
            side: 0,
            counts: [1; 4],
        }; 3];
        assert!(setup.problem().is_some());
        setup.fleets[1].side = 1;
        assert!(setup.problem().is_none());
        setup.fleets[1].counts = [9; 4];
        assert!(setup.problem().is_some());
    }
}
