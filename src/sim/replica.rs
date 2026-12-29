//! Copy of a battle that another computer decides.
//!
//! The copy runs the same flight physics a few steps ahead of the original, so its own ship
//! answers at once and everybody else is seen where they should be by now. It never decides
//! damage: that comes from the original, together with the corrections that keep both
//! battles in step.

use super::arms::{Missile, Slug};
use super::crew::Health;
use super::hangar::{Berth, MOST_CRAFT, Sortie};
use super::ordnance::{Course, Decoy, Round, Seek, Torpedo};
use super::packing::{Hundredths, Pose, Roll, RoughWay, Steps, Way, short};
use super::ship::{Controls, Core, ModuleState, PdcMode, Power, RepairFocus, SINK_ROOM, Ship};
use super::spec::{ModuleKind, ShipClass};
use super::{Battle, DT, Event, Loss, ShipId, damage::Weapon, mission::Tally};
use bevy::math::{DQuat, DVec3};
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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Console {
    heading: Option<Way>,
    up: Option<Way>,
    throttle: Hundredths,
    strafe: Steps<250>,
    target: Option<ShipId>,
    aim_part: Option<ModuleKind>,
    rail_aim: Option<Way>,
    pdc_aim: Option<Way>,
    pdc_mode: PdcMode,
    repair_focus: RepairFocus,
    repair_first: Option<u16>,
    slug: u8,
    missile: u8,
    course: Course,
    special_aim: Option<Way>,
    flights: [Sortie; 2],
    /// Craft with orders of their own, by place aboard. Hardly any ship has them.
    solo: Vec<(u8, Sortie)>,
    power: Power,
    /// One bit per switch, in the order of `switches`.
    switches: u16,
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
            controls.use_bay,
        ];
        Self {
            heading: Way::new(controls.heading),
            up: Way::new(controls.up),
            throttle: Hundredths::new(controls.throttle),
            strafe: Steps::new(controls.strafe),
            target: controls.target,
            aim_part: controls.aim_part,
            rail_aim: controls.rail_aim.and_then(Way::new),
            pdc_aim: controls.pdc_aim.and_then(Way::new),
            pdc_mode: controls.pdc_mode,
            repair_focus: controls.repair_focus,
            repair_first: controls
                .repair_first
                .and_then(|module| u16::try_from(module).ok()),
            slug: controls.slug,
            missile: controls.missile,
            course: controls.course,
            special_aim: controls.special_aim.and_then(Way::new),
            flights: controls.flights,
            solo: (0u8..)
                .zip(controls.solo)
                .filter_map(|(place, order)| Some((place, order?)))
                .collect(),
            switches: switches
                .iter()
                .enumerate()
                .fold(0, |bits, (slot, on)| bits | u16::from(*on) << slot),
            power: controls.power,
        }
    }
}

impl Console {
    const FIRE_RAIL: u16 = 1;
    const FIRE_TORPEDO: u16 = 1 << 1;
    const DROP_DECOY: u16 = 1 << 2;
    const RADIATORS_OUT: u16 = 1 << 3;
    const VENTED: u16 = 1 << 4;
    const EJECT_CORE: u16 = 1 << 5;
    const RETREAT: u16 = 1 << 6;
    const FIRE_SPECIAL: u16 = 1 << 7;
    const USE_BAY: u16 = 1 << 8;

