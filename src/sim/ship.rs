//! One ship: flight, crew, power, heat and damage control. No hit points anywhere: a ship is
//! the sum of its modules and the people running them.

use super::arms::{Belt, Missile, Slug};
use super::damage::Weapon;
use super::fit::Bay;
use super::hangar::{Berth, MOST_CRAFT, Sortie};
use super::math::{G, Rng, look_rotation};
use super::mission::Fate;
use super::ordnance::Course;
use super::spec::{ModuleKind, Role, ShipSpec};
use super::stores::{Loadout, Store};
use super::{Event, Loss, ShipId};
use bevy::math::{DQuat, DVec3};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

const SURNAMES: [&str; 53] = [
    "Rocha",
    "Okafor",
    "Lindqvist",
    "Amaral",
    "Tanaka",
    "Moreau",
    "Siqueira",
    "Haddad",
    "Novak",
    "Prates",
    "Iyer",
    "Castelo",
    "Bjarne",
    "Quispe",
    "Duarte",
    "Zhou",
    "Farias",
    "Mbeki",
    "Ivanova",
    "Teixeira",
    "Kowal",
    "Braga",
    "Nakano",
    "Salgado",
    "Petrov",
    "Lacerda",
    "Adeyemi",
    "Fontes",
    "Rasmus",
    "Vilela",
    "Osei",
    "Marchetti",
    "Pimentel",
    "Sato",
    "Guerra",
    "Halloran",
    "Bastos",
    "Yilmaz",
    "Campos",
    "Dvorak",
    "Nogueira",
    "Achebe",
    "Serrano",
    "Lund",
    "Paiva",
    "Rahman",
    "Torquato",
    "Weiss",
    "Jardim",
    "Maliki",
    "Estrela",
    "Costa",
    "Brandt",
];

/// Seconds of battery after the reactor goes dark.
pub const BATTERY_SECONDS: f64 = 150.0;
/// Seconds between a containment failure and the explosion.
pub const BREACH_SECONDS: f64 = 14.0;
/// Seconds for another crew member to take an empty post.
const RELIEF_SECONDS: f64 = 7.0;
/// Acceleration a crew in pressure suits and reclined seats can take all day, in g.
const BEARABLE: f64 = 6.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModuleState {
    Working,
    Damaged,
    Critical,
    Destroyed,
}

#[derive(Debug, Clone)]
pub struct Module {
    pub kind: ModuleKind,
    /// 1 is intact, 0 is destroyed.
    pub integrity: f64,
    /// 0 is no fire, 1 is fully ablaze.
    pub fire: f64,
}

impl Module {
    pub fn state(&self) -> ModuleState {
        if self.integrity <= 0.0 {
            ModuleState::Destroyed
        } else if self.integrity < 0.3 {
            ModuleState::Critical
        } else if self.integrity < 0.7 {
            ModuleState::Damaged
        } else {
            ModuleState::Working
        }
    }

