//! Copy of a battle that another computer decides.
//!
//! The copy runs the same flight physics a few steps ahead of the original, so its own ship
//! answers at once and everybody else is seen where they should be by now. It never decides
//! damage: that comes from the original, together with the corrections that keep both
//! battles in step.

use super::arms::{Missile, Slug};
use super::hangar::{Berth, MOST_CRAFT, Sortie};
use super::ordnance::{Decoy, Round, Torpedo};
use super::ship::{Controls, Core, Health, PdcMode, RepairFocus, Ship};
use super::spec::{ModuleKind, Role, ShipClass};
use super::{Battle, DT, Event, Loss, ShipId, damage::Weapon, mission::Tally};
use bevy::math::{DQuat, DVec3, Quat, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// A copy further off than this jumps to the right place instead of easing into it, metres.
const JUMP: f64 = 60.0;
/// Share of an error taken out by each correction. The rest follows with the next ones.
const EASE: f64 = 0.3;
/// Steps after which a shot the original did not report never happened.
const UNHEARD_SHOT: u64 = 90;
/// Corrections older than this are replayed only in part, steps.
const LONGEST_REPLAY: u64 = 90;

/// Ships a copy accepts in one battle, wrecks included. Waves add at most seven at a time, so
/// no real battle comes close.
pub const MAX_ROSTER: usize = 400;

/// `Controls` as they travel: compact, and checked on arrival.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Console {
    heading: Vec3,
    up: Vec3,
    throttle: f32,
    strafe: Vec3,
    target: Option<ShipId>,
    aim_part: Option<ModuleKind>,
    rail_aim: Option<Vec3>,
    pdc_aim: Option<Vec3>,
    pdc_mode: PdcMode,
    repair_focus: RepairFocus,
    repair_first: Option<u16>,
    slug: u8,
    missile: u8,
    special_aim: Option<Vec3>,
    flights: [Sortie; 2],
    solo: [Option<Sortie>; MOST_CRAFT],
    /// One bit per switch, in the order of `switches`.
    switches: u8,
}

impl From<&Controls> for Console {
    fn from(controls: &Controls) -> Self {
        let switches = [
            controls.fire_rail,
            controls.fire_torpedo,
            controls.drop_decoy,
            controls.radiators_out,
            controls.vented,
            controls.eject_core,
            controls.retreat,
            controls.fire_special,
        ];
        Self {
            heading: controls.heading.as_vec3(),
            up: controls.up.as_vec3(),
            throttle: controls.throttle as f32,
            strafe: controls.strafe.as_vec3(),
            target: controls.target,
            aim_part: controls.aim_part,
            rail_aim: controls.rail_aim.map(DVec3::as_vec3),
            pdc_aim: controls.pdc_aim.map(DVec3::as_vec3),
            pdc_mode: controls.pdc_mode,
            repair_focus: controls.repair_focus,
            repair_first: controls
                .repair_first
                .and_then(|module| u16::try_from(module).ok()),
            slug: controls.slug,
            missile: controls.missile,
            special_aim: controls.special_aim.map(DVec3::as_vec3),
            flights: controls.flights,
            solo: controls.solo,
            switches: switches
                .iter()
                .enumerate()
                .fold(0, |bits, (slot, on)| bits | u8::from(*on) << slot),
        }
    }
}

impl Console {
    const FIRE_RAIL: u8 = 1;
    const FIRE_TORPEDO: u8 = 1 << 1;
    const DROP_DECOY: u8 = 1 << 2;
    const RADIATORS_OUT: u8 = 1 << 3;
    const VENTED: u8 = 1 << 4;
    const EJECT_CORE: u8 = 1 << 5;
    const RETREAT: u8 = 1 << 6;
    const FIRE_SPECIAL: u8 = 1 << 7;