    /// Nothing that comes over the wire is trusted: amounts are clamped and ships that do not
    /// exist are dropped. Directions can only be told as such.
    pub fn controls(&self, ships: usize) -> Controls {
        let has = |switch: u16| self.switches & switch != 0;
        let mut solo = [None; MOST_CRAFT];
        for (place, order) in &self.solo {
            if let Some(slot) = solo.get_mut(usize::from(*place)) {
                *slot = Some(order.checked(ships));
            }
        }
        Controls {
            heading: self.heading.map_or(DVec3::ZERO, Way::open),
            up: self.up.map_or(DVec3::Y, Way::open),
            throttle: self.throttle.open().clamp(0.0, 2.0),
            strafe: self.strafe.open().clamp(DVec3::NEG_ONE, DVec3::ONE),
            target: self.target.filter(|target| target.0 < ships),
            aim_part: self.aim_part,
            rail_aim: self.rail_aim.map(Way::open),
            fire_rail: has(Self::FIRE_RAIL),
            fire_torpedo: has(Self::FIRE_TORPEDO),
            pdc_mode: self.pdc_mode,
            pdc_aim: self.pdc_aim.map(Way::open),
            drop_decoy: has(Self::DROP_DECOY),
            radiators_out: has(Self::RADIATORS_OUT),
            vented: has(Self::VENTED),
            eject_core: has(Self::EJECT_CORE),
            retreat: has(Self::RETREAT),
            repair_focus: self.repair_focus,
            repair_first: self.repair_first.map(usize::from),
            slug: self.slug,
            missile: self.missile,
            course: self.course,
            fire_special: has(Self::FIRE_SPECIAL),
            power: self.power,
            use_bay: has(Self::USE_BAY),
            special_aim: self.special_aim.map(Way::open),
            flights: self.flights.map(|sortie| sortie.checked(ships)),
            solo,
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
        self.throttle = Hundredths::new(0.0);
        self.strafe = Steps::new(DVec3::ZERO);
        self.pdc_aim = None;
        self.switches &= Self::RADIATORS_OUT | Self::VENTED | Self::RETREAT;
        self
    }
}

/// Where a ship is and what it is being told to do.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Motion {
    /// From the anchor of the report.
    pos: Steps<32>,
    vel: Steps<100>,
    rot: Pose,
    spin: Steps<10_000>,
    console: Console,
}

impl Motion {
    fn of(ship: &Ship, anchor: DVec3) -> Self {
        Self {
            pos: Steps::new(ship.pos - anchor),
            vel: Steps::new(ship.vel),
            rot: Pose::new(ship.rot),
            spin: Steps::new(ship.spin),
            console: Console::from(&ship.controls),
        }
    }
}

/// A missile as it travels. A copy flies it by the same rules, so this is only needed now and
/// then.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct MissileState {
    model: Missile,
    owner: ShipId,
    team: u8,
    course: Course,
    seek: Seek,
    pos: Steps<32>,
    vel: Steps<32>,
    nose: RoughWay,
    age: Hundredths,
    delta_v: u32,
    integrity: Hundredths,
}

impl MissileState {
    fn of(torpedo: &Torpedo, anchor: DVec3) -> Self {
        Self {
            model: torpedo.model,
            owner: torpedo.owner,
            team: torpedo.team,
            course: torpedo.course,
            seek: torpedo.seek,
            pos: Steps::new(torpedo.pos - anchor),
            vel: Steps::new(torpedo.vel),
            nose: RoughWay::new(torpedo.nose),
            age: Hundredths::new(torpedo.age),
            // Rounds up: the last drop still burns.
            delta_v: torpedo.delta_v.ceil() as u32,
            integrity: Hundredths::new(torpedo.integrity),
        }
    }

    fn open(&self, id: u64, anchor: DVec3) -> Torpedo {
        let (pos, vel) = (anchor + self.pos.open(), self.vel.open());
        Torpedo {
            id,
            model: self.model,
            owner: self.owner,
            team: self.team,
            course: self.course,
            seek: self.seek,
            pos,
            prev_pos: pos - vel * DT,
            vel,
            acc: DVec3::ZERO,
            nose: self.nose.open(),
            age: self.age.open(),
            delta_v: f64::from(self.delta_v),
            integrity: self.integrity.open(),
        }
    }
}

/// A decoy as it travels. It drifts in a straight line until it burns out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct DecoyState {
    team: u8,
    pos: Steps<32>,
    vel: Steps<100>,
    age: Hundredths,
    of: Option<ShipId>,
}

impl DecoyState {
    fn of(decoy: &Decoy, anchor: DVec3) -> Self {
        Self {
            team: decoy.team,
            pos: Steps::new(decoy.pos - anchor),
            vel: Steps::new(decoy.vel),
            age: Hundredths::new(decoy.age),
            of: decoy.of,
        }
    }

    fn open(&self, id: u64, anchor: DVec3) -> Decoy {
        let (pos, vel) = (anchor + self.pos.open(), self.vel.open());
        Decoy {
            id,
            team: self.team,
            pos,
            prev_pos: pos - vel * DT,
            vel,
            age: self.age.open(),
            of: self.of,
        }
    }
}