    /// Fraction of nominal performance.
    pub fn output(&self) -> f64 {
        match self.state() {
            ModuleState::Working => 1.0,
            ModuleState::Damaged => 0.65,
            ModuleState::Critical => 0.3,
            ModuleState::Destroyed => 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Health {
    Fit,
    Wounded,
    Dead,
}

#[derive(Debug, Clone)]
pub struct CrewMember {
    pub name: String,
    pub role: Role,
    pub station: usize,
    /// Where they are now; engineers walk.
    pub position: DVec3,
    pub health: Health,
    /// Part an engineer was sent to.
    pub job: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Core {
    Online,
    /// Containment failing, seconds left.
    Breaching(f64),
    /// Shut down or ejected; running on battery.
    Offline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PdcMode {
    /// Only torpedoes.
    Defend,
    /// Torpedoes first, ships in range otherwise.
    Free,
    Hold,
}

/// What engineers fix first when several things are broken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RepairFocus {
    #[default]
    Balanced,
    Mobility,
    Weapons,
    Survival,
}

/// What the reactor feeds first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Power {
    #[default]
    Even,
    Drive,
    Guns,
    Defence,
}

impl Power {
    pub const ALL: [Self; 4] = [Self::Even, Self::Drive, Self::Guns, Self::Defence];

    pub fn name(self) -> &'static str {
        match self {
            Self::Even => "igual",
            Self::Drive => "motor",
            Self::Guns => "armas",
            Self::Defence => "defesa",
        }
    }

    #[must_use]
    pub fn next(self) -> Self {
        Self::ALL[(self as usize + 1) % Self::ALL.len()]
    }

    /// Thrust of the drives, relative to an even share.
    pub fn drive(self) -> f64 {
        match self {
            Self::Even => 1.0,
            Self::Drive => 1.18,
            Self::Guns => 0.85,
            Self::Defence => 0.92,
        }
    }

    /// Rate at which railguns charge.
    pub fn guns(self) -> f64 {
        match self {
            Self::Even => 1.0,
            Self::Drive => 0.72,
            Self::Guns => 1.30,
            Self::Defence => 0.75,
        }
    }

    /// Thrusters, lasers and jammers.
    pub fn defence(self) -> f64 {
        match self {
            Self::Even => 1.0,
            Self::Drive => 0.90,
            Self::Guns => 0.85,
            Self::Defence => 1.28,
        }
    }
}

/// Where the plating is no longer whole, in ship space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hole {
    pub at: DVec3,
    /// Reaches this far, less and less.
    pub radius: f64,
    /// Share of the plate gone in the middle.
    pub depth: f64,
}

/// Side of whoever has nothing to do with the battle. Nobody aims at it, but shots do not
/// know that.
pub const NEUTRAL: u8 = 3;

/// Holes remembered on each hull; the oldest ones are forgotten.
const MOST_HOLES: usize = 72;
/// Share of the mass of a laden ship that is propellant.
const PROPELLANT: f64 = 0.24;
/// Heat a sink takes in, in the scale of `Ship::heat`.
pub const SINK_ROOM: f64 = 0.65;

/// What the pilot, human or not, is asking for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each one is an independent switch on the console"
)]
pub struct Controls {
    /// World direction for the nose.
    pub heading: DVec3,
    /// World direction for the dorsal side.
    pub up: DVec3,
    /// 0..=1 reaches the cruise limit, 1..=2 pushes on to the structural one.
    pub throttle: f64,
    /// Ship-space manoeuvring thrust, each axis in -1..=1.
    pub strafe: DVec3,
    pub target: Option<ShipId>,
    /// System of the target to aim at; its centre when `None`.
    pub aim_part: Option<ModuleKind>,
    /// World direction railguns should point along.
    pub rail_aim: Option<DVec3>,
    pub fire_rail: bool,
    pub fire_torpedo: bool,
    pub pdc_mode: PdcMode,
    /// World direction for manual defence cannon fire.
    pub pdc_aim: Option<DVec3>,
    pub drop_decoy: bool,
    pub radiators_out: bool,
    /// Cabin open to vacuum: no fires, slower repairs.
    pub vented: bool,
    pub eject_core: bool,
    /// Leaving the fight: the ship is gone once it is far enough from every enemy.
    pub retreat: bool,
    pub repair_focus: RepairFocus,
    /// Part the captain wants fixed before anything else.
    pub repair_first: Option<usize>,
    /// Places in the magazines the next slug and missile come from.
    pub slug: u8,
    pub missile: u8,
    /// How missiles launched from now on get there.
    pub course: Course,
    pub fire_special: bool,
    pub power: Power,
    /// Opens the service bay: lets the heat into the sink, or a phantom out.
    pub use_bay: bool,
    /// World direction for the special weapon; at the target when `None`.
    pub special_aim: Option<DVec3>,
    /// Orders for the two flights of a carrier.
    pub flights: [Sortie; 2],
    /// Craft with orders of their own, by their place aboard.
    pub solo: [Option<Sortie>; MOST_CRAFT],
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            heading: DVec3::NEG_Z,
            up: DVec3::Y,
            throttle: 0.0,
            strafe: DVec3::ZERO,
            target: None,
            aim_part: None,
            rail_aim: None,
            fire_rail: false,
            fire_torpedo: false,
            pdc_mode: PdcMode::Free,
            pdc_aim: None,
            drop_decoy: false,
            radiators_out: true,
            vented: true,
            eject_core: false,
            retreat: false,
            repair_focus: RepairFocus::Balanced,
            repair_first: None,
            slug: 0,
            missile: 0,
            course: Course::Direct,
            fire_special: false,
            power: Power::Even,
            use_bay: false,
            special_aim: None,
            flights: [Sortie::Hold; 2],
            solo: [None; MOST_CRAFT],
        }
    }
}

#[derive(Debug, Clone)]
pub struct Pdc {
    /// Ship-space aim.
    pub aim: DVec3,
    pub ammo: u32,
    pub cooldown: f64,
    pub firing: bool,
}

#[derive(Debug, Clone)]
pub struct Railgun {
    /// Ship-space aim.
    pub aim: DVec3,
    pub cooldown: f64,
}

/// State of one mount of a special weapon.
#[derive(Debug, Clone)]
pub struct Gadget {
    /// Ship-space aim.
    pub aim: DVec3,
    pub rounds: u32,
    pub cooldown: f64,
    /// Rounds still to leave in the current volley.
    pub volley: u32,
    /// Working right now: a laser that is lit, or a pod letting go.
    pub active: bool,
}

#[derive(Debug, Clone)]
pub struct Ship {
    pub id: ShipId,
    pub spec: Arc<ShipSpec>,
    pub name: String,
    pub team: u8,
    pub pos: DVec3,
    pub vel: DVec3,
    /// Acceleration applied during the last step, used by everyone's lead computers.
    pub acc: DVec3,
    pub rot: DQuat,
    pub spin: DVec3,
    pub prev_pos: DVec3,
    pub prev_rot: DQuat,
    pub modules: Vec<Module>,
    pub crew: Vec<CrewMember>,
    pub pdcs: Vec<Pdc>,
    pub railguns: Vec<Railgun>,
    pub tubes: Vec<f64>,
    pub slugs: Store<Slug>,
    pub torpedoes: Store<Missile>,
    /// What the magazines held when they were full.
    pub loadout: Loadout,
    pub gadgets: Vec<Gadget>,
    /// Place of a small craft in the hangar of its carrier.
    pub berth: Option<Berth>,
    /// Seconds until the next craft may leave this ship.
    pub catapult: f64,
    pub decoys: u32,
    pub decoy_cooldown: f64,
    /// Drones left in the service bay.
    pub phantoms: u32,
    pub phantom_wait: f64,
    /// Missiles that only go for other missiles, and leave by themselves.
    pub interceptors: u32,
    /// Heat held by the sink, up to `SINK_ROOM`.
    pub sunk: f64,
    pub holes: Vec<Hole>,
    pub launch_delay: f64,
    /// Seconds until railguns and tubes may be used.
    pub safety: f64,
    /// m/s left.
    pub delta_v: f64,
    /// 0 is cold, 1 is the emergency limit.
    pub heat: f64,
    /// 0 is vacuum, 1 is sea level.
    pub atmosphere: f64,
    /// Crew exhaustion from acceleration; above 1 people get hurt.
    pub strain: f64,
    pub battery: f64,
    /// 0 is folded, 1 is fully extended.
    pub radiators: f64,
    pub core: Core,
    pub destroyed: bool,
    /// Left the area under its own power.
    pub withdrawn: bool,
    /// Who hit this ship last, and with what.
    pub last_hit: Option<(ShipId, Weapon)>,
    /// Drive output in the last step, 0..=1 of the structural maximum.
    pub burn: f64,
    pub controls: Controls,
    /// Turning effort of the last step in ship space, each axis relative to full authority.
    pub torque: DVec3,
    /// Accuracy gained with experience; 1 for a new crew.
    pub drill: f64,
    /// Multiplier on repair work.
    pub workshop: f64,
    /// Seconds a tender beside it still counts as helping, and until it hands over more.
    pub tended: f64,
    pub handover: f64,
    /// Set by whatever destroyed the ship.
    pub lost_to: Option<Loss>,
    helm_vacant: f64,
}