    /// Nothing that comes over the wire is trusted: directions are normalised, amounts are
    /// clamped and ships that do not exist are dropped.
    pub fn controls(&self, ships: usize) -> Controls {
        let direction = |dir: Vec3| dir.as_dvec3().try_normalize();
        let has = |switch: u8| self.switches & switch != 0;
        let finite = |value: f32| {
            if value.is_finite() {
                f64::from(value)
            } else {
                0.0
            }
        };
        Controls {
            heading: direction(self.heading).unwrap_or(DVec3::ZERO),
            up: direction(self.up).unwrap_or(DVec3::Y),
            throttle: finite(self.throttle).clamp(0.0, 2.0),
            strafe: DVec3::new(
                finite(self.strafe.x).clamp(-1.0, 1.0),
                finite(self.strafe.y).clamp(-1.0, 1.0),
                finite(self.strafe.z).clamp(-1.0, 1.0),
            ),
            target: self.target.filter(|target| target.0 < ships),
            aim_part: self.aim_part,
            rail_aim: self.rail_aim.and_then(direction),
            fire_rail: has(Self::FIRE_RAIL),
            fire_torpedo: has(Self::FIRE_TORPEDO),
            pdc_mode: self.pdc_mode,
            pdc_aim: self.pdc_aim.and_then(direction),
            drop_decoy: has(Self::DROP_DECOY),
            radiators_out: has(Self::RADIATORS_OUT),
            vented: has(Self::VENTED),
            eject_core: has(Self::EJECT_CORE),
            retreat: has(Self::RETREAT),
            repair_focus: self.repair_focus,
            repair_first: self.repair_first.map(usize::from),
            slug: self.slug,
            missile: self.missile,
            fire_special: has(Self::FIRE_SPECIAL),
            special_aim: self.special_aim.and_then(direction),
            flights: self.flights.map(|sortie| sortie.checked(ships)),
            solo: self
                .solo
                .map(|order| order.map(|sortie| sortie.checked(ships))),
        }
    }

    /// Keeps the triggers of an older order that is skipped because a newer one is due too.
    #[must_use]
    pub fn with_triggers_of(mut self, older: &Self) -> Self {
        let triggers = Self::FIRE_RAIL
            | Self::FIRE_TORPEDO
            | Self::DROP_DECOY
            | Self::EJECT_CORE
            | Self::FIRE_SPECIAL;
        self.switches |= older.switches & triggers;
        self
    }

    /// What a ship does when its captain stops answering: coasts and holds fire.
    #[must_use]
    pub fn idle(mut self) -> Self {
        self.throttle = 0.0;
        self.strafe = Vec3::ZERO;
        self.pdc_aim = None;
        self.switches &= Self::RADIATORS_OUT | Self::VENTED | Self::RETREAT;
        self
    }
}

/// Where a ship is and what it is being told to do.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Motion {
    pos: DVec3,
    vel: Vec3,
    rot: Quat,
    spin: Vec3,
    console: Console,
}

impl Motion {
    pub fn of(ship: &Ship) -> Self {
        Self {
            pos: ship.pos,
            vel: ship.vel.as_vec3(),
            rot: ship.rot.as_quat(),
            spin: ship.spin.as_vec3(),
            console: Console::from(&ship.controls),
        }
    }

    fn is_sound(&self) -> bool {
        self.pos.is_finite()
            && self.vel.is_finite()
            && self.rot.is_finite()
            && self.rot.length_squared() > 0.5
            && self.spin.is_finite()
    }
}

/// The state of what is aboard, which changes far less often than the motion.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Condition {
    /// Integrity and fire of each module, in 1/255.
    modules: Vec<(u8, u8)>,
    crew: Vec<Hand>,
    pdcs: Vec<u32>,
    railguns: Vec<f32>,
    tubes: Vec<f32>,
    slugs: Vec<(Slug, u32)>,
    torpedoes: Vec<(Missile, u32)>,
    /// Rounds and cooldown of each special mount.
    gadgets: Vec<(u32, f32)>,
    berth: Option<Berth>,
    decoys: u32,
    delta_v: f32,
    heat: f32,
    atmosphere: f32,
    strain: f32,
    battery: f32,
    radiators: f32,
    safety: f32,
    core: Core,
    destroyed: bool,
    withdrawn: bool,
    lost_to: Option<Loss>,
    helm_vacant: f32,
    tally: Tally,
}

/// One person aboard: what they do, how they are, where they are going and where they stand,
/// in tenths of a metre.
type Hand = (Role, Health, Option<u16>, [i16; 3]);

/// Longest list of munitions a copy accepts.
const MOST_LOTS: usize = 8;

/// Rounds up, so a part hanging by a thread does not arrive destroyed.
fn squeeze(share: f64) -> u8 {
    (share.clamp(0.0, 1.0) * 255.0).ceil() as u8
}