/// The missiles in flight: which ones are still there, and how some of them are. What a copy
/// already follows goes on by itself until its turn comes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct Salvo {
    ids: Roll,
    /// By place in `ids`.
    states: Vec<(u32, MissileState)>,
}

impl Salvo {
    /// `all` with their numbers, and the state of those whose turn it is.
    fn of(all: impl Iterator<Item = (u64, Option<MissileState>)>) -> Self {
        let mut all: Vec<_> = all.collect();
        all.sort_by_key(|(id, _)| *id);
        Self {
            ids: Roll::new(all.iter().map(|(id, _)| *id)),
            states: (0u32..)
                .zip(all)
                .filter_map(|(place, (_, state))| Some((place, state?)))
                .collect(),
        }
    }

    /// Numbers of all of them, in order, and the states that came along.
    fn open(&self) -> (Vec<u64>, Vec<(u64, &MissileState)>) {
        let ids = self.ids.open();
        let states = self.states.iter();
        let known = states
            .filter_map(|(place, state)| Some((*ids.get(*place as usize)?, state)))
            .collect();
        (ids, known)
    }
}

/// The state of what is aboard, which changes far less often than the motion.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Condition {
    /// Integrity and fire of each module, in 1/255.
    modules: Vec<(u8, u8)>,
    /// Fit, wounded and dead of each squad.
    crew: Vec<(u16, u16, u16)>,
    officers: Vec<Health>,
    /// Part each repair party was sent to.
    jobs: Vec<Option<u16>>,
    /// Where each party stands, in tenths of a metre. Only told of ships whose inside
    /// somebody may be looking at.
    places: Vec<[i16; 3]>,
    pdcs: Vec<u32>,
    railguns: Vec<Hundredths>,
    tubes: Vec<Hundredths>,
    slugs: Vec<(Slug, u32)>,
    torpedoes: Vec<(Missile, u32)>,
    /// Rounds and cooldown of each special mount.
    gadgets: Vec<(u32, Hundredths)>,
    berth: Option<Berth>,
    decoys: u32,
    phantoms: u32,
    interceptors: u32,
    sunk: Hundredths,
    delta_v: Hundredths,
    tanks: Vec<Hundredths>,
    dry: bool,
    heat: Hundredths,
    atmosphere: Hundredths,
    strain: Hundredths,
    battery: Hundredths,
    radiators: Hundredths,
    safety: Hundredths,
    core: Core,
    destroyed: bool,
    withdrawn: bool,
    lost_to: Option<Loss>,
    helm_vacant: Hundredths,
    tally: Tally,
}

/// Longest list of munitions a copy accepts.
const MOST_LOTS: usize = 8;

/// Rounds up, so a part hanging by a thread does not arrive destroyed.
fn squeeze(share: f64) -> u8 {
    (share.clamp(0.0, 1.0) * 255.0).ceil() as u8
}