impl Ship {
    pub fn new(id: ShipId, spec: Arc<ShipSpec>, name: String, team: u8, pos: DVec3) -> Self {
        let modules = spec
            .modules
            .iter()
            .map(|module| Module {
                kind: module.kind,
                integrity: 1.0,
                fire: 0.0,
            })
            .collect();
        let crew = spec
            .crew
            .iter()
            .enumerate()
            .map(|(seat, member)| CrewMember {
                // Strides of a prime keep one crew from repeating a name.
                name: SURNAMES[(id.0 * 17 + seat * 7 + usize::from(team) * 29) % SURNAMES.len()]
                    .into(),
                role: member.role,
                station: member.station,
                position: member.position,
                health: Health::Fit,
                job: None,
            })
            .collect();
        let pdcs = spec
            .pdcs
            .iter()
            .map(|mount| Pdc {
                aim: mount.axis,
                ammo: spec.pdc_rounds,
                cooldown: 0.0,
                firing: false,
            })
            .collect();
        let railguns = spec
            .railguns
            .iter()
            .map(|mount| Railgun {
                aim: mount.axis,
                cooldown: 0.0,
            })
            .collect();
        let gadgets = spec
            .specials
            .iter()
            .map(|mount| Gadget {
                aim: mount.axis,
                rounds: spec.arms.special.map_or(0, |weapon| weapon.spec().rounds),
                cooldown: 0.0,
                volley: 0,
                active: false,
            })
            .collect();
        let loadout = Loadout::standard(spec.class);
        Self {
            id,
            name,
            team,
            pos,
            vel: DVec3::ZERO,
            acc: DVec3::ZERO,
            rot: DQuat::IDENTITY,
            spin: DVec3::ZERO,
            prev_pos: pos,
            prev_rot: DQuat::IDENTITY,
            modules,
            crew,
            pdcs,
            railguns,
            tubes: vec![0.0; spec.tubes.len()],
            slugs: loadout.slugs.clone(),
            torpedoes: loadout.missiles.clone(),
            loadout,
            gadgets,
            berth: None,
            catapult: 0.0,
            decoys: spec.decoys,
            decoy_cooldown: 0.0,
            phantoms: spec.phantoms,
            phantom_wait: 0.0,
            interceptors: 0,
            sunk: 0.0,
            holes: Vec::new(),
            launch_delay: 0.0,
            safety: 0.0,
            delta_v: spec.delta_v,
            heat: 0.1,
            atmosphere: 0.0,
            strain: 0.0,
            battery: BATTERY_SECONDS,
            radiators: 1.0,
            core: Core::Online,
            destroyed: false,
            withdrawn: false,
            last_hit: None,
            burn: 0.0,
            controls: Controls::default(),
            torque: DVec3::ZERO,
            drill: 1.0,
            workshop: if spec.fit.bay == Bay::Workshop {
                1.4
            } else {
                1.0
            },
            tended: 0.0,
            handover: 0.0,
            lost_to: None,
            helm_vacant: 0.0,
            spec,
        }
    }

    /// Fills the magazines the way the captain wants them.
    pub fn load(&mut self, loadout: &Loadout) {
        self.slugs = loadout.slugs.clone();
        self.torpedoes = loadout.missiles.clone();
        self.interceptors = loadout.interceptors;
        self.loadout = loadout.clone();
    }

    pub fn belt(&self) -> Belt {
        self.loadout.belt
    }

    /// How full of warheads the magazines are, 0..=1.
    pub fn racks(&self) -> f64 {
        let full = self.loadout.missiles.total().max(1);
        (f64::from(self.torpedoes.total()) / f64::from(full)).min(1.0)
    }

    /// Kind of missile the next launch uses.
    pub fn missile(&self) -> Missile {
        self.torpedoes
            .next(self.controls.missile)
            .unwrap_or(self.spec.arms.missile)
    }

    /// Kind of slug the next shot uses.
    pub fn slug(&self) -> Slug {
        self.slugs.next(self.controls.slug).unwrap_or_default()
    }

    /// Whether the side `team` fights this ship.
    pub fn is_foe_of(&self, team: u8) -> bool {
        self.team != team && self.team != NEUTRAL && team != NEUTRAL
    }

    /// Out in space, and not inside a hangar or gone.
    pub fn is_present(&self) -> bool {
        !self.withdrawn && !self.is_docked()
    }

    pub fn is_docked(&self) -> bool {
        self.berth.is_some_and(|berth| berth.docked)
    }

    /// Rounds left in the special weapon; lasers run on power and never run out.
    pub fn special_rounds(&self) -> u32 {
        self.gadgets.iter().map(|gadget| gadget.rounds).sum()
    }

    /// Whether some working railgun can point that way without the hull turning. A gun fixed
    /// to the keel always can: the ship turns with it.
    pub fn rail_bears(&self, dir: DVec3) -> bool {
        let local = self.rot.inverse() * dir;
        !self.spec.has_turrets()
            || self.spec.railguns.iter().any(|mount| {
                self.modules[mount.module].output() > 0.0
                    && super::ordnance::within_arc(mount, local)
                    && !self.spec.is_in_the_way(mount, local)
            })
    }