impl Condition {
    pub fn of(battle: &Battle, id: ShipId) -> Self {
        let ship = battle.ship(id);
        Self {
            modules: ship
                .modules
                .iter()
                .map(|module| (squeeze(module.integrity), squeeze(module.fire)))
                .collect(),
            crew: ship
                .crew
                .iter()
                .map(|c| {
                    let job = c.job.and_then(|job| u16::try_from(job).ok());
                    let at = (c.position * 10.0).to_array().map(|axis| axis as i16);
                    (c.role, c.health, job, at)
                })
                .collect(),
            pdcs: ship.pdcs.iter().map(|pdc| pdc.ammo).collect(),
            railguns: ship
                .railguns
                .iter()
                .map(|gun| gun.cooldown as f32)
                .collect(),
            tubes: ship.tubes.iter().map(|tube| *tube as f32).collect(),
            slugs: ship.slugs.lots.clone(),
            torpedoes: ship.torpedoes.lots.clone(),
            gadgets: ship
                .gadgets
                .iter()
                .map(|gadget| (gadget.rounds, gadget.cooldown as f32))
                .collect(),
            berth: ship.berth,
            decoys: ship.decoys,
            delta_v: ship.delta_v as f32,
            heat: ship.heat as f32,
            atmosphere: ship.atmosphere as f32,
            strain: ship.strain as f32,
            battery: ship.battery as f32,
            radiators: ship.radiators as f32,
            safety: ship.safety as f32,
            core: ship.core,
            destroyed: ship.destroyed,
            withdrawn: ship.withdrawn,
            lost_to: ship.lost_to,
            helm_vacant: ship.helm_vacancy() as f32,
            tally: battle.tallies[id.0].clone(),
        }
    }

    /// `ships` is how many there are here: a berth may only name one of them.
    fn write(&self, ship: &mut Ship, ships: usize) {
        for (module, (integrity, fire)) in ship.modules.iter_mut().zip(&self.modules) {
            module.integrity = f64::from(*integrity) / 255.0;
            module.fire = f64::from(*fire) / 255.0;
        }
        let parts = ship.modules.len();
        for (member, (role, health, job, at)) in ship.crew.iter_mut().zip(&self.crew) {
            (member.role, member.health) = (*role, *health);
            member.job = job.map(usize::from).filter(|job| *job < parts);
            let place = DVec3::from(at.map(|axis| f64::from(axis) / 10.0));
            // Small differences are only the walk since the report was written.
            if member.position.distance(place) > 2.5 {
                member.position = place;
            }
        }
        for (pdc, ammo) in ship.pdcs.iter_mut().zip(&self.pdcs) {
            pdc.ammo = *ammo;
        }
        for (gun, cooldown) in ship.railguns.iter_mut().zip(&self.railguns) {
            gun.cooldown = f64::from(*cooldown);
        }
        for (tube, cooldown) in ship.tubes.iter_mut().zip(&self.tubes) {
            *tube = f64::from(*cooldown);
        }
        ship.slugs.lots = self.slugs.iter().take(MOST_LOTS).copied().collect();
        ship.torpedoes.lots = self.torpedoes.iter().take(MOST_LOTS).copied().collect();
        for (gadget, (rounds, cooldown)) in ship.gadgets.iter_mut().zip(&self.gadgets) {
            (gadget.rounds, gadget.cooldown) = (*rounds, f64::from(*cooldown).clamp(0.0, 60.0));
        }
        // Craft stay craft and ships stay ships; only where they are changes.
        if let (Some(mine), Some(theirs)) = (&mut ship.berth, self.berth)
            && theirs.carrier.0 < ships
        {
            *mine = Berth {
                flight: theirs.flight % 2,
                turnaround: theirs.turnaround.clamp(0.0, 600.0),
                ..theirs
            };
        }
        ship.decoys = self.decoys;
        ship.delta_v = f64::from(self.delta_v);
        ship.heat = f64::from(self.heat);
        ship.atmosphere = f64::from(self.atmosphere);
        ship.strain = f64::from(self.strain);
        ship.battery = f64::from(self.battery);
        ship.radiators = f64::from(self.radiators);
        ship.safety = f64::from(self.safety);
        ship.core = self.core;
        ship.destroyed = self.destroyed;
        ship.withdrawn = self.withdrawn;
        ship.lost_to = self.lost_to;
        ship.set_helm_vacancy(f64::from(self.helm_vacant));
    }
}

