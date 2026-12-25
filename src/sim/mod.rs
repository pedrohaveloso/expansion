//! Engine-independent battle simulation: fixed step, deterministic for a given seed.

pub mod ai;
pub mod damage;
pub mod field;
pub mod math;
pub mod mission;
pub mod navigation;
pub mod ordnance;
pub mod replica;
pub mod scenario;
pub mod ship;
pub mod spec;

use ai::Pilot;
use bevy::math::DVec3;
use damage::{Impact, Penetrator, Weapon, strike};
use field::Rock;
use math::{Rng, closest_approach};
use mission::{Director, Fate, Objective, Tally};
use ordnance::{Decoy, Round, Seek, Torpedo};
use serde::{Deserialize, Serialize};
use ship::{Health, ModuleState, Ship};
use spec::{ModuleKind, Role, ShipClass, ShipSpec, spec};
use std::sync::Arc;

pub const DT: f64 = 1.0 / 60.0;
/// Seconds at the start of a battle with railguns and tubes locked, for everyone.
pub const WEAPONS_LOCK: f64 = 12.0;
/// Distance from every enemy at which a retreating ship gets away, metres.
pub const ESCAPE_RANGE: f64 = 22_000.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ShipId(pub usize);

/// What finished off a hull.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Loss {
    Reactor,
    Magazine,
    Collision,
}