    /// Whether the special weapon could do something.
    pub fn has_special(&self) -> bool {
        let Some(weapon) = self.spec.arms.special else {
            return false;
        };
        let fed = weapon.spec().needs_no_rounds() || self.special_rounds() > 0;
        fed && self.power() > 0.0 && self.output(ModuleKind::Special) > 0.0
    }

    pub fn face(&mut self, forward: DVec3) {
        self.rot = look_rotation(forward, DVec3::Y);
        self.prev_rot = self.rot;
        self.controls.heading = forward;
    }

    pub fn forward(&self) -> DVec3 {
        self.rot * DVec3::NEG_Z
    }

    pub fn to_local(&self, world: DVec3) -> DVec3 {
        self.rot.inverse() * (world - self.pos)
    }

    pub fn to_world(&self, local: DVec3) -> DVec3 {
        self.pos + self.rot * local
    }

    pub fn alive_crew(&self) -> usize {
        self.crew
            .iter()
            .filter(|c| c.health != Health::Dead)
            .count()
    }

    /// Fraction of a role still able to work, wounded counting half.
    pub fn role_strength(&self, role: Role) -> f64 {
        let (mut able, mut total) = (0.0, 0.0);
        for member in self.crew.iter().filter(|c| c.role == role) {
            total += 1.0;
            able += match member.health {
                Health::Fit => 1.0,
                Health::Wounded => 0.5,
                Health::Dead => 0.0,
            };
        }
        if total > 0.0 { able / total } else { 0.0 }
    }

    /// Average output of every module of a kind.
    pub fn output(&self, kind: ModuleKind) -> f64 {
        let (mut sum, mut count) = (0.0, 0.0);
        for module in self.modules.iter().filter(|m| m.kind == kind) {
            sum += module.output();
            count += 1.0;
        }
        if count > 0.0 { sum / count } else { 0.0 }
    }

    /// How well the air is kept breathable. Whoever flies a small craft lives in a suit.
    fn life_support(&self) -> f64 {
        let mut plants = self.spec.modules_of(ModuleKind::Quarters);
        if plants.next().is_some() {
            self.output(ModuleKind::Quarters)
        } else {
            1.0
        }
    }

    /// Share of the drives still pushing. A lost one takes its own part of the thrust away.
    pub fn thrust(&self) -> f64 {
        let working: f64 = self
            .spec
            .modules_of(ModuleKind::Drive)
            .map(|index| self.spec.thrust_share(index) * self.modules[index].output())
            .sum();
        working * self.controls.power.drive() / self.lightness()
    }

    /// Mass now over the mass with full tanks: the ship gets livelier as it burns.
    pub fn lightness(&self) -> f64 {
        let burnt = 1.0 - (self.delta_v / self.spec.delta_v.max(1.0)).clamp(0.0, 1.0);
        1.0 - PROPELLANT * burnt
    }

    /// How whole the plating is at a point, from 0 to 1.
    pub fn plating_at(&self, point: DVec3) -> f64 {
        let worst = self
            .holes
            .iter()
            .map(|hole| hole.depth * (1.0 - hole.at.distance(point) / hole.radius).max(0.0))
            .fold(0.0, f64::max);
        1.0 - worst
    }

    /// Leaves a mark in the plating. Marks close together become a single deeper one.
    pub fn wear(&mut self, at: DVec3, radius: f64, depth: f64) {
        let near = |hole: &&mut Hole| hole.at.distance(at) < hole.radius.max(radius) * 0.5;
        if let Some(hole) = self.holes.iter_mut().find(near) {
            hole.depth = (hole.depth + depth * (1.0 - hole.depth)).min(0.92);
            hole.radius = hole.radius.max(radius);
            return;
        }
        if self.holes.len() >= MOST_HOLES {
            self.holes.remove(0);
        }
        self.holes.push(Hole { at, radius, depth });
    }

    /// Electrical power available to weapons and thrusters.
    pub fn power(&self) -> f64 {
        match self.core {
            Core::Online | Core::Breaching(_) => self.output(ModuleKind::Reactor).max(0.3),
            Core::Offline if self.battery > 0.0 => 0.5,
            Core::Offline => 0.0,
        }
    }

    /// Only the reactor can feed the main drive and the railguns.
    pub fn main_power(&self) -> f64 {
        match self.core {
            Core::Online => {
                let throttled = if self.heat > 1.0 { 0.5 } else { 1.0 };
                self.output(ModuleKind::Reactor) * throttled
            }
            Core::Breaching(_) | Core::Offline => 0.0,
        }
    }

    /// Accuracy and reaction penalty: 1 is a fresh crew with working sensors.
    pub fn fire_control(&self) -> f64 {
        let crew = 0.35 + 0.65 * self.role_strength(Role::Gunner);
        let eyes = 0.4 + 0.6 * self.output(ModuleKind::Sensors);
        crew * eyes * self.drill * (1.0 - 0.5 * self.strain.min(1.0))
    }

    pub fn can_steer(&self) -> bool {
        self.power() > 0.0 && self.helm_vacant < RELIEF_SECONDS && self.alive_crew() > 0
    }

    /// Whether the ship can still influence the battle.
    pub fn is_effective(&self) -> bool {
        if self.destroyed || !self.is_present() || self.alive_crew() == 0 {
            return false;
        }
        let drive = self.main_power() * self.output(ModuleKind::Drive) > 0.0 && self.delta_v > 0.0;
        let guns = self.main_power() > 0.0
            && self.slugs.total() > 0
            && self.output(ModuleKind::Railgun) > 0.0;
        let tubes = self.power() > 0.0
            && self.torpedoes.total() > 0
            && self.output(ModuleKind::Tube) > 0.0
            && self.output(ModuleKind::Magazine) > 0.0;
        drive || guns || tubes
    }