/// Everything that moves, as it was at `tick`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub tick: u64,
    ships: Vec<Motion>,
    torpedoes: Vec<Torpedo>,
    decoys: Vec<Decoy>,
    /// Some of the ships; the others take their turn in the next reports.
    conditions: Vec<(ShipId, Condition)>,
}

/// Something that happened in the original battle and has to reach every copy.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum News {
    Event(Event),
    Shot {
        ship: ShipId,
        gun: usize,
        pos: DVec3,
        vel: DVec3,
    },
    Joined(Newcomer),
}

/// Ship that entered after the battle began.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Newcomer {
    pub class: ShipClass,
    pub name: String,
    pub team: u8,
    pub pos: DVec3,
    /// For craft that came with a carrier.
    pub berth: Option<Berth>,
}

impl Newcomer {
    pub fn of(ship: &Ship) -> Self {
        Self {
            class: ship.spec.class,
            name: ship.name.clone(),
            team: ship.team,
            pos: ship.pos,
            berth: ship.berth,
        }
    }

    /// `ships` is how many there are before it: a carrier always comes before its craft.
    pub fn is_sound(&self, ships: usize) -> bool {
        self.pos.is_finite() && self.berth.is_none_or(|berth| berth.carrier.0 < ships)
    }
}

/// Orders given to the own ship, by step, so corrections can be brought up to date.
#[derive(Debug, Clone, Default)]
pub struct Logbook(VecDeque<(u64, Controls)>);

impl Logbook {
    pub fn note(&mut self, tick: u64, controls: &Controls) {
        self.0.push_back((tick, controls.clone()));
        while self.0.len() as u64 > LONGEST_REPLAY {
            self.0.pop_front();
        }
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    fn at(&self, tick: u64) -> Option<&Controls> {
        self.0
            .iter()
            .find(|(when, _)| *when == tick)
            .map(|(_, controls)| controls)
    }
}

impl Battle {
    /// State of the battle for the copies, with the full condition of one ship in `every`.
    pub fn report(&self, turn: u64, every: u64) -> Report {
        Report {
            tick: self.ticks,
            ships: self.ships.iter().map(Motion::of).collect(),
            torpedoes: self.torpedoes.clone(),
            decoys: self.decoys.clone(),
            conditions: (0..self.ships.len())
                .filter(|index| *index as u64 % every == turn % every)
                .map(|index| (ShipId(index), Condition::of(self, ShipId(index))))
                .collect(),
        }
    }

    /// Turns this battle into a copy flown from the bridge of `own`.
    pub fn follow(&mut self, own: ShipId) {
        self.replica = Some(own);
        self.director.reinforcements.clear();
        self.pilots.fill(None);
    }

    pub fn is_replica(&self) -> bool {
        self.replica.is_some()
    }

    pub(super) fn step_replica(&mut self) {
        for ship in &mut self.ships {
            ship.coast(DT);
        }
        self.step_hangars();
        self.step_collisions();
        self.step_decoys();
        let mut torpedoes = std::mem::take(&mut self.torpedoes);
        for torpedo in &mut torpedoes {
            self.fly_torpedo(torpedo);
        }
        self.torpedoes = torpedoes;
        self.step_rounds();
        let marks = self.pdc_marks();
        for (index, marks) in marks.iter().enumerate() {
            if !self.ships[index].destroyed && self.ships[index].is_present() {
                self.aim_pdcs(index, marks);
                self.fire_railguns(index);
                self.step_special(index);
            }
        }
    }

    /// Steps this copy is ahead of the original at `tick`.
    fn lead_over(&self, tick: u64) -> u64 {
        self.ticks.saturating_sub(tick).min(LONGEST_REPLAY)
    }

