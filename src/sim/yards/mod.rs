//! Where ships are drawn: compartments, armour, weapons and stores of every class.

mod earth;
mod saturn;
mod venus;

use super::arms::{Arsenal, Cannon, Missile, Rail};
use super::math::Box3;
use super::spec::{
    CrewSpec, Faction, HullVolume, ModuleKind, ModuleSpec, Mount, Role, ShipClass, ShipSpec,
};
use Role::{Engineer, Gunner, Pilot, Sensors};
use bevy::math::DVec3;

/// Engines, thrusters and tanks of the current generation, relative to what the drawings say.
const THRUST: f64 = 1.35;
const THRUSTERS: f64 = 2.4;
const PROPELLANT: f64 = 1.25;

pub(super) fn draw(class: ShipClass) -> ShipSpec {
    let mut ship = drawing(class);
    // A depot only turns.
    if class != ShipClass::Depot {
        ship.cruise_g *= THRUST;
        ship.max_g *= THRUST;
        ship.strafe_g *= THRUSTERS;
        ship.delta_v *= PROPELLANT;
    }
    ship
}

fn drawing(class: ShipClass) -> ShipSpec {
    match class {
        ShipClass::Gibraltar => earth::gibraltar(),
        ShipClass::Adriatic => earth::adriatic(),
        ShipClass::Bosporus => earth::bosporus(),
        ShipClass::Atlantic => earth::atlantic(),
        ShipClass::Bering => earth::bering(),
        ShipClass::Magellan => earth::magellan(),
        ShipClass::Hormuz => earth::hormuz(),
        ShipClass::Indian => earth::indian(),
        ShipClass::Dover => earth::dover(),
        ShipClass::Skagerrak => earth::skagerrak(),
        ShipClass::Cook => earth::cook(),
        ShipClass::Malacca => earth::malacca(),
        ShipClass::Sunda => earth::sunda(),
        ShipClass::Tasman => earth::tasman(),
        ShipClass::Bass => earth::bass(),
        ShipClass::Torres => earth::torres(),
        ShipClass::Drake => earth::drake(),
        ShipClass::Marmara => earth::marmara(),
        ShipClass::Caspian => earth::caspian(),
        ShipClass::Austral => earth::austral(),
        ShipClass::Palk => earth::palk(),
        ShipClass::Corinth => earth::corinth(),
        ShipClass::Bahama => earth::bahama(),
        ShipClass::Andaman => earth::andaman(),
        ShipClass::Coral => earth::coral(),
        ShipClass::Sargasso => earth::sargasso(),
        ShipClass::Pacific => earth::pacific(),
        ShipClass::Baltic => earth::baltic(),
        ShipClass::Aegean => earth::aegean(),
        ShipClass::Ionian => earth::ionian(),
        ShipClass::Caribbean => earth::caribbean(),
        ShipClass::Arctic => earth::arctic(),
        ShipClass::Kiel => earth::kiel(),
        ShipClass::Dardanelles => earth::dardanelles(),
        ShipClass::Suez => earth::suez(),
        ShipClass::Panama => earth::panama(),
        ShipClass::Bengal => earth::bengal(),
        ShipClass::Weddell => earth::weddell(),
        ShipClass::Ross => earth::ross(),
        ShipClass::Barents => earth::barents(),
        ShipClass::Artemis => venus::artemis(),
        ShipClass::Danu => venus::danu(),
        ShipClass::Akna => venus::akna(),
        ShipClass::Ishtar => venus::ishtar(),
        ShipClass::Sif => venus::sif(),
        ShipClass::Freyja => venus::freyja(),
        ShipClass::Themis => venus::themis(),
        ShipClass::Lakshmi => venus::lakshmi(),
        ShipClass::Dali => venus::dali(),
        ShipClass::Leda => venus::leda(),
        ShipClass::Ushas => venus::ushas(),
        ShipClass::Aino => venus::aino(),
        ShipClass::Niobe => venus::niobe(),
        ShipClass::Atalanta => venus::atalanta(),
        ShipClass::Rusalka => venus::rusalka(),
        ShipClass::Nokomis => venus::nokomis(),
        ShipClass::Diana => venus::diana(),
        ShipClass::Latona => venus::latona(),
        ShipClass::Sekhmet => venus::sekhmet(),
        ShipClass::Aphrodite => venus::aphrodite(),
        ShipClass::Kali => venus::kali(),
        ShipClass::Innini => venus::innini(),
        ShipClass::Hecate => venus::hecate(),
        ShipClass::Lavinia => venus::lavinia(),
        ShipClass::Sedna => venus::sedna(),
        ShipClass::Fortuna => venus::fortuna(),
        ShipClass::Tellus => venus::tellus(),
        ShipClass::Lada => venus::lada(),
        ShipClass::Eistla => venus::eistla(),
        ShipClass::Thetis => venus::thetis(),
        ShipClass::Guinevere => venus::guinevere(),
        ShipClass::Ovda => venus::ovda(),
        ShipClass::Gula => venus::gula(),
        ShipClass::Maat => venus::maat(),
        ShipClass::Anat => venus::anat(),
        ShipClass::Hathor => venus::hathor(),
        ShipClass::Ozza => venus::ozza(),
        ShipClass::Theia => venus::theia(),
        ShipClass::Nike => venus::nike(),
        ShipClass::Atla => venus::atla(),
        ShipClass::Prometheus => saturn::prometheus(),
        ShipClass::Iapetus => saturn::iapetus(),
        ShipClass::Daphnis => saturn::daphnis(),
        ShipClass::Titan => saturn::titan(),
        ShipClass::Hauler => saturn::hauler(),
        ShipClass::Depot => saturn::depot(),
        ShipClass::Pan => saturn::pan(),
        ShipClass::Mimas => saturn::mimas(),
        ShipClass::Hyperion => saturn::hyperion(),
        ShipClass::Enceladus => saturn::enceladus(),
        ShipClass::Atlas => saturn::atlas(),
        ShipClass::Telesto => saturn::telesto(),
        ShipClass::Helene => saturn::helene(),
        ShipClass::Polydeuces => saturn::polydeuces(),
        ShipClass::Calypso => saturn::calypso(),
        ShipClass::Janus => saturn::janus(),
        ShipClass::Epimetheus => saturn::epimetheus(),
        ShipClass::Methone => saturn::methone(),
        ShipClass::Anthe => saturn::anthe(),
        ShipClass::Pallene => saturn::pallene(),
        ShipClass::Narvi => saturn::narvi(),
        ShipClass::Kiviuq => saturn::kiviuq(),
        ShipClass::Skathi => saturn::skathi(),
        ShipClass::Fornjot => saturn::fornjot(),
        ShipClass::Paaliaq => saturn::paaliaq(),
        ShipClass::Tarvos => saturn::tarvos(),
        ShipClass::Ymir => saturn::ymir(),
        ShipClass::Fenrir => saturn::fenrir(),
        ShipClass::Pandora => saturn::pandora(),
        ShipClass::Albiorix => saturn::albiorix(),
        ShipClass::Siarnaq => saturn::siarnaq(),
        ShipClass::Erriapus => saturn::erriapus(),
        ShipClass::Dione => saturn::dione(),
        ShipClass::Ijiraq => saturn::ijiraq(),
        ShipClass::Surtur => saturn::surtur(),
        ShipClass::Loge => saturn::loge(),
        ShipClass::Hati => saturn::hati(),
        ShipClass::Skoll => saturn::skoll(),
        ShipClass::Bestla => saturn::bestla(),
        ShipClass::Bergelmir => saturn::bergelmir(),
        ShipClass::Thrymr => saturn::thrymr(),
        ShipClass::Aegir => saturn::aegir(),
    }
}