    /// Why a ship that is no longer effective got that way.
    pub fn fate(&self) -> Fate {
        if self.withdrawn {
            Fate::Withdrew
        } else if let Some(cause) = self.lost_to {
            match cause {
                Loss::Reactor => Fate::ReactorExploded,
                Loss::Magazine => Fate::MagazineExploded,
                Loss::Collision => Fate::Collision,
                Loss::Cargo => Fate::CargoExploded,
            }
        } else if self.alive_crew() == 0 {
            Fate::CrewLost
        } else {
            Fate::Disabled
        }
    }

    /// World position of a system worth aiming at; the ship's centre when it is gone.
    pub fn part_position(&self, part: Option<ModuleKind>) -> DVec3 {
        let index = part.and_then(|kind| {
            self.spec
                .modules_of(kind)
                .find(|&index| self.modules[index].integrity > 0.0)
        });
        index.map_or(self.pos, |index| {
            self.to_world(self.spec.modules[index].shape.center)
        })
    }

    /// Whether the captain should think about saving the crew instead of fighting on.
    pub fn is_broken(&self) -> bool {
        let guns = self.output(ModuleKind::Railgun) > 0.0 && self.slugs.total() > 0;
        let tubes = self.output(ModuleKind::Tube) > 0.0
            && self.output(ModuleKind::Magazine) > 0.0
            && self.torpedoes.total() > 0;
        let wing = self.spec.wing > 0 && self.output(ModuleKind::Hangar) > 0.0;
        let toothless = !(guns || tubes || wing || self.spec.is_civilian());
        toothless || self.alive_crew() * 3 < self.crew.len()
    }

    /// Restocks a share of every consumable and patches what can still be patched.
    /// One load from a tender: a few of everything that is missing.
    pub(super) fn take_load(&mut self) {
        let share =
            |full: u32, part: f64| (f64::from(full) * part).max(1.0) / f64::from(full.max(1));
        let slugs = share(self.loadout.slugs.total(), 0.06);
        self.slugs.top_up(&self.loadout.slugs, slugs);
        // Missiles one at a time: they are heavy, and nobody wants to drop one.
        let full = &self.loadout.missiles.lots;
        let room = self.torpedoes.total() < self.loadout.missiles.total();
        let mut short = self.torpedoes.lots.iter_mut().zip(full).filter(|_| room);
        if let Some(((_, count), _)) = short.find(|((_, have), (_, most))| have < most) {
            *count += 1;
        }
        self.interceptors = (self.interceptors + 1).min(self.loadout.interceptors);
        self.decoys = (self.decoys + 1).min(self.spec.decoys);
        for pdc in &mut self.pdcs {
            pdc.ammo = (pdc.ammo + self.spec.pdc_rounds / 20).min(self.spec.pdc_rounds);
        }
        self.delta_v = (self.delta_v + self.spec.delta_v * 0.03).min(self.spec.delta_v);
    }

    pub fn resupply(&mut self, share: f64) {
        if self.destroyed {
            return;
        }
        let top_up = |now: u32, full: u32| full.min(now + (f64::from(full) * share).ceil() as u32);
        self.slugs.top_up(&self.loadout.slugs, share);
        self.torpedoes.top_up(&self.loadout.missiles, share);
        if let Some(weapon) = self.spec.arms.special {
            for gadget in &mut self.gadgets {
                gadget.rounds = top_up(gadget.rounds, weapon.spec().rounds);
            }
        }
        self.decoys = top_up(self.decoys, self.spec.decoys);
        for pdc in &mut self.pdcs {
            pdc.ammo = top_up(pdc.ammo, self.spec.pdc_rounds);
        }
        self.delta_v = (self.delta_v + self.spec.delta_v * share).min(self.spec.delta_v);
        for module in &mut self.modules {
            if module.integrity > 0.0 {
                module.integrity = (module.integrity + share * 0.6).min(1.0);
            }
        }
    }

    pub fn step(&mut self, dt: f64, rng: &mut Rng, events: &mut Vec<Event>) {
        self.prev_pos = self.pos;
        self.prev_rot = self.rot;
        if self.destroyed {
            self.acc = DVec3::ZERO;
            self.torque = DVec3::ZERO;
            self.burn = 0.0;
            self.pos += self.vel * dt;
            self.rot = (DQuat::from_scaled_axis(self.spin * dt) * self.rot).normalize();
            return;
        }
        self.safety = (self.safety - dt).max(0.0);
        if super::train::is_volatile(self.spec.class)
            && self
                .spec
                .modules_of(ModuleKind::Tank)
                .any(|tank| self.modules[tank].integrity <= 0.0)
        {
            self.blow_up(Loss::Cargo, events);
        }
        self.step_core(dt, rng, events);
        self.step_crew(dt, rng, events);
        self.step_attitude(dt);
        self.step_thrust(dt);
        self.step_heat(dt);
        self.step_atmosphere(dt);
        self.step_damage_control(dt, rng, events);
        self.pos += self.vel * dt;
    }

    /// Flight only, for copies of a battle decided elsewhere: nothing aboard changes by chance.
    pub fn coast(&mut self, dt: f64) {
        self.prev_pos = self.pos;
        self.prev_rot = self.rot;
        if self.destroyed {
            self.acc = DVec3::ZERO;
            self.torque = DVec3::ZERO;
            self.burn = 0.0;
            self.rot = (DQuat::from_scaled_axis(self.spin * dt) * self.rot).normalize();
        } else {
            self.safety = (self.safety - dt).max(0.0);
            if let Core::Breaching(left) = &mut self.core {
                *left = (*left - dt).max(0.0);
            }
            self.step_attitude(dt);
            self.step_thrust(dt);
            self.step_heat(dt);
            self.step_atmosphere(dt);
            self.walk(dt);
        }
        self.pos += self.vel * dt;
    }

