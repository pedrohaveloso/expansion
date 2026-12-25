//! Factions, ship classes and the layout of everything that can break inside a hull.
//!
//! Ship space: nose at -Z, stern at +Z, +Y dorsal, metres. Decks are stacked along Z, so
//! thrust gravity points to the stern.

use super::math::Box3;
use bevy::math::DVec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Faction {
    Meridian,
    Vesper,
    Rings,
}

impl Faction {
    pub const ALL: [Self; 3] = [Self::Meridian, Self::Vesper, Self::Rings];

    pub fn name(self) -> &'static str {
        match self {
            Self::Meridian => "Pacto Meridiano",
            Self::Vesper => "Diretório Vésper",
            Self::Rings => "Comuna dos Anéis",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Meridian => {
                "Terra e Luna. Cascos largos, escudo de proa espesso e muita defesa de ponto."
            }
            Self::Vesper => {
                "Cidades aerostáticas de Vênus. Naves esguias, rápidas e com o melhor canhão."
            }
            Self::Rings => {
                "Luas e estaleiros de Saturno. Treliça e tanques à mostra, porões cheios de torpedos."
            }
        }
    }

    pub fn ship_names(self) -> &'static [&'static str] {
        match self {
            Self::Meridian => &[
                "Aurora Austral",
                "Linha do Equador",
                "Maré Alta",
                "Farol da Barra",
                "Vento Sul",
                "Pedra do Sino",
                "Meio-Dia",
                "Serra Azul",
                "Horizonte Largo",
                "Boa Travessia",
            ],
            Self::Vesper => &[
                "Estrela da Tarde",
                "Lâmina Âmbar",
                "Nono Decreto",
                "Alto Vento",
                "Véu de Enxofre",
                "Última Palavra",
                "Chuva Seca",
                "Segunda Vontade",
                "Brilho Frio",
                "Regra de Ouro",
            ],
            Self::Rings => &[
                "Pão e Gelo",
                "Dona da Poeira",
                "Sem Patrão",
                "Turno da Noite",
                "Remendo Bom",
                "Conta Paga",
                "Café Requentado",
                "Volta e Meia",
                "Mão Suja",
                "Ninguém Manda",
            ],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ShipClass {
    Aurora,
    Equinox,
    Penumbra,
    Twilight,
    Eclipse,
    Solstice,
    Apogee,
    Zenith,
    Needle,
    Dagger,
    Stiletto,
    Sabre,
    Lance,
    Halberd,
    Scimitar,
    Greatsword,
    Spark,
    Gravel,
    Prospector,
    Hammer,
    Swarm,
    Windlass,
    Monsoon,
    Hive,
    /// Unarmed ore carrier.
    Hauler,
    /// Armed depot; it turns but does not travel.
    Depot,
}

impl ShipClass {
    pub const ALL: [Self; 24] = [
        Self::Aurora,
        Self::Equinox,
        Self::Penumbra,
        Self::Twilight,
        Self::Eclipse,
        Self::Solstice,
        Self::Apogee,
        Self::Zenith,
        Self::Needle,
        Self::Dagger,
        Self::Stiletto,
        Self::Sabre,
        Self::Lance,
        Self::Halberd,
        Self::Scimitar,
        Self::Greatsword,
        Self::Spark,
        Self::Gravel,
        Self::Prospector,
        Self::Hammer,
        Self::Swarm,
        Self::Windlass,
        Self::Monsoon,
        Self::Hive,
    ];

    /// Combat classes plus the ones only missions use.
    pub const EVERY: [Self; 26] = [
        Self::Aurora,
        Self::Equinox,
        Self::Penumbra,
        Self::Twilight,
        Self::Eclipse,
        Self::Solstice,
        Self::Apogee,
        Self::Zenith,
        Self::Needle,
        Self::Dagger,
        Self::Stiletto,
        Self::Sabre,
        Self::Lance,
        Self::Halberd,
        Self::Scimitar,
        Self::Greatsword,
        Self::Spark,
        Self::Gravel,
        Self::Prospector,
        Self::Hammer,
        Self::Swarm,
        Self::Windlass,
        Self::Monsoon,
        Self::Hive,
        Self::Hauler,
        Self::Depot,
    ];

    /// Classes of a faction, smallest first.
    pub fn of(faction: Faction) -> [Self; 8] {
        match faction {
            Faction::Meridian => [
                Self::Aurora,
                Self::Equinox,
                Self::Penumbra,
                Self::Twilight,
                Self::Eclipse,
                Self::Solstice,
                Self::Apogee,
                Self::Zenith,
            ],
            Faction::Vesper => [
                Self::Needle,
                Self::Dagger,
                Self::Stiletto,
                Self::Sabre,
                Self::Lance,
                Self::Halberd,
                Self::Scimitar,
                Self::Greatsword,
            ],
            Faction::Rings => [
                Self::Spark,
                Self::Gravel,
                Self::Prospector,
                Self::Hammer,
                Self::Swarm,
                Self::Windlass,
                Self::Monsoon,
                Self::Hive,
            ],
        }
    }

    /// Backbone of a faction's fleet: light, second light or medium, heavy and capital.
    pub fn core(faction: Faction) -> [Self; 4] {
        match faction {
            Faction::Meridian => [Self::Equinox, Self::Twilight, Self::Solstice, Self::Zenith],
            Faction::Vesper => [
                Self::Dagger,
                Self::Stiletto,
                Self::Halberd,
                Self::Greatsword,
            ],
            Faction::Rings => [Self::Gravel, Self::Prospector, Self::Monsoon, Self::Hive],
        }
    }

    /// Size band, for fair match-ups: 0 light, 1 heavy, 2 capital.
    pub fn tier(self) -> u8 {
        match self {
            Self::Aurora
            | Self::Equinox
            | Self::Needle
            | Self::Dagger
            | Self::Stiletto
            | Self::Spark
            | Self::Gravel
            | Self::Prospector => 0,
            Self::Penumbra
            | Self::Twilight
            | Self::Eclipse
            | Self::Solstice
            | Self::Sabre
            | Self::Lance
            | Self::Halberd
            | Self::Scimitar
            | Self::Hammer
            | Self::Swarm
            | Self::Windlass
            | Self::Monsoon
            | Self::Hauler => 1,
            Self::Apogee | Self::Zenith | Self::Greatsword | Self::Hive | Self::Depot => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModuleKind {
    Bridge,
    Engineering,
    Quarters,
    Reactor,
    Drive,
    Tank,
    Magazine,
    Sensors,
    Thrusters,
    Radiator,
    Pdc,
    Railgun,
    Tube,
}

impl ModuleKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Bridge => "Ponte",
            Self::Engineering => "Controle de avarias",
            Self::Quarters => "Suporte de vida",
            Self::Reactor => "Reator",
            Self::Drive => "Motor principal",
            Self::Tank => "Tanque de propelente",
            Self::Magazine => "Paiol de torpedos",
            Self::Sensors => "Sensores",
            Self::Thrusters => "Propulsores de manobra",
            Self::Radiator => "Radiador",
            Self::Pdc => "Canhão de defesa",
            Self::Railgun => "Railgun",
            Self::Tube => "Tubo de torpedo",
        }
    }

    /// Grammatical gender of `name`, for messages that agree with it.
    pub fn is_feminine(self) -> bool {
        match self {
            Self::Bridge | Self::Railgun => true,
            Self::Engineering
            | Self::Quarters
            | Self::Reactor
            | Self::Drive
            | Self::Tank
            | Self::Magazine
            | Self::Sensors
            | Self::Thrusters
            | Self::Radiator
            | Self::Pdc
            | Self::Tube => false,
        }
    }

    /// `Sensores` and `Propulsores de manobra` take plural agreement.
    pub fn is_plural(self) -> bool {
        match self {
            Self::Sensors | Self::Thrusters => true,
            Self::Bridge
            | Self::Engineering
            | Self::Quarters
            | Self::Reactor
            | Self::Drive
            | Self::Tank
            | Self::Magazine
            | Self::Radiator
            | Self::Pdc
            | Self::Railgun
            | Self::Tube => false,
        }
    }

    /// Damage absorbed from intact to destroyed. A defence cannon round deals about 1.
    pub fn toughness(self) -> f64 {
        match self {
            Self::Bridge | Self::Engineering | Self::Quarters => 34.0,
            Self::Reactor => 60.0,
            Self::Drive => 52.0,
            Self::Tank => 30.0,
            Self::Magazine => 32.0,
            Self::Sensors | Self::Thrusters => 10.0,
            Self::Radiator => 14.0,
            Self::Pdc => 11.0,
            Self::Railgun => 26.0,
            Self::Tube => 16.0,
        }
    }

    /// Equivalent armour in millimetres lost by a projectile per metre travelled inside.
    pub fn density(self) -> f64 {
        match self {
            Self::Reactor | Self::Drive => 40.0,
            Self::Railgun | Self::Magazine | Self::Tube => 25.0,
            Self::Tank => 14.0,
            Self::Pdc | Self::Thrusters | Self::Sensors => 12.0,
            Self::Bridge | Self::Engineering | Self::Quarters | Self::Radiator => 6.0,
        }
    }

    /// Mounted outside the armour: hit directly, and lost for good once destroyed.
    pub fn is_external(self) -> bool {
        match self {
            Self::Radiator | Self::Pdc | Self::Sensors | Self::Thrusters | Self::Drive => true,
            Self::Bridge
            | Self::Engineering
            | Self::Quarters
            | Self::Reactor
            | Self::Tank
            | Self::Magazine
            | Self::Railgun
            | Self::Tube => false,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ModuleSpec {
    pub kind: ModuleKind,
    pub shape: Box3,
}

#[derive(Debug, Clone, Copy)]
pub struct HullVolume {
    pub shape: Box3,
    pub armor_mm: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Pilot,
    Gunner,
    Engineer,
    Sensors,
}

impl Role {
    pub fn name(self) -> &'static str {
        match self {
            Self::Pilot => "Piloto",
            Self::Gunner => "Artilheiro",
            Self::Engineer => "Engenheiro",
            Self::Sensors => "Operador de sensores",
        }
    }

    /// Department, which reads the same for anyone.
    pub fn department(self) -> &'static str {
        match self {
            Self::Pilot => "pilotagem",
            Self::Gunner => "artilharia",
            Self::Engineer => "engenharia",
            Self::Sensors => "sensores",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CrewSpec {
    pub role: Role,
    pub station: usize,
    pub position: DVec3,
}

/// A weapon bolted to the module with the given index.
#[derive(Debug, Clone, Copy)]
pub struct Mount {
    pub module: usize,
    pub position: DVec3,
    /// Centre of the firing arc.
    pub axis: DVec3,
    /// Half angle of the firing arc, radians.
    pub arc: f64,
    /// Distance from `position` to the end of the barrel.
    pub reach: f64,
}

impl Mount {
    /// End of the barrel when the weapon points along `aim`, in ship space.
    pub fn muzzle(&self, aim: DVec3) -> DVec3 {
        self.position + aim * self.reach
    }

    pub fn is_turret(&self) -> bool {
        self.arc > 1.0
    }
}

#[derive(Debug, Clone)]
pub struct ShipSpec {
    pub class: ShipClass,
    pub faction: Faction,
    pub name: &'static str,
    pub role: &'static str,
    pub length: f64,
    /// Radius of the sphere enclosing the ship, for broad collision checks.
    pub radius: f64,
    pub cruise_g: f64,
    pub max_g: f64,
    pub strafe_g: f64,
    /// rad/s²
    pub turn_acceleration: f64,
    /// rad/s
    pub turn_rate: f64,
    /// m/s
    pub delta_v: f64,
    pub pdc_rounds: u32,
    pub rail_reload: f64,
    pub rail_slugs: u32,
    pub torpedoes: u32,
    pub tube_reload: f64,
    pub decoys: u32,
    pub hull: Vec<HullVolume>,
    pub modules: Vec<ModuleSpec>,
    pub crew: Vec<CrewSpec>,
    pub pdcs: Vec<Mount>,
    pub railguns: Vec<Mount>,
    pub tubes: Vec<Mount>,
}

impl ShipSpec {
    pub fn names(&self) -> &'static [&'static str] {
        match self.class {
            ShipClass::Hauler => &[
                "Boa Carga",
                "Formiga",
                "Frete Certo",
                "Vagarosa",
                "Dona Benta",
                "Estrada Longa",
            ],
            ShipClass::Depot => &[
                "Entreposto Nove",
                "Porto Seco",
                "Doca Alta",
                "Posto Avançado",
            ],
            _ => self.faction.ship_names(),
        }
    }

    /// Cargo ships neither fight nor take orders.
    pub fn is_civilian(&self) -> bool {
        self.class == ShipClass::Hauler
    }

    /// Acceleration commanded by a throttle setting; see `Controls::throttle`.
    pub fn thrust_g(&self, throttle: f64) -> f64 {
        let cruise = throttle.clamp(0.0, 1.0);
        let push = (throttle - 1.0).clamp(0.0, 1.0);
        self.cruise_g * cruise + (self.max_g - self.cruise_g) * push
    }

    /// Whether some railgun can fire without pointing the whole ship.
    pub fn has_turrets(&self) -> bool {
        self.railguns.iter().any(Mount::is_turret)
    }

    pub fn modules_of(&self, kind: ModuleKind) -> impl Iterator<Item = usize> + '_ {
        self.modules
            .iter()
            .enumerate()
            .filter(move |(_, module)| module.kind == kind)
            .map(|(index, _)| index)
    }
}

/// Collects modules while a class is being described.
struct Layout {
    hull: Vec<HullVolume>,
    modules: Vec<ModuleSpec>,
    crew: Vec<CrewSpec>,
    pdcs: Vec<Mount>,
    railguns: Vec<Mount>,
    tubes: Vec<Mount>,
}

impl Layout {
    fn new() -> Self {
        Self {
            hull: Vec::new(),
            modules: Vec::new(),
            crew: Vec::new(),
            pdcs: Vec::new(),
            railguns: Vec::new(),
            tubes: Vec::new(),
        }
    }

    fn hull(&mut self, center: [f64; 3], half: [f64; 3], armor_mm: f64) {
        self.hull.push(HullVolume {
            shape: Box3::new(center.into(), half.into()),
            armor_mm,
        });
    }

    fn module(&mut self, kind: ModuleKind, center: [f64; 3], half: [f64; 3]) -> usize {
        self.modules.push(ModuleSpec {
            kind,
            shape: Box3::new(center.into(), half.into()),
        });
        self.modules.len() - 1
    }

    fn mirrored(&mut self, kind: ModuleKind, center: [f64; 3], half: [f64; 3]) {
        self.module(kind, center, half);
        self.module(kind, [-center[0], center[1], center[2]], half);
    }

    /// Seats `roles` in two rows inside a module.
    fn crew(&mut self, station: usize, roles: &[Role]) {
        let shape = self.modules[station].shape;
        let columns = roles.len().div_ceil(2);
        for (seat, &role) in roles.iter().enumerate() {
            let column = (seat / 2) as f64 + 0.5;
            let x = (column / columns as f64 * 2.0 - 1.0) * shape.half.x * 0.8;
            let y = if seat % 2 == 0 { 0.45 } else { -0.45 } * shape.half.y;
            self.crew.push(CrewSpec {
                role,
                station,
                position: shape.center + DVec3::new(x, y, 0.0),
            });
        }
    }

    fn pdc(&mut self, position: [f64; 3], axis: [f64; 3]) {
        let axis = DVec3::from(axis).normalize();
        let position = DVec3::from(position);
        let module = self.module(
            ModuleKind::Pdc,
            (position + axis * 0.9).into(),
            [1.3, 1.3, 1.3],
        );
        self.pdcs.push(Mount {
            module,
            position,
            axis,
            arc: 100f64.to_radians(),
            reach: 3.6,
        });
    }

    fn railgun(&mut self, breech: [f64; 3], half: [f64; 3], muzzle: [f64; 3], arc_degrees: f64) {
        let module = self.module(ModuleKind::Railgun, breech, half);
        self.railguns.push(Mount {
            module,
            position: muzzle.into(),
            axis: DVec3::NEG_Z,
            arc: arc_degrees.to_radians(),
            // Turret barrels are modelled 13.8 m long; keel guns end at `position`.
            reach: if arc_degrees > 60.0 { 13.8 } else { 0.0 },
        });
    }

    fn tube(&mut self, center: [f64; 3], half: [f64; 3], muzzle: [f64; 3], axis: [f64; 3]) {
        let module = self.module(ModuleKind::Tube, center, half);
        self.tubes.push(Mount {
            module,
            position: muzzle.into(),
            axis: DVec3::from(axis).normalize(),
            arc: 0.0,
            reach: 0.0,
        });
    }
}

/// Load the bow and stern may feel in a steady turn, m/s². About 5 g.
const TIP_LOAD: f64 = 49.0;
/// Load they may feel while the turn starts or stops, m/s². About 3 g.
const TIP_JERK: f64 = 30.0;

/// Fastest turn, rad/s, before the ends of a hull of this length exceed `TIP_LOAD`.
fn turn_rate(length: f64, agility: f64) -> f64 {
    (TIP_LOAD / (length / 2.0)).sqrt() * agility
}

/// Angular acceleration, rad/s², that keeps the ends within `TIP_JERK`.
fn turn_acceleration(length: f64, agility: f64) -> f64 {
    TIP_JERK / (length / 2.0) * agility
}

pub fn spec(class: ShipClass) -> ShipSpec {
    match class {
        ShipClass::Equinox => equinox(),
        ShipClass::Twilight => twilight(),
        ShipClass::Zenith => zenith(),
        ShipClass::Dagger => dagger(),
        ShipClass::Greatsword => greatsword(),
        ShipClass::Gravel => gravel(),
        ShipClass::Hive => hive(),
        ShipClass::Aurora => aurora(),
        ShipClass::Penumbra => penumbra(),
        ShipClass::Eclipse => eclipse(),
        ShipClass::Apogee => apogee(),
        ShipClass::Needle => needle(),
        ShipClass::Sabre => sabre(),
        ShipClass::Lance => lance(),
        ShipClass::Scimitar => scimitar(),
        ShipClass::Spark => spark(),
        ShipClass::Hammer => hammer(),
        ShipClass::Swarm => swarm(),
        ShipClass::Windlass => windlass(),
        ShipClass::Hauler => hauler(),
        ShipClass::Depot => depot(),
        ShipClass::Solstice => solstice(),
        ShipClass::Stiletto => stiletto(),
        ShipClass::Halberd => halberd(),
        ShipClass::Prospector => prospector(),
        ShipClass::Monsoon => monsoon(),
    }
}

use ModuleKind as K;
use Role::{Engineer, Gunner, Pilot, Sensors};

/// Meridian corvette: broad bow shield, four tanks clustered around the spine.
fn equinox() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -28.5], [8.5, 8.5, 2.0], 110.0);
    l.hull([0.0, 0.0, -13.5], [5.5, 5.5, 13.0], 38.0);
    l.hull([0.0, 0.0, 9.0], [8.0, 8.0, 10.0], 26.0);
    l.hull([0.0, 0.0, 23.0], [5.0, 5.0, 4.5], 32.0);
    let bridge = l.module(K::Bridge, [0.0, 0.0, -9.0], [3.4, 3.4, 2.2]);
    let quarters = l.module(K::Quarters, [0.0, 0.0, -3.6], [3.4, 3.4, 2.0]);
    let engineering = l.module(K::Engineering, [0.0, 0.0, 15.8], [2.8, 2.8, 2.0]);
    l.module(K::Reactor, [0.0, 0.0, 22.6], [3.2, 3.2, 3.6]);
    l.module(K::Drive, [0.0, 0.0, 31.0], [3.8, 3.8, 3.6]);
    l.mirrored(K::Tank, [4.9, 4.9, 8.5], [2.4, 2.4, 7.0]);
    l.mirrored(K::Tank, [4.9, -4.9, 8.5], [2.4, 2.4, 7.0]);
    l.module(K::Magazine, [0.0, -2.4, -16.5], [3.2, 1.8, 3.6]);
    l.module(K::Sensors, [0.0, 7.2, -21.0], [0.9, 1.6, 0.9]);
    l.mirrored(K::Thrusters, [6.3, 0.0, -20.0], [0.8, 0.8, 1.0]);
    l.mirrored(K::Thrusters, [5.8, 0.0, 24.0], [0.8, 0.8, 1.0]);
    l.mirrored(K::Radiator, [14.5, 0.0, 9.0], [6.2, 0.25, 7.0]);
    l.railgun([0.0, 3.0, -18.0], [0.9, 0.9, 9.0], [0.0, 3.0, -31.5], 9.0);
    l.tube(
        [3.0, -3.0, -24.0],
        [0.6, 0.6, 3.0],
        [3.0, -3.0, -31.0],
        [0.0, 0.0, -1.0],
    );
    l.tube(
        [-3.0, -3.0, -24.0],
        [0.6, 0.6, 3.0],
        [-3.0, -3.0, -31.0],
        [0.0, 0.0, -1.0],
    );
    l.pdc([0.0, 5.5, -12.5], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -5.5, -12.5], [0.0, -1.0, 0.0]);
    l.pdc([5.5, 0.0, -9.0], [1.0, 0.0, 0.0]);
    l.pdc([-5.5, 0.0, -9.0], [-1.0, 0.0, 0.0]);
    l.pdc([0.0, 5.0, 24.0], [0.0, 1.0, 0.4]);
    l.pdc([0.0, -5.0, 24.0], [0.0, -1.0, 0.4]);
    l.crew(bridge, &[Pilot, Gunner, Sensors, Gunner]);
    l.crew(quarters, &[Pilot, Engineer]);
    l.crew(engineering, &[Engineer, Engineer]);
    ShipSpec {
        class: ShipClass::Equinox,
        faction: Faction::Meridian,
        name: "Equinócio",
        role: "Corveta de escolta",
        length: 66.0,
        radius: 36.0,
        cruise_g: 4.0,
        max_g: 8.0,
        strafe_g: 0.9,
        turn_acceleration: turn_acceleration(66.0, 0.94),
        turn_rate: turn_rate(66.0, 0.94),
        delta_v: 26_000.0,
        pdc_rounds: 2200,
        rail_reload: 5.0,
        rail_slugs: 40,
        torpedoes: 8,
        tube_reload: 5.0,
        decoys: 5,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Meridian cruiser: the same shield-and-cluster logic, scaled up with two turreted railguns.
fn solstice() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -68.0], [17.0, 17.0, 3.5], 190.0);
    l.hull([0.0, 0.0, -36.0], [11.0, 11.0, 28.5], 80.0);
    l.hull([0.0, 0.0, 18.0], [16.0, 16.0, 25.5], 55.0);
    l.hull([0.0, 0.0, 52.5], [10.5, 10.5, 9.0], 70.0);
    let bridge = l.module(K::Bridge, [0.0, 0.0, -28.0], [5.0, 5.0, 3.0]);
    let gunnery = l.module(K::Quarters, [0.0, 0.0, -18.0], [6.0, 6.0, 4.0]);
    let engineering = l.module(K::Engineering, [0.0, 0.0, 34.0], [5.0, 5.0, 3.5]);
    l.module(K::Reactor, [0.0, 0.0, 50.0], [6.5, 6.5, 7.0]);
    l.module(K::Drive, [0.0, 0.0, 69.0], [8.0, 8.0, 7.0]);
    l.mirrored(K::Tank, [9.8, 9.8, 16.0], [4.8, 4.8, 17.0]);
    l.mirrored(K::Tank, [9.8, -9.8, 16.0], [4.8, 4.8, 17.0]);
    l.module(K::Magazine, [0.0, -4.5, -45.0], [6.5, 3.6, 7.5]);
    l.module(K::Sensors, [0.0, 14.0, -55.0], [1.6, 3.0, 1.6]);
    l.mirrored(K::Thrusters, [12.0, 0.0, -56.0], [1.2, 1.2, 1.8]);
    l.mirrored(K::Thrusters, [11.6, 0.0, 56.0], [1.2, 1.2, 1.8]);
    l.mirrored(K::Radiator, [28.0, 0.0, 18.0], [12.0, 0.4, 17.0]);
    l.railgun(
        [0.0, 11.5, -34.0],
        [2.6, 2.4, 4.0],
        [0.0, 13.8, -34.0],
        105.0,
    );
    l.railgun(
        [0.0, -11.5, -34.0],
        [2.6, 2.4, 4.0],
        [0.0, -13.8, -34.0],
        105.0,
    );
    for (x, y) in [(6.5, 5.0), (-6.5, 5.0), (6.5, -5.0), (-6.5, -5.0)] {
        l.tube(
            [x, y, -58.0],
            [0.9, 0.9, 5.5],
            [x, y, -73.0],
            [0.0, 0.0, -1.0],
        );
    }
    for z in [-50.0, -12.0] {
        l.pdc([11.0, 5.0, z], [1.0, 0.4, 0.0]);
        l.pdc([-11.0, 5.0, z], [-1.0, 0.4, 0.0]);
        l.pdc([11.0, -5.0, z], [1.0, -0.4, 0.0]);
        l.pdc([-11.0, -5.0, z], [-1.0, -0.4, 0.0]);
    }
    l.pdc([0.0, 10.5, 53.0], [0.0, 1.0, 0.4]);
    l.pdc([0.0, -10.5, 53.0], [0.0, -1.0, 0.4]);
    l.crew(bridge, &[Pilot, Gunner, Sensors, Gunner, Pilot, Sensors]);
    l.crew(
        gunnery,
        &[Gunner, Gunner, Engineer, Gunner, Engineer, Pilot],
    );
    l.crew(engineering, &[Engineer, Engineer, Engineer, Engineer]);
    ShipSpec {
        class: ShipClass::Solstice,
        faction: Faction::Meridian,
        name: "Solstício",
        role: "Cruzador",
        length: 150.0,
        radius: 80.0,
        cruise_g: 2.5,
        max_g: 5.0,
        strafe_g: 0.4,
        turn_acceleration: turn_acceleration(150.0, 0.94),
        turn_rate: turn_rate(150.0, 0.94),
        delta_v: 22_000.0,
        pdc_rounds: 3000,
        rail_reload: 7.0,
        rail_slugs: 90,
        torpedoes: 20,
        tube_reload: 9.0,
        decoys: 8,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Vesper frigate: a faceted needle built around one long keel gun.
fn stiletto() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -21.0], [2.6, 1.9, 9.0], 48.0);
    l.hull([0.0, 0.0, -3.0], [4.6, 3.3, 9.0], 36.0);
    l.hull([0.0, 0.0, 14.0], [6.6, 4.6, 8.0], 28.0);
    let bridge = l.module(K::Bridge, [0.0, 0.8, -2.0], [2.8, 1.7, 2.4]);
    let engineering = l.module(K::Engineering, [0.0, 0.8, 9.5], [2.6, 2.2, 1.8]);
    l.module(K::Quarters, [0.0, 0.8, 3.6], [2.8, 1.8, 2.2]);
    l.module(K::Reactor, [0.0, 0.4, 16.6], [2.7, 2.7, 3.6]);
    l.module(K::Drive, [0.0, 0.0, 26.0], [3.2, 3.2, 3.6]);
    l.mirrored(K::Tank, [4.7, 0.0, 13.5], [1.6, 2.6, 6.6]);
    l.module(K::Magazine, [0.0, -1.6, 4.4], [2.7, 1.1, 3.0]);
    l.module(K::Sensors, [0.0, 2.8, -15.0], [0.7, 0.9, 1.2]);
    l.mirrored(K::Thrusters, [3.4, 0.0, -13.0], [0.7, 0.6, 1.0]);
    l.mirrored(K::Thrusters, [7.4, 0.0, 19.5], [0.7, 0.6, 1.0]);
    l.module(K::Radiator, [0.0, 10.4, 12.5], [0.2, 5.4, 6.5]);
    l.module(K::Radiator, [0.0, -10.4, 12.5], [0.2, 5.4, 6.5]);
    l.railgun(
        [0.0, -0.5, -17.0],
        [0.8, 0.8, 12.0],
        [0.0, -2.05, -31.0],
        7.0,
    );
    l.tube(
        [2.6, -2.2, -5.0],
        [0.55, 0.55, 3.0],
        [2.6, -2.6, -11.5],
        [0.05, -0.1, -1.0],
    );
    l.tube(
        [-2.6, -2.2, -5.0],
        [0.55, 0.55, 3.0],
        [-2.6, -2.6, -11.5],
        [-0.05, -0.1, -1.0],
    );
    l.pdc([0.0, 3.3, -5.5], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -3.3, -1.0], [0.0, -1.0, 0.0]);
    l.pdc([6.6, 0.0, 9.0], [1.0, 0.0, 0.1]);
    l.pdc([-6.6, 0.0, 9.0], [-1.0, 0.0, 0.1]);
    l.crew(bridge, &[Pilot, Gunner, Sensors, Gunner]);
    l.crew(engineering, &[Engineer, Engineer, Pilot]);
    ShipSpec {
        class: ShipClass::Stiletto,
        faction: Faction::Vesper,
        name: "Estilete",
        role: "Fragata de ataque",
        length: 60.0,
        radius: 32.0,
        cruise_g: 5.0,
        max_g: 10.0,
        strafe_g: 1.1,
        turn_acceleration: turn_acceleration(60.0, 1.10),
        turn_rate: turn_rate(60.0, 1.10),
        delta_v: 30_000.0,
        pdc_rounds: 1900,
        rail_reload: 4.0,
        rail_slugs: 45,
        torpedoes: 6,
        tube_reload: 5.0,
        decoys: 5,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Vesper destroyer: the needle stretched, one keel gun and a dorsal turret.
fn halberd() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -48.0], [5.6, 4.0, 20.0], 95.0);
    l.hull([0.0, 0.0, -8.0], [9.8, 7.0, 20.0], 108.0);
    l.hull([0.0, 0.0, 33.0], [14.0, 9.6, 21.0], 84.0);
    let bridge = l.module(K::Bridge, [0.0, 1.5, -10.0], [5.0, 3.0, 3.0]);
    let quarters = l.module(K::Quarters, [0.0, 1.5, 0.0], [5.5, 3.5, 4.0]);
    let engineering = l.module(K::Engineering, [0.0, 1.5, 21.0], [5.0, 4.0, 3.0]);
    l.module(K::Reactor, [0.0, 0.5, 37.0], [5.8, 5.8, 7.0]);
    l.module(K::Drive, [0.0, 0.0, 61.5], [7.0, 7.0, 7.0]);
    l.mirrored(K::Tank, [10.0, 0.0, 32.0], [3.2, 5.4, 17.0]);
    l.module(K::Magazine, [0.0, -4.0, 6.0], [6.0, 2.2, 7.0]);
    l.module(K::Sensors, [0.0, 5.6, -36.0], [1.3, 1.7, 2.4]);
    l.mirrored(K::Thrusters, [7.0, 0.0, -32.0], [1.1, 1.0, 1.7]);
    l.mirrored(K::Thrusters, [15.2, 0.0, 48.0], [1.1, 1.0, 1.7]);
    l.module(K::Radiator, [0.0, 21.5, 30.0], [0.35, 11.0, 15.0]);
    l.module(K::Radiator, [0.0, -21.5, 30.0], [0.35, 11.0, 15.0]);
    l.railgun(
        [0.0, -1.0, -38.0],
        [1.5, 1.5, 26.0],
        [0.0, -4.3, -66.0],
        6.0,
    );
    l.railgun([0.0, 7.6, -20.0], [2.4, 2.0, 3.6], [0.0, 9.6, -20.0], 100.0);
    for (x, y) in [(6.0, -4.6), (-6.0, -4.6), (6.0, 4.0), (-6.0, 4.0)] {
        l.tube(
            [x, y, -12.0],
            [0.9, 0.9, 5.0],
            [x, y * 1.15, -24.0],
            [0.0, y * 0.02, -1.0],
        );
    }
    l.pdc([9.8, 0.0, -14.0], [1.0, 0.0, 0.0]);
    l.pdc([-9.8, 0.0, -14.0], [-1.0, 0.0, 0.0]);
    l.pdc([0.0, 7.0, 4.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -7.0, -8.0], [0.0, -1.0, 0.0]);
    l.pdc([14.0, 4.0, 20.0], [1.0, 0.4, 0.0]);
    l.pdc([-14.0, 4.0, 20.0], [-1.0, 0.4, 0.0]);
    l.pdc([14.0, -4.0, 46.0], [1.0, -0.4, 0.3]);
    l.pdc([-14.0, -4.0, 46.0], [-1.0, -0.4, 0.3]);
    l.crew(bridge, &[Pilot, Gunner, Sensors, Gunner, Pilot, Sensors]);
    l.crew(quarters, &[Gunner, Engineer, Gunner, Engineer]);
    l.crew(engineering, &[Engineer, Engineer, Engineer, Pilot]);
    ShipSpec {
        class: ShipClass::Halberd,
        faction: Faction::Vesper,
        name: "Alabarda",
        role: "Contratorpedeiro",
        length: 138.0,
        radius: 74.0,
        cruise_g: 3.2,
        max_g: 6.5,
        strafe_g: 0.5,
        turn_acceleration: turn_acceleration(138.0, 1.10),
        turn_rate: turn_rate(138.0, 1.10),
        delta_v: 26_000.0,
        pdc_rounds: 2600,
        rail_reload: 4.2,
        rail_slugs: 100,
        torpedoes: 16,
        tube_reload: 9.0,
        decoys: 7,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Rings raider: a converted ice tug with a truss spine and bolted-on armament.
fn prospector() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.5, -20.0], [5.0, 4.2, 7.5], 34.0);
    l.hull([0.0, 0.0, 0.0], [1.7, 1.7, 13.0], 20.0);
    l.hull([6.2, -0.5, -2.0], [2.6, 3.0, 6.0], 22.0);
    l.hull([0.0, 0.0, 17.5], [5.2, 5.2, 5.0], 30.0);
    let bridge = l.module(K::Bridge, [0.0, 1.0, -21.5], [3.2, 2.4, 2.4]);
    let engineering = l.module(K::Engineering, [0.0, 0.4, -16.0], [3.2, 2.4, 1.8]);
    l.module(K::Quarters, [6.2, -0.5, -4.4], [1.8, 2.0, 2.4]);
    l.module(K::Reactor, [0.0, 0.0, 18.0], [3.2, 3.2, 3.6]);
    l.module(K::Drive, [0.0, 0.0, 27.0], [3.8, 3.8, 3.8]);
    l.module(K::Tank, [-5.8, 0.0, 6.4], [3.6, 3.6, 3.6]);
    l.module(K::Tank, [-5.8, 0.0, -3.4], [3.6, 3.6, 3.6]);
    l.module(K::Tank, [0.0, 5.8, 3.0], [3.4, 3.4, 3.4]);
    l.module(K::Magazine, [6.2, -0.5, 1.4], [1.9, 2.2, 2.4]);
    l.module(K::Sensors, [2.8, 6.0, -19.0], [0.8, 1.8, 0.8]);
    l.mirrored(K::Thrusters, [5.8, 0.5, -23.0], [0.8, 0.8, 0.9]);
    l.mirrored(K::Thrusters, [6.0, 0.0, 18.0], [0.8, 0.8, 0.9]);
    l.module(K::Radiator, [0.0, -9.2, 5.0], [0.25, 6.6, 6.5]);
    l.module(K::Radiator, [11.4, 5.4, 12.0], [4.6, 0.25, 4.5]);
    l.railgun(
        [-2.6, -3.4, -18.0],
        [0.9, 0.9, 7.5],
        [-2.6, -4.4, -30.0],
        10.0,
    );
    l.tube(
        [5.2, -4.0, -1.0],
        [0.55, 0.55, 3.0],
        [5.2, -4.2, -9.0],
        [0.0, -0.05, -1.0],
    );
    l.tube(
        [7.2, -4.0, -1.0],
        [0.55, 0.55, 3.0],
        [7.2, -4.2, -9.0],
        [0.05, -0.05, -1.0],
    );
    l.tube(
        [6.2, 3.1, -1.0],
        [0.55, 0.55, 3.0],
        [6.2, 3.6, -9.0],
        [0.0, 0.05, -1.0],
    );
    l.pdc([0.0, 4.7, -17.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -3.7, -15.0], [0.0, -1.0, 0.0]);
    l.pdc([8.8, 0.0, -4.0], [1.0, 0.0, 0.0]);
    l.pdc([-5.2, 0.0, 15.0], [-1.0, 0.0, 0.2]);
    l.crew(bridge, &[Pilot, Gunner, Sensors, Gunner]);
    l.crew(engineering, &[Engineer, Engineer, Pilot, Engineer]);
    ShipSpec {
        class: ShipClass::Prospector,
        faction: Faction::Rings,
        name: "Garimpeiro",
        role: "Rebocador armado",
        length: 62.0,
        radius: 33.0,
        cruise_g: 4.2,
        max_g: 8.0,
        strafe_g: 1.0,
        turn_acceleration: turn_acceleration(62.0, 1.0),
        turn_rate: turn_rate(62.0, 1.0),
        delta_v: 28_000.0,
        pdc_rounds: 2000,
        rail_reload: 6.0,
        rail_slugs: 30,
        torpedoes: 12,
        tube_reload: 4.0,
        decoys: 6,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Rings arsenal ship: an ore carrier whose container racks now hold torpedoes.
fn monsoon() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 1.0, -58.0], [10.0, 8.0, 14.0], 78.0);
    l.hull([0.0, 0.0, -5.0], [3.6, 3.6, 39.0], 45.0);
    l.hull([12.0, 0.0, -18.0], [6.5, 7.0, 16.0], 48.0);
    l.hull([-12.0, 0.0, -18.0], [6.5, 7.0, 16.0], 48.0);
    l.hull([0.0, 0.0, 46.0], [11.0, 11.0, 13.0], 62.0);
    let bridge = l.module(K::Bridge, [0.0, 2.0, -60.0], [6.0, 4.0, 3.5]);
    let quarters = l.module(K::Quarters, [0.0, 1.0, -50.0], [6.5, 4.5, 4.0]);
    let engineering = l.module(K::Engineering, [0.0, 0.0, 37.0], [6.0, 6.0, 3.0]);
    l.module(K::Reactor, [0.0, 0.0, 49.0], [6.8, 6.8, 7.0]);
    l.module(K::Drive, [0.0, 0.0, 69.0], [8.6, 8.6, 9.0]);
    l.mirrored(K::Tank, [12.5, 0.0, 17.0], [8.0, 8.0, 8.0]);
    l.module(K::Tank, [0.0, 12.5, 17.0], [8.0, 8.0, 8.0]);
    l.module(K::Tank, [0.0, -12.5, 17.0], [8.0, 8.0, 8.0]);
    l.mirrored(K::Magazine, [12.0, 0.0, -14.0], [3.4, 3.4, 5.5]);
    l.module(K::Sensors, [-5.0, 12.0, -56.0], [1.5, 3.4, 1.5]);
    l.mirrored(K::Thrusters, [11.2, 1.0, -64.0], [1.2, 1.2, 1.8]);
    l.mirrored(K::Thrusters, [12.2, 0.0, 50.0], [1.2, 1.2, 1.8]);
    l.mirrored(K::Radiator, [24.0, 12.0, 42.0], [11.0, 0.4, 10.0]);
    l.module(K::Radiator, [0.0, -24.0, 40.0], [0.4, 12.0, 11.0]);
    l.railgun(
        [0.0, 9.6, -52.0],
        [2.4, 2.0, 3.6],
        [0.0, 11.6, -52.0],
        105.0,
    );
    for x in [9.5, 14.5, -9.5, -14.5] {
        l.tube(
            [x, 4.6, -28.0],
            [0.9, 0.9, 5.0],
            [x, 4.6, -36.5],
            [0.0, 0.0, -1.0],
        );
    }
    l.tube(
        [9.5, -4.6, -28.0],
        [0.9, 0.9, 5.0],
        [9.5, -4.6, -36.5],
        [0.0, 0.0, -1.0],
    );
    l.tube(
        [-9.5, -4.6, -28.0],
        [0.9, 0.9, 5.0],
        [-9.5, -4.6, -36.5],
        [0.0, 0.0, -1.0],
    );
    l.pdc([10.0, 1.0, -54.0], [1.0, 0.0, 0.0]);
    l.pdc([-10.0, 1.0, -54.0], [-1.0, 0.0, 0.0]);
    l.pdc([0.0, -7.0, -58.0], [0.0, -1.0, 0.0]);
    l.pdc([18.5, 0.0, -10.0], [1.0, 0.0, 0.0]);
    l.pdc([-18.5, 0.0, -10.0], [-1.0, 0.0, 0.0]);
    l.pdc([0.0, 11.0, 40.0], [0.0, 1.0, 0.1]);
    l.pdc([7.0, -11.0, 50.0], [0.4, -1.0, 0.2]);
    l.pdc([-7.0, -11.0, 50.0], [-0.4, -1.0, 0.2]);
    l.crew(bridge, &[Pilot, Gunner, Sensors, Gunner, Pilot, Sensors]);
    l.crew(quarters, &[Gunner, Engineer, Gunner, Engineer, Pilot]);
    l.crew(engineering, &[Engineer, Engineer, Engineer, Engineer]);
    ShipSpec {
        class: ShipClass::Monsoon,
        faction: Faction::Rings,
        name: "Monção",
        role: "Nave-arsenal",
        length: 156.0,
        radius: 82.0,
        cruise_g: 2.4,
        max_g: 5.0,
        strafe_g: 0.4,
        turn_acceleration: turn_acceleration(156.0, 1.0),
        turn_rate: turn_rate(156.0, 1.0),
        delta_v: 24_000.0,
        pdc_rounds: 2600,
        rail_reload: 7.5,
        rail_slugs: 50,
        torpedoes: 36,
        tube_reload: 8.0,
        decoys: 8,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Meridian gunboat: two armoured booms around a gun deck, so either half can die alone.
fn twilight() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -4.0], [6.0, 4.6, 24.0], 62.0);
    l.hull([13.5, 0.0, -4.0], [5.4, 6.0, 38.0], 78.0);
    l.hull([-13.5, 0.0, -4.0], [5.4, 6.0, 38.0], 78.0);
    let bridge = l.module(K::Bridge, [0.0, 0.0, -12.0], [4.0, 3.0, 2.8]);
    let quarters = l.module(K::Quarters, [0.0, 0.0, -3.0], [4.4, 3.0, 3.6]);
    let engineering = l.module(K::Engineering, [0.0, 0.0, 8.0], [4.2, 3.0, 3.0]);
    l.mirrored(K::Reactor, [13.5, 0.0, 26.0], [3.8, 3.8, 5.0]);
    l.mirrored(K::Drive, [13.5, 0.0, 40.5], [4.6, 4.6, 6.0]);
    l.mirrored(K::Tank, [13.5, 0.0, 8.0], [3.9, 4.4, 10.0]);
    l.mirrored(K::Magazine, [13.5, -1.0, -18.0], [3.6, 3.0, 6.0]);
    l.module(K::Sensors, [0.0, 7.0, -22.0], [1.2, 2.4, 1.2]);
    l.mirrored(K::Thrusters, [19.6, 0.0, -34.0], [1.0, 1.0, 1.5]);
    l.mirrored(K::Thrusters, [19.6, 0.0, 28.0], [1.0, 1.0, 1.5]);
    l.module(K::Radiator, [0.0, 0.0, 28.0], [7.4, 0.35, 7.0]);
    l.mirrored(K::Radiator, [13.5, 13.0, 14.0], [0.35, 6.6, 9.0]);
    l.railgun([0.0, 4.8, -8.0], [2.6, 2.0, 4.0], [0.0, 7.0, -8.0], 105.0);
    l.railgun([0.0, -4.8, -2.0], [2.6, 2.0, 4.0], [0.0, -7.0, -2.0], 105.0);
    for x in [13.5, -13.5] {
        l.tube(
            [x, 2.0, -34.0],
            [0.9, 0.9, 5.0],
            [x, 2.0, -43.4],
            [0.0, 0.0, -1.0],
        );
        l.pdc([x, 6.0, -24.0], [0.0, 1.0, 0.0]);
        l.pdc([x, -6.0, -24.0], [0.0, -1.0, 0.0]);
        l.pdc([x * 1.4, 0.0, -10.0], [x, 0.0, 0.0]);
        l.pdc([x, -6.0, 24.0], [0.0, -1.0, 0.2]);
    }
    l.crew(bridge, &[Pilot, Gunner, Sensors, Gunner, Pilot]);
    l.crew(quarters, &[Gunner, Engineer, Sensors, Gunner]);
    l.crew(engineering, &[Engineer, Engineer, Engineer]);
    ShipSpec {
        class: ShipClass::Twilight,
        faction: Faction::Meridian,
        name: "Crepúsculo",
        role: "Canhoneira de casco duplo",
        length: 94.0,
        radius: 52.0,
        cruise_g: 3.4,
        max_g: 6.5,
        strafe_g: 0.7,
        turn_acceleration: turn_acceleration(94.0, 0.94),
        turn_rate: turn_rate(94.0, 0.94),
        delta_v: 24_000.0,
        pdc_rounds: 2400,
        rail_reload: 6.0,
        rail_slugs: 70,
        torpedoes: 10,
        tube_reload: 7.0,
        decoys: 6,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Meridian battleship: six tanks around the spine, four drives, four turrets.
fn zenith() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -98.0], [24.0, 24.0, 5.0], 260.0);
    l.hull([0.0, 0.0, -52.0], [15.0, 15.0, 41.0], 120.0);
    l.hull([0.0, 0.0, 26.0], [23.0, 23.0, 36.0], 78.0);
    l.hull([0.0, 0.0, 76.0], [17.0, 17.0, 14.0], 110.0);
    let bridge = l.module(K::Bridge, [0.0, 0.0, -40.0], [6.5, 6.5, 4.0]);
    let gunnery = l.module(K::Quarters, [0.0, 0.0, -26.0], [8.0, 8.0, 5.0]);
    let engineering = l.module(K::Engineering, [0.0, 0.0, 52.0], [7.0, 7.0, 4.5]);
    l.mirrored(K::Reactor, [7.6, 0.0, 74.0], [6.0, 6.4, 8.0]);
    for (x, y) in [(8.6, 8.6), (-8.6, 8.6), (8.6, -8.6), (-8.6, -8.6)] {
        l.module(K::Drive, [x, y, 99.0], [7.0, 7.0, 9.0]);
    }
    for turn in 0..6 {
        let angle = f64::from(turn) * std::f64::consts::FRAC_PI_3 + std::f64::consts::FRAC_PI_6;
        let (sin, cos) = angle.sin_cos();
        l.module(K::Tank, [cos * 16.5, sin * 16.5, 22.0], [5.4, 5.4, 25.0]);
    }
    l.mirrored(K::Magazine, [6.0, -5.0, -68.0], [4.6, 4.4, 9.0]);
    l.module(K::Sensors, [0.0, 19.0, -78.0], [2.0, 4.0, 2.0]);
    l.mirrored(K::Thrusters, [16.2, 0.0, -82.0], [1.5, 1.5, 2.2]);
    l.mirrored(K::Thrusters, [18.2, 0.0, 80.0], [1.5, 1.5, 2.2]);
    l.mirrored(K::Radiator, [38.0, 0.0, 26.0], [15.0, 0.5, 26.0]);
    l.module(K::Radiator, [0.0, 38.0, 26.0], [0.5, 15.0, 20.0]);
    for z in [-60.0, -30.0] {
        l.railgun([0.0, 15.5, z], [2.8, 2.6, 4.4], [0.0, 17.8, z], 105.0);
        l.railgun([0.0, -15.5, z], [2.8, 2.6, 4.4], [0.0, -17.8, z], 105.0);
    }
    for (x, y) in [
        (9.0, 7.0),
        (-9.0, 7.0),
        (9.0, -7.0),
        (-9.0, -7.0),
        (12.0, 0.0),
        (-12.0, 0.0),
    ] {
        l.tube(
            [x, y, -84.0],
            [1.0, 1.0, 6.0],
            [x, y, -104.6],
            [0.0, 0.0, -1.0],
        );
    }
    for z in [-74.0, -46.0, -18.0] {
        l.pdc([15.0, 7.0, z], [1.0, 0.4, 0.0]);
        l.pdc([-15.0, 7.0, z], [-1.0, 0.4, 0.0]);
        l.pdc([15.0, -7.0, z], [1.0, -0.4, 0.0]);
        l.pdc([-15.0, -7.0, z], [-1.0, -0.4, 0.0]);
    }
    l.pdc([0.0, 17.0, 78.0], [0.0, 1.0, 0.4]);
    l.pdc([0.0, -17.0, 78.0], [0.0, -1.0, 0.4]);
    l.crew(
        bridge,
        &[
            Pilot, Gunner, Sensors, Gunner, Pilot, Sensors, Gunner, Gunner,
        ],
    );
    l.crew(
        gunnery,
        &[
            Gunner, Gunner, Engineer, Gunner, Engineer, Pilot, Gunner, Sensors,
        ],
    );
    l.crew(engineering, &[Engineer; 8]);
    ShipSpec {
        class: ShipClass::Zenith,
        faction: Faction::Meridian,
        name: "Zênite",
        role: "Encouraçado",
        length: 216.0,
        radius: 116.0,
        cruise_g: 1.8,
        max_g: 3.6,
        strafe_g: 0.3,
        turn_acceleration: turn_acceleration(216.0, 0.94),
        turn_rate: turn_rate(216.0, 0.94),
        delta_v: 20_000.0,
        pdc_rounds: 3600,
        rail_reload: 9.0,
        rail_slugs: 180,
        torpedoes: 36,
        tube_reload: 9.0,
        decoys: 12,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Vesper interceptor: a delta blade with almost no armour and far too much engine.
fn dagger() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -7.0], [1.9, 1.5, 9.5], 34.0);
    l.hull([0.0, 0.0, 7.5], [4.4, 2.0, 5.5], 26.0);
    let bridge = l.module(K::Bridge, [0.0, 0.2, -3.0], [1.5, 1.1, 1.8]);
    let engineering = l.module(K::Engineering, [0.0, 0.1, 3.6], [2.0, 1.2, 1.4]);
    l.module(K::Quarters, [0.0, 0.1, 0.4], [1.5, 1.1, 1.2]);
    l.module(K::Reactor, [0.0, 0.0, 8.6], [1.8, 1.6, 2.4]);
    l.module(K::Drive, [0.0, 0.0, 15.6], [2.6, 2.6, 2.8]);
    l.mirrored(K::Tank, [3.0, 0.0, 7.6], [1.1, 1.3, 3.8]);
    l.module(K::Magazine, [0.0, -0.8, 3.0], [1.6, 0.6, 1.8]);
    l.module(K::Sensors, [0.0, 1.8, -8.0], [0.4, 0.6, 0.8]);
    l.mirrored(K::Thrusters, [2.3, 0.0, -9.0], [0.5, 0.5, 0.7]);
    l.mirrored(K::Thrusters, [4.9, 0.0, 11.4], [0.5, 0.5, 0.7]);
    l.mirrored(K::Radiator, [8.0, 0.0, 7.4], [3.4, 0.2, 4.0]);
    l.railgun([0.0, -0.4, -8.0], [0.6, 0.6, 6.5], [0.0, -1.9, -19.4], 8.0);
    l.tube(
        [2.0, -1.4, 1.0],
        [0.5, 0.5, 2.6],
        [2.0, -1.8, -3.4],
        [0.05, -0.1, -1.0],
    );
    l.tube(
        [-2.0, -1.4, 1.0],
        [0.5, 0.5, 2.6],
        [-2.0, -1.8, -3.4],
        [-0.05, -0.1, -1.0],
    );
    l.pdc([0.0, 2.0, 5.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -2.0, 7.0], [0.0, -1.0, 0.0]);
    l.crew(bridge, &[Pilot, Gunner, Sensors]);
    l.crew(engineering, &[Engineer]);
    ShipSpec {
        class: ShipClass::Dagger,
        faction: Faction::Vesper,
        name: "Punhal",
        role: "Interceptador",
        length: 38.0,
        radius: 22.0,
        cruise_g: 7.0,
        max_g: 13.0,
        strafe_g: 1.6,
        turn_acceleration: turn_acceleration(38.0, 1.10),
        turn_rate: turn_rate(38.0, 1.10),
        delta_v: 34_000.0,
        pdc_rounds: 1500,
        rail_reload: 4.5,
        rail_slugs: 25,
        torpedoes: 4,
        tube_reload: 5.0,
        decoys: 4,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Vesper battlecruiser: three blades side by side, a keel gun in each outer one.
fn greatsword() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -44.0], [8.0, 5.6, 40.0], 120.0);
    l.hull([0.0, 0.0, 30.0], [14.0, 9.4, 38.0], 118.0);
    l.hull([30.0, 0.0, 10.0], [6.0, 5.0, 46.0], 150.0);
    l.hull([-30.0, 0.0, 10.0], [6.0, 5.0, 46.0], 150.0);
    let bridge = l.module(K::Bridge, [0.0, 1.0, -12.0], [6.0, 3.6, 4.0]);
    let quarters = l.module(K::Quarters, [0.0, 1.0, 2.0], [7.5, 5.0, 5.0]);
    let engineering = l.module(K::Engineering, [0.0, 0.0, 30.0], [6.0, 5.4, 4.0]);
    l.module(K::Reactor, [0.0, 0.0, 50.0], [7.4, 7.4, 9.0]);
    l.module(K::Drive, [0.0, 0.0, 83.0], [9.0, 9.0, 11.0]);
    l.mirrored(K::Drive, [30.0, 0.0, 64.0], [4.6, 4.6, 7.0]);
    l.mirrored(K::Tank, [10.6, 0.0, 34.0], [2.8, 6.0, 24.0]);
    l.mirrored(K::Magazine, [30.0, 0.0, 10.0], [4.2, 3.4, 8.0]);
    l.module(K::Sensors, [0.0, 8.0, -50.0], [1.6, 2.2, 3.0]);
    l.mirrored(K::Thrusters, [37.0, 0.0, -28.0], [1.3, 1.2, 2.0]);
    l.mirrored(K::Thrusters, [37.0, 0.0, 48.0], [1.3, 1.2, 2.0]);
    l.module(K::Radiator, [0.0, 26.0, 36.0], [0.4, 15.0, 22.0]);
    l.module(K::Radiator, [0.0, -26.0, 36.0], [0.4, 15.0, 22.0]);
    for x in [30.0, -30.0] {
        l.railgun([x, 0.0, -20.0], [1.6, 1.6, 14.0], [x, -5.2, -62.0], 6.0);
        l.tube(
            [x * 0.9, 3.0, -10.0],
            [0.9, 0.9, 5.0],
            [x * 0.9, 4.6, -20.0],
            [0.0, 0.02, -1.0],
        );
        l.tube(
            [x * 1.1, 3.0, -10.0],
            [0.9, 0.9, 5.0],
            [x * 1.1, 4.6, -20.0],
            [0.0, 0.02, -1.0],
        );
        l.pdc([x, 5.0, 4.0], [0.0, 1.0, 0.0]);
        l.pdc([x, -5.0, 24.0], [0.0, -1.0, 0.0]);
        l.pdc([x * 1.2, 0.0, 18.0], [x, 0.0, 0.0]);
    }
    l.railgun([0.0, 6.2, -26.0], [2.4, 2.0, 3.6], [0.0, 8.6, -26.0], 100.0);
    l.railgun(
        [0.0, -6.2, -20.0],
        [2.4, 2.0, 3.6],
        [0.0, -8.6, -20.0],
        100.0,
    );
    l.pdc([0.0, 9.0, 12.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -9.0, 10.0], [0.0, -1.0, 0.0]);
    l.pdc([8.0, 0.0, -50.0], [1.0, 0.0, 0.0]);
    l.pdc([-8.0, 0.0, -50.0], [-1.0, 0.0, 0.0]);
    l.crew(
        bridge,
        &[Pilot, Gunner, Sensors, Gunner, Pilot, Sensors, Gunner],
    );
    l.crew(
        quarters,
        &[Gunner, Engineer, Gunner, Engineer, Pilot, Gunner],
    );
    l.crew(engineering, &[Engineer; 6]);
    ShipSpec {
        class: ShipClass::Greatsword,
        faction: Faction::Vesper,
        name: "Montante",
        role: "Cruzador de batalha",
        length: 188.0,
        radius: 102.0,
        cruise_g: 2.4,
        max_g: 4.8,
        strafe_g: 0.35,
        turn_acceleration: turn_acceleration(188.0, 1.10),
        turn_rate: turn_rate(188.0, 1.10),
        delta_v: 24_000.0,
        pdc_rounds: 3000,
        rail_reload: 4.2,
        rail_slugs: 150,
        torpedoes: 24,
        tube_reload: 9.0,
        decoys: 9,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Rings torpedo boat: an engine, a cabin and as many launchers as the frame would take.
fn gravel() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.6, -13.0], [2.8, 2.4, 4.6], 28.0);
    l.hull([0.0, 0.0, -1.0], [1.0, 1.0, 8.0], 16.0);
    l.hull([4.2, 0.0, -1.0], [2.0, 2.2, 5.6], 18.0);
    l.hull([-4.2, 0.0, -1.0], [2.0, 2.2, 5.6], 18.0);
    l.hull([0.0, 0.0, 10.4], [3.4, 3.4, 3.6], 24.0);
    let bridge = l.module(K::Bridge, [0.0, 0.8, -14.4], [1.9, 1.5, 1.6]);
    let engineering = l.module(K::Engineering, [0.0, 0.6, -10.8], [1.9, 1.5, 1.3]);
    l.module(K::Quarters, [0.0, 0.0, 7.6], [1.8, 1.8, 0.8]);
    l.module(K::Reactor, [0.0, 0.0, 10.8], [2.0, 2.0, 2.2]);
    l.module(K::Drive, [0.0, 0.0, 17.0], [2.6, 2.6, 3.0]);
    l.module(K::Tank, [0.0, 4.2, 2.6], [2.3, 2.3, 2.3]);
    l.module(K::Tank, [0.0, -4.2, 2.6], [2.3, 2.3, 2.3]);
    l.mirrored(K::Magazine, [4.2, 0.0, 1.0], [1.4, 1.5, 2.2]);
    l.module(K::Sensors, [-1.4, 3.8, -12.0], [0.5, 1.2, 0.5]);
    l.mirrored(K::Thrusters, [3.3, 0.6, -14.6], [0.5, 0.5, 0.7]);
    l.mirrored(K::Thrusters, [4.0, 0.0, 10.6], [0.5, 0.5, 0.7]);
    l.mirrored(K::Radiator, [6.8, 2.6, 8.4], [2.6, 0.2, 2.8]);
    l.railgun(
        [1.2, -2.0, -11.0],
        [0.6, 0.6, 5.0],
        [1.2, -2.8, -20.0],
        10.0,
    );
    for x in [3.3, 5.1, -3.3, -5.1] {
        l.tube(
            [x, 0.9, -4.0],
            [0.5, 0.5, 2.6],
            [x, 1.1, -7.2],
            [0.0, 0.0, -1.0],
        );
    }
    l.pdc([0.0, 3.0, -9.6], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -3.4, 10.0], [0.0, -1.0, 0.1]);
    l.crew(bridge, &[Pilot, Gunner, Sensors]);
    l.crew(engineering, &[Engineer, Engineer]);
    ShipSpec {
        class: ShipClass::Gravel,
        faction: Faction::Rings,
        name: "Cascalho",
        role: "Lancha torpedeira",
        length: 41.0,
        radius: 23.0,
        cruise_g: 5.5,
        max_g: 10.0,
        strafe_g: 1.3,
        turn_acceleration: turn_acceleration(41.0, 1.0),
        turn_rate: turn_rate(41.0, 1.0),
        delta_v: 30_000.0,
        pdc_rounds: 1500,
        rail_reload: 6.5,
        rail_slugs: 18,
        torpedoes: 14,
        tube_reload: 6.0,
        decoys: 4,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Rings fortress: a mining station that learned to move, crew ring and all.
fn hive() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -66.0], [12.0, 11.0, 16.0], 96.0);
    l.hull([0.0, 0.0, -4.0], [4.6, 4.6, 48.0], 60.0);
    l.hull([15.0, 0.0, 16.0], [7.0, 8.0, 15.0], 56.0);
    l.hull([-15.0, 0.0, 16.0], [7.0, 8.0, 15.0], 56.0);
    l.hull([0.0, 0.0, 58.0], [14.0, 14.0, 15.0], 84.0);
    // Crew ring.
    l.hull([25.0, 0.0, -32.0], [3.8, 17.0, 4.4], 22.0);
    l.hull([-25.0, 0.0, -32.0], [3.8, 17.0, 4.4], 22.0);
    l.hull([0.0, 25.0, -32.0], [17.0, 3.8, 4.4], 22.0);
    l.hull([0.0, -25.0, -32.0], [17.0, 3.8, 4.4], 22.0);
    let bridge = l.module(K::Bridge, [0.0, 1.0, -70.0], [7.0, 5.0, 4.0]);
    let quarters = l.module(K::Quarters, [0.0, 0.0, -57.0], [8.0, 6.0, 5.0]);
    let engineering = l.module(K::Engineering, [0.0, 0.0, 47.0], [7.0, 7.0, 3.4]);
    l.module(K::Reactor, [0.0, 0.0, 60.0], [8.4, 8.4, 8.0]);
    l.module(K::Drive, [0.0, 0.0, 84.0], [10.8, 10.8, 11.0]);
    l.module(K::Tank, [0.0, 14.0, 10.0], [8.4, 8.4, 8.4]);
    l.module(K::Tank, [0.0, -14.0, 10.0], [8.4, 8.4, 8.4]);
    l.module(K::Tank, [0.0, 14.0, 29.0], [8.4, 8.4, 8.4]);
    l.module(K::Tank, [0.0, -14.0, 29.0], [8.4, 8.4, 8.4]);
    l.mirrored(K::Magazine, [15.0, 0.0, 18.0], [3.6, 3.6, 5.5]);
    l.module(K::Sensors, [7.0, 15.0, -62.0], [1.8, 4.0, 1.8]);
    l.mirrored(K::Thrusters, [13.4, 0.0, -74.0], [1.4, 1.4, 2.0]);
    l.mirrored(K::Thrusters, [15.4, 0.0, 62.0], [1.4, 1.4, 2.0]);
    l.mirrored(K::Radiator, [28.0, 14.0, 56.0], [12.0, 0.45, 13.0]);
    l.mirrored(K::Radiator, [28.0, -14.0, 56.0], [12.0, 0.45, 13.0]);
    l.railgun(
        [0.0, 11.8, -62.0],
        [2.6, 2.2, 4.0],
        [0.0, 14.6, -62.0],
        105.0,
    );
    l.railgun(
        [0.0, -11.8, -62.0],
        [2.6, 2.2, 4.0],
        [0.0, -14.6, -62.0],
        105.0,
    );
    l.railgun([0.0, 14.8, 54.0], [2.6, 2.2, 4.0], [0.0, 17.6, 54.0], 105.0);
    for (x, y) in [(12.0, 4.6), (18.0, 4.6), (12.0, -4.6), (18.0, -4.6)] {
        l.tube([x, y, 4.0], [0.9, 0.9, 5.0], [x, y, -0.4], [0.0, 0.0, -1.0]);
        l.tube(
            [-x, y, 4.0],
            [0.9, 0.9, 5.0],
            [-x, y, -0.4],
            [0.0, 0.0, -1.0],
        );
    }
    for z in [-74.0, -56.0] {
        l.pdc([12.0, 4.0, z], [1.0, 0.2, 0.0]);
        l.pdc([-12.0, 4.0, z], [-1.0, 0.2, 0.0]);
    }
    l.pdc([22.0, 0.0, 20.0], [1.0, 0.0, 0.0]);
    l.pdc([-22.0, 0.0, 20.0], [-1.0, 0.0, 0.0]);
    l.pdc([14.0, 0.0, 52.0], [1.0, 0.0, 0.1]);
    l.pdc([-14.0, 0.0, 52.0], [-1.0, 0.0, 0.1]);
    l.pdc([6.0, -14.0, 60.0], [0.2, -1.0, 0.2]);
    l.pdc([-6.0, -14.0, 60.0], [-0.2, -1.0, 0.2]);
    l.crew(bridge, &[Pilot, Gunner, Sensors, Gunner, Pilot, Sensors]);
    l.crew(
        quarters,
        &[
            Gunner, Engineer, Gunner, Engineer, Pilot, Gunner, Gunner, Sensors,
        ],
    );
    l.crew(engineering, &[Engineer; 7]);
    ShipSpec {
        class: ShipClass::Hive,
        faction: Faction::Rings,
        name: "Colmeia",
        role: "Fortaleza móvel",
        length: 182.0,
        radius: 100.0,
        cruise_g: 1.7,
        max_g: 3.4,
        strafe_g: 0.3,
        turn_acceleration: turn_acceleration(182.0, 1.0),
        turn_rate: turn_rate(182.0, 1.0),
        delta_v: 20_000.0,
        pdc_rounds: 3000,
        rail_reload: 6.5,
        rail_slugs: 110,
        torpedoes: 56,
        tube_reload: 9.0,
        decoys: 12,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Ore carrier: a cab, a long truss of holds and one tired drive.
fn hauler() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 1.0, -48.0], [7.0, 5.6, 8.0], 22.0);
    l.hull([0.0, 0.0, -2.0], [2.6, 2.6, 38.0], 18.0);
    l.hull([9.4, 0.0, -8.0], [5.4, 6.4, 24.0], 14.0);
    l.hull([-9.4, 0.0, -8.0], [5.4, 6.4, 24.0], 14.0);
    l.hull([0.0, 0.0, 42.0], [7.6, 7.6, 7.0], 22.0);
    let bridge = l.module(K::Bridge, [0.0, 1.6, -50.0], [4.4, 3.0, 2.6]);
    let quarters = l.module(K::Quarters, [0.0, 1.0, -43.6], [4.6, 3.2, 2.8]);
    let engineering = l.module(K::Engineering, [0.0, 0.0, 37.6], [4.0, 4.0, 2.0]);
    l.module(K::Reactor, [0.0, 0.0, 43.6], [4.6, 4.6, 4.0]);
    l.module(K::Drive, [0.0, 0.0, 56.0], [6.2, 6.2, 6.4]);
    l.mirrored(K::Tank, [8.4, 0.0, 25.0], [5.2, 5.2, 5.2]);
    l.module(K::Sensors, [3.4, 8.8, -46.0], [1.0, 2.2, 1.0]);
    l.mirrored(K::Thrusters, [8.0, 1.0, -52.0], [0.9, 0.9, 1.3]);
    l.mirrored(K::Thrusters, [8.6, 0.0, 42.0], [0.9, 0.9, 1.3]);
    l.mirrored(K::Radiator, [16.0, 6.6, 40.0], [7.0, 0.3, 6.0]);
    l.pdc([0.0, 6.6, -47.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -7.6, 42.0], [0.0, -1.0, 0.1]);
    l.crew(bridge, &[Pilot, Sensors, Gunner]);
    l.crew(quarters, &[Pilot, Gunner]);
    l.crew(engineering, &[Engineer, Engineer]);
    ShipSpec {
        class: ShipClass::Hauler,
        faction: Faction::Rings,
        name: "Carreta",
        role: "Cargueiro de minério",
        length: 124.0,
        radius: 66.0,
        cruise_g: 1.0,
        max_g: 1.8,
        strafe_g: 0.2,
        turn_acceleration: turn_acceleration(124.0, 0.5),
        turn_rate: turn_rate(124.0, 0.5),
        delta_v: 18_000.0,
        pdc_rounds: 1200,
        rail_reload: 9.0,
        rail_slugs: 0,
        torpedoes: 0,
        tube_reload: 9.0,
        decoys: 6,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Armed depot: crew ring, ore racks and guns, with only thrusters to turn itself.
fn depot() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -52.0], [13.0, 12.0, 15.0], 110.0);
    l.hull([0.0, 0.0, 2.0], [5.0, 5.0, 42.0], 70.0);
    l.hull([17.0, 0.0, 16.0], [8.0, 9.0, 17.0], 60.0);
    l.hull([-17.0, 0.0, 16.0], [8.0, 9.0, 17.0], 60.0);
    l.hull([0.0, 0.0, 56.0], [15.0, 15.0, 14.0], 90.0);
    l.hull([29.0, 0.0, -20.0], [4.2, 19.0, 5.0], 30.0);
    l.hull([-29.0, 0.0, -20.0], [4.2, 19.0, 5.0], 30.0);
    l.hull([0.0, 29.0, -20.0], [19.0, 4.2, 5.0], 30.0);
    l.hull([0.0, -29.0, -20.0], [19.0, 4.2, 5.0], 30.0);
    let bridge = l.module(K::Bridge, [0.0, 1.0, -56.0], [7.4, 5.4, 4.2]);
    let quarters = l.module(K::Quarters, [0.0, 0.0, -44.0], [8.0, 6.4, 5.0]);
    let engineering = l.module(K::Engineering, [0.0, 0.0, 46.0], [7.4, 7.4, 3.4]);
    l.module(K::Reactor, [0.0, 0.0, 59.0], [8.0, 8.0, 7.6]);
    l.module(K::Tank, [0.0, 14.0, 16.0], [8.4, 8.4, 8.4]);
    l.module(K::Tank, [0.0, -14.0, 16.0], [8.4, 8.4, 8.4]);
    l.mirrored(K::Magazine, [17.0, 0.0, 18.0], [4.0, 4.0, 6.0]);
    l.module(K::Sensors, [7.0, 16.0, -50.0], [2.0, 4.4, 2.0]);
    l.mirrored(K::Thrusters, [14.4, 0.0, -60.0], [1.4, 1.4, 2.0]);
    l.mirrored(K::Thrusters, [16.4, 0.0, 60.0], [1.4, 1.4, 2.0]);
    l.mirrored(K::Radiator, [30.0, 14.0, 56.0], [13.0, 0.45, 12.0]);
    l.mirrored(K::Radiator, [30.0, -14.0, 56.0], [13.0, 0.45, 12.0]);
    l.railgun(
        [0.0, 12.6, -50.0],
        [2.6, 2.2, 4.0],
        [0.0, 15.6, -50.0],
        120.0,
    );
    l.railgun(
        [0.0, -12.6, -50.0],
        [2.6, 2.2, 4.0],
        [0.0, -15.6, -50.0],
        120.0,
    );
    l.railgun([0.0, 15.6, 52.0], [2.6, 2.2, 4.0], [0.0, 18.6, 52.0], 120.0);
    l.railgun(
        [0.0, -15.6, 52.0],
        [2.6, 2.2, 4.0],
        [0.0, -18.6, 52.0],
        120.0,
    );
    for x in [14.0, 20.0, -14.0, -20.0] {
        l.tube(
            [x, 5.0, 4.0],
            [0.9, 0.9, 5.0],
            [x, 5.0, -1.4],
            [0.0, 0.0, -1.0],
        );
    }
    for z in [-58.0, -46.0] {
        l.pdc([13.0, 4.0, z], [1.0, 0.2, 0.0]);
        l.pdc([-13.0, 4.0, z], [-1.0, 0.2, 0.0]);
    }
    for x in [1.0, -1.0] {
        l.pdc([x * 25.0, 0.0, 22.0], [x, 0.0, 0.0]);
        l.pdc([x * 15.0, 0.0, 50.0], [x, 0.0, 0.1]);
        l.pdc([x * 6.0, -15.0, 60.0], [x * 0.2, -1.0, 0.2]);
        l.pdc([x * 6.0, 15.0, 62.0], [x * 0.2, 1.0, 0.2]);
    }
    l.crew(bridge, &[Pilot, Gunner, Sensors, Gunner, Pilot, Sensors]);
    l.crew(
        quarters,
        &[
            Gunner, Engineer, Gunner, Engineer, Pilot, Gunner, Gunner, Sensors,
        ],
    );
    l.crew(engineering, &[Engineer; 8]);
    ShipSpec {
        class: ShipClass::Depot,
        faction: Faction::Rings,
        name: "Entreposto",
        role: "Estação armada",
        length: 146.0,
        radius: 84.0,
        cruise_g: 0.02,
        max_g: 0.04,
        strafe_g: 0.05,
        turn_acceleration: 0.05,
        turn_rate: 0.12,
        delta_v: 2_000.0,
        pdc_rounds: 4000,
        rail_reload: 7.5,
        rail_slugs: 240,
        torpedoes: 40,
        tube_reload: 8.0,
        decoys: 10,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Meridian patrol craft: the corvette's shield on a hull two thirds the size.
fn aurora() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -20.0], [6.4, 6.4, 1.6], 84.0);
    l.hull([0.0, 0.0, -8.6], [3.8, 3.8, 10.0], 30.0);
    l.hull([0.0, 0.0, 9.6], [4.8, 4.8, 8.4], 28.0);
    let bridge = l.module(K::Bridge, [0.0, 0.0, -8.0], [2.4, 2.4, 1.8]);
    l.module(K::Quarters, [0.0, 0.0, -3.4], [2.4, 2.4, 1.6]);
    let engineering = l.module(K::Engineering, [0.0, 0.0, 4.0], [2.2, 2.2, 1.6]);
    l.module(K::Reactor, [0.0, 0.0, 11.6], [2.4, 2.4, 2.8]);
    l.module(K::Drive, [0.0, 0.0, 20.6], [3.0, 3.0, 3.2]);
    l.mirrored(K::Tank, [6.9, 0.0, 8.0], [1.9, 1.9, 5.4]);
    l.module(K::Magazine, [0.0, -1.4, -14.4], [2.2, 1.2, 2.6]);
    l.module(K::Sensors, [0.0, 5.0, -14.0], [0.6, 1.2, 0.6]);
    l.mirrored(K::Thrusters, [4.5, 0.0, -14.6], [0.6, 0.6, 0.8]);
    l.mirrored(K::Thrusters, [5.4, 3.0, 15.0], [0.6, 0.6, 0.8]);
    l.module(K::Radiator, [0.0, 9.2, 9.6], [0.2, 4.2, 5.4]);
    l.module(K::Radiator, [0.0, -9.2, 9.6], [0.2, 4.2, 5.4]);
    l.railgun([0.0, 1.8, -12.0], [0.7, 0.7, 7.0], [0.0, 1.8, -22.8], 9.0);
    l.tube(
        [2.2, -2.0, -16.0],
        [0.5, 0.5, 2.6],
        [2.2, -2.0, -22.0],
        [0.0, 0.0, -1.0],
    );
    l.tube(
        [-2.2, -2.0, -16.0],
        [0.5, 0.5, 2.6],
        [-2.2, -2.0, -22.0],
        [0.0, 0.0, -1.0],
    );
    l.pdc([3.8, 0.0, -9.6], [1.0, 0.0, 0.0]);
    l.pdc([-3.8, 0.0, -9.6], [-1.0, 0.0, 0.0]);
    l.pdc([0.0, 3.8, -5.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -3.8, -5.0], [0.0, -1.0, 0.0]);
    l.crew(bridge, &[Pilot, Gunner, Sensors]);
    l.crew(engineering, &[Engineer, Engineer]);
    ShipSpec {
        class: ShipClass::Aurora,
        faction: Faction::Meridian,
        name: "Aurora",
        role: "Patrulha",
        length: 46.0,
        radius: 26.0,
        cruise_g: 5.0,
        max_g: 9.5,
        strafe_g: 1.2,
        turn_acceleration: turn_acceleration(46.0, 0.94),
        turn_rate: turn_rate(46.0, 0.94),
        delta_v: 28_000.0,
        pdc_rounds: 1800,
        rail_reload: 5.0,
        rail_slugs: 28,
        torpedoes: 5,
        tube_reload: 5.0,
        decoys: 4,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Meridian torpedo frigate: a slim spine between two slabs of launch cells.
fn penumbra() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -10.0], [5.0, 5.0, 28.0], 58.0);
    l.hull([13.0, 0.0, -8.0], [5.0, 8.0, 17.0], 64.0);
    l.hull([-13.0, 0.0, -8.0], [5.0, 8.0, 17.0], 64.0);
    l.hull([0.0, 0.0, 28.0], [8.0, 8.0, 10.0], 50.0);
    let bridge = l.module(K::Bridge, [0.0, 0.0, -28.0], [3.4, 3.4, 2.6]);
    let quarters = l.module(K::Quarters, [0.0, 0.0, -20.0], [3.4, 3.4, 3.2]);
    let engineering = l.module(K::Engineering, [0.0, 0.0, 21.6], [4.0, 4.0, 2.6]);
    l.module(K::Reactor, [0.0, 0.0, 30.0], [4.4, 4.4, 4.8]);
    l.module(K::Drive, [0.0, 0.0, 43.4], [5.4, 5.4, 5.6]);
    l.module(K::Tank, [0.0, 0.0, 6.0], [3.8, 3.8, 9.0]);
    l.mirrored(K::Magazine, [13.0, 0.0, -2.0], [3.4, 5.4, 6.0]);
    l.module(K::Sensors, [0.0, 7.6, -30.0], [1.1, 2.2, 1.1]);
    l.mirrored(K::Thrusters, [6.0, 0.0, -34.0], [0.9, 0.9, 1.4]);
    l.mirrored(K::Thrusters, [9.0, 0.0, 30.0], [0.9, 0.9, 1.4]);
    l.mirrored(K::Radiator, [17.0, 0.0, 27.0], [7.4, 0.3, 8.0]);
    l.railgun([0.0, 4.6, -12.0], [2.4, 1.9, 3.6], [0.0, 7.4, -12.0], 105.0);
    for x in [10.6, 15.4, -10.6, -15.4] {
        l.tube(
            [x, 4.4, -18.0],
            [0.9, 0.9, 5.0],
            [x, 4.4, -25.4],
            [0.0, 0.0, -1.0],
        );
        l.tube(
            [x, -4.4, -18.0],
            [0.9, 0.9, 5.0],
            [x, -4.4, -25.4],
            [0.0, 0.0, -1.0],
        );
    }
    for x in [1.0, -1.0] {
        l.pdc([x * 18.0, 0.0, -14.0], [x, 0.0, 0.0]);
        l.pdc([x * 13.0, 8.0, 2.0], [0.0, 1.0, 0.0]);
        l.pdc([x * 13.0, -8.0, 2.0], [0.0, -1.0, 0.0]);
    }
    l.pdc([0.0, -5.0, -28.0], [0.0, -1.0, 0.0]);
    l.crew(bridge, &[Pilot, Gunner, Sensors, Gunner]);
    l.crew(quarters, &[Pilot, Gunner, Engineer, Sensors]);
    l.crew(engineering, &[Engineer, Engineer, Engineer]);
    ShipSpec {
        class: ShipClass::Penumbra,
        faction: Faction::Meridian,
        name: "Penumbra",
        role: "Fragata de torpedos",
        length: 92.0,
        radius: 52.0,
        cruise_g: 3.2,
        max_g: 6.2,
        strafe_g: 0.6,
        turn_acceleration: turn_acceleration(92.0, 0.94),
        turn_rate: turn_rate(92.0, 0.94),
        delta_v: 24_000.0,
        pdc_rounds: 2200,
        rail_reload: 7.5,
        rail_slugs: 35,
        torpedoes: 32,
        tube_reload: 10.0,
        decoys: 6,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Meridian escort: a broad collar crowded with defence cannons around a plain hull.
fn eclipse() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -30.0], [7.4, 7.4, 28.0], 70.0);
    l.hull([0.0, 0.0, -16.0], [19.0, 19.0, 4.6], 96.0);
    l.hull([0.0, 0.0, 20.0], [11.0, 11.0, 22.0], 52.0);
    let bridge = l.module(K::Bridge, [0.0, 0.0, -34.0], [4.4, 4.4, 2.8]);
    let quarters = l.module(K::Quarters, [0.0, 0.0, -24.0], [5.0, 5.0, 3.8]);
    let engineering = l.module(K::Engineering, [0.0, 0.0, 20.0], [5.0, 5.0, 3.0]);
    l.module(K::Reactor, [0.0, 0.0, 33.0], [5.4, 5.4, 5.8]);
    l.module(K::Drive, [0.0, 0.0, 50.6], [6.8, 6.8, 7.2]);
    l.mirrored(K::Tank, [6.4, 0.0, 7.0], [3.6, 7.0, 8.0]);
    l.module(K::Magazine, [0.0, -3.0, -46.0], [4.0, 2.4, 4.6]);
    l.module(K::Sensors, [0.0, 11.0, -40.0], [1.4, 3.0, 1.4]);
    l.mirrored(K::Thrusters, [8.4, 0.0, -52.0], [1.1, 1.1, 1.6]);
    l.mirrored(K::Thrusters, [12.0, 0.0, 34.0], [1.1, 1.1, 1.6]);
    l.module(K::Radiator, [0.0, 20.0, 24.0], [0.35, 8.4, 13.0]);
    l.module(K::Radiator, [0.0, -20.0, 24.0], [0.35, 8.4, 13.0]);
    l.railgun([0.0, 7.0, -34.0], [2.4, 2.0, 3.6], [0.0, 9.8, -34.0], 105.0);
    l.tube(
        [3.6, 3.0, -52.0],
        [0.9, 0.9, 5.0],
        [3.6, 3.0, -58.6],
        [0.0, 0.0, -1.0],
    );
    l.tube(
        [-3.6, 3.0, -52.0],
        [0.9, 0.9, 5.0],
        [-3.6, 3.0, -58.6],
        [0.0, 0.0, -1.0],
    );
    for turn in 0..10 {
        let angle = (f64::from(turn) + 0.5) * std::f64::consts::TAU / 10.0;
        let (sin, cos) = angle.sin_cos();
        l.pdc([cos * 19.0, sin * 19.0, -16.0], [cos, sin, 0.0]);
    }
    for (x, y) in [(1.0, 0.0), (-1.0, 0.0)] {
        l.pdc([x * 7.4, y, -44.0], [x, 0.0, -0.3]);
        l.pdc([x * 11.0, y, 12.0], [x, 0.0, 0.3]);
    }
    l.crew(bridge, &[Pilot, Gunner, Sensors, Gunner, Sensors]);
    l.crew(quarters, &[Gunner, Gunner, Engineer, Pilot, Gunner]);
    l.crew(engineering, &[Engineer, Engineer, Engineer, Engineer]);
    ShipSpec {
        class: ShipClass::Eclipse,
        faction: Faction::Meridian,
        name: "Eclipse",
        role: "Escolta antitorpedo",
        length: 116.0,
        radius: 64.0,
        cruise_g: 3.0,
        max_g: 5.8,
        strafe_g: 0.5,
        turn_acceleration: turn_acceleration(116.0, 0.94),
        turn_rate: turn_rate(116.0, 0.94),
        delta_v: 24_000.0,
        pdc_rounds: 3800,
        rail_reload: 7.0,
        rail_slugs: 50,
        torpedoes: 8,
        tube_reload: 10.0,
        decoys: 14,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Meridian artillery ship: three keel guns most of the hull long, and little else.
fn apogee() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -44.0], [13.0, 6.4, 42.0], 150.0);
    l.hull([0.0, 0.0, 14.0], [15.0, 12.0, 17.0], 92.0);
    l.hull([0.0, 0.0, 50.0], [13.0, 13.0, 19.0], 84.0);
    let bridge = l.module(K::Bridge, [0.0, 0.0, 3.0], [6.0, 5.0, 3.4]);
    let quarters = l.module(K::Quarters, [0.0, 0.0, 14.0], [7.0, 6.0, 4.6]);
    let engineering = l.module(K::Engineering, [0.0, 0.0, 38.0], [6.0, 6.0, 3.8]);
    l.module(K::Reactor, [0.0, 0.0, 54.0], [7.4, 7.4, 8.0]);
    l.module(K::Drive, [0.0, 0.0, 78.0], [9.4, 9.4, 10.0]);
    l.mirrored(K::Tank, [18.4, 0.0, 40.0], [5.0, 5.0, 17.0]);
    l.module(K::Magazine, [0.0, -6.6, 20.0], [6.0, 3.4, 6.0]);
    l.module(K::Sensors, [0.0, 15.4, 8.0], [1.8, 4.0, 1.8]);
    l.mirrored(K::Thrusters, [14.2, 0.0, -76.0], [1.3, 1.3, 2.0]);
    l.mirrored(K::Thrusters, [14.2, 6.0, 64.0], [1.3, 1.3, 2.0]);
    l.module(K::Radiator, [0.0, 25.0, 50.0], [0.45, 11.0, 17.0]);
    l.module(K::Radiator, [0.0, -25.0, 50.0], [0.45, 11.0, 17.0]);
    for x in [0.0, 8.4, -8.4] {
        l.railgun([x, 0.0, -46.0], [1.7, 1.7, 36.0], [x, 0.0, -90.0], 6.0);
    }
    l.tube(
        [6.0, 8.0, 0.0],
        [0.9, 0.9, 5.0],
        [6.0, 9.4, -4.4],
        [0.0, 0.05, -1.0],
    );
    l.tube(
        [-6.0, 8.0, 0.0],
        [0.9, 0.9, 5.0],
        [-6.0, 9.4, -4.4],
        [0.0, 0.05, -1.0],
    );
    for x in [1.0, -1.0] {
        l.pdc([x * 13.0, 0.0, -56.0], [x, 0.0, 0.0]);
        l.pdc([x * 15.0, 0.0, 10.0], [x, 0.0, 0.0]);
        l.pdc([x * 8.0, 12.0, 18.0], [x * 0.2, 1.0, 0.0]);
        l.pdc([x * 8.0, -12.0, 14.0], [x * 0.2, -1.0, 0.0]);
    }
    l.crew(bridge, &[Pilot, Gunner, Sensors, Gunner, Pilot, Gunner]);
    l.crew(
        quarters,
        &[Gunner, Gunner, Engineer, Sensors, Engineer, Gunner],
    );
    l.crew(engineering, &[Engineer; 6]);
    ShipSpec {
        class: ShipClass::Apogee,
        faction: Faction::Meridian,
        name: "Apogeu",
        role: "Artilharia pesada",
        length: 178.0,
        radius: 98.0,
        cruise_g: 2.0,
        max_g: 4.0,
        strafe_g: 0.3,
        turn_acceleration: turn_acceleration(178.0, 0.94),
        turn_rate: turn_rate(178.0, 0.94),
        delta_v: 21_000.0,
        pdc_rounds: 3000,
        rail_reload: 8.0,
        rail_slugs: 150,
        torpedoes: 12,
        tube_reload: 10.0,
        decoys: 9,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Vesper scout: a crew of three, one gun and more thrust than sense.
fn needle() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -5.4], [1.5, 1.2, 7.2], 26.0);
    l.hull([0.0, 0.0, 5.4], [2.6, 1.7, 4.2], 20.0);
    let bridge = l.module(K::Bridge, [0.0, 0.1, -3.0], [1.1, 0.9, 1.5]);
    let engineering = l.module(K::Engineering, [0.0, 0.0, 2.2], [1.4, 1.0, 1.0]);
    l.module(K::Quarters, [0.0, 0.0, -0.2], [1.1, 0.9, 0.9]);
    l.module(K::Reactor, [0.0, 0.0, 6.0], [1.4, 1.3, 1.9]);
    l.module(K::Drive, [0.0, 0.0, 11.8], [2.1, 2.1, 2.4]);
    l.mirrored(K::Tank, [1.9, 0.0, 5.0], [0.6, 0.9, 2.6]);
    l.module(K::Magazine, [0.0, -0.8, 0.8], [1.0, 0.4, 1.2]);
    l.module(K::Sensors, [0.0, 1.5, -6.6], [0.4, 0.5, 0.6]);
    l.mirrored(K::Thrusters, [1.9, 0.0, -7.0], [0.4, 0.4, 0.6]);
    l.mirrored(K::Thrusters, [3.2, 0.0, 8.0], [0.4, 0.4, 0.6]);
    l.module(K::Radiator, [0.0, 4.2, 5.4], [0.15, 2.2, 3.0]);
    l.railgun([0.0, -0.3, -6.4], [0.5, 0.5, 5.0], [0.0, -1.7, -15.0], 8.0);
    l.tube(
        [1.2, -1.2, -1.0],
        [0.45, 0.4, 2.4],
        [1.2, -1.6, -5.0],
        [0.05, -0.1, -1.0],
    );
    l.pdc([0.0, -1.7, 4.6], [0.0, -1.0, 0.0]);
    l.crew(bridge, &[Pilot, Gunner, Sensors]);
    l.crew(engineering, &[Engineer]);
    ShipSpec {
        class: ShipClass::Needle,
        faction: Faction::Vesper,
        name: "Agulha",
        role: "Batedor",
        length: 28.0,
        radius: 16.0,
        cruise_g: 8.0,
        max_g: 14.5,
        strafe_g: 1.9,
        turn_acceleration: turn_acceleration(28.0, 1.10),
        turn_rate: turn_rate(28.0, 1.10),
        delta_v: 36_000.0,
        pdc_rounds: 1200,
        rail_reload: 3.4,
        rail_slugs: 18,
        torpedoes: 2,
        tube_reload: 6.0,
        decoys: 4,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Vesper corvette, lopsided on purpose: the crew to port, the guns to starboard.
fn sabre() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -20.0], [3.8, 2.8, 20.0], 60.0);
    l.hull([0.0, 0.0, 14.0], [7.6, 5.0, 15.0], 46.0);
    l.hull([15.0, 0.0, 2.0], [3.6, 3.0, 24.0], 66.0);
    let bridge = l.module(K::Bridge, [-1.0, 0.4, 2.0], [3.6, 2.4, 2.6]);
    let quarters = l.module(K::Quarters, [0.0, 0.0, 8.6], [4.4, 2.8, 3.0]);
    let engineering = l.module(K::Engineering, [0.0, 0.0, 15.2], [4.0, 3.0, 2.4]);
    l.module(K::Reactor, [0.0, 0.0, 22.6], [3.8, 3.8, 4.2]);
    l.module(K::Drive, [0.0, 0.0, 36.6], [4.8, 4.8, 5.4]);
    l.module(K::Tank, [-5.4, 0.0, 15.0], [1.8, 3.2, 9.0]);
    l.module(K::Tank, [15.0, 0.0, 14.0], [2.4, 2.0, 9.0]);
    l.module(K::Magazine, [15.0, 0.0, -4.0], [2.6, 2.0, 4.6]);
    l.module(K::Sensors, [0.0, 4.0, -14.0], [0.9, 1.2, 1.8]);
    l.module(K::Thrusters, [-4.8, 0.0, -20.0], [0.8, 0.8, 1.2]);
    l.module(K::Thrusters, [19.4, 0.0, -14.0], [0.8, 0.8, 1.2]);
    l.module(K::Thrusters, [-8.6, 0.0, 24.0], [0.8, 0.8, 1.2]);
    l.module(K::Thrusters, [19.4, 0.0, 20.0], [0.8, 0.8, 1.2]);
    l.module(K::Radiator, [0.0, 12.4, 16.0], [0.3, 6.8, 10.0]);
    l.module(K::Radiator, [0.0, -12.4, 16.0], [0.3, 6.8, 10.0]);
    l.railgun(
        [0.0, -0.6, -20.0],
        [1.0, 1.0, 14.0],
        [0.0, -3.4, -46.0],
        7.0,
    );
    l.railgun([15.0, 2.6, -8.0], [2.2, 1.6, 3.4], [15.0, 5.2, -8.0], 105.0);
    l.tube(
        [13.6, -1.0, -16.0],
        [0.7, 0.7, 4.0],
        [13.6, -1.4, -23.0],
        [0.0, 0.0, -1.0],
    );
    l.tube(
        [16.4, -1.0, -16.0],
        [0.7, 0.7, 4.0],
        [16.4, -1.4, -23.0],
        [0.0, 0.0, -1.0],
    );
    l.pdc([-7.6, 0.0, 8.0], [-1.0, 0.0, 0.0]);
    l.pdc([18.6, 0.0, 4.0], [1.0, 0.0, 0.0]);
    l.pdc([15.0, -3.0, 6.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, 2.8, -6.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -5.0, 5.0], [0.0, -1.0, 0.0]);
    l.crew(bridge, &[Pilot, Gunner, Sensors, Gunner]);
    l.crew(quarters, &[Gunner, Engineer, Pilot]);
    l.crew(engineering, &[Engineer, Engineer]);
    ShipSpec {
        class: ShipClass::Sabre,
        faction: Faction::Vesper,
        name: "Sabre",
        role: "Corveta assimétrica",
        length: 84.0,
        radius: 48.0,
        cruise_g: 4.0,
        max_g: 8.0,
        strafe_g: 0.9,
        turn_acceleration: turn_acceleration(84.0, 1.10),
        turn_rate: turn_rate(84.0, 1.10),
        delta_v: 28_000.0,
        pdc_rounds: 2200,
        rail_reload: 5.0,
        rail_slugs: 70,
        torpedoes: 10,
        tube_reload: 7.0,
        decoys: 6,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Vesper marksman: a hundred and twenty metres of barrel with a ship around it.
fn lance() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -30.0], [3.4, 2.6, 32.0], 76.0);
    l.hull([0.0, 0.0, 22.0], [6.4, 4.8, 22.0], 54.0);
    let bridge = l.module(K::Bridge, [0.0, 0.4, 6.0], [3.4, 2.6, 2.8]);
    let quarters = l.module(K::Quarters, [0.0, 0.0, 14.0], [4.0, 3.0, 3.4]);
    let engineering = l.module(K::Engineering, [0.0, 0.0, 22.0], [4.0, 3.2, 2.6]);
    l.module(K::Reactor, [0.0, 0.0, 33.0], [4.2, 4.2, 5.4]);
    l.module(K::Drive, [0.0, 0.0, 52.0], [5.4, 5.4, 6.6]);
    l.mirrored(K::Tank, [9.4, 0.0, 24.0], [2.6, 2.6, 13.0]);
    l.module(K::Magazine, [0.0, -2.8, 12.0], [2.8, 1.2, 3.0]);
    l.module(K::Sensors, [0.0, 4.6, -16.0], [1.4, 1.8, 3.0]);
    l.mirrored(K::Thrusters, [4.4, 0.0, -48.0], [0.9, 0.9, 1.4]);
    l.mirrored(K::Thrusters, [7.4, 3.0, 38.0], [0.9, 0.9, 1.4]);
    l.module(K::Radiator, [0.0, 14.4, 24.0], [0.3, 9.0, 15.0]);
    l.module(K::Radiator, [0.0, -14.4, 24.0], [0.3, 9.0, 15.0]);
    l.railgun([0.0, 0.0, -28.0], [1.3, 1.3, 30.0], [0.0, -3.4, -70.0], 7.0);
    l.tube(
        [3.6, -1.6, 2.0],
        [0.8, 0.8, 4.4],
        [4.0, -3.4, -4.6],
        [0.05, -0.05, -1.0],
    );
    l.pdc([0.0, 4.8, 14.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -4.8, 18.0], [0.0, -1.0, 0.0]);
    l.pdc([3.4, 0.0, -24.0], [1.0, 0.0, 0.0]);
    l.pdc([-3.4, 0.0, -24.0], [-1.0, 0.0, 0.0]);
    l.crew(bridge, &[Pilot, Gunner, Sensors, Gunner]);
    l.crew(quarters, &[Sensors, Engineer, Pilot, Gunner]);
    l.crew(engineering, &[Engineer, Engineer]);
    ShipSpec {
        class: ShipClass::Lance,
        faction: Faction::Vesper,
        name: "Lança",
        role: "Atirador de longa distância",
        length: 124.0,
        radius: 72.0,
        cruise_g: 3.6,
        max_g: 7.2,
        strafe_g: 0.7,
        turn_acceleration: turn_acceleration(124.0, 1.10),
        turn_rate: turn_rate(124.0, 1.10),
        delta_v: 28_000.0,
        pdc_rounds: 2000,
        rail_reload: 2.8,
        rail_slugs: 90,
        torpedoes: 4,
        tube_reload: 9.0,
        decoys: 7,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Vesper cruiser: four gun blades in a cross around a short core.
fn scimitar() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -26.0], [6.6, 4.8, 34.0], 92.0);
    l.hull([0.0, 0.0, 28.0], [12.0, 8.4, 26.0], 70.0);
    for (x, y) in [(20.0, 11.0), (-20.0, 11.0), (20.0, -11.0), (-20.0, -11.0)] {
        l.hull([x, y, 4.0], [4.4, 3.4, 30.0], 62.0);
    }
    let bridge = l.module(K::Bridge, [0.0, 0.6, -8.0], [5.0, 3.0, 3.2]);
    let quarters = l.module(K::Quarters, [0.0, 0.0, 6.0], [6.4, 4.4, 4.2]);
    let engineering = l.module(K::Engineering, [0.0, 0.0, 24.0], [5.6, 5.0, 3.4]);
    l.module(K::Reactor, [0.0, 0.0, 40.0], [6.4, 6.4, 7.4]);
    l.module(K::Drive, [0.0, 0.0, 66.0], [8.0, 8.0, 9.0]);
    l.mirrored(K::Tank, [8.8, 0.0, 30.0], [2.4, 5.2, 14.0]);
    l.module(K::Magazine, [0.0, -3.0, -24.0], [4.2, 1.6, 6.0]);
    l.module(K::Sensors, [0.0, 7.0, -32.0], [1.4, 1.8, 2.6]);
    for (x, y) in [(25.4, 11.0), (-25.4, 11.0), (25.4, -11.0), (-25.4, -11.0)] {
        l.module(
            K::Thrusters,
            [x, y, if y > 0.0 { -20.0 } else { 28.0 }],
            [1.1, 1.0, 1.7],
        );
    }
    l.module(K::Radiator, [0.0, 20.0, 34.0], [0.35, 10.6, 17.0]);
    l.module(K::Radiator, [0.0, -20.0, 34.0], [0.35, 10.6, 17.0]);
    l.railgun(
        [20.0, 13.0, -8.0],
        [2.4, 1.8, 3.6],
        [20.0, 16.4, -8.0],
        105.0,
    );
    l.railgun(
        [-20.0, 13.0, -8.0],
        [2.4, 1.8, 3.6],
        [-20.0, 16.4, -8.0],
        105.0,
    );
    l.railgun(
        [0.0, -4.4, -34.0],
        [2.4, 1.8, 3.6],
        [0.0, -7.6, -34.0],
        105.0,
    );
    for (x, y) in [(20.0, 11.0), (-20.0, 11.0), (20.0, -11.0), (-20.0, -11.0)] {
        l.tube(
            [x, y, -18.0],
            [0.9, 0.9, 5.0],
            [x, y, -27.0],
            [0.0, 0.0, -1.0],
        );
        l.pdc([x * 1.22, y, 10.0], [x, 0.0, 0.0]);
        l.pdc([x, y * 1.31, 20.0], [0.0, y, 0.0]);
    }
    l.crew(bridge, &[Pilot, Gunner, Sensors, Gunner, Pilot, Sensors]);
    l.crew(quarters, &[Gunner, Engineer, Gunner, Engineer, Gunner]);
    l.crew(engineering, &[Engineer; 5]);
    ShipSpec {
        class: ShipClass::Scimitar,
        faction: Faction::Vesper,
        name: "Cimitarra",
        role: "Cruzador em X",
        length: 158.0,
        radius: 86.0,
        cruise_g: 2.9,
        max_g: 5.8,
        strafe_g: 0.5,
        turn_acceleration: turn_acceleration(158.0, 1.10),
        turn_rate: turn_rate(158.0, 1.10),
        delta_v: 25_000.0,
        pdc_rounds: 2800,
        rail_reload: 6.0,
        rail_slugs: 110,
        torpedoes: 18,
        tube_reload: 10.0,
        decoys: 8,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Rings gunboat: a tug cab with a cannon mount wherever there was room.
fn spark() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.4, -10.4], [2.6, 2.2, 4.0], 30.0);
    l.hull([0.0, 0.0, -0.6], [1.1, 1.1, 6.6], 16.0);
    l.hull([0.0, 0.0, 8.6], [3.4, 3.4, 3.4], 26.0);
    let bridge = l.module(K::Bridge, [0.0, 0.6, -11.4], [1.7, 1.4, 1.5]);
    let engineering = l.module(K::Engineering, [0.0, 0.4, -8.2], [1.7, 1.3, 1.1]);
    l.module(K::Quarters, [0.0, 0.0, 5.8], [1.6, 1.6, 0.6]);
    l.module(K::Reactor, [0.0, 0.0, 8.8], [1.9, 1.9, 2.0]);
    l.module(K::Drive, [0.0, 0.0, 14.8], [2.5, 2.5, 2.8]);
    l.mirrored(K::Tank, [3.4, 0.0, -0.4], [1.9, 1.9, 1.9]);
    l.module(K::Magazine, [0.0, 0.0, 1.6], [0.9, 0.9, 1.2]);
    l.module(K::Sensors, [1.2, 3.4, -9.6], [0.4, 1.1, 0.4]);
    l.mirrored(K::Thrusters, [3.1, 0.4, -11.6], [0.5, 0.5, 0.7]);
    l.mirrored(K::Thrusters, [3.9, 0.0, 9.0], [0.5, 0.5, 0.7]);
    l.module(K::Radiator, [0.0, 5.8, 8.0], [0.2, 2.6, 2.8]);
    l.railgun(
        [-1.2, -1.6, -8.6],
        [0.6, 0.6, 4.4],
        [-1.2, -2.6, -17.0],
        10.0,
    );
    l.tube(
        [1.4, -1.2, -7.4],
        [0.45, 0.45, 2.4],
        [1.4, -2.2, -11.0],
        [0.0, -0.05, -1.0],
    );
    l.pdc([0.0, 2.6, -8.0], [0.0, 1.0, 0.0]);
    l.pdc([2.6, 0.2, -8.4], [1.0, 0.0, 0.0]);
    l.pdc([-2.6, 0.2, -8.4], [-1.0, 0.0, 0.0]);
    l.pdc([0.0, -3.4, 8.0], [0.0, -1.0, 0.0]);
    l.crew(bridge, &[Pilot, Gunner, Sensors]);
    l.crew(engineering, &[Engineer]);
    ShipSpec {
        class: ShipClass::Spark,
        faction: Faction::Rings,
        name: "Faísca",
        role: "Canhoneira",
        length: 35.0,
        radius: 20.0,
        cruise_g: 6.0,
        max_g: 11.0,
        strafe_g: 1.4,
        turn_acceleration: turn_acceleration(35.0, 1.0),
        turn_rate: turn_rate(35.0, 1.0),
        delta_v: 30_000.0,
        pdc_rounds: 2600,
        rail_reload: 6.0,
        rail_slugs: 16,
        torpedoes: 3,
        tube_reload: 6.0,
        decoys: 4,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Rings brawler: the bow is a slab of mining shield meant to face the enemy.
fn hammer() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -27.0], [12.0, 11.0, 9.0], 300.0);
    l.hull([0.0, 0.0, -4.0], [3.0, 3.0, 15.0], 40.0);
    l.hull([9.0, 0.0, -4.0], [4.4, 5.0, 10.0], 60.0);
    l.hull([-9.0, 0.0, -4.0], [4.4, 5.0, 10.0], 60.0);
    l.hull([0.0, 0.0, 20.0], [8.4, 8.4, 9.0], 70.0);
    let bridge = l.module(K::Bridge, [0.0, 0.0, -23.0], [5.0, 4.0, 2.8]);
    let quarters = l.module(K::Quarters, [9.0, 0.0, -6.0], [3.0, 3.2, 3.4]);
    let engineering = l.module(K::Engineering, [0.0, 0.0, 14.6], [4.4, 4.4, 2.4]);
    l.module(K::Reactor, [0.0, 0.0, 21.6], [4.8, 4.8, 4.6]);
    l.module(K::Drive, [0.0, 0.0, 34.4], [6.4, 6.4, 6.0]);
    l.module(K::Tank, [0.0, 7.0, 2.0], [4.0, 4.0, 4.0]);
    l.module(K::Tank, [0.0, -7.0, 2.0], [4.0, 4.0, 4.0]);
    l.module(K::Magazine, [-9.0, 0.0, -3.0], [2.8, 3.0, 4.0]);
    l.module(K::Sensors, [6.0, 13.4, -22.0], [1.1, 2.6, 1.1]);
    l.mirrored(K::Thrusters, [13.2, 0.0, -24.0], [1.0, 1.0, 1.4]);
    l.mirrored(K::Thrusters, [9.6, 0.0, 22.0], [1.0, 1.0, 1.4]);
    l.mirrored(K::Radiator, [17.0, 6.0, 19.0], [8.0, 0.3, 7.0]);
    l.railgun(
        [0.0, 10.4, -23.0],
        [2.4, 2.0, 3.6],
        [0.0, 14.0, -23.0],
        105.0,
    );
    l.railgun(
        [0.0, -10.4, -23.0],
        [2.4, 2.0, 3.6],
        [0.0, -14.0, -23.0],
        105.0,
    );
    l.tube(
        [-7.4, -3.0, -8.0],
        [0.8, 0.8, 4.4],
        [-7.4, -6.0, -14.4],
        [0.0, -0.1, -1.0],
    );
    l.tube(
        [-10.6, -3.0, -8.0],
        [0.8, 0.8, 4.4],
        [-10.6, -6.0, -14.4],
        [0.0, -0.1, -1.0],
    );
    for x in [1.0, -1.0] {
        l.pdc([x * 12.0, 4.0, -30.0], [x, 0.0, 0.0]);
        l.pdc([x * 12.0, -4.0, -30.0], [x, 0.0, 0.0]);
        l.pdc([x * 8.4, 0.0, 16.0], [x, 0.0, 0.0]);
        l.pdc([x * 3.0, x * 8.4, 22.0], [0.0, x, 0.0]);
    }
    l.crew(bridge, &[Pilot, Gunner, Sensors, Gunner]);
    l.crew(quarters, &[Gunner, Engineer, Pilot]);
    l.crew(engineering, &[Engineer, Engineer, Engineer]);
    ShipSpec {
        class: ShipClass::Hammer,
        faction: Faction::Rings,
        name: "Marreta",
        role: "Aríete blindado",
        length: 80.0,
        radius: 46.0,
        cruise_g: 3.4,
        max_g: 6.6,
        strafe_g: 0.7,
        turn_acceleration: turn_acceleration(80.0, 1.0),
        turn_rate: turn_rate(80.0, 1.0),
        delta_v: 23_000.0,
        pdc_rounds: 3000,
        rail_reload: 6.5,
        rail_slugs: 60,
        torpedoes: 8,
        tube_reload: 8.0,
        decoys: 6,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Rings missile barge: four racks, twelve tubes and a crew that sleeps between them.
fn swarm() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.6, -36.0], [6.4, 5.4, 9.0], 44.0);
    l.hull([0.0, 0.0, -2.0], [2.8, 2.8, 26.0], 30.0);
    for (x, y) in [(8.6, 6.4), (-8.6, 6.4), (8.6, -6.4), (-8.6, -6.4)] {
        l.hull([x, y, -4.0], [4.6, 4.4, 15.0], 40.0);
    }
    l.hull([0.0, 0.0, 30.0], [7.6, 7.6, 9.0], 46.0);
    let bridge = l.module(K::Bridge, [0.0, 1.2, -38.0], [4.0, 3.0, 2.6]);
    let quarters = l.module(K::Quarters, [0.0, 0.6, -31.4], [4.2, 3.2, 2.8]);
    let engineering = l.module(K::Engineering, [0.0, 0.0, 24.6], [4.2, 4.2, 2.4]);
    l.module(K::Reactor, [0.0, 0.0, 31.6], [4.6, 4.6, 4.4]);
    l.module(K::Drive, [0.0, 0.0, 44.4], [6.0, 6.0, 6.2]);
    l.mirrored(K::Tank, [8.0, 0.0, 17.4], [4.0, 4.0, 4.0]);
    for (x, y) in [(8.6, 6.4), (-8.6, 6.4), (8.6, -6.4), (-8.6, -6.4)] {
        l.module(K::Magazine, [x, y, 3.0], [2.8, 2.6, 4.4]);
        for shift in [-2.4, 0.0, 2.4] {
            l.tube(
                [x + shift, y, -13.0],
                [0.7, 0.7, 4.4],
                [x + shift, y, -19.4],
                [0.0, 0.0, -1.0],
            );
        }
    }
    l.module(K::Sensors, [-3.0, 8.4, -35.0], [1.0, 2.4, 1.0]);
    l.mirrored(K::Thrusters, [7.4, 0.6, -40.0], [0.9, 0.9, 1.3]);
    l.mirrored(K::Thrusters, [8.8, 0.0, 31.0], [0.9, 0.9, 1.3]);
    l.mirrored(K::Radiator, [16.0, 6.0, 30.0], [7.4, 0.3, 7.0]);
    l.railgun([0.0, 5.0, -33.0], [2.2, 1.6, 3.4], [0.0, 7.8, -33.0], 105.0);
    l.pdc([0.0, -4.8, -37.0], [0.0, -1.0, 0.0]);
    l.pdc([13.2, 6.4, -4.0], [1.0, 0.2, 0.0]);
    l.pdc([-13.2, 6.4, -4.0], [-1.0, 0.2, 0.0]);
    l.pdc([13.2, -6.4, -4.0], [1.0, -0.2, 0.0]);
    l.pdc([-13.2, -6.4, -4.0], [-1.0, -0.2, 0.0]);
    l.pdc([0.0, 7.6, 28.0], [0.0, 1.0, 0.1]);
    l.crew(bridge, &[Pilot, Gunner, Sensors, Gunner]);
    l.crew(quarters, &[Gunner, Engineer, Pilot, Gunner]);
    l.crew(engineering, &[Engineer, Engineer, Engineer]);
    ShipSpec {
        class: ShipClass::Swarm,
        faction: Faction::Rings,
        name: "Enxame",
        role: "Barcaça de torpedos",
        length: 98.0,
        radius: 54.0,
        cruise_g: 3.0,
        max_g: 5.8,
        strafe_g: 0.6,
        turn_acceleration: turn_acceleration(98.0, 1.0),
        turn_rate: turn_rate(98.0, 1.0),
        delta_v: 24_000.0,
        pdc_rounds: 2000,
        rail_reload: 8.0,
        rail_slugs: 24,
        torpedoes: 60,
        tube_reload: 16.0,
        decoys: 6,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

/// Rings cruiser: a yard ship that kept its cranes and added guns between them.
fn windlass() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 1.0, -56.0], [9.0, 7.4, 12.0], 88.0);
    l.hull([0.0, 0.0, -4.0], [4.4, 4.4, 42.0], 56.0);
    l.hull([13.0, 0.0, -14.0], [6.0, 7.6, 14.0], 62.0);
    l.hull([-13.0, 0.0, 8.0], [6.0, 7.6, 14.0], 62.0);
    l.hull([0.0, 0.0, 47.0], [11.4, 11.4, 13.0], 74.0);
    let bridge = l.module(K::Bridge, [0.0, 1.8, -58.0], [5.6, 4.0, 3.4]);
    let quarters = l.module(K::Quarters, [0.0, 1.0, -49.0], [6.0, 4.6, 3.8]);
    let engineering = l.module(K::Engineering, [0.0, 0.0, 38.6], [6.0, 6.0, 3.0]);
    l.module(K::Reactor, [0.0, 0.0, 49.0], [6.8, 6.8, 7.0]);
    l.module(K::Drive, [0.0, 0.0, 67.6], [8.8, 8.8, 9.0]);
    l.module(K::Tank, [-13.0, 0.0, -18.0], [6.4, 6.4, 6.4]);
    l.module(K::Tank, [13.0, 0.0, 14.0], [6.4, 6.4, 6.4]);
    l.module(K::Tank, [0.0, 11.4, 22.0], [6.0, 6.0, 6.0]);
    l.module(K::Tank, [0.0, -11.4, 22.0], [6.0, 6.0, 6.0]);
    l.module(K::Magazine, [13.0, 0.0, -10.0], [3.6, 4.4, 5.4]);
    l.module(K::Sensors, [4.0, 11.6, -55.0], [1.4, 3.2, 1.4]);
    l.mirrored(K::Thrusters, [10.2, 1.0, -62.0], [1.2, 1.2, 1.8]);
    l.mirrored(K::Thrusters, [12.6, 0.0, 50.0], [1.2, 1.2, 1.8]);
    l.mirrored(K::Radiator, [23.0, -8.0, 47.0], [10.0, 0.4, 10.0]);
    l.railgun(
        [0.0, 8.0, -50.0],
        [2.4, 2.0, 3.6],
        [0.0, 11.0, -50.0],
        105.0,
    );
    l.railgun(
        [-13.0, 7.6, 8.0],
        [2.4, 2.0, 3.6],
        [-13.0, 10.4, 8.0],
        105.0,
    );
    l.railgun(
        [13.0, -7.6, -14.0],
        [2.4, 2.0, 3.6],
        [13.0, -10.4, -14.0],
        105.0,
    );
    for y in [4.4, 0.0, -4.4] {
        l.tube(
            [13.0, y, -24.0],
            [0.9, 0.9, 4.0],
            [13.0, y, -28.4],
            [0.0, 0.0, -1.0],
        );
    }
    for x in [1.0, -1.0] {
        l.pdc([x * 9.0, 1.0, -56.0], [x, 0.0, 0.0]);
        l.pdc([x * 11.4, 0.0, 42.0], [x, 0.0, 0.1]);
        l.pdc([x * 5.0, -11.4, 48.0], [x * 0.3, -1.0, 0.2]);
    }
    l.pdc([19.0, 0.0, -16.0], [1.0, 0.0, 0.0]);
    l.pdc([-19.0, 0.0, 10.0], [-1.0, 0.0, 0.0]);
    l.pdc([0.0, 11.4, 50.0], [0.0, 1.0, 0.1]);
    l.crew(bridge, &[Pilot, Gunner, Sensors, Gunner, Pilot]);
    l.crew(quarters, &[Gunner, Engineer, Gunner, Engineer, Sensors]);
    l.crew(engineering, &[Engineer; 5]);
    ShipSpec {
        class: ShipClass::Windlass,
        faction: Faction::Rings,
        name: "Cabrestante",
        role: "Cruzador de estaleiro",
        length: 150.0,
        radius: 82.0,
        cruise_g: 2.6,
        max_g: 5.2,
        strafe_g: 0.45,
        turn_acceleration: turn_acceleration(150.0, 1.0),
        turn_rate: turn_rate(150.0, 1.0),
        delta_v: 24_000.0,
        pdc_rounds: 2800,
        rail_reload: 6.5,
        rail_slugs: 95,
        torpedoes: 18,
        tube_reload: 9.0,
        decoys: 8,
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_can_fly_fight_and_break() {
        for class in ShipClass::ALL {
            let ship = spec(class);
            for kind in [
                K::Bridge,
                K::Reactor,
                K::Drive,
                K::Magazine,
                K::Radiator,
                K::Tank,
            ] {
                assert!(
                    ship.modules_of(kind).next().is_some(),
                    "{class:?} lacks {kind:?}"
                );
            }
            for role in [Pilot, Gunner, Engineer, Sensors] {
                assert!(
                    ship.crew.iter().any(|c| c.role == role),
                    "{class:?} lacks {role:?}"
                );
            }
            assert!(!ship.pdcs.is_empty() && !ship.railguns.is_empty() && !ship.tubes.is_empty());
            assert!(ship.max_g > ship.cruise_g);
        }
    }

    #[test]
    fn turning_never_loads_the_hull_beyond_what_people_survive() {
        for class in ShipClass::EVERY {
            let ship = spec(class);
            let tip = ship.length / 2.0;
            assert!(ship.turn_rate.powi(2) * tip < 6.5 * 9.81, "{class:?}");
            assert!(ship.turn_acceleration * tip < 4.0 * 9.81, "{class:?}");
        }
    }

    #[test]
    fn vital_modules_sit_behind_armor() {
        for class in ShipClass::EVERY {
            let ship = spec(class);
            for module in &ship.modules {
                let exposed = module.kind.is_external() || module.kind == K::Tank;
                let covered = ship.hull.iter().any(|volume| {
                    let offset = (module.shape.center - volume.shape.center).abs();
                    offset.cmple(volume.shape.half + 1.0).all()
                });
                assert!(
                    exposed || covered,
                    "{class:?} {:?} floats outside",
                    module.kind
                );
            }
        }
    }

    #[test]
    fn crew_sits_inside_the_assigned_station() {
        for class in ShipClass::EVERY {
            let ship = spec(class);
            for member in &ship.crew {
                let station = ship.modules[member.station].shape;
                let offset = (member.position - station.center).abs();
                assert!(offset.cmple(station.half).all());
            }
        }
    }
}