    /// Brings the copy into line with what the original looked like at `report.tick`.
    pub fn correct(&mut self, report: &Report, log: &Logbook) {
        let lead = self.lead_over(report.tick);
        let count = self.ships.len();
        if self.ticks > self.guns_ahead + UNHEARD_SHOT {
            // The original never fired it.
            self.unconfirmed_shots = 0;
        }
        for (id, condition) in &report.conditions {
            let Some(ship) = self.ships.get_mut(id.0) else {
                continue;
            };
            // Guns we fired after the report was written are not loaded, whatever it says.
            let ahead = self.replica == Some(*id)
                && (self.unconfirmed_shots > 0 || report.tick < self.guns_ahead);
            let guns = ahead.then(|| (ship.railguns.clone(), ship.slugs.clone()));
            condition.write(ship, count);
            if let Some((railguns, slugs)) = guns {
                (ship.railguns, ship.slugs) = (railguns, slugs);
            } else {
                for gun in &mut ship.railguns {
                    gun.cooldown = (gun.cooldown - DT * lead as f64).max(0.0);
                }
            }
            // The deeds may involve a ship whose arrival is still on its way here.
            if condition.tally.fits(count) {
                self.tallies[id.0] = condition.tally.clone();
            }
        }
        for (index, motion) in report.ships.iter().enumerate().take(count) {
            if !motion.is_sound() {
                continue;
            }
            let own = self.replica == Some(ShipId(index));
            // Fly a stand-in from the reported state up to now, then move towards it.
            let mut ghost = self.ships[index].clone();
            ghost.pos = motion.pos;
            ghost.vel = motion.vel.as_dvec3();
            ghost.rot = motion.rot.as_dquat().normalize();
            ghost.spin = motion.spin.as_dvec3();
            if !own {
                ghost.controls = motion.console.controls(count);
            }
            for step in 1..=lead {
                if own && let Some(controls) = log.at(report.tick + step) {
                    ghost.controls.clone_from(controls);
                }
                ghost.coast(DT);
            }
            let ship = &mut self.ships[index];
            settle(ship, &ghost);
            if !own {
                ship.controls = ghost.controls;
            }
        }
        self.correct_torpedoes(report, lead);
        self.decoys.clone_from(&report.decoys);
        for decoy in &mut self.decoys {
            decoy.pos += decoy.vel * (DT * lead as f64);
            decoy.prev_pos = decoy.pos - decoy.vel * DT;
            decoy.age += DT * lead as f64;
        }
    }

    fn correct_torpedoes(&mut self, report: &Report, lead: u64) {
        let known = std::mem::take(&mut self.torpedoes);
        let mut current = report.torpedoes.clone();
        current.retain(|torpedo| torpedo.is_sound(self.ships.len()));
        for torpedo in &mut current {
            for _ in 0..lead {
                self.fly_torpedo(torpedo);
            }
            let before = known.iter().find(|other| other.id == torpedo.id);
            if let Some(before) = before {
                let gap = torpedo.pos - before.pos;
                if gap.length() < JUMP * 2.0 {
                    torpedo.pos = before.pos + gap * EASE;
                }
            }
            torpedo.prev_pos = torpedo.pos - torpedo.vel * DT;
        }
        self.torpedoes = current;
    }

    /// Adds a ship the original already has. False when it makes no sense here.
    pub fn welcome(&mut self, newcomer: Newcomer) -> bool {
        let sound = newcomer.is_sound(self.ships.len()) && self.ships.len() < MAX_ROSTER;
        if sound {
            let id = self.add_ship(
                newcomer.class,
                newcomer.name,
                newcomer.team,
                newcomer.pos,
                None,
            );
            self.ships[id.0].berth = newcomer.berth;
        }
        sound
    }

    /// Applies news that left the original at `tick`. Returns the event to show, if any.
    pub fn hear(&mut self, news: News, tick: u64) -> Option<Event> {
        match news {
            News::Joined(newcomer) => {
                self.welcome(newcomer);
                None
            }
            News::Shot {
                ship,
                gun,
                pos,
                vel,
            } => {
                let guns = self.ships.get(ship.0)?.spec.railguns.len();
                let sound = pos.is_finite() && vel.is_finite() && gun < guns;
                if !sound || self.already_fired(ship, tick) {
                    return None;
                }
                let flown = DT * self.lead_over(tick) as f64;
                let round = self.add_slug(ship, pos + vel * flown, vel);
                Some(Event::RailFired { ship, gun, round })
            }
            News::Event(event) => {
                if !event.fits(&self.ships) {
                    return None;
                }
                match &event {
                    Event::ShipDestroyed { ship, cause } => {
                        let ship = &mut self.ships[ship.0];
                        ship.destroyed = true;
                        ship.lost_to = Some(*cause);
                    }
                    Event::Wave { number } => self.director.wave = *number,
                    Event::TorpedoKilled { pos, vel } | Event::Detonation { pos, vel } => {
                        let at = *pos + *vel * (DT * self.lead_over(tick) as f64);
                        let nearest = (0..self.torpedoes.len())
                            .map(|index| (self.torpedoes[index].pos.distance(at), index))
                            .filter(|(gap, _)| *gap < 400.0)
                            .min_by(|a, b| a.0.total_cmp(&b.0));
                        if let Some((_, index)) = nearest {
                            self.torpedoes.swap_remove(index);
                        }
                    }
                    _ => {}
                }
                Some(event)
            }
        }
    }