    pub fn helm_vacancy(&self) -> f64 {
        self.helm_vacant
    }

    pub fn set_helm_vacancy(&mut self, seconds: f64) {
        self.helm_vacant = seconds;
    }

    fn step_core(&mut self, dt: f64, rng: &mut Rng, events: &mut Vec<Event>) {
        match self.core {
            Core::Online => {}
            Core::Breaching(left) => {
                // A living engineering team may manage a shutdown before containment is lost.
                let engineers = self.role_strength(Role::Engineer);
                if self.controls.eject_core || rng.chance(engineers * 0.035 * dt) {
                    self.core = Core::Offline;
                    events.push(Event::CoreEjected { ship: self.id });
                } else if left <= dt {
                    self.blow_up(Loss::Reactor, events);
                } else {
                    self.core = Core::Breaching(left - dt);
                }
            }
            Core::Offline => self.battery = (self.battery - dt).max(0.0),
        }
    }

    fn step_crew(&mut self, dt: f64, rng: &mut Rng, events: &mut Vec<Event>) {
        // A turn also presses people into their seats, the more so far from the middle.
        let arm = self.spec.length * 0.22;
        let load = (self.acc.length() + self.spin.length_squared() * arm) / G;
        if load > BEARABLE {
            self.strain += (load - BEARABLE) * 0.0068 * dt;
        } else {
            // Suits keep people alive; it takes working life support to get their breath back.
            let relief = 0.25 + 0.75 * self.life_support();
            self.strain -= (BEARABLE - load) * 0.008 * relief * dt;
        }
        self.strain = self.strain.clamp(0.0, 1.3);
        if self.strain > 1.0 && rng.chance((self.strain - 1.0) * 0.5 * dt) {
            let index = rng.index(self.crew.len());
            self.hurt(index, false, events);
        }

        // An empty helm is covered by whoever is left, after a delay.
        let pilot = self
            .crew
            .iter()
            .any(|c| c.role == Role::Pilot && c.health != Health::Dead);
        let bridge = self.output(ModuleKind::Bridge) > 0.0;
        if pilot && bridge {
            self.helm_vacant = 0.0;
        } else {
            self.helm_vacant += dt;
            if self.helm_vacant >= RELIEF_SECONDS {
                let relief = self
                    .crew
                    .iter()
                    .position(|c| c.health == Health::Fit && c.role != Role::Pilot)
                    .or_else(|| self.crew.iter().position(|c| c.health != Health::Dead));
                if let Some(index) = relief {
                    self.crew[index].role = Role::Pilot;
                    self.helm_vacant = 0.0;
                    if bridge {
                        events.push(Event::HelmRelieved { ship: self.id });
                    } else {
                        // Emergency steering from engineering: slower, but it answers.
                        self.helm_vacant = RELIEF_SECONDS * 0.5;
                    }
                }
            }
        }
    }

    /// Worsens one crew member's condition; lethal wounds skip straight to death.
    pub fn hurt(&mut self, index: usize, lethal: bool, events: &mut Vec<Event>) {
        let member = &mut self.crew[index];
        let next = match member.health {
            Health::Dead => return,
            Health::Fit if !lethal => Health::Wounded,
            Health::Fit | Health::Wounded => Health::Dead,
        };
        member.health = next;
        events.push(Event::CrewHurt {
            ship: self.id,
            member: index,
            role: member.role,
            health: next,
        });
    }

    fn step_attitude(&mut self, dt: f64) {
        let authority = if self.can_steer() {
            0.25 + 0.75 * self.output(ModuleKind::Thrusters)
        } else {
            0.0
        };
        let max_acc = self.spec.turn_acceleration * authority;
        let max_rate = self.spec.turn_rate * authority.sqrt();
        self.torque = DVec3::ZERO;
        if max_acc > 0.0 && self.controls.heading.length_squared() > 0.5 {
            let goal = look_rotation(self.controls.heading.normalize(), self.controls.up);
            let mut error = goal * self.rot.inverse();
            if error.w < 0.0 {
                error = -error;
            }
            let (axis, angle) = error.to_axis_angle();
            // Fastest rate from which the turn can still be stopped on target.
            let rate = (2.0 * max_acc * 0.7 * angle).sqrt().min(angle / dt * 0.2);
            let change = axis * rate.min(max_rate) - self.spin;
            let push = change.clamp_length_max(max_acc * dt);
            self.spin += push;
            self.torque = self.rot.inverse() * push / (self.spec.turn_acceleration * dt);
        }
        self.rot = (DQuat::from_scaled_axis(self.spin * dt) * self.rot).normalize();
    }

    fn step_thrust(&mut self, dt: f64) {
        let steer = self.can_steer();
        let limit = self.spec.thrust_g(self.controls.throttle);
        let drive = self.thrust() * self.main_power();
        let mut main = if steer && self.delta_v > 0.0 {
            limit * G * drive
        } else {
            0.0
        };
        // An unconscious crew cannot hold the throttle down.
        if self.strain > 1.15 {
            main = main.min(2.0 * G);
        }
        self.burn = (main / (self.spec.max_g * G)).min(1.0);
        let strafe = if steer {
            self.controls.strafe.clamp(DVec3::NEG_ONE, DVec3::ONE)
                * (self.spec.strafe_g
                    * G
                    * self.output(ModuleKind::Thrusters)
                    * self.controls.power.defence())
        } else {
            DVec3::ZERO
        };
        self.acc = self.rot * (DVec3::NEG_Z * main + strafe);
        self.vel += self.acc * dt;
        self.delta_v = (self.delta_v - self.acc.length() * dt).max(0.0);
        for index in 0..self.modules.len() {
            let module = &self.modules[index];
            if module.kind == ModuleKind::Tank && module.integrity < 0.7 {
                let leak = (0.7 - module.integrity) * 0.012 * self.spec.delta_v;
                self.delta_v = (self.delta_v - leak * dt).max(0.0);
            }
        }
    }

