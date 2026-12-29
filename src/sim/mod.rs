//! Engine-independent battle simulation: fixed step, deterministic for a given seed.

pub mod ai;
pub mod arms;
pub mod crew;
pub mod damage;
pub mod field;
pub mod fit;
pub mod fuel;
pub mod hangar;
pub mod math;
pub mod mission;
pub mod navigation;
pub mod ordnance;
mod packing;
pub mod passages;
mod repair;
pub mod replica;
pub mod scenario;
pub mod sense;
mod share;
pub mod ship;
pub mod signature;
pub mod spec;
pub mod special;
pub mod stores;
pub mod train;
pub mod trial;
mod yards;

use ai::Pilot;
use arms::{Arsenal, Belt, Missile};
use bevy::math::DVec3;
use crew::{Health, Toll};
use damage::{Impact, Penetrator, Weapon, strike};
use field::{Place, Rock};
use math::{Rng, closest_approach};
use mission::{Director, Fate, Objective, Tally};
use ordnance::{Decoy, Round, Seek, Torpedo};
use sense::{SIDES, Track};
use serde::{Deserialize, Serialize};
use share::among_cores;
use ship::{Controls, ModuleState, Ship};
use spec::{ModuleKind, ShipClass, ShipSpec, spec};
use special::Beam;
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
    /// A tanker full of propellant.
    Cargo,
}