impl Condition {
    fn of(battle: &Battle, id: ShipId, inside: bool) -> Self {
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
                .map(|squad| (squad.fit, squad.wounded, squad.dead))
                .collect(),
            officers: ship.officers.iter().map(|o| o.health).collect(),
            jobs: ship
                .parties
                .iter()
                .map(|party| party.job.and_then(|job| u16::try_from(job).ok()))
                .collect(),
            places: ship
                .parties
                .iter()
                .filter(|_| inside)
                .map(|party| (party.position * 10.0).to_array().map(|axis| axis as i16))
                .collect(),
            pdcs: ship.pdcs.iter().map(|pdc| pdc.ammo).collect(),
            railguns: ship
                .railguns
                .iter()
                .map(|gun| Hundredths::new(gun.cooldown))
                .collect(),
            tubes: ship
                .tubes
                .iter()
                .map(|tube| Hundredths::new(*tube))
                .collect(),
            slugs: ship.slugs.lots.clone(),
            torpedoes: ship.torpedoes.lots.clone(),
            gadgets: ship
                .gadgets
                .iter()
                .map(|gadget| (gadget.rounds, Hundredths::new(gadget.cooldown)))
                .collect(),
            berth: ship.berth,
            decoys: ship.decoys,
            phantoms: ship.phantoms,
            interceptors: ship.interceptors,
            sunk: Hundredths::new(ship.sunk),
            delta_v: Hundredths::new(ship.delta_v),
            tanks: ship.tanks.iter().map(|t| Hundredths::new(*t)).collect(),
            dry: ship.dry,
            heat: Hundredths::new(ship.heat),
            atmosphere: Hundredths::new(ship.atmosphere),
            strain: Hundredths::new(ship.strain),
            battery: Hundredths::new(ship.battery),
            radiators: Hundredths::new(ship.radiators),
            safety: Hundredths::new(ship.safety),
            core: ship.core,
            destroyed: ship.destroyed,
            withdrawn: ship.withdrawn,
            lost_to: ship.lost_to,
            helm_vacant: Hundredths::new(ship.helm_vacancy()),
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
        // People change squads, but nobody joins or leaves during a battle.
        let count = |(fit, wounded, dead): &(u16, u16, u16)| {
            u32::from(*fit) + u32::from(*wounded) + u32::from(*dead)
        };
        let told: u32 = self.crew.iter().map(count).sum();
        if self.crew.len() == ship.crew.len() && told == ship.spec.complement() {
            for (squad, counts) in ship.crew.iter_mut().zip(&self.crew) {
                (squad.fit, squad.wounded, squad.dead) = *counts;
            }
        }
        for (officer, health) in ship.officers.iter_mut().zip(&self.officers) {
            officer.health = *health;
        }
        for (party, job) in ship.parties.iter_mut().zip(&self.jobs) {
            party.job = job.map(usize::from).filter(|job| *job < parts);
        }
        for (party, at) in ship.parties.iter_mut().zip(&self.places) {
            let place = DVec3::from(at.map(|axis| f64::from(axis) / 10.0));
            // Small differences are only the walk since the report was written.
            if party.position.distance(place) > 2.5 {
                party.position = place;
            }
        }
        for (pdc, ammo) in ship.pdcs.iter_mut().zip(&self.pdcs) {
            pdc.ammo = *ammo;
        }
        for (gun, cooldown) in ship.railguns.iter_mut().zip(&self.railguns) {
            gun.cooldown = cooldown.open();
        }
        for (tube, cooldown) in ship.tubes.iter_mut().zip(&self.tubes) {
            *tube = cooldown.open();
        }
        ship.slugs.lots = self.slugs.iter().take(MOST_LOTS).copied().collect();
        ship.torpedoes.lots = self.torpedoes.iter().take(MOST_LOTS).copied().collect();
        for (gadget, (rounds, cooldown)) in ship.gadgets.iter_mut().zip(&self.gadgets) {
            (gadget.rounds, gadget.cooldown) = (*rounds, cooldown.open().clamp(0.0, 60.0));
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
        ship.phantoms = self.phantoms;
        ship.interceptors = self.interceptors;
        ship.sunk = self.sunk.open().clamp(0.0, SINK_ROOM);
        ship.delta_v = self.delta_v.open();
        ship.dry = self.dry;
        for (tank, held) in ship.tanks.iter_mut().zip(&self.tanks) {
            *tank = held.open();
        }
        ship.heat = self.heat.open();
        ship.atmosphere = self.atmosphere.open();
        ship.strain = self.strain.open();
        ship.battery = self.battery.open();
        ship.radiators = self.radiators.open();
        ship.safety = self.safety.open();
        ship.core = self.core;
        ship.destroyed = self.destroyed;
        ship.withdrawn = self.withdrawn;
        ship.lost_to = self.lost_to;
        ship.set_helm_vacancy(self.helm_vacant.open());
    }
}

/// Everything that moves, as it was at `tick`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub tick: u64,
    /// Positions are told from here, which keeps them short.
    anchor: DVec3,
    /// Those whose turn it is, or all of them for whoever is just arriving.
    ships: Vec<(ShipId, Motion)>,
    conditions: Vec<(ShipId, Condition)>,
    missiles: Salvo,
    /// Only the recent ones. The others drift on and burn out without being told.
    decoys: Vec<(u64, DecoyState)>,
}

/// Whose eyes a report is for: what is close to them comes more often.
#[derive(Debug, Clone, Copy)]
pub struct Audience {
    pub own: ShipId,
    /// Goes up by one with each report.
    pub turn: u64,
}