    fn step_heat(&mut self, dt: f64) {
        let goal = if self.controls.radiators_out {
            1.0
        } else {
            0.0
        };
        self.radiators += (goal - self.radiators).clamp(-dt / 3.0, dt / 3.0);
        if self.core == Core::Online {
            self.heat += (0.004 + 0.022 * self.burn) * dt;
        }
        let panels = self.radiators * self.output(ModuleKind::Radiator);
        let reject = 0.12 + 0.88 * panels * self.spec.fit.cooling.output();
        if self.spec.fit.bay == Bay::Sink {
            self.step_sink(dt, panels);
        }
        self.heat = (self.heat - 0.05 * self.heat * reject * dt).clamp(0.0, 1.5);
        if self.heat > 1.0 {
            for module in &mut self.modules {
                if module.kind == ModuleKind::Reactor && module.integrity > 0.25 {
                    module.integrity -= (self.heat - 1.0) * 0.05 * dt;
                }
            }
        }
    }

    /// The sink fills quickly while asked to, and gives the heat back once the radiators can
    /// take it.
    fn step_sink(&mut self, dt: f64, panels: f64) {
        if self.controls.use_bay {
            let taken = (0.09 * dt).min(SINK_ROOM - self.sunk).min(self.heat);
            self.heat -= taken;
            self.sunk += taken;
        } else if self.heat < 0.45 {
            let given = (0.012 * panels * dt).min(self.sunk);
            self.sunk -= given;
            self.heat += given;
        }
    }

    fn step_atmosphere(&mut self, dt: f64) {
        let goal = if self.controls.vented {
            0.0
        } else {
            self.life_support()
        };
        let rate = if self.controls.vented { 0.2 } else { 0.05 };
        self.atmosphere += (goal - self.atmosphere).clamp(-rate * dt, rate * dt);
    }

    /// The hull comes apart, from the part named by `cause`.
    pub fn blow_up(&mut self, cause: Loss, events: &mut Vec<Event>) {
        if self.destroyed {
            return;
        }
        self.destroyed = true;
        self.lost_to = Some(cause);
        events.push(Event::ShipDestroyed {
            ship: self.id,
            cause,
        });
    }