/// Collects modules while a class is being described.
pub(super) struct Layout {
    hull: Vec<HullVolume>,
    modules: Vec<ModuleSpec>,
    crew: Vec<CrewSpec>,
    pdcs: Vec<Mount>,
    railguns: Vec<Mount>,
    tubes: Vec<Mount>,
}

impl Layout {
    pub(super) fn new() -> Self {
        Self {
            hull: Vec::new(),
            modules: Vec::new(),
            crew: Vec::new(),
            pdcs: Vec::new(),
            railguns: Vec::new(),
            tubes: Vec::new(),
        }
    }

    pub(super) fn hull(&mut self, center: [f64; 3], half: [f64; 3], armor_mm: f64) {
        self.hull.push(HullVolume {
            shape: Box3::new(center.into(), half.into()),
            armor_mm,
        });
    }

    pub(super) fn module(&mut self, kind: ModuleKind, center: [f64; 3], half: [f64; 3]) -> usize {
        self.modules.push(ModuleSpec {
            kind,
            shape: Box3::new(center.into(), half.into()),
        });
        self.modules.len() - 1
    }

    pub(super) fn mirrored(&mut self, kind: ModuleKind, center: [f64; 3], half: [f64; 3]) {
        self.module(kind, center, half);
        self.module(kind, [-center[0], center[1], center[2]], half);
    }