impl Loss {
    /// Part of the ship that gave way first.
    pub fn part(self) -> ModuleKind {
        match self {
            Self::Reactor => ModuleKind::Reactor,
            Self::Magazine => ModuleKind::Magazine,
            Self::Collision => ModuleKind::Bridge,
            Self::Cargo => ModuleKind::Tank,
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
        #[serde(with = "packing::short")]
        vel: DVec3,
    },
    Detonation {
        pos: DVec3,
        #[serde(with = "packing::short")]
        vel: DVec3,
    },
    DecoyDropped {
        ship: ShipId,
    },
    /// A directed warhead went off far from its target.
    Lance {
        pos: DVec3,
        #[serde(with = "packing::short")]
        vel: DVec3,
        #[serde(with = "packing::short")]
        dir: DVec3,
    },
    InterceptorLaunched {
        ship: ShipId,
    },
    SpecialFired {
        ship: ShipId,
        gun: usize,
    },
    CraftLaunched {
        ship: ShipId,
        craft: ShipId,
    },
    CraftLanded {
        ship: ShipId,
        craft: ShipId,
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
        squad: usize,
        toll: Toll,
    },
    OfficerHurt {
        ship: ShipId,
        officer: usize,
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
    /// Lasers lit during the last step.
    pub beams: Vec<Beam>,
    pub rocks: Vec<Rock>,
    pub place: Place,
    pub objective: Objective,
    pub director: Director,
    /// One per ship, same order.
    pub tallies: Vec<Tally>,
    /// Filled by `step`; the caller drains it.
    pub events: Vec<Event>,
    pilots: Vec<Option<Pilot>>,
    /// Controls on their way to a ship; see `script`.
    script: Option<(ShipId, Controls)>,
    /// What each side makes of each ship, in the same order as the ships.
    tracks: Vec<[Track; SIDES]>,
    /// Nobody hides from anybody.
    bare: bool,
    /// Missile an operation puts aboard the flagship, whatever else she loads.
    pub(crate) gift: Option<Missile>,
    /// Missiles that interceptors are after: number, place, velocity and acceleration.
    prey: Vec<(u64, DVec3, DVec3, DVec3)>,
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

/// Something a round can hit, as it is during one step.
struct Obstacle {
    /// Place along the axis the lane is sorted by.
    along: f64,
    from: DVec3,
    /// How far it gets from there, its own size included.
    reach: f64,
    /// Place in the original list.
    index: usize,
}

/// Things that rounds can hit, in the order they lie along one axis. Thousands of rounds are in
/// the air in a large battle, and almost everything is far from almost all of them.
struct Lane {
    line: Vec<Obstacle>,
    axis: usize,
    /// The largest reach of all.
    margin: f64,
}

impl Lane {
    fn new(things: impl Iterator<Item = (DVec3, DVec3, f64)>) -> Self {
        let mut line = Vec::new();
        let (mut margin, mut low, mut high) = (0.0f64, DVec3::INFINITY, DVec3::NEG_INFINITY);
        for (index, (from, to, radius)) in things.enumerate() {
            let reach = from.distance(to) + radius;
            margin = margin.max(reach);
            (low, high) = (low.min(from), high.max(from));
            line.push(Obstacle {
                along: 0.0,
                from,
                reach,
                index,
            });
        }
        // The more spread out they are, the fewer lie beside any one round.
        let axis = (high - low).max_position();
        for thing in &mut line {
            thing.along = thing.from[axis];
        }
        line.sort_by(|a, b| a.along.total_cmp(&b.along));
        Self { line, axis, margin }
    }

    /// Whatever a path could touch, in no particular order.
    fn passing(&self, from: DVec3, to: DVec3) -> impl Iterator<Item = usize> {
        let path = from.distance(to);
        let (along, reach) = (from[self.axis], path + self.margin);
        let first = self
            .line
            .partition_point(|thing| thing.along < along - reach);
        self.line[first..]
            .iter()
            .take_while(move |thing| thing.along <= along + reach)
            .filter(move |thing| {
                let reach = path + thing.reach;
                from.distance_squared(thing.from) <= reach * reach
            })
            .map(|thing| thing.index)
    }

    /// The same, written over `near` in the original order.
    fn beside(&self, from: DVec3, to: DVec3, near: &mut Vec<usize>) {
        near.clear();
        near.extend(self.passing(from, to));
        near.sort_unstable();
    }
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
            beams: Vec::new(),
            rocks: Vec::new(),
            place: Place::default(),
            objective: Objective::default(),
            director: Director::default(),
            tallies: Vec::new(),
            events: Vec::new(),
            pilots: Vec::new(),
            script: None,
            tracks: Vec::new(),
            bare: false,
            gift: None,
            prey: Vec::new(),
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
                // A large fleet comes in ranks, one behind and above the other.
                let files = if classes.len() > 12 { 8 } else { classes.len() };
                let (rank, file) = (index / files, index % files);
                let abreast = files.min(classes.len() - rank * files);
                let slot = file as f64 - (abreast - 1) as f64 / 2.0;
                let pos = outward * (radius + rank as f64 * 800.0)
                    + DVec3::Y * (rank as f64 * 420.0)
                    + beam * (slot * 900.0 + battle.rng.range(-80.0, 80.0))
                    + DVec3::Y * (slot.abs() * 260.0 + battle.rng.range(-150.0, 150.0));
                let spec = spec(class);
                let names = spec.names();
                let used = &mut named[spec.faction as usize];
                let name = names[*used % names.len()];
                let name = match *used / names.len() {
                    0 => name.to_string(),
                    again => format!("{name} {}", again + 1),
                };
                *used += 1;
                let pilot = Pilot::new(skill, battle.rng.next_u64());
                let id = battle.add_ship(class, name, team as u8, pos, Some(pilot));
                let ship = &mut battle.ships[id.0];
                ship.face(-outward);
                ship.vel = -outward * 120.0;
            }
        }
        battle.man_hangars();
        battle.lock_weapons(WEAPONS_LOCK);
        battle.lay_bare_for(skill);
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
        self.enlist(spec(class).clone(), name, team, pos, pilot)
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
        self.beams.clear();
        // Every captain decides on the same moment, without knowing what the others will do.
        let mut pilots = std::mem::take(&mut self.pilots);
        let orders = among_cores(&mut pilots, 8, |index, pilot| {
            let pilot = pilot.as_mut()?;
            Some(pilot.think(self, ShipId(index), DT))
        });
        self.pilots = pilots;
        for (ship, orders) in self.ships.iter_mut().zip(orders) {
            if let Some(orders) = orders {
                ship.controls = orders;
            }
        }
        if let Some((ship, controls)) = self.script.take() {
            self.ships[ship.0].controls = controls;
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
        self.step_hangars();
        self.step_retreats();
        self.step_collisions();
        self.step_decoys();
        self.step_sight();
        self.step_torpedoes();
        self.step_rounds();
        // Last, so whatever is fired starts exactly at this step's muzzle position.
        let marks = self.pdc_marks();
        for (index, marks) in marks.iter().enumerate() {
            if !self.ships[index].destroyed && self.ships[index].is_present() {
                self.step_weapons(index, marks);
            }
        }
        self.settle_accounts();
        self.step_tenders();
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

    /// Controls a ship takes in the next step, at the moment the captains decide.
    pub fn script(&mut self, ship: ShipId, controls: Controls) {
        self.script = Some((ship, controls));
    }

    pub fn has_pilot(&self, ship: ShipId) -> bool {
        self.pilots[ship.0].is_some()
    }

    /// Every ship of a side that can still fly leaves at once.
    pub fn concede(&mut self, team: u8) {
        for ship in self.ships.iter_mut().filter(|ship| ship.team == team) {
            let drive = ship.main_power() * ship.thrust();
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
            .filter(|other| other.is_foe_of(ship.team) && other.holds_field())
            .map(|other| other.pos.distance(ship.pos))
            .fold(f64::INFINITY, f64::min)
    }

    /// Weapons of a ship. A copy may hear of a shot before the ship that fired it.
    fn arms_of(&self, owner: ShipId) -> Arsenal {
        let ship = self.ships.get(owner.0).or_else(|| self.ships.first());
        ship.map_or(spec(ShipClass::Gibraltar).arms, |ship| ship.spec.arms)
    }

    fn belt_of(&self, owner: ShipId) -> Belt {
        self.ships.get(owner.0).map_or(Belt::Mixed, Ship::belt)
    }

    fn step_weapons(&mut self, index: usize, marks: &[Option<DVec3>]) {
        self.aim_pdcs(index, marks);
        self.fire_railguns(index);
        self.step_special(index);
        self.launch_torpedoes(index);
        self.launch_interceptors(index);
        self.drop_decoys(index);
        self.drop_phantom(index);
    }

    fn step_decoys(&mut self) {
        for decoy in &mut self.decoys {
            decoy.age += DT;
            decoy.prev_pos = decoy.pos;
            decoy.vel += decoy.thrust() * DT;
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
        for round in rounds.iter_mut().filter(|round| round.seek.is_some()) {
            self.guide(round);
        }
        let ships = self.ships.iter();
        let ships = Lane::new(ships.map(|ship| (ship.prev_pos, ship.pos, ship.spec.radius)));
        let missiles = self.torpedoes.iter();
        let missiles = Lane::new(missiles.map(|torpedo| (torpedo.prev_pos, torpedo.pos, 12.0)));
        let rocks = self.rocks.iter();
        let rocks = Lane::new(rocks.map(|rock| (rock.center, rock.center, rock.radius)));
        let lanes = [&ships, &missiles];
        // Nearly all of them touch nothing, which can be told without changing anything.
        let alone = among_cores(&mut rounds, 700, |_, round| {
            round.prev_pos = round.pos;
            round.pos += round.vel * DT;
            round.age += DT;
            round.life -= DT;
            round.life > 0.0 && self.is_alone(round, &rocks, lanes)
        });
        let mut near = Vec::new();
        let mut alone = alone.into_iter();
        rounds.retain_mut(|round| {
            alone.next() == Some(true)
                || round.life > 0.0 && !self.round_hits(round, lanes, &mut near)
        });
        // Nothing fires during this loop, but keep any round added meanwhile.
        rounds.append(&mut self.rounds);
        self.rounds = rounds;
    }

    /// Whether a round surely meets nothing during the current step.
    fn is_alone(&self, round: &Round, rocks: &Lane, [ships, missiles]: [&Lane; 2]) -> bool {
        // Shells burst beside things, by rules of their own.
        if round.weapon == Weapon::Shell {
            return false;
        }
        let (start, end) = (round.prev_pos, round.pos);
        let struck = |index: usize| self.rocks[index].crossing(start, end).is_some();
        if rocks.passing(start, end).any(struck) {
            return false;
        }
        let near_missile = |index: usize| {
            let torpedo = &self.torpedoes[index];
            let from = start - torpedo.prev_pos;
            let reach = (end - torpedo.pos - from).length() + 12.0;
            torpedo.team != round.team && from.length_squared() <= reach * reach
        };
        if missiles.passing(start, end).any(near_missile) {
            return false;
        }
        let near_ship = |index: usize| {
            let ship = &self.ships[index];
            let (from, to) = (start - ship.prev_pos, end - ship.pos);
            ship.team != round.team && closest_approach(from, to).1 <= ship.spec.radius
        };
        !ships.passing(start, end).any(near_ship)
    }

    /// Resolves collisions of one round during the current step.
    fn round_hits(
        &mut self,
        round: &Round,
        [ships, missiles]: [&Lane; 2],
        near: &mut Vec<usize>,
    ) -> bool {
        if let Some((_, at)) = self.blocked_by(round.prev_pos, round.pos) {
            self.events.push(Event::RockHit {
                pos: round.prev_pos.lerp(round.pos, at),
                weapon: round.weapon,
            });
            return true;
        }
        let copy = self.replica.is_some();
        let arms = self.arms_of(round.owner);
        let cannon = arms.cannon.spec();
        let belt = self.belt_of(round.owner);
        let special = arms.special.map(arms::Special::spec);
        let reach_out = ordnance::TORPEDO_RADIUS
            + match round.weapon {
                Weapon::Pdc => (cannon.burst + belt.spec().burst).max(-0.6),
                Weapon::Shell => special.map_or(0.0, |weapon| weapon.fuse),
                _ => 0.0,
            };
        let leader = self.leader(round.owner);
        missiles.beside(round.prev_pos, round.pos, near);
        for &index in near.iter() {
            let torpedo = &mut self.torpedoes[index];
            if copy || torpedo.team == round.team || torpedo.integrity <= 0.0 {
                continue;
            }
            let from = round.prev_pos - torpedo.prev_pos;
            let to = round.pos - torpedo.pos;
            let reach = (to - from).length() + 12.0;
            if from.length_squared() > reach * reach {
                continue;
            }
            if closest_approach(from, to).1 < reach_out {
                torpedo.integrity -= match round.weapon {
                    Weapon::Slug | Weapon::Rocket | Weapon::Coil => f64::INFINITY,
                    Weapon::Shell => 7.0,
                    Weapon::Pdc | Weapon::Torpedo | Weapon::Fragment | Weapon::Laser => {
                        cannon.stopping_power()
                    }
                };
                if torpedo.integrity <= 0.0
                    && let Some(tally) = self.tallies.get_mut(leader.0)
                {
                    tally.torpedoes_stopped += 1;
                }
                return true;
            }
        }
        if let (Weapon::Shell, Some(weapon)) = (round.weapon, special)
            && self.shell_bursts(round, weapon)
        {
            return true;
        }
        ships.beside(round.prev_pos, round.pos, near);
        for &index in near.iter() {
            let ship = &self.ships[index];
            if ship.team == round.team || !ship.is_solid() {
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
            let (nominal, mut shot) = match (round.weapon, special) {
                (Weapon::Slug, _) => {
                    let rail = arms.rail.spec();
                    (rail.speed, rail.penetrator(round.slug, origin, dir))
                }
                (Weapon::Shell | Weapon::Rocket | Weapon::Coil, Some(weapon)) => {
                    (weapon.speed, weapon.penetrator(origin, dir))
                }
                _ => (cannon.speed, cannon.penetrator(belt, origin, dir)),
            };
            if round.weapon == Weapon::Rocket {
                let fragments = special.map_or(0, |weapon| weapon.fragments);
                let pos = ship.pos + ship.rot * (origin - dir * 2.0);
                shot.origin = origin - dir * 40.0;
                self.burst(
                    index,
                    round.owner,
                    pos,
                    round.vel,
                    Some(shot),
                    fragments,
                    Weapon::Rocket,
                );
                return true;
            }
            let energy = (length / DT / nominal).powi(2).clamp(0.3, 2.0);
            shot.penetration *= energy;
            shot.damage *= energy.sqrt();
            let was_whole = !self.ships[index].destroyed;
            if let Some(impact) = strike(
                &mut self.ships[index],
                &shot,
                &mut self.rng,
                &mut self.events,
            ) {
                self.blame(index, round.owner, round.weapon, &impact);
                if round.weapon == Weapon::Slug
                    && let Some(tally) = self.tallies.get_mut(leader.0)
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

    /// Keeps who hurt a ship last. What strikes a wreck changes nothing about how it was lost.
    fn blame(&mut self, target: usize, by: ShipId, weapon: Weapon, impact: &Impact) {
        let ship = &mut self.ships[target];
        if !ship.destroyed || impact.fatal.is_some() {
            ship.last_hit = Some((by, weapon));
        }
    }

    /// Warhead going off at `pos` against one ship: a jet plus a cloud of fragments.
    fn warhead(&mut self, target: usize, torpedo: &Torpedo, pos: DVec3, contact: bool) {
        let (vel, missile) = (torpedo.vel, torpedo.model.spec());
        let ship = &self.ships[target];
        let unrotate = ship.rot.inverse();
        let approach = (unrotate * (vel - ship.vel)).try_normalize();
        // Back off so the jet starts outside the armour it is about to cut.
        let jet = approach
            .filter(|_| contact)
            .map(|dir| missile.jet(unrotate * (pos - ship.pos) - dir * 40.0, dir));
        let fragments = if contact {
            missile.fragments
        } else {
            missile.fragments * 5 / 8
        };
        self.burst(
            target,
            torpedo.owner,
            pos,
            vel,
            jet,
            fragments,
            Weapon::Torpedo,
        );
    }

    /// Something exploding beside or against a ship: what is thrown forward, if anything, and
    /// splinters in every direction the hull lies in.
    fn burst(
        &mut self,
        target: usize,
        by: ShipId,
        pos: DVec3,
        vel: DVec3,
        jet: Option<Penetrator>,
        fragments: usize,
        weapon: Weapon,
    ) {
        self.events.push(Event::Detonation { pos, vel });
        let ship = &self.ships[target];
        let origin = jet.map_or_else(|| ship.to_local(pos), |jet| jet.origin);
        let hulls: Vec<_> = ship.spec.hull.iter().map(|volume| volume.shape).collect();
        let mut result: Option<Impact> = None;
        if let Some(jet) = jet {
            result = strike(
                &mut self.ships[target],
                &jet,
                &mut self.rng,
                &mut self.events,
            );
        }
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
            let shard = Penetrator::fragment(origin, dir);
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
                result = Some(Impact { weapon, ..hit });
            }
        }
        if let Some(impact) = result {
            self.blame(target, by, weapon, &impact);
            let leader = self.leader(by);
            if weapon == Weapon::Torpedo
                && let Some(tally) = self.tallies.get_mut(leader.0)
            {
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

#[cfg(test)]
mod tests {
    use super::ship::PdcMode;
    use super::spec::Faction;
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
    fn shots_fly_through_the_place_where_a_ship_blew_up() {
        for lost in [false, true] {
            let mut battle = Battle::new(3);
            let shooter = battle.add_ship(ShipClass::Barents, "Nós".into(), 0, DVec3::ZERO, None);
            let at = DVec3::NEG_Z * 3_000.0;
            let prey = battle.add_ship(ShipClass::Panthalassa, "Eles".into(), 1, at, None);
            battle.ships[prey.0].destroyed = lost;
            let vel = DVec3::NEG_Z * 12_000.0;
            battle.rounds.push(Round {
                id: 1,
                weapon: Weapon::Slug,
                slug: crate::sim::arms::Slug::Dart,
                owner: shooter,
                team: 0,
                pos: DVec3::NEG_Z * 400.0,
                prev_pos: DVec3::NEG_Z * 400.0 - vel * DT,
                vel,
                age: 0.0,
                life: 6.0,
                seek: None,
                steer: 0.0,
            });
            let mut hits = 0;
            for _ in 0..40 {
                battle.step();
                let events = battle.events.drain(..);
                hits += events.filter(|e| matches!(e, Event::Impact { .. })).count();
            }
            assert_eq!(hits > 0, !lost, "{hits} hits, lost: {lost}");
        }
    }

    /// Barents with everything of one kind in ruins, told to do all it can.
    fn without(kind: Option<ModuleKind>) -> Battle {
        let mut battle = Battle::new(5);
        let me = battle.add_ship(ShipClass::Barents, "Nós".into(), 0, DVec3::ZERO, None);
        let at = DVec3::NEG_Z * 1_500.0;
        let foe = battle.add_ship(ShipClass::Atlantic, "Eles".into(), 1, at, None);
        battle.ships[foe.0].controls.pdc_mode = PdcMode::Hold;
        let ship = &mut battle.ships[me.0];
        for module in &mut ship.modules {
            if Some(module.kind) == kind {
                module.integrity = 0.0;
            }
        }
        ship.controls.target = Some(foe);
        ship.controls.heading = DVec3::NEG_Z;
        ship.controls.throttle = 1.0;
        ship.controls.vented = false;
        (ship.controls.fire_rail, ship.controls.rail_aim) = (true, Some(DVec3::NEG_Z));
        (ship.controls.fire_torpedo, ship.controls.fire_special) = (true, true);
        // Nobody aboard to put it back together.
        ship.workshop = 0.0;
        for _ in 0..(6.0 / DT) as usize {
            battle.step();
        }
        battle
    }

    #[test]
    fn a_lane_never_misses_what_a_round_could_touch() {
        let mut rng = Rng::new(9);
        for _ in 0..200 {
            let point = |rng: &mut Rng, size: f64| rng.direction() * size * rng.unit();
            let things: Vec<(DVec3, DVec3, f64)> = (0..40)
                .map(|_| {
                    let from = point(&mut rng, 3_000.0);
                    (from, from + point(&mut rng, 60.0), 120.0 * rng.unit())
                })
                .collect();
            let lane = Lane::new(things.iter().copied());
            let from = point(&mut rng, 3_000.0);
            let to = from + point(&mut rng, 400.0);
            let mut near = Vec::new();
            lane.beside(from, to, &mut near);
            assert!(near.is_sorted());
            for (index, (start, end, radius)) in things.iter().enumerate() {
                let gap = math::closest_approach(from - start, to - end).1;
                assert!(
                    gap > *radius || near.contains(&index),
                    "missed one at {gap:.0} m"
                );
            }
        }
    }

    /// How long a step of a large battle takes: a frame has 16.7 ms for everything.
    #[test]
    #[ignore = "prints a report"]
    #[expect(clippy::print_stdout, reason = "the report is the point")]
    fn fleet_report() {
        for side in [8, 16, 32] {
            for rank in [3, 7] {
                let fleet = |faction: Faction| -> Vec<ShipClass> {
                    let tree = ShipClass::tree(faction);
                    (0..side)
                        .map(|index| tree[index % 5][rank - index / 5 % 2])
                        .collect()
                };
                let sides = [fleet(Faction::Earth), fleet(Faction::Venus)];
                let sides: Vec<&[ShipClass]> = sides.iter().map(Vec::as_slice).collect();
                let mut battle = Battle::skirmish(3, &sides, 8_000.0, 0.5);
                battle.scatter_rocks(14, 11_800.0);
                let mut steps: Vec<f64> = Vec::new();
                let (mut rounds, mut missiles) = (0, 0);
                for _ in 0..(75.0 / DT) as usize {
                    let start = std::time::Instant::now();
                    battle.step();
                    steps.push(start.elapsed().as_secs_f64() * 1e3);
                    battle.events.clear();
                    rounds = rounds.max(battle.rounds.len());
                    missiles = missiles.max(battle.torpedoes.len());
                }
                steps.sort_by(f64::total_cmp);
                let at = |share: f64| steps[(steps.len() as f64 * share) as usize];
                println!(
                    "{side} x {side} rank {}: median {:.2} ms, worst 1% {:.2} ms, \
                     {rounds} rounds and {missiles} missiles at once",
                    rank + 1,
                    at(0.5),
                    at(0.99)
                );
            }
        }
    }

    #[test]
    fn whatever_is_destroyed_stops_working() {
        let did = |kind: Option<ModuleKind>| {
            let battle = without(kind);
            let me = &battle.ships[0];
            let mine = |event: &Event| match event {
                Event::RailFired { ship, .. } => (1, *ship),
                Event::TorpedoLaunched { ship, .. } => (2, *ship),
                Event::SpecialFired { ship, .. } => (3, *ship),
                _ => (0, ShipId(9)),
            };
            let fired = |what: i32| {
                battle
                    .events
                    .iter()
                    .any(|event| mine(event) == (what, me.id))
            };
            let rounds = me.spec.pdc_rounds;
            [
                (ModuleKind::Drive, me.vel.length() > 20.0),
                (ModuleKind::Railgun, fired(1)),
                (ModuleKind::Tube, fired(2)),
                (ModuleKind::Special, fired(3)),
                (ModuleKind::Pdc, me.pdcs.iter().any(|pdc| pdc.ammo < rounds)),
                (ModuleKind::Quarters, me.atmosphere > 0.05),
            ]
        };
        for (kind, works) in did(None) {
            assert!(works, "{kind:?} does nothing even when it is whole");
        }
        for (kind, _) in did(None) {
            let after = did(Some(kind));
            let works = after.iter().any(|(other, works)| *other == kind && *works);
            assert!(!works, "{kind:?} still works in ruins");
        }
    }

    #[test]
    fn each_lost_drive_takes_its_share_of_the_thrust() {
        let mut battle = Battle::new(5);
        let me = battle.add_ship(ShipClass::Barents, "Nós".into(), 0, DVec3::ZERO, None);
        let ship = &mut battle.ships[me.0];
        let drives: Vec<usize> = ship.spec.modules_of(ModuleKind::Drive).collect();
        assert_eq!(drives.len(), 3);
        let mut left = ship.thrust();
        assert!((left - 1.0).abs() < 1e-9);
        for drive in drives {
            let share = ship.spec.thrust_share(drive);
            ship.modules[drive].integrity = 0.0;
            assert!((left - share - ship.thrust()).abs() < 1e-9);
            left = ship.thrust();
        }
        assert!(left.abs() < 1e-9);
    }

    #[test]
    fn a_turret_knows_where_it_cannot_shoot() {
        let mut battle = Battle::new(5);
        let me = battle.add_ship(ShipClass::Barents, "Nós".into(), 0, DVec3::ZERO, None);
        let ship = &mut battle.ships[me.0];
        ship.face(DVec3::NEG_Z);
        assert!(ship.rail_bears(DVec3::NEG_Z));
        assert!(!ship.rail_bears(DVec3::Z), "through its own engines");
        for mount in ship.spec.railguns.clone() {
            ship.modules[mount.module].integrity = 0.0;
        }
        assert!(!ship.rail_bears(DVec3::NEG_Z));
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
            slug: crate::sim::arms::Slug::Dart,
            id: 0,
            weapon: Weapon::Slug,
            owner: ShipId(7),
            team: 0,
            pos: DVec3::new(1010.0, 0.0, 9.0),
            prev_pos: DVec3::ZERO,
            vel: DVec3::NEG_X * 14_000.0,
            age: 0.0,
            life: 5.0,
            seek: None,
            steer: 0.0,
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

    /// Every class against every other of its rank, and how the lines and nations fare:
    /// `cargo test --release --lib balance_report -- --ignored --nocapture`.
    #[test]
    #[ignore = "balance report, not a check"]
    #[expect(clippy::print_stdout, reason = "the report is the point")]
    fn balance_report() {
        use spec::{Branch, Faction, RANKS};
        use std::sync::Mutex;
        use std::sync::atomic::{AtomicUsize, Ordering};
        const BATTLES: u64 = 4;
        let mut pairs = Vec::new();
        for left in ShipClass::ALL {
            for right in ShipClass::ALL {
                if left.rank() == right.rank() && (left as usize) < right as usize {
                    pairs.push((left, right));
                }
            }
        }
        let next = AtomicUsize::new(0);
        // Points out of the duels fought, by class; a draw is half a point.
        let score = Mutex::new(vec![(0.0f64, 0.0f64); ShipClass::ALL.len()]);
        let totals = Mutex::new((0.0f64, 0usize, 0usize));
        std::thread::scope(|scope| {
            for _ in 0..std::thread::available_parallelism().map_or(4, usize::from) {
                scope.spawn(|| {
                    while let Some(&(left, right)) = pairs.get(next.fetch_add(1, Ordering::Relaxed))
                    {
                        for seed in 0..BATTLES {
                            let sides: [&[ShipClass]; 2] = [&[left], &[right]];
                            let mut battle = Battle::skirmish(seed, &sides, 14_000.0, 0.7);
                            let points = match run(&mut battle, 300.0) {
                                Verdict::Won(0) => 1.0,
                                Verdict::Won(_) => 0.0,
                                Verdict::Draw | Verdict::Ongoing => 0.5,
                            };
                            let blown = battle
                                .events
                                .iter()
                                .filter(|e| matches!(e, Event::ShipDestroyed { .. }))
                                .count();
                            if let Ok(mut score) = score.lock() {
                                score[left as usize].0 += points;
                                score[left as usize].1 += 1.0;
                                score[right as usize].0 += 1.0 - points;
                                score[right as usize].1 += 1.0;
                            }
                            if let Ok(mut totals) = totals.lock() {
                                totals.0 += battle.time;
                                totals.1 += blown;
                                totals.2 += 1;
                            }
                        }
                    }
                });
            }
        });
        let score = score.into_inner().expect("counted");
        let share = |classes: &mut dyn Iterator<Item = ShipClass>| {
            let (won, fought) = classes
                .map(|class| score[class as usize])
                .fold((0.0, 0.0), |sum, one| (sum.0 + one.0, sum.1 + one.1));
            won / fought * 100.0
        };
        for faction in Faction::ALL {
            println!(
                "{}: {:.0}%",
                faction.name(),
                share(&mut ShipClass::of(faction))
            );
            for branch in Branch::ALL {
                let line: Vec<ShipClass> = ShipClass::of(faction)
                    .filter(|class| class.branch() == branch)
                    .collect();
                let each: Vec<String> = line
                    .iter()
                    .map(|class| {
                        format!(
                            "{} {:.0}",
                            class.name(),
                            share(&mut std::iter::once(*class))
                        )
                    })
                    .collect();
                println!(
                    "  {:10} {:3.0}%  {}",
                    branch.name(),
                    share(&mut line.into_iter()),
                    each.join(", ")
                );
            }
        }
        for branch in Branch::ALL {
            let mut all = ShipClass::ALL
                .into_iter()
                .filter(|class| class.branch() == branch);
            println!("{:10} {:.0}%", branch.name(), share(&mut all));
        }
        let (time, blown, count) = totals.into_inner().expect("counted");
        println!(
            "{count} duels in {RANKS} ranks, {:.0} s each, {:.2} explosions each",
            time / count as f64,
            blown as f64 / count as f64
        );
    }
}