impl Loss {
    /// Part of the ship that gave way first.
    pub fn part(self) -> ModuleKind {
        match self {
            Self::Reactor => ModuleKind::Reactor,
            Self::Magazine => ModuleKind::Magazine,
            Self::Collision => ModuleKind::Bridge,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Event {
    RailFired {
        ship: ShipId,
        gun: usize,
        /// `id` of the slug.
        round: u64,
    },
    TorpedoLaunched {
        ship: ShipId,
        target: ShipId,
    },
    TorpedoKilled {
        pos: DVec3,
        vel: DVec3,
    },
    Detonation {
        pos: DVec3,
        vel: DVec3,
    },
    DecoyDropped {
        ship: ShipId,
    },
    Impact {
        ship: ShipId,
        by: ShipId,
        impact: Box<Impact>,
    },
    ModuleDamaged {
        ship: ShipId,
        module: usize,
        state: ModuleState,
    },
    ModuleRepaired {
        ship: ShipId,
        module: usize,
        state: ModuleState,
    },
    CrewHurt {
        ship: ShipId,
        member: usize,
        role: Role,
        health: Health,
    },
    HelmRelieved {
        ship: ShipId,
    },
    FireStarted {
        ship: ShipId,
        module: usize,
    },
    CoreBreaching {
        ship: ShipId,
    },
    CoreEjected {
        ship: ShipId,
    },
    ShipDestroyed {
        ship: ShipId,
        cause: Loss,
    },
    /// Something struck a rock.
    RockHit {
        pos: DVec3,
        weapon: Weapon,
    },
    Collision {
        ship: ShipId,
        speed: f64,
    },
    /// A ship left the fight, one way or another.
    Defeated {
        ship: ShipId,
        fate: Fate,
        by: Option<(ShipId, Weapon)>,
    },
    Reinforcements {
        team: u8,
    },
    Wave {
        number: u32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Verdict {
    Ongoing,
    Won(u8),
    Draw,
}

#[derive(Debug, Clone)]
pub struct Battle {
    pub time: f64,
    /// Steps taken so far.
    pub ticks: u64,
    pub ships: Vec<Ship>,
    pub rounds: Vec<Round>,
    pub torpedoes: Vec<Torpedo>,
    pub decoys: Vec<Decoy>,
    pub rocks: Vec<Rock>,
    pub objective: Objective,
    pub director: Director,
    /// One per ship, same order.
    pub tallies: Vec<Tally>,
    /// Filled by `step`; the caller drains it.
    pub events: Vec<Event>,
    pilots: Vec<Option<Pilot>>,
    rng: Rng,
    next_torpedo: u64,
    next_round: u64,
    /// Our own ship, when another computer decides this battle.
    replica: Option<ShipId>,
    /// Shots of ours already on screen that the original has not confirmed yet.
    unconfirmed_shots: u32,
    /// Step up to which our own guns are ahead of what the original reports.
    guns_ahead: u64,
}

impl Battle {
    pub fn new(seed: u64) -> Self {
        Self {
            time: 0.0,
            ticks: 0,
            ships: Vec::new(),
            rounds: Vec::new(),
            torpedoes: Vec::new(),
            decoys: Vec::new(),
            rocks: Vec::new(),
            objective: Objective::default(),
            director: Director::default(),
            tallies: Vec::new(),
            events: Vec::new(),
            pilots: Vec::new(),
            rng: Rng::new(seed),
            next_torpedo: 0,
            next_round: 0,
            replica: None,
            unconfirmed_shots: 0,
            guns_ahead: 0,
        }
    }

    /// Every side in its own line, spread around the battlefield and facing its centre.
    /// The first entry of the first side ends up as ship 0.
    pub fn skirmish(seed: u64, sides: &[&[ShipClass]], distance: f64, skill: f64) -> Self {
        let mut battle = Self::new(seed);
        let count = sides.len().max(2) as f64;
        // Radius at which neighbouring sides start `distance` apart.
        let radius = distance / (2.0 * (std::f64::consts::PI / count).sin());
        let mut named = [0usize; 3];
        for (team, classes) in sides.iter().enumerate() {
            let angle = team as f64 / count * std::f64::consts::TAU;
            let outward = DVec3::new(angle.sin(), 0.0, angle.cos());
            let beam = outward.cross(DVec3::Y);
            for (index, &class) in classes.iter().enumerate() {
                let slot = index as f64 - (classes.len() - 1) as f64 / 2.0;
                let pos = outward * radius
                    + beam * (slot * 900.0 + battle.rng.range(-80.0, 80.0))
                    + DVec3::Y * (slot.abs() * 260.0 + battle.rng.range(-150.0, 150.0));
                let spec = spec(class);
                let names = spec.names();
                let used = &mut named[spec.faction as usize];
                let name = names[*used % names.len()].to_string();
                *used += 1;
                let pilot = Pilot::new(skill, battle.rng.next_u64());
                let id = battle.add_ship(class, name, team as u8, pos, Some(pilot));
                let ship = &mut battle.ships[id.0];
                ship.face(-outward);
                ship.vel = -outward * 120.0;
            }
        }
        battle.lock_weapons(WEAPONS_LOCK);
        battle
    }

    pub fn add_ship(
        &mut self,
        class: ShipClass,
        name: String,
        team: u8,
        pos: DVec3,
        pilot: Option<Pilot>,
    ) -> ShipId {
        self.enlist(spec(class), name, team, pos, pilot)
    }

    /// Like `add_ship`, for hulls that were modified after leaving the yard.
    pub fn enlist(
        &mut self,
        spec: ShipSpec,
        name: String,
        team: u8,
        pos: DVec3,
        pilot: Option<Pilot>,
    ) -> ShipId {
        let id = ShipId(self.ships.len());
        self.ships
            .push(Ship::new(id, Arc::new(spec), name, team, pos));
        self.pilots.push(pilot);
        self.tallies.push(Tally::default());
        id
    }

    /// Locks every railgun and tube for a while, so nobody dies before looking around.
    pub fn lock_weapons(&mut self, seconds: f64) {
        for ship in &mut self.ships {
            ship.safety = seconds;
        }
    }

    /// Hands a ship over to a human (`None`) or back to an automatic pilot.
    pub fn set_pilot(&mut self, ship: ShipId, pilot: Option<Pilot>) {
        self.pilots[ship.0] = pilot;
    }

    pub fn ship(&self, id: ShipId) -> &Ship {
        &self.ships[id.0]
    }

    pub fn step(&mut self) {
        self.time += DT;
        self.ticks += 1;
        for index in 0..self.ships.len() {
            if let Some(mut pilot) = self.pilots[index].take() {
                self.ships[index].controls = pilot.think(self, ShipId(index), DT);
                self.pilots[index] = Some(pilot);
            }
        }
        if self.replica.is_some() {
            self.step_replica();
            return;
        }
        for ship in &mut self.ships {
            let before = ship.destroyed;
            ship.step(DT, &mut self.rng, &mut self.events);
            if ship.destroyed && !before {
                ship.spin += self.rng.direction() * 0.25;
            }
        }
        self.step_retreats();
        self.step_collisions();
        self.step_decoys();
        self.step_torpedoes();
        self.step_rounds();
        // Last, so whatever is fired starts exactly at this step's muzzle position.
        for index in 0..self.ships.len() {
            if !self.ships[index].destroyed && !self.ships[index].withdrawn {
                self.step_weapons(index);
            }
        }
        self.settle_accounts();
        self.step_director();
    }

    /// A ship that is retreating and has opened enough distance is out of the battle.
    fn step_retreats(&mut self) {
        for index in 0..self.ships.len() {
            let ship = &self.ships[index];
            if ship.controls.retreat
                && ship.is_effective()
                && self.pursuit(ShipId(index)) > ESCAPE_RANGE
            {
                self.ships[index].withdrawn = true;
            }
        }
    }

    /// Every ship of a side that can still fly leaves at once.
    pub fn concede(&mut self, team: u8) {
        for ship in self.ships.iter_mut().filter(|ship| ship.team == team) {
            let drive = ship.main_power() * ship.output(ModuleKind::Drive);
            if ship.is_effective() && drive > 0.0 {
                ship.withdrawn = true;
            }
        }
        self.settle_accounts();
    }

    /// Distance to the closest enemy that can still give chase.
    pub fn pursuit(&self, id: ShipId) -> f64 {
        let ship = self.ship(id);
        self.ships
            .iter()
            .filter(|other| other.team != ship.team && other.is_effective())
            .map(|other| other.pos.distance(ship.pos))
            .fold(f64::INFINITY, f64::min)
    }

    fn step_weapons(&mut self, index: usize) {
        self.aim_pdcs(index);
        self.fire_railguns(index);
        self.launch_torpedoes(index);
        self.drop_decoys(index);
    }

    fn step_decoys(&mut self) {
        for decoy in &mut self.decoys {
            decoy.age += DT;
            decoy.prev_pos = decoy.pos;
            decoy.pos += decoy.vel * DT;
        }
        // Expired decoys stay addressable until every torpedo chasing them has let go.
        for torpedo in &mut self.torpedoes {
            if let Seek::Decoy(id) = torpedo.seek
                && !self.decoys.iter().any(|d| d.id == id && d.is_hot())
            {
                torpedo.seek = Seek::Lost;
            }
        }
        self.decoys.retain(Decoy::is_hot);
    }

    fn step_rounds(&mut self) {
        let mut rounds = std::mem::take(&mut self.rounds);
        rounds.retain_mut(|round| {
            round.prev_pos = round.pos;
            round.pos += round.vel * DT;
            round.age += DT;
            round.life -= DT;
            round.life > 0.0 && !self.round_hits(round)
        });
        // Nothing fires during this loop, but keep any round added meanwhile.
        rounds.append(&mut self.rounds);
        self.rounds = rounds;
    }

    /// Resolves collisions of one round during the current step.
    fn round_hits(&mut self, round: &Round) -> bool {
        if let Some((_, at)) = self.blocked_by(round.prev_pos, round.pos) {
            self.events.push(Event::RockHit {
                pos: round.prev_pos.lerp(round.pos, at),
                weapon: round.weapon,
            });
            return true;
        }
        let copy = self.replica.is_some();
        for torpedo in &mut self.torpedoes {
            if copy || torpedo.team == round.team || torpedo.hits_left == 0 {
                continue;
            }
            let from = round.prev_pos - torpedo.prev_pos;
            let to = round.pos - torpedo.pos;
            let reach = (to - from).length() + 5.0;
            if from.length_squared() > reach * reach {
                continue;
            }
            if closest_approach(from, to).1 < ordnance::TORPEDO_RADIUS {
                torpedo.hits_left = match round.weapon {
                    Weapon::Slug => 0,
                    Weapon::Pdc | Weapon::Torpedo | Weapon::Fragment => torpedo.hits_left - 1,
                };
                if torpedo.hits_left == 0
                    && let Some(tally) = self.tallies.get_mut(round.owner.0)
                {
                    tally.torpedoes_stopped += 1;
                }
                return true;
            }
        }
        for index in 0..self.ships.len() {
            let ship = &self.ships[index];
            if ship.team == round.team || ship.withdrawn {
                continue;
            }
            let from = round.prev_pos - ship.prev_pos;
            let to = round.pos - ship.pos;
            if closest_approach(from, to).1 > ship.spec.radius {
                continue;
            }
            let unrotate = ship.rot.inverse();
            let (origin, step) = (unrotate * from, unrotate * (to - from));
            let length = step.length();
            let Some(dir) = step.try_normalize() else {
                continue;
            };
            if first_contact(ship, origin, dir).is_none_or(|at| at > length) {
                continue;
            }
            if copy {
                // It struck, and the original will tell what it did.
                return true;
            }
            // Closing speed, not muzzle speed, is what the armour feels.
            let energy = (length / DT / round.weapon.nominal_speed()).powi(2);
            let shot = round.weapon.penetrator(origin, dir, energy.clamp(0.3, 2.0));
            let was_whole = !self.ships[index].destroyed;
            if let Some(impact) = strike(
                &mut self.ships[index],
                &shot,
                &mut self.rng,
                &mut self.events,
            ) {
                self.ships[index].last_hit = Some((round.owner, round.weapon));
                if round.weapon == Weapon::Slug
                    && let Some(tally) = self.tallies.get_mut(round.owner.0)
                {
                    tally.slugs_hit += 1;
                }
                self.events.push(Event::Impact {
                    ship: ShipId(index),
                    by: round.owner,
                    impact: Box::new(impact),
                });
                if was_whole && self.ships[index].destroyed {
                    let tumble = self.rng.direction() * 0.3;
                    self.ships[index].spin += tumble;
                }
                return true;
            }
        }
        false
    }

    /// Warhead going off at `pos` against one ship: a jet plus a cloud of fragments.
    fn warhead(&mut self, target: usize, pos: DVec3, vel: DVec3, by: ShipId, contact: bool) {
        self.events.push(Event::Detonation { pos, vel });
        let ship = &self.ships[target];
        let unrotate = ship.rot.inverse();
        let mut origin = unrotate * (pos - ship.pos);
        let approach = unrotate * (vel - ship.vel);
        let hulls: Vec<_> = ship.spec.hull.iter().map(|volume| volume.shape).collect();
        let mut result: Option<Impact> = None;
        if contact && let Some(dir) = approach.try_normalize() {
            // Back off so the jet starts outside the armour it is about to cut.
            origin -= dir * 40.0;
            let jet = Weapon::Torpedo.penetrator(origin, dir, 1.0);
            result = strike(
                &mut self.ships[target],
                &jet,
                &mut self.rng,
                &mut self.events,
            );
        }
        let fragments = if contact { 26 } else { 16 };
        for _ in 0..fragments {
            let shape = hulls[self.rng.index(hulls.len())];
            let spread = DVec3::new(
                self.rng.range(-1.3, 1.3),
                self.rng.range(-1.3, 1.3),
                self.rng.range(-1.3, 1.3),
            );
            let aim = shape.center + shape.half * spread;
            let Some(dir) = (aim - origin).try_normalize() else {
                continue;
            };
            let shard = Weapon::Fragment.penetrator(origin, dir, 1.0);
            let hit = strike(
                &mut self.ships[target],
                &shard,
                &mut self.rng,
                &mut self.events,
            );
            let Some(hit) = hit else { continue };
            if let Some(total) = &mut result {
                total.absorb(hit);
            } else {
                result = Some(Impact {
                    weapon: Weapon::Torpedo,
                    ..hit
                });
            }
        }
        if let Some(impact) = result {
            self.ships[target].last_hit = Some((by, Weapon::Torpedo));
            if let Some(tally) = self.tallies.get_mut(by.0) {
                tally.torpedoes_hit += 1;
            }
            self.events.push(Event::Impact {
                ship: ShipId(target),
                by,
                impact: Box::new(impact),
            });
        }
    }
}

/// Ray distance to the first solid part of a ship, in ship space.
pub fn first_contact(ship: &Ship, origin: DVec3, dir: DVec3) -> Option<f64> {
    let hull = ship.spec.hull.iter().map(|volume| volume.shape);
    let modules = ship
        .spec
        .modules
        .iter()
        .zip(&ship.modules)
        .filter(|(spec, module)| {
            spec.kind.is_external()
                && module.integrity > 0.0
                && (spec.kind != ModuleKind::Radiator || ship.radiators >= 0.5)
        })
        .map(|(spec, _)| spec.shape);
    let mut nearest: Option<f64> = None;
    for shape in hull.chain(modules) {
        if let Some(span) = shape.intersect(origin, dir) {
            nearest = Some(nearest.map_or(span.enter, |at| at.min(span.enter)));
        }
    }
    nearest
}

impl Weapon {
    /// m/s relative to the launcher.
    pub fn nominal_speed(self) -> f64 {
        match self {
            Self::Pdc => ordnance::PDC_SPEED,
            Self::Slug => ordnance::SLUG_SPEED,
            Self::Torpedo | Self::Fragment => 1500.0,
        }
    }

    pub fn penetrator(self, origin: DVec3, dir: DVec3, energy: f64) -> Penetrator {
        let (penetration, damage, radius) = match self {
            Self::Pdc => (62.0, 1.3, 0.1),
            Self::Slug => (950.0, 27.0, 0.7),
            Self::Torpedo => (520.0, 34.0, 1.3),
            Self::Fragment => (70.0, 3.6, 0.15),
        };
        Penetrator {
            weapon: self,
            origin,
            dir,
            penetration: penetration * energy,
            damage: damage * energy.sqrt(),
            radius,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(battle: &mut Battle, seconds: f64) -> Verdict {
        for _ in 0..(seconds / DT) as usize {
            battle.step();
            if battle.verdict() != Verdict::Ongoing {
                break;
            }
        }
        battle.verdict()
    }

    #[test]
    fn same_seed_same_battle() {
        let play = || {
            let sides: [&[ShipClass]; 2] = [&[ShipClass::Gibraltar], &[ShipClass::Prometheus]];
            let mut battle = Battle::skirmish(9, &sides, 24_000.0, 0.7);
            run(&mut battle, 60.0);
            (
                battle.ships[0].pos,
                battle.ships[1].pos,
                battle.events.len(),
            )
        };
        assert_eq!(play(), play());
    }

    #[test]
    fn slugs_do_not_tunnel_through_ships() {
        let mut battle = Battle::new(1);
        let class = ShipClass::Gibraltar;
        let target = battle.add_ship(class, "Alvo".into(), 1, DVec3::ZERO, None);
        battle.rounds.push(Round {
            id: 0,
            weapon: Weapon::Slug,
            owner: ShipId(7),
            team: 0,
            pos: DVec3::new(1010.0, 0.0, 9.0),
            prev_pos: DVec3::ZERO,
            vel: DVec3::NEG_X * ordnance::SLUG_SPEED,
            age: 0.0,
            life: 5.0,
        });
        for _ in 0..30 {
            battle.step();
        }
        let hit = battle
            .events
            .iter()
            .any(|e| matches!(e, Event::Impact { ship, .. } if *ship == target));
        assert!(hit && battle.rounds.is_empty());
    }

    #[test]
    fn verdict_follows_the_last_effective_ship() {
        let sides: [&[ShipClass]; 2] = [&[ShipClass::Gibraltar], &[ShipClass::Artemis]];
        let mut battle = Battle::skirmish(1, &sides, 20_000.0, 0.5);
        assert_eq!(battle.verdict(), Verdict::Ongoing);
        battle.ships[1].destroyed = true;
        assert_eq!(battle.verdict(), Verdict::Won(0));
        battle.ships[0].destroyed = true;
        assert_eq!(battle.verdict(), Verdict::Draw);
    }

    #[test]
    fn nobody_fires_a_heavy_weapon_while_the_lock_holds() {
        let sides: [&[ShipClass]; 2] = [&[ShipClass::Danu; 3], &[ShipClass::Bosporus; 3]];
        let mut battle = Battle::skirmish(2, &sides, 7_000.0, 0.95);
        let fired = |battle: &Battle| {
            battle
                .events
                .iter()
                .any(|e| matches!(e, Event::RailFired { .. } | Event::TorpedoLaunched { .. }))
        };
        for _ in 0..((WEAPONS_LOCK - 0.1) / DT) as usize {
            battle.step();
        }
        assert!(!fired(&battle));
        for _ in 0..(15.0 / DT) as usize {
            battle.step();
        }
        assert!(fired(&battle));
    }

    #[test]
    fn three_sides_fight_until_one_is_left() {
        let sides: [&[ShipClass]; 3] = [
            &[ShipClass::Gibraltar],
            &[ShipClass::Artemis],
            &[ShipClass::Prometheus],
        ];
        let mut battle = Battle::skirmish(4, &sides, 20_000.0, 0.5);
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let gap = battle.ships[a].pos.distance(battle.ships[b].pos);
            assert!(
                (gap - 20_000.0).abs() < 600.0,
                "{a} and {b} start {gap} m apart"
            );
        }
        battle.ships[0].destroyed = true;
        assert_eq!(battle.verdict(), Verdict::Ongoing);
        battle.ships[2].destroyed = true;
        assert_eq!(battle.verdict(), Verdict::Won(1));
    }

    #[test]
    fn captains_do_not_open_every_battle_alike() {
        let opening = |seed| {
            let sides: [&[ShipClass]; 2] = [&[ShipClass::Gibraltar], &[ShipClass::Gibraltar]];
            let mut battle = Battle::skirmish(seed, &sides, 24_000.0, 0.7);
            for _ in 0..1500 {
                battle.step();
            }
            battle.ships[0].forward()
        };
        let first = opening(1);
        assert!((2..8).any(|seed| opening(seed).angle_between(first) > 0.2));
    }

    /// Prints a balance table: `cargo test --release balance -- --ignored --nocapture`.
    #[test]
    #[ignore = "balance report, not a check"]
    #[expect(clippy::print_stdout, reason = "the report is the point")]
    fn balance_report() {
        let mut pairs = Vec::new();
        for (index, left) in ShipClass::ALL.into_iter().enumerate() {
            for right in ShipClass::ALL.into_iter().skip(index + 1) {
                if left.tier() == right.tier() {
                    pairs.push((left, right));
                }
            }
        }
        std::thread::scope(|scope| {
            for (left, right) in pairs {
                scope.spawn(move || println!("{}", duel_report(left, right)));
            }
        });
    }

    fn duel_report(left: ShipClass, right: ShipClass) -> String {
        const BATTLES: u64 = 12;
        let (mut wins, mut losses, mut draws, mut time) = (0, 0, 0, 0.0);
        let (mut torpedo, mut slug, mut pdc, mut blown) = (0, 0, 0, 0);
        for seed in 0..BATTLES {
            let mut battle = Battle::skirmish(seed, &[&[left], &[right]], 24_000.0, 0.7);
            match run(&mut battle, 420.0) {
                Verdict::Won(0) => wins += 1,
                Verdict::Won(_) => losses += 1,
                Verdict::Draw | Verdict::Ongoing => draws += 1,
            }
            time += battle.time / BATTLES as f64;
            for event in &battle.events {
                match event {
                    Event::ShipDestroyed { .. } => blown += 1,
                    Event::Impact { impact, .. } => match impact.weapon {
                        Weapon::Torpedo | Weapon::Fragment => torpedo += 1,
                        Weapon::Slug => slug += 1,
                        Weapon::Pdc => pdc += 1,
                    },
                    _ => {}
                }
            }
        }
        format!(
            "{left:?} x {right:?}: {wins}-{losses}-{draws} {time:.0}s \
             torp {torpedo} slug {slug} pdc {pdc} blown {blown}"
        )
    }
}
