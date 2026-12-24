//! Factions, ship classes and the layout of everything that can break inside a hull.
//!
//! Ship space: nose at -Z, stern at +Z, +Y dorsal, metres. Decks are stacked along Z, so
//! thrust gravity points to the stern.

use super::math::Box3;
use bevy::math::DVec3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
            ],
            Self::Vesper => &[
                "Estrela da Tarde",
                "Lâmina Âmbar",
                "Nono Decreto",
                "Alto Vento",
            ],
            Self::Rings => &[
                "Pão e Gelo",
                "Dona da Poeira",
                "Sem Patrão",
                "Turno da Noite",
            ],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShipClass {
    Equinox,
    Solstice,
    Stiletto,
    Halberd,
    Prospector,
    Monsoon,
}

impl ShipClass {
    pub const ALL: [Self; 6] = [
        Self::Equinox,
        Self::Solstice,
        Self::Stiletto,
        Self::Halberd,
        Self::Prospector,
        Self::Monsoon,
    ];

    pub fn of(faction: Faction) -> [Self; 2] {
        match faction {
            Faction::Meridian => [Self::Equinox, Self::Solstice],
            Faction::Vesper => [Self::Stiletto, Self::Halberd],
            Faction::Rings => [Self::Prospector, Self::Monsoon],
        }
    }

    pub fn is_heavy(self) -> bool {
        match self {
            Self::Equinox | Self::Stiletto | Self::Prospector => false,
            Self::Solstice | Self::Halberd | Self::Monsoon => true,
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
        });
    }

    fn railgun(&mut self, breech: [f64; 3], half: [f64; 3], muzzle: [f64; 3], arc_degrees: f64) {
        let module = self.module(ModuleKind::Railgun, breech, half);
        self.railguns.push(Mount {
            module,
            position: muzzle.into(),
            axis: DVec3::NEG_Z,
            arc: arc_degrees.to_radians(),
        });
    }

    fn tube(&mut self, center: [f64; 3], half: [f64; 3], muzzle: [f64; 3], axis: [f64; 3]) {
        let module = self.module(ModuleKind::Tube, center, half);
        self.tubes.push(Mount {
            module,
            position: muzzle.into(),
            axis: DVec3::from(axis).normalize(),
            arc: 0.0,
        });
    }
}

pub fn spec(class: ShipClass) -> ShipSpec {
    match class {
        ShipClass::Equinox => equinox(),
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
        turn_acceleration: 0.55,
        turn_rate: 0.85,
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
        turn_acceleration: 0.16,
        turn_rate: 0.36,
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
        [0.0, -0.5, -31.0],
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
        turn_acceleration: 0.7,
        turn_rate: 1.0,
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
    l.hull([0.0, 0.0, -8.0], [9.8, 7.0, 20.0], 72.0);
    l.hull([0.0, 0.0, 33.0], [14.0, 9.6, 21.0], 58.0);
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
        [0.0, -1.0, -70.0],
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
        turn_acceleration: 0.2,
        turn_rate: 0.42,
        delta_v: 26_000.0,
        pdc_rounds: 2600,
        rail_reload: 5.5,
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
        turn_acceleration: 0.6,
        turn_rate: 0.9,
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
    l.mirrored(K::Magazine, [12.0, 0.0, -14.0], [4.6, 4.6, 8.0]);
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
        turn_acceleration: 0.15,
        turn_rate: 0.34,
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
    fn vital_modules_sit_behind_armor() {
        for class in ShipClass::ALL {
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
        for class in ShipClass::ALL {
            let ship = spec(class);
            for member in &ship.crew {
                let station = ship.modules[member.station].shape;
                let offset = (member.position - station.center).abs();
                assert!(offset.cmple(station.half).all());
            }
        }
    }
}