impl Audience {
    /// Ships that are in every report, the closest first.
    const CLOSE: usize = 12;
    /// Reports between news of a ship further away.
    const FAR: u64 = 3;
    /// The same for what is inside a ship, and for ships out of the fight.
    const INSIDE_CLOSE: u64 = 5;
    const INSIDE_FAR: u64 = 20;
    const MISSILE: u64 = 4;
    const DECOY: u64 = 3;
    /// What was launched this recently is told more than once, in case a report is lost.
    const YOUNG: f64 = 0.35;

    fn is_due(self, number: u64, every: u64) -> bool {
        (number + self.turn).is_multiple_of(every)
    }
}

/// Something that happened in the original battle and has to reach every copy.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum News {
    Event(Event),
    Shot {
        ship: ShipId,
        gun: usize,
        pos: DVec3,
        #[serde(with = "short")]
        vel: DVec3,
    },
    Joined(Newcomer),
}

impl News {
    /// The same for somebody who is not part of it: only whoever fired or was hit gets to
    /// see where the splinters went.
    #[must_use]
    pub fn told_to(&self, own: ShipId) -> Self {
        let mut news = self.clone();
        if let Self::Event(Event::Impact { ship, by, impact }) = &mut news
            && *ship != own
            && *by != own
        {
            impact.spall = Vec::new();
        }
        news
    }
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
    /// State of the battle for a copy; without an audience, everything there is to know.
    pub fn report(&self, audience: Option<Audience>) -> Report {
        let own = audience.and_then(|audience| self.ships.get(audience.own.0));
        let anchor = own.or(self.ships.first()).map_or(DVec3::ZERO, |s| s.pos);
        let target = own.and_then(|own| own.controls.target);
        let resting = |ship: &Ship| ship.destroyed || !ship.is_present();
        let mut close = vec![false; self.ships.len()];
        let mut around: Vec<&Ship> = self.ships.iter().filter(|s| !resting(s)).collect();
        around.sort_by(|a, b| {
            let away = |ship: &Ship| ship.pos.distance_squared(anchor);
            away(a).total_cmp(&away(b))
        });
        for ship in around.into_iter().take(Audience::CLOSE) {
            close[ship.id.0] = true;
        }
        let mut report = Report {
            tick: self.ticks,
            anchor,
            ..Report::default()
        };
        for (index, ship) in self.ships.iter().enumerate() {
            let (moved, changed, inside) = match audience {
                None => (true, true, true),
                Some(audience) => {
                    let mine = ship.id == audience.own || target == Some(ship.id);
                    let craft = ship.berth.is_some_and(|b| b.carrier == audience.own);
                    let every = if resting(ship) {
                        Audience::INSIDE_FAR
                    } else if mine || close[index] {
                        1
                    } else {
                        Audience::FAR
                    };
                    let inside = if mine || craft {
                        Audience::INSIDE_CLOSE
                    } else {
                        Audience::INSIDE_FAR
                    };
                    let due = |every| audience.is_due(index as u64, every);
                    (due(every), due(inside), mine)
                }
            };
            if moved {
                report.ships.push((ship.id, Motion::of(ship, anchor)));
            }
            if changed {
                let condition = Condition::of(self, ship.id, inside);
                report.conditions.push((ship.id, condition));
            }
        }
        let due = |id: u64, every: u64| audience.is_none_or(|audience| audience.is_due(id, every));
        report.missiles = Salvo::of(self.torpedoes.iter().map(|torpedo| {
            let due = torpedo.age < Audience::YOUNG || due(torpedo.id, Audience::MISSILE);
            (torpedo.id, due.then(|| MissileState::of(torpedo, anchor)))
        }));
        for decoy in &self.decoys {
            let young = audience.is_none() || decoy.age < Audience::YOUNG;
            if young && due(decoy.id, Audience::DECOY) {
                report
                    .decoys
                    .push((decoy.id, DecoyState::of(decoy, anchor)));
            }
        }
        report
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
        self.step_sight();
        self.step_tenders();
        self.note_prey();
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
        if !report.anchor.is_finite() {
            return;
        }
        for (id, motion) in &report.ships {
            let index = id.0;
            if index >= count {
                continue;
            }
            let own = self.replica == Some(*id);
            // Fly a stand-in from the reported state up to now, then move towards it.
            let mut ghost = self.ships[index].clone();
            ghost.pos = report.anchor + motion.pos.open();
            ghost.vel = motion.vel.open();
            ghost.rot = motion.rot.open();
            ghost.spin = motion.spin.open();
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
        self.correct_decoys(report, lead);
    }

    fn correct_torpedoes(&mut self, report: &Report, lead: u64) {
        let (alive, states) = report.missiles.open();
        self.note_prey();
        for (id, state) in states {
            let mut torpedo = state.open(id, report.anchor);
            if !torpedo.is_sound(self.ships.len()) {
                continue;
            }
            for _ in 0..lead {
                self.fly_torpedo(&mut torpedo);
            }
            let known = self.torpedoes.iter_mut().find(|other| other.id == id);
            if let Some(known) = known {
                let gap = torpedo.pos - known.pos;
                if gap.length() < JUMP * 2.0 {
                    torpedo.pos = known.pos + gap * EASE;
                }
                torpedo.prev_pos = torpedo.pos - torpedo.vel * DT;
                *known = torpedo;
            } else {
                torpedo.prev_pos = torpedo.pos - torpedo.vel * DT;
                self.torpedoes.push(torpedo);
            }
        }
        self.torpedoes
            .retain(|torpedo| alive.binary_search(&torpedo.id).is_ok());
    }

    fn correct_decoys(&mut self, report: &Report, lead: u64) {
        let late = DT * lead as f64;
        for (id, state) in &report.decoys {
            if self.decoys.iter().any(|known| known.id == *id) {
                continue;
            }
            let mut decoy = state.open(*id, report.anchor);
            if decoy.of.is_some_and(|ship| ship.0 >= self.ships.len()) {
                continue;
            }
            decoy.pos += decoy.vel * late;
            decoy.prev_pos += decoy.vel * late;
            decoy.age += late;
            self.decoys.push(decoy);
        }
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
                    // The condition of a ship far away may take a second to come.
                    Event::ModuleDamaged {
                        ship,
                        module,
                        state: ModuleState::Destroyed,
                    } => self.ships[ship.0].modules[*module].integrity = 0.0,
                    Event::OfficerHurt {
                        ship,
                        officer,
                        health,
                    } => self.ships[ship.0].officers[*officer].health = *health,
                    Event::CraftLaunched { craft, .. } | Event::CraftLanded { craft, .. } => {
                        let docked = matches!(event, Event::CraftLanded { .. });
                        if let Some(berth) = &mut self.ships[craft.0].berth {
                            berth.docked = docked;
                        }
                    }
                    Event::Wave { number } => self.director.wave = *number,
                    Event::TorpedoKilled { pos, vel }
                    | Event::Detonation { pos, vel }
                    | Event::Lance { pos, vel, .. } => {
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
            seek: None,
            steer: 0.0,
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
            Self::CrewHurt { ship, squad, .. } => ships
                .get(ship.0)
                .is_some_and(|ship| *squad < ship.crew.len()),
            Self::OfficerHurt { ship, officer, .. } => ships
                .get(ship.0)
                .is_some_and(|ship| *officer < ship.officers.len()),
            Self::DecoyDropped { ship }
            | Self::InterceptorLaunched { ship }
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
            | Self::Lance { .. }
            | Self::RockHit { .. }
            | Self::Reinforcements { .. }
            | Self::Wave { .. } => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn duel() -> Battle {
        Battle::skirmish(
            11,
            &[&[ShipClass::Gibraltar], &[ShipClass::Akna]],
            9_000.0,
            0.7,
        )
    }

    fn follow(report: &Report) -> Battle {
        let mut copy = duel();
        copy.follow(ShipId(1));
        copy.correct(report, &Logbook::default());
        copy.step();
        copy
    }

    #[test]
    fn a_report_about_what_is_not_there_changes_nothing() {
        let mut original = duel();
        original.ships[0].pos += DVec3::Y * 500.0;
        let sound = original.report(None);
        let untouched = follow(&Report::default());
        let moved = follow(&sound);
        assert!(moved.ships[0].pos.distance(untouched.ships[0].pos) > 400.0);

        let motion = sound.ships[0].1.clone();
        let condition = sound.conditions[0].1.clone();
        let missile = MissileState {
            model: Missile::Mistral,
            owner: ShipId(0),
            team: 0,
            course: Course::Direct,
            seek: Seek::Lost,
            pos: Steps::new(DVec3::X * 3_000.0),
            vel: Steps::new(DVec3::X),
            nose: RoughWay::new(DVec3::X),
            age: Hundredths::new(1.0),
            delta_v: 900,
            integrity: Hundredths::new(1.0),
        };
        let nobody = Report {
            ships: vec![(ShipId(2), motion)],
            conditions: vec![(ShipId(900), condition)],
            missiles: Salvo {
                ids: Roll::new([5]),
                // Only one is there, so nothing can be said of a fourth.
                states: vec![(3, missile.clone())],
            },
            ..Report::default()
        };
        let copy = follow(&nobody);
        assert_eq!(copy.ships.len(), 2);
        assert_eq!(copy.ships[0].pos, untouched.ships[0].pos);
        assert_eq!(copy.torpedoes, []);

        let listed = Report {
            missiles: Salvo {
                ids: Roll::new([5]),
                states: vec![(0, missile)],
            },
            ..Report::default()
        };
        assert_eq!(follow(&listed).torpedoes.len(), 1);
    }

    #[test]
    fn a_crew_that_does_not_add_up_is_ignored() {
        let mut original = duel();
        original.ships[0].crew[0].fit -= 1;
        original.ships[0].crew[0].dead += 1;
        let sound = original.report(None);
        assert_eq!(follow(&sound).ships[0].dead(), 1);

        let full = duel().ships[0].crew.clone();
        let crews: [Vec<(u16, u16, u16)>; 3] = [
            vec![(u16::MAX, u16::MAX, u16::MAX); full.len()],
            vec![(0, 0, 0); full.len()],
            vec![(full.iter().map(|squad| squad.fit).sum(), 0, 0)],
        ];
        for crew in crews {
            let mut report = original.report(None);
            report.conditions[0].1.crew = crew;
            assert_eq!(follow(&report).ships[0].crew, full);
        }
    }

    #[test]
    fn a_report_from_nowhere_changes_nothing() {
        let mut original = duel();
        original.ships[0].pos += DVec3::Y * 500.0;
        let untouched = follow(&Report::default()).ships[0].pos;
        for anchor in [DVec3::NAN, DVec3::X * f64::INFINITY] {
            let report = Report {
                anchor,
                ..original.report(None)
            };
            let place = follow(&report).ships[0].pos;
            assert!(place.is_finite() && place.distance(untouched) < 1.0);
        }
    }

    #[test]
    fn orders_to_craft_that_do_not_exist_are_dropped() {
        let mut console = Console::from(&Controls::default());
        let order = Sortie::Escort(ShipId(0));
        console.solo = vec![(1, order), (200, order), (2, Sortie::Strike(ShipId(9)))];
        let solo = console.controls(2).solo;
        assert_eq!(solo[..3], [None, Some(order), Some(Sortie::Hold)]);
        assert!(solo[3..].iter().all(Option::is_none));
    }

    #[test]
    fn what_is_close_comes_more_often() {
        let fleet = [ShipClass::Gibraltar; 32];
        let battle = Battle::skirmish(3, &[&fleet, &fleet], 9_000.0, 0.7);
        let own = ShipId(0);
        let mut told = vec![0; battle.ships.len()];
        let mut opened = vec![0; battle.ships.len()];
        for turn in 0..60 {
            let report = battle.report(Some(Audience { own, turn }));
            for (id, _) in &report.ships {
                told[id.0] += 1;
            }
            for (id, _) in &report.conditions {
                opened[id.0] += 1;
            }
        }
        assert_eq!((told[0], opened[0]), (60, 12));
        assert_eq!(told.iter().filter(|times| **times == 60).count(), 12);
        // Nobody is forgotten.
        assert!(told.iter().all(|times| *times >= 20));
        assert!(opened.iter().all(|times| *times >= 3));
        let all = battle.report(None);
        assert_eq!((all.ships.len(), all.conditions.len()), (64, 64));
    }
}