    /// Seats `roles` in two rows inside a module.
    pub(super) fn crew(&mut self, station: usize, roles: &[Role]) {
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

    pub(super) fn pdc(&mut self, position: [f64; 3], axis: [f64; 3]) {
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
            scale: 1.0,
        });
    }

    pub(super) fn railgun(
        &mut self,
        breech: [f64; 3],
        half: [f64; 3],
        muzzle: [f64; 3],
        arc_degrees: f64,
    ) {
        let module = self.module(ModuleKind::Railgun, breech, half);
        self.railguns.push(Mount {
            module,
            position: muzzle.into(),
            axis: DVec3::NEG_Z,
            arc: arc_degrees.to_radians(),
            // Turret barrels are modelled 13.8 m long; keel guns end at `position`.
            reach: if arc_degrees > 60.0 { 13.8 } else { 0.0 },
            scale: 1.0,
        });
    }

    pub(super) fn tube(
        &mut self,
        center: [f64; 3],
        half: [f64; 3],
        muzzle: [f64; 3],
        axis: [f64; 3],
    ) {
        let module = self.module(ModuleKind::Tube, center, half);
        self.tubes.push(Mount {
            module,
            position: muzzle.into(),
            axis: DVec3::from(axis).normalize(),
            arc: 0.0,
            reach: 0.0,
            scale: 1.0,
        });
    }
}

/// Load the bow and stern may feel in a steady turn, m/s². About 6.5 g.
const TIP_LOAD: f64 = 64.0;
/// Load they may feel while the turn starts or stops, m/s². About 5 g.
const TIP_JERK: f64 = 50.0;

/// Fastest turn, rad/s, before the ends of a hull of this length exceed `TIP_LOAD`.
pub(super) fn turn_rate(length: f64, agility: f64) -> f64 {
    (TIP_LOAD / (length / 2.0)).sqrt() * agility
}

/// Angular acceleration, rad/s², that keeps the ends within `TIP_JERK`.
pub(super) fn turn_acceleration(length: f64, agility: f64) -> f64 {
    TIP_JERK / (length / 2.0) * agility
}

/// What the crew of a compartment is trained for, repeated until every seat is taken.
const BRIDGE: [Role; 4] = [Pilot, Gunner, Sensors, Gunner];
const QUARTERS: [Role; 4] = [Gunner, Engineer, Pilot, Sensors];

/// Missiles, railguns and cannons of a class.
pub(super) fn arms(missile: Missile, rail: Rail, cannon: Cannon) -> Arsenal {
    Arsenal {
        missile,
        rail,
        cannon,
    }
}

impl Layout {
    /// Compartments along the spine at height `y`: kind, centre and half size.
    pub(super) fn rooms(&mut self, y: f64, rooms: &[(ModuleKind, f64, [f64; 3])]) {
        for &(kind, z, half) in rooms {
            self.module(kind, [0.0, y, z], half);
        }
    }

    /// Mirrored thruster pods, one pair per position.
    pub(super) fn jets(&mut self, size: f64, places: &[[f64; 3]]) {
        for &place in places {
            self.mirrored(ModuleKind::Thrusters, place, [size, size, size * 1.4]);
        }
    }

    /// Mirrored pair of defence cannons on the beam or, with `axis`, anywhere.
    pub(super) fn guns(&mut self, position: [f64; 3], axis: [f64; 3]) {
        self.pdc(position, axis);
        let flip = |v: [f64; 3]| [-v[0], v[1], v[2]];
        self.pdc(flip(position), flip(axis));
    }

    /// Railgun turret standing on a deck at `y`, or hanging from one when `y` is negative.
    pub(super) fn turret(&mut self, x: f64, y: f64, z: f64, scale: f64) {
        self.raised_turret(x, y, z, scale, 0.0);
    }

    /// The same on a barbette `lift` metres tall, to fire over whatever stands ahead of it.
    pub(super) fn raised_turret(&mut self, x: f64, y: f64, z: f64, scale: f64, lift: f64) {
        let up = y.signum();
        let y = y + up * lift;
        let module = self.module(
            ModuleKind::Railgun,
            [x, y - up * 0.6 * scale, z],
            [2.4 * scale, 1.9 * scale, 3.5 * scale],
        );
        self.railguns.push(Mount {
            module,
            position: DVec3::new(x, y + up * 2.1 * scale, z),
            axis: DVec3::NEG_Z,
            arc: 105f64.to_radians(),
            reach: 13.8 * scale,
            scale,
        });
    }

