//! One ship: flight, crew, power, heat and damage control. No hit points anywhere: a ship is
//! the sum of its modules and the people running them.

use super::damage::Weapon;
use super::math::{G, Rng, look_rotation};
use super::mission::Fate;
use super::spec::{ModuleKind, Role, ShipSpec};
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
    pub position: DVec3,
    pub health: Health,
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

/// What the pilot, human or not, is asking for.
#[derive(Debug, Clone)]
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
            pdc_mode: PdcMode::Defend,
            pdc_aim: None,
            drop_decoy: false,
            radiators_out: true,
            vented: true,
            eject_core: false,
            retreat: false,
            repair_focus: RepairFocus::Balanced,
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
    pub slugs: u32,
    pub torpedoes: u32,
    pub decoys: u32,
    pub decoy_cooldown: f64,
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
            slugs: spec.rail_slugs,
            torpedoes: spec.torpedoes,
            decoys: spec.decoys,
            decoy_cooldown: 0.0,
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
            workshop: 1.0,
            lost_to: None,
            helm_vacant: 0.0,
            spec,
        }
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
        if self.destroyed || self.withdrawn || self.alive_crew() == 0 {
            return false;
        }
        let drive = self.main_power() * self.output(ModuleKind::Drive) > 0.0 && self.delta_v > 0.0;
        let guns =
            self.main_power() > 0.0 && self.slugs > 0 && self.output(ModuleKind::Railgun) > 0.0;
        let tubes = self.power() > 0.0
            && self.torpedoes > 0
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
        let guns = self.output(ModuleKind::Railgun) > 0.0 && self.slugs > 0;
        let tubes = self.output(ModuleKind::Tube) > 0.0
            && self.output(ModuleKind::Magazine) > 0.0
            && self.torpedoes > 0;
        let toothless = !(guns || tubes || self.spec.is_civilian());
        toothless || self.alive_crew() * 3 < self.crew.len()
    }

    /// Restocks a share of every consumable and patches what can still be patched.
    pub fn resupply(&mut self, share: f64) {
        if self.destroyed {
            return;
        }
        let top_up = |now: u32, full: u32| full.min(now + (f64::from(full) * share).ceil() as u32);
        self.slugs = top_up(self.slugs, self.spec.rail_slugs);
        self.torpedoes = top_up(self.torpedoes, self.spec.torpedoes);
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
            self.strain -= (BEARABLE - load) * 0.008 * dt;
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
        let drive = self.output(ModuleKind::Drive) * self.main_power();
        let mut main = if steer && self.delta_v > 0.0 {
            limit * G * drive
        } else {
            0.0
        };
        // An unconscious crew cannot hold the throttle down.
        if self.strain > 1.15 {
            main = main.min(2.0 * G);
        }
        self.burn = main / (self.spec.max_g * G);
        let strafe = if steer {
            self.controls.strafe.clamp(DVec3::NEG_ONE, DVec3::ONE)
                * (self.spec.strafe_g * G * self.output(ModuleKind::Thrusters))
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
        let reject = 0.12 + 0.88 * self.radiators * self.output(ModuleKind::Radiator);
        self.heat = (self.heat - 0.05 * self.heat * reject * dt).clamp(0.0, 1.5);
        if self.heat > 1.0 {
            for module in &mut self.modules {
                if module.kind == ModuleKind::Reactor && module.integrity > 0.25 {
                    module.integrity -= (self.heat - 1.0) * 0.05 * dt;
                }
            }
        }
    }

    fn step_atmosphere(&mut self, dt: f64) {
        let goal = if self.controls.vented { 0.0 } else { 1.0 };
        let rate = if self.controls.vented { 0.2 } else { 0.05 };
        self.atmosphere += (goal - self.atmosphere).clamp(-rate * dt, rate * dt);
    }

    fn step_damage_control(&mut self, dt: f64, rng: &mut Rng, events: &mut Vec<Event>) {
        let engineers = self
            .crew
            .iter()
            .filter(|c| c.role == Role::Engineer)
            .map(|c| match c.health {
                Health::Fit => 1.0,
                Health::Wounded => 0.4,
                Health::Dead => 0.0,
            })
            .sum::<f64>();
        let workshop = 0.4 + 0.6 * self.output(ModuleKind::Engineering);
        let pressure = 0.6 + 0.4 * self.atmosphere;
        let load = (1.0 - (self.acc.length() / G - 4.0).max(0.0) * 0.25).max(0.0);
        let mut effort = engineers * workshop * pressure * load * self.workshop;

        for index in 0..self.modules.len() {
            if self.modules[index].fire <= 0.0 {
                continue;
            }
            let fight = effort.min(1.5);
            effort -= fight;
            let module = &mut self.modules[index];
            let growth = if self.atmosphere > 0.25 { 0.07 } else { -0.5 };
            module.fire = (module.fire + (growth - 0.09 * fight) * dt).clamp(0.0, 1.0);
            let burning = module.fire;
            self.damage_module(index, burning * 1.6 * dt, rng, events);
            for member in 0..self.crew.len() {
                if self.crew[member].station == index && rng.chance(burning * 0.03 * dt) {
                    self.hurt(member, false, events);
                }
            }
        }

        // Repairs go to one module at a time, most important first.
        let job = self
            .modules
            .iter()
            .enumerate()
            .filter(|(_, m)| m.integrity < 0.7 && m.fire <= 0.0)
            .filter(|(_, m)| m.integrity > 0.0 || !m.kind.is_external())
            .filter(|(_, m)| m.kind != ModuleKind::Reactor || m.integrity > 0.0)
            .min_by_key(|(_, m)| repair_priority(m.kind, self.controls.repair_focus))
            .map(|(index, _)| index);
        if let Some(index) = job
            && effort > 0.0
        {
            let before = self.modules[index].state();
            let toughness = self.modules[index].kind.toughness();
            self.modules[index].integrity += effort * 0.35 / toughness * dt;
            let after = self.modules[index].state();
            if before != after {
                events.push(Event::ModuleRepaired {
                    ship: self.id,
                    module: index,
                    state: after,
                });
            }
        }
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
        let module = &mut self.modules[index];
        if module.integrity <= 0.0 || amount <= 0.0 {
            return;
        }
        let before = module.state();
        module.integrity = (module.integrity - amount / module.kind.toughness()).max(0.0);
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
                let loaded = f64::from(self.torpedoes) / f64::from(self.spec.torpedoes);
                let magazines = self.spec.modules_of(ModuleKind::Magazine).count() as u32;
                self.torpedoes -= self.torpedoes / magazines;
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
            | ModuleKind::Tube => {}
        }
    }
}