    /// Our own shots are drawn the moment the trigger is pulled, before the original hears
    /// of them; the news of each one must not draw it again.
    fn already_fired(&mut self, ship: ShipId, tick: u64) -> bool {
        let own = self.replica == Some(ship) && self.unconfirmed_shots > 0;
        if own {
            self.unconfirmed_shots -= 1;
            self.guns_ahead = self.guns_ahead.max(tick);
        }
        own
    }

    fn add_slug(&mut self, owner: ShipId, pos: DVec3, vel: DVec3) -> u64 {
        // The news tells of one projectile; the rest of a cartridge flies around it.
        let rail = self.ships[owner.0].spec.arms.rail.spec();
        for _ in 1..rail.pellets {
            let dir = self.rng.scatter(vel.normalize_or(DVec3::X), rail.spread);
            self.track_slug(owner, pos, dir * vel.length());
        }
        self.track_slug(owner, pos, vel)
    }

    fn track_slug(&mut self, owner: ShipId, pos: DVec3, vel: DVec3) -> u64 {
        self.next_round += 1;
        self.rounds.push(Round {
            id: self.next_round,
            weapon: Weapon::Slug,
            slug: Slug::Dart,
            owner,
            team: self.ships[owner.0].team,
            pos,
            prev_pos: pos - vel * DT,
            vel,
            age: 0.0,
            life: 6.0,
        });
        self.next_round
    }
}

/// Moves a ship towards its stand-in: velocities at once, the pose a little at a time.
fn settle(ship: &mut Ship, ghost: &Ship) {
    let gap = ghost.pos - ship.pos;
    let far = gap.length() > JUMP;
    let shift = if far { gap } else { gap * EASE };
    ship.pos += shift;
    ship.prev_pos += shift;
    let mut turn = ghost.rot * ship.rot.inverse();
    if turn.w < 0.0 {
        turn = -turn;
    }
    if !far && turn.to_axis_angle().1 < 0.5 {
        turn = DQuat::IDENTITY.slerp(turn, EASE);
    }
    ship.rot = (turn * ship.rot).normalize();
    ship.prev_rot = (turn * ship.prev_rot).normalize();
    ship.vel = ghost.vel;
    ship.spin = ghost.spin;
}

impl Event {
    /// Whether every ship and part it mentions exists here.
    fn fits(&self, ships: &[Ship]) -> bool {
        let known = |id: &ShipId| id.0 < ships.len();
        let part = |id: &ShipId, module: usize| {
            ships
                .get(id.0)
                .is_some_and(|ship| module < ship.modules.len())
        };
        match self {
            // Copies pull their own triggers.
            Self::RailFired { .. } | Self::SpecialFired { .. } => false,
            Self::CraftLaunched { ship, craft } | Self::CraftLanded { ship, craft } => {
                known(ship) && known(craft)
            }
            Self::TorpedoLaunched { ship, target } => known(ship) && known(target),
            Self::Impact { ship, by, impact } => {
                known(by)
                    && ships.get(ship.0).is_some_and(|ship| {
                        impact
                            .modules
                            .iter()
                            .all(|(at, _)| *at < ship.modules.len())
                            && impact.crew.iter().all(|(at, _)| *at < ship.crew.len())
                    })
            }
            Self::ModuleDamaged { ship, module, .. }
            | Self::ModuleRepaired { ship, module, .. }
            | Self::FireStarted { ship, module } => part(ship, *module),
            Self::CrewHurt { ship, member, .. } => ships
                .get(ship.0)
                .is_some_and(|ship| *member < ship.crew.len()),
            Self::DecoyDropped { ship }
            | Self::HelmRelieved { ship }
            | Self::CoreBreaching { ship }
            | Self::CoreEjected { ship }
            | Self::ShipDestroyed { ship, .. }
            | Self::Collision { ship, .. } => known(ship),
            Self::Defeated { ship, by, .. } => {
                known(ship) && by.as_ref().is_none_or(|(by, _)| known(by))
            }
            Self::TorpedoKilled { .. }
            | Self::Detonation { .. }
            | Self::RockHit { .. }
            | Self::Reinforcements { .. }
            | Self::Wave { .. } => true,
        }
    }
}