    /// Railgun fixed along the keel, with its muzzle at `muzzle`.
    pub(super) fn keel(&mut self, muzzle: [f64; 3], length: f64, bore: f64) {
        let breech = [muzzle[0], muzzle[1], muzzle[2] + 2.0 + length / 2.0];
        self.railgun(breech, [bore, bore, length / 2.0], muzzle, 8.0);
    }

    /// Launch tubes `depth` deep whose doors sit at `doors` and open towards `axis`.
    pub(super) fn launchers(&mut self, depth: f64, axis: [f64; 3], doors: &[[f64; 3]]) {
        let way = DVec3::from(axis).normalize();
        for &door in doors {
            let center = DVec3::from(door) - way * (depth / 2.0 + 0.6);
            let half = way.abs() * (depth / 2.0) + (DVec3::ONE - way.abs()) * 0.7;
            self.tube(center.into(), half.into(), door, axis);
        }
    }

    /// Seats the crew and works out everything that follows from size and yard.
    pub(super) fn launch(
        mut self,
        class: ShipClass,
        role: &'static str,
        length: f64,
        arms: Arsenal,
    ) -> ShipSpec {
        let faction = class.faction();
        // Seats grow with the ship, but slower: big hulls are mostly machinery.
        let seats = (length / 13.0).powf(0.75);
        for (kind, share, roles) in [
            (ModuleKind::Bridge, 1.15, &BRIDGE[..]),
            (ModuleKind::Quarters, 0.9, &QUARTERS[..]),
            (ModuleKind::Engineering, 0.75, &[Engineer][..]),
        ] {
            let station = self.modules.iter().position(|module| module.kind == kind);
            if let Some(station) = station {
                let count = ((seats * share).round() as usize).clamp(roles.len().min(3), 8);
                let crew: Vec<Role> = roles.iter().copied().cycle().take(count).collect();
                self.crew(station, &crew);
            }
        }
        let (thrust, shrink, agility, delta_v) = match faction {
            Faction::Earth => (5.0 * 46f64.powf(0.65), 0.65, 0.96, 26_000.0),
            Faction::Venus => (8.0 * 28f64.powf(0.62), 0.62, 1.10, 28_000.0),
            Faction::Saturn => (6.0 * 35f64.powf(0.68), 0.68, 1.0, 24_000.0),
        };
        let cruise = thrust / length.powf(shrink);
        let corner = |shape: &Box3| (shape.center.abs() + shape.half).length();
        let radius = self
            .hull
            .iter()
            .map(|volume| corner(&volume.shape))
            .chain(self.modules.iter().map(|module| corner(&module.shape)))
            .fold(0.0, f64::max);
        ShipSpec {
            class,
            faction,
            name: class.name(),
            role,
            length,
            radius: radius + 1.0,
            cruise_g: cruise,
            max_g: cruise * 1.95,
            strafe_g: 0.32 + cruise * 0.15,
            turn_acceleration: turn_acceleration(length, agility),
            turn_rate: turn_rate(length, agility),
            delta_v,
            pdc_rounds: (1500.0 + length * 11.0) as u32,
            rail_reload: 5.0,
            rail_slugs: (18.0 + length * 0.5) as u32,
            torpedoes: 6,
            tube_reload: 7.0,
            decoys: (3.0 + length / 26.0) as u32,
            arms,
            hull: self.hull,
            modules: self.modules,
            crew: self.crew,
            pdcs: self.pdcs,
            railguns: self.railguns,
            tubes: self.tubes,
        }
    }
}

impl ShipSpec {
    /// Seconds between railgun shots and how many shots there are.
    pub(super) fn guns(mut self, reload: f64, slugs: u32) -> Self {
        (self.rail_reload, self.rail_slugs) = (reload, slugs);
        self
    }

    /// Seconds to reload a tube and how many missiles there are.
    pub(super) fn missiles(mut self, reload: f64, count: u32) -> Self {
        (self.tube_reload, self.torpedoes) = (reload, count);
        self
    }

    /// Engines, thrusters and turning relative to other ships of the same size and yard.
    pub(super) fn engines(mut self, thrust: f64, agility: f64) -> Self {
        self.cruise_g *= thrust;
        self.max_g *= thrust;
        self.strafe_g *= agility;
        self.turn_acceleration *= agility;
        self.turn_rate *= agility.sqrt();
        self
    }
}