    /// Applies damage and its direct consequences: leaks, breaches and magazine explosions.
    pub fn damage_module(
        &mut self,
        index: usize,
        amount: f64,
        rng: &mut Rng,
        events: &mut Vec<Event>,
    ) {
        let cooling = self.spec.fit.cooling;
        let module = &mut self.modules[index];
        if module.integrity <= 0.0 || amount <= 0.0 {
            return;
        }
        let before = module.state();
        let mut harm = amount / module.kind.toughness();
        if module.kind == ModuleKind::Radiator {
            harm *= cooling.harm();
            if cooling.frailty() > 0.0 && rng.chance(cooling.frailty() * amount.min(1.0)) {
                harm = 1.0;
            }
        }
        module.integrity = (module.integrity - harm).max(0.0);
        let after = module.state();
        let kind = module.kind;
        if before != after {
            events.push(Event::ModuleDamaged {
                ship: self.id,
                module: index,
                state: after,
            });
        }
        if after != ModuleState::Destroyed {
            return;
        }
        match kind {
            ModuleKind::Reactor if self.core == Core::Online => {
                if rng.chance(0.6) {
                    self.core = Core::Breaching(BREACH_SECONDS);
                    events.push(Event::CoreBreaching { ship: self.id });
                } else {
                    self.core = Core::Offline;
                    events.push(Event::CoreEjected { ship: self.id });
                }
            }
            ModuleKind::Magazine => {
                let loaded = self.racks();
                let magazines = self.spec.modules_of(ModuleKind::Magazine).count();
                self.torpedoes.lose(1.0 / magazines as f64);
                // Fire and fragments can still cook off what a projectile missed.
                if rng.chance(0.45 * loaded) {
                    self.blow_up(Loss::Magazine, events);
                }
            }
            ModuleKind::Reactor
            | ModuleKind::Bridge
            | ModuleKind::Engineering
            | ModuleKind::Quarters
            | ModuleKind::Drive
            | ModuleKind::Tank
            | ModuleKind::Sensors
            | ModuleKind::Thrusters
            | ModuleKind::Radiator
            | ModuleKind::Pdc
            | ModuleKind::Railgun
            | ModuleKind::Tube
            | ModuleKind::Special
            | ModuleKind::Hangar => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::spec::{ShipClass, spec};
    use super::*;

    fn ship(class: ShipClass) -> Ship {
        Ship::new(
            ShipId(0),
            Arc::new(spec(class).clone()),
            "Teste".into(),
            0,
            DVec3::ZERO,
        )
    }

    fn run(ship: &mut Ship, seconds: f64) -> Vec<Event> {
        let (mut rng, mut events) = (Rng::new(1), Vec::new());
        for _ in 0..(seconds * 60.0) as usize {
            ship.step(1.0 / 60.0, &mut rng, &mut events);
        }
        events
    }

    #[test]
    fn every_class_flips_and_settles() {
        for class in ShipClass::ALL {
            let mut ship = ship(class);
            ship.controls.heading = DVec3::Z;
            run(&mut ship, 25.0);
            let error = ship.forward().angle_between(DVec3::Z);
            assert!(error < 0.01, "{class:?} is {error} rad off");
            assert!(ship.spin.length() < 0.01, "{class:?} still spinning");
        }
    }

    #[test]
    fn thrusters_push_to_start_a_turn_and_again_to_stop_it() {
        let mut ship = ship(ShipClass::Gibraltar);
        ship.controls.heading = DVec3::X;
        let (mut left, mut right) = (0, 0);
        for _ in 0..600 {
            ship.step(1.0 / 60.0, &mut Rng::new(1), &mut Vec::new());
            left += usize::from(ship.torque.y > 0.5);
            right += usize::from(ship.torque.y < -0.5);
        }
        assert!(left > 10 && right > 10, "{left} against {right}");
        assert!(ship.torque.length() < 0.05, "still firing after settling");
    }

    #[test]
    fn throttle_past_cruise_reaches_the_structural_limit() {
        let spec = spec(ShipClass::Danu);
        assert!((spec.thrust_g(1.0) - spec.cruise_g).abs() < 1e-9);
        assert!((spec.thrust_g(2.0) - spec.max_g).abs() < 1e-9);
        assert!((spec.thrust_g(9.0) - spec.max_g).abs() < 1e-9);
        assert!(spec.thrust_g(-1.0).abs() < 1e-9);
    }

    #[test]
    fn momentum_is_kept_when_the_drive_stops() {
        let mut ship = ship(ShipClass::Gibraltar);
        ship.controls.throttle = 1.0;
        run(&mut ship, 10.0);
        let speed = ship.vel.length();
        // A little more than cruise, for the propellant already gone.
        let steady = ship.spec.cruise_g * G * 10.0;
        assert!(
            (1.0..1.02).contains(&(speed / steady)),
            "{speed} of {steady}"
        );
        ship.controls.throttle = 0.0;
        run(&mut ship, 10.0);
        assert!((ship.vel.length() - speed).abs() < 1e-6);
    }

    #[test]
    fn burning_spends_delta_v_until_dry() {
        let mut ship = ship(ShipClass::Gibraltar);
        ship.delta_v = 100.0;
        ship.controls.throttle = 1.0;
        run(&mut ship, 10.0);
        assert!(ship.delta_v <= 0.0);
        assert!(ship.vel.length() < 101.0);
    }

    #[test]
    fn sustained_hard_burn_hurts_the_crew() {
        let mut ship = ship(ShipClass::Artemis);
        ship.controls.throttle = 2.0;
        let events = run(&mut ship, 60.0);
        assert!(events.iter().any(|e| matches!(e, Event::CrewHurt { .. })));
    }

    #[test]
    fn dead_drive_gives_no_thrust() {
        let mut ship = ship(ShipClass::Danu);
        let drive = ship
            .spec
            .modules_of(ModuleKind::Drive)
            .next()
            .expect("drive");
        ship.modules[drive].integrity = 0.0;
        ship.controls.throttle = 1.0;
        run(&mut ship, 5.0);
        assert!(ship.vel.length() < 1e-9);
    }

    #[test]
    fn breach_destroys_the_ship_unless_the_core_is_ejected() {
        for eject in [false, true] {
            let mut ship = ship(ShipClass::Gibraltar);
            for member in &mut ship.crew {
                if member.role == Role::Engineer {
                    member.health = Health::Dead;
                }
            }
            ship.core = Core::Breaching(BREACH_SECONDS);
            ship.controls.eject_core = eject;
            run(&mut ship, BREACH_SECONDS + 1.0);
            assert_eq!(ship.destroyed, !eject);
        }
    }

    #[test]
    fn fires_need_air() {
        for (vented, burns) in [(true, false), (false, true)] {
            let mut ship = ship(ShipClass::Gibraltar);
            ship.atmosphere = if vented { 0.0 } else { 1.0 };
            ship.controls.vented = vented;
            for member in &mut ship.crew {
                if member.role == Role::Engineer {
                    member.health = Health::Dead;
                }
            }
            ship.modules[0].fire = 0.4;
            run(&mut ship, 5.0);
            assert_eq!(ship.modules[0].fire > 0.0, burns);
        }
    }

    #[test]
    fn folded_radiators_cook_the_ship() {
        let mut open = ship(ShipClass::Adriatic);
        let mut folded = ship(ShipClass::Adriatic);
        for ship in [&mut open, &mut folded] {
            ship.controls.throttle = 1.0;
        }
        folded.controls.radiators_out = false;
        run(&mut open, 60.0);
        run(&mut folded, 60.0);
        assert!(folded.heat > open.heat * 1.5);
    }

    #[test]
    fn engineers_follow_the_repair_focus() {
        for (focus, first) in [
            (RepairFocus::Mobility, ModuleKind::Drive),
            (RepairFocus::Weapons, ModuleKind::Railgun),
            (RepairFocus::Survival, ModuleKind::Engineering),
        ] {
            let mut ship = ship(ShipClass::Gibraltar);
            ship.controls.repair_focus = focus;
            for module in &mut ship.modules {
                if matches!(
                    module.kind,
                    ModuleKind::Drive | ModuleKind::Railgun | ModuleKind::Engineering
                ) {
                    module.integrity = 0.4;
                }
            }
            // Time to walk there and get something done.
            run(&mut ship, 7.0);
            let best = ship
                .modules
                .iter()
                .filter(|module| module.integrity < 0.9)
                .max_by(|a, b| a.integrity.total_cmp(&b.integrity))
                .expect("something was broken");
            assert!(best.integrity > 0.42, "{focus:?}: nobody worked");
            assert_eq!(best.kind, first, "{focus:?}");
        }
    }

    #[test]
    fn someone_takes_the_helm_when_pilots_die() {
        let mut ship = ship(ShipClass::Gibraltar);
        for member in &mut ship.crew {
            if member.role == Role::Pilot {
                member.health = Health::Dead;
            }
        }
        let events = run(&mut ship, RELIEF_SECONDS + 1.0);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::HelmRelieved { .. }))
        );
        assert!(ship.can_steer());
    }
}