fn repair_priority(kind: ModuleKind, focus: RepairFocus) -> u8 {
    let favoured = match focus {
        RepairFocus::Balanced => false,
        RepairFocus::Mobility => matches!(
            kind,
            ModuleKind::Drive | ModuleKind::Thrusters | ModuleKind::Tank | ModuleKind::Bridge
        ),
        RepairFocus::Weapons => matches!(
            kind,
            ModuleKind::Railgun
                | ModuleKind::Pdc
                | ModuleKind::Tube
                | ModuleKind::Magazine
                | ModuleKind::Sensors
        ),
        RepairFocus::Survival => matches!(
            kind,
            ModuleKind::Reactor
                | ModuleKind::Radiator
                | ModuleKind::Quarters
                | ModuleKind::Engineering
        ),
    };
    let rank = match kind {
        ModuleKind::Reactor => 0,
        ModuleKind::Drive => 1,
        ModuleKind::Bridge => 2,
        ModuleKind::Thrusters => 3,
        ModuleKind::Tank => 4,
        ModuleKind::Pdc => 5,
        ModuleKind::Railgun => 6,
        ModuleKind::Magazine => 7,
        ModuleKind::Tube => 8,
        ModuleKind::Sensors => 9,
        ModuleKind::Engineering => 10,
        ModuleKind::Radiator => 11,
        ModuleKind::Quarters => 12,
    };
    if favoured { rank } else { rank + 20 }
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
        assert!((speed - ship.spec.cruise_g * G * 10.0).abs() < 1.0);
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
            run(&mut ship, 3.0);
            for module in &ship.modules {
                let fixed = module.integrity > 0.4 && module.integrity < 0.9;
                assert_eq!(
                    fixed,
                    module.kind == first,
                    "{focus:?} worked on {:?}",
                    module.kind
                );
            }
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
