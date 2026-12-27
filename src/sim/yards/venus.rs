//! Directorate classes: blades of one kind or another, each with its own idea of where the
//! edge should be.

use super::super::arms::{Cannon, Missile, Rail};
use super::super::fit::Fit;
use super::super::passages::Passages;
use super::super::spec::{Faction, ModuleKind as K, Role, ShipClass, ShipSpec};
use super::{Layout, arms, turn_acceleration, turn_rate};
use Role::{Engineer, Gunner, Pilot, Sensors};

/// Venus frigate: a faceted needle built around one long keel gun.
pub(super) fn artemis() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -21.0], [2.6, 1.9, 9.0], 46.0);
    l.hull([0.0, 0.0, -3.0], [4.6, 3.3, 9.0], 35.0);
    l.hull([0.0, 0.0, 14.0], [6.6, 4.6, 8.0], 27.0);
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
        class: ShipClass::Artemis,
        faction: Faction::Venus,
        name: ShipClass::Artemis.name(),
        role: "Corveta",
        length: 60.0,
        radius: 32.0,
        cruise_g: 5.0,
        max_g: 10.0,
        strafe_g: 1.1,
        turn_acceleration: turn_acceleration(60.0, 1.10),
        turn_rate: turn_rate(60.0, 1.10),
        delta_v: 30_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 1900,
        rail_reload: 4.3,
        rail_slugs: 45,
        torpedoes: 6,
        tube_reload: 5.0,
        decoys: 5,
        arms: arms(Missile::Naja, Rail::Florete, Cannon::Vespa),
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
        specials: Vec::new(),
        bays: l.bays,
        wing: 0,
        passages: Passages::default(),
    }
}

/// Venus destroyer: the needle stretched, one keel gun and a dorsal turret.
pub(super) fn danu() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -48.0], [5.6, 4.0, 20.0], 114.0);
    l.hull([0.0, 0.0, -8.0], [9.8, 7.0, 20.0], 130.0);
    l.hull([0.0, 0.0, 33.0], [14.0, 9.6, 21.0], 101.0);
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
        class: ShipClass::Danu,
        faction: Faction::Venus,
        name: ShipClass::Danu.name(),
        role: "Cruzador leve",
        length: 138.0,
        radius: 74.0,
        cruise_g: 3.2,
        max_g: 6.5,
        strafe_g: 0.5,
        turn_acceleration: turn_acceleration(138.0, 1.10),
        turn_rate: turn_rate(138.0, 1.10),
        delta_v: 26_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 2600,
        rail_reload: 2.1,
        rail_slugs: 100,
        torpedoes: 16,
        tube_reload: 9.0,
        decoys: 7,
        arms: arms(Missile::Aspide, Rail::Estoque, Cannon::Vespa),
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
        specials: Vec::new(),
        bays: l.bays,
        wing: 0,
        passages: Passages::default(),
    }
}

/// Venus interceptor: a delta blade with almost no armour and far too much engine.
pub(super) fn akna() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -7.0], [1.9, 1.5, 9.5], 39.0);
    l.hull([0.0, 0.0, 7.5], [4.4, 2.0, 5.5], 30.0);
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
        class: ShipClass::Akna,
        faction: Faction::Venus,
        name: ShipClass::Akna.name(),
        role: "Interceptador",
        length: 38.0,
        radius: 22.0,
        cruise_g: 7.0,
        max_g: 13.0,
        strafe_g: 1.6,
        turn_acceleration: turn_acceleration(38.0, 1.10),
        turn_rate: turn_rate(38.0, 1.10),
        delta_v: 34_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 1500,
        rail_reload: 3.3,
        rail_slugs: 25,
        torpedoes: 4,
        tube_reload: 5.0,
        decoys: 4,
        arms: arms(Missile::Naja, Rail::Agulha, Cannon::Libelula),
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
        specials: Vec::new(),
        bays: l.bays,
        wing: 0,
        passages: Passages::default(),
    }
}

/// Venus battlecruiser: three blades side by side, a keel gun in each outer one.
pub(super) fn ishtar() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -44.0], [8.0, 5.6, 40.0], 144.0);
    l.hull([0.0, 0.0, 30.0], [14.0, 9.4, 38.0], 142.0);
    l.hull([30.0, 0.0, 10.0], [6.0, 5.0, 46.0], 180.0);
    l.hull([-30.0, 0.0, 10.0], [6.0, 5.0, 46.0], 180.0);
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
        class: ShipClass::Ishtar,
        faction: Faction::Venus,
        name: ShipClass::Ishtar.name(),
        role: "Cruzador de batalha",
        length: 188.0,
        radius: 102.0,
        cruise_g: 2.4,
        max_g: 4.8,
        strafe_g: 0.35,
        turn_acceleration: turn_acceleration(188.0, 1.10),
        turn_rate: turn_rate(188.0, 1.10),
        delta_v: 24_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 3000,
        rail_reload: 2.1,
        rail_slugs: 150,
        torpedoes: 24,
        tube_reload: 9.0,
        decoys: 9,
        arms: arms(Missile::Basilisco, Rail::Estoque, Cannon::Vespao),
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
        specials: Vec::new(),
        bays: l.bays,
        wing: 0,
        passages: Passages::default(),
    }
}

/// Venus scout: a crew of three, one gun and more thrust than sense.
pub(super) fn sif() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -5.4], [1.5, 1.2, 7.2], 30.0);
    l.hull([0.0, 0.0, 5.4], [2.6, 1.7, 4.2], 23.0);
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
        class: ShipClass::Sif,
        faction: Faction::Venus,
        name: ShipClass::Sif.name(),
        role: "Nave de reconhecimento",
        length: 28.0,
        radius: 16.0,
        cruise_g: 8.0,
        max_g: 14.5,
        strafe_g: 1.9,
        turn_acceleration: turn_acceleration(28.0, 1.10),
        turn_rate: turn_rate(28.0, 1.10),
        delta_v: 36_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 1200,
        rail_reload: 2.4,
        rail_slugs: 18,
        torpedoes: 2,
        tube_reload: 6.0,
        decoys: 4,
        arms: arms(Missile::Naja, Rail::Agulha, Cannon::Vespa),
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
        specials: Vec::new(),
        bays: l.bays,
        wing: 0,
        passages: Passages::default(),
    }
}

/// Venus corvette, lopsided on purpose: the crew to port, the guns to starboard.
pub(super) fn freyja() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -20.0], [3.8, 2.8, 20.0], 72.0);
    l.hull([0.0, 0.0, 14.0], [7.6, 5.0, 15.0], 55.0);
    l.hull([15.0, 0.0, 2.0], [3.6, 3.0, 24.0], 79.0);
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
        class: ShipClass::Freyja,
        faction: Faction::Venus,
        name: ShipClass::Freyja.name(),
        role: "Fragata",
        length: 84.0,
        radius: 48.0,
        cruise_g: 4.0,
        max_g: 8.0,
        strafe_g: 0.9,
        turn_acceleration: turn_acceleration(84.0, 1.10),
        turn_rate: turn_rate(84.0, 1.10),
        delta_v: 28_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 2200,
        rail_reload: 2.5,
        rail_slugs: 70,
        torpedoes: 10,
        tube_reload: 7.0,
        decoys: 6,
        arms: arms(Missile::Urutu, Rail::Florete, Cannon::Vespa),
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
        specials: Vec::new(),
        bays: l.bays,
        wing: 0,
        passages: Passages::default(),
    }
}

/// Venus marksman: a hundred and twenty metres of barrel with a ship around it.
pub(super) fn themis() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -30.0], [3.4, 2.6, 32.0], 79.0);
    l.hull([0.0, 0.0, 22.0], [6.4, 4.8, 22.0], 56.0);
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
        class: ShipClass::Themis,
        faction: Faction::Venus,
        name: ShipClass::Themis.name(),
        role: "Destróier de longo alcance",
        length: 124.0,
        radius: 72.0,
        cruise_g: 3.6,
        max_g: 7.2,
        strafe_g: 0.7,
        turn_acceleration: turn_acceleration(124.0, 1.10),
        turn_rate: turn_rate(124.0, 1.10),
        delta_v: 28_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 2000,
        rail_reload: 1.6,
        rail_slugs: 90,
        torpedoes: 4,
        tube_reload: 9.0,
        decoys: 7,
        arms: arms(Missile::Urutu, Rail::Estoque, Cannon::Vespa),
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
        specials: Vec::new(),
        bays: l.bays,
        wing: 0,
        passages: Passages::default(),
    }
}

/// Venus cruiser: four gun blades in a cross around a short core.
pub(super) fn lakshmi() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -26.0], [6.6, 4.8, 34.0], 75.0);
    l.hull([0.0, 0.0, 28.0], [12.0, 8.4, 26.0], 57.0);
    for (x, y) in [(20.0, 11.0), (-20.0, 11.0), (20.0, -11.0), (-20.0, -11.0)] {
        l.hull([x, y, 4.0], [4.4, 3.4, 30.0], 51.0);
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
            [x, y, -31.6],
            [0.0, 0.0, -1.0],
        );
        l.pdc([x * 1.22, y, 10.0], [x, 0.0, 0.0]);
        l.pdc([x, y * 1.31, 20.0], [0.0, y, 0.0]);
    }
    l.crew(bridge, &[Pilot, Gunner, Sensors, Gunner, Pilot, Sensors]);
    l.crew(quarters, &[Gunner, Engineer, Gunner, Engineer, Gunner]);
    l.crew(engineering, &[Engineer; 5]);
    ShipSpec {
        class: ShipClass::Lakshmi,
        faction: Faction::Venus,
        name: ShipClass::Lakshmi.name(),
        role: "Cruzador pesado",
        length: 158.0,
        radius: 86.0,
        cruise_g: 2.9,
        max_g: 5.8,
        strafe_g: 0.5,
        turn_acceleration: turn_acceleration(158.0, 1.10),
        turn_rate: turn_rate(158.0, 1.10),
        delta_v: 25_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 2800,
        rail_reload: 9.6,
        rail_slugs: 110,
        torpedoes: 18,
        tube_reload: 10.0,
        decoys: 8,
        arms: arms(Missile::Basilisco, Rail::Florete, Cannon::Vespao),
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
        specials: Vec::new(),
        bays: l.bays,
        wing: 0,
        passages: Passages::default(),
    }
}

/// Picket dart: all nose, with swept canards that carry the cannons.
pub(super) fn dali() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -9.0], [1.5, 1.2, 6.4], 31.0);
    l.hull([0.0, 0.0, 4.0], [2.8, 1.9, 7.0], 31.0);
    l.hull([3.6, 0.0, -3.0], [2.0, 0.6, 1.8], 29.0);
    l.hull([-3.6, 0.0, -3.0], [2.0, 0.6, 1.8], 29.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -6.4, [0.9, 0.8, 1.1]),
            (K::Bridge, -3.2, [1.4, 1.1, 1.3]),
            (K::Quarters, -0.4, [1.7, 1.2, 1.1]),
            (K::Engineering, 2.4, [1.7, 1.3, 1.0]),
            (K::Reactor, 6.8, [1.8, 1.6, 2.0]),
            (K::Drive, 13.0, [2.0, 2.0, 2.6]),
        ],
    );
    l.mirrored(K::Tank, [2.2, 0.0, 2.6], [0.8, 0.9, 3.2]);
    l.module(K::Sensors, [0.0, 2.2, -1.0], [0.4, 0.9, 0.4]);
    l.jets(0.45, &[[1.9, 0.0, -11.4], [3.1, 0.0, 9.0]]);
    l.module(K::Radiator, [0.0, 4.6, 7.0], [0.15, 2.4, 2.8]);
    l.module(K::Radiator, [0.0, -4.6, 7.0], [0.15, 2.4, 2.8]);
    l.keel([0.0, -0.2, -16.0], 7.0, 0.4);
    l.launchers(2.2, [0.0, 0.0, -1.0], &[[0.0, -1.7, -7.4]]);
    l.guns([5.0, 0.6, -2.6], [0.4, 1.0, 0.0]);
    l.guns([5.0, -0.6, -2.6], [0.4, -1.0, 0.0]);
    l.launch(
        ShipClass::Dali,
        "Dardo de vigilância",
        32.0,
        arms(Missile::Naja, Rail::Agulha, Cannon::Libelula),
    )
    .guns(1.8, 20)
    .missiles(5.0, 3)
    .engines(1.05, 1.1)
}

/// Manta: a flat lens of a hull, hard to hit from ahead and impossible to miss from above.
pub(super) fn leda() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -3.0], [6.4, 1.8, 16.0], 31.0);
    l.hull([9.0, 0.0, 3.0], [4.6, 0.9, 7.0], 29.0);
    l.hull([-9.0, 0.0, 3.0], [4.6, 0.9, 7.0], 29.0);
    l.hull([0.0, 0.0, 15.4], [3.4, 2.4, 4.6], 29.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -13.0, [2.2, 1.0, 2.0]),
            (K::Bridge, -8.0, [2.6, 1.3, 1.8]),
            (K::Quarters, -3.6, [2.8, 1.3, 1.6]),
            (K::Engineering, 7.0, [2.6, 1.4, 1.5]),
            (K::Reactor, 13.4, [2.4, 2.1, 2.7]),
            (K::Drive, 22.0, [2.8, 2.8, 3.4]),
        ],
    );
    l.mirrored(K::Tank, [4.6, 0.0, 3.0], [1.4, 1.1, 5.0]);
    l.module(K::Sensors, [0.0, 2.8, -5.0], [0.5, 1.1, 0.5]);
    l.jets(0.6, &[[4.4, 0.0, -16.4], [13.9, 0.0, 6.0]]);
    l.module(K::Radiator, [0.0, 6.0, 14.4], [0.2, 3.4, 4.2]);
    l.module(K::Radiator, [0.0, -6.0, 14.4], [0.2, 3.4, 4.2]);
    l.keel([0.0, 0.0, -24.6], 9.0, 0.6);
    l.launchers(
        3.2,
        [0.0, 0.0, -1.0],
        &[[3.0, 0.0, -20.0], [-3.0, 0.0, -20.0]],
    );
    l.guns([6.0, 1.7, -4.0], [0.1, 1.0, 0.0]);
    l.guns([6.0, -1.7, -4.0], [0.1, -1.0, 0.0]);
    l.guns([11.0, 0.9, 4.0], [0.3, 1.0, 0.0]);
    l.guns([11.0, -0.9, 4.0], [0.3, -1.0, 0.0]);
    l.launch(
        ShipClass::Leda,
        "Batedora furtiva",
        52.0,
        arms(Missile::Serpe, Rail::Agulha, Cannon::Libelula),
    )
    .guns(4.7, 30)
    .missiles(6.0, 8)
    .engines(1.05, 1.1)
}

/// Three blades around a core: whatever comes, two gun edges can see it.
pub(super) fn ushas() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -10.0], [3.4, 3.4, 20.0], 35.0);
    l.hull([0.0, 8.0, 5.0], [0.9, 5.6, 9.0], 33.0);
    l.hull([6.9, -4.0, 5.0], [4.9, 3.0, 9.0], 33.0);
    l.hull([-6.9, -4.0, 5.0], [4.9, 3.0, 9.0], 33.0);
    l.hull([0.0, 0.0, 18.0], [4.2, 4.2, 8.0], 33.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -20.0, [2.0, 1.8, 2.6]),
            (K::Bridge, -13.6, [2.4, 2.2, 2.0]),
            (K::Quarters, -8.4, [2.4, 2.2, 1.9]),
            (K::Engineering, -3.0, [2.4, 2.2, 1.7]),
            (K::Reactor, 17.0, [3.0, 3.0, 3.6]),
            (K::Drive, 28.6, [3.6, 3.6, 4.4]),
        ],
    );
    l.module(K::Tank, [0.0, 0.0, 6.0], [2.4, 2.4, 5.0]);
    l.module(K::Sensors, [0.0, 4.8, -16.0], [0.7, 1.5, 0.7]);
    l.jets(0.72, &[[4.0, 0.0, -24.0], [4.9, 0.0, 22.0]]);
    l.mirrored(K::Radiator, [9.6, 3.4, 18.0], [5.0, 0.22, 5.4]);
    l.keel([0.0, -1.0, -31.4], 14.0, 0.7);
    l.launchers(
        3.8,
        [0.0, 0.0, -1.0],
        &[[0.0, 2.2, -30.0], [0.0, 10.0, -4.4]],
    );
    l.pdc([0.9, 11.4, 2.0], [1.0, 0.7, 0.0]);
    l.pdc([-0.9, 11.4, 6.0], [-1.0, 0.7, 0.0]);
    l.guns([11.6, -5.0, 4.0], [1.0, -0.3, 0.0]);
    l.guns([7.4, -7.0, 7.0], [0.2, -1.0, 0.0]);
    l.guns([3.4, 0.0, -12.0], [1.0, 0.0, 0.0]);
    l.launch(
        ShipClass::Ushas,
        "Corveta de escolta",
        66.0,
        arms(Missile::Naja, Rail::Agulha, Cannon::Libelula),
    )
    .guns(5.7, 40)
    .missiles(6.0, 10)
}

/// A blade through a hoop: the ring keeps cannons clear of the hull on every side.
pub(super) fn aino() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -18.0], [4.4, 3.4, 20.0], 38.0);
    l.hull([0.0, 0.0, 14.0], [6.0, 4.4, 14.0], 36.0);
    l.hull([0.0, 13.0, 0.0], [9.0, 1.7, 3.0], 36.0);
    l.hull([0.0, -13.0, 0.0], [9.0, 1.7, 3.0], 36.0);
    l.hull([13.0, 0.0, 0.0], [1.7, 9.0, 3.0], 36.0);
    l.hull([-13.0, 0.0, 0.0], [1.7, 9.0, 3.0], 36.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -28.0, [2.4, 1.8, 3.2]),
            (K::Bridge, -20.0, [3.0, 2.2, 2.3]),
            (K::Quarters, -13.6, [3.2, 2.2, 2.4]),
            (K::Engineering, 4.6, [3.4, 2.8, 2.0]),
            (K::Reactor, 16.0, [3.8, 3.4, 4.2]),
            (K::Drive, 34.0, [4.4, 4.4, 5.6]),
        ],
    );
    l.mirrored(K::Tank, [4.4, 0.0, 14.0], [1.4, 2.0, 7.0]);
    l.module(K::Sensors, [0.0, 5.0, -20.0], [0.8, 1.7, 0.8]);
    l.jets(0.85, &[[4.9, 0.0, -26.0], [6.6, 0.0, 24.0]]);
    l.module(K::Radiator, [0.0, 10.6, 18.0], [0.25, 6.0, 7.4]);
    l.module(K::Radiator, [0.0, -10.6, 18.0], [0.25, 6.0, 7.4]);
    l.turret(0.0, 3.4, -30.0, 0.6);
    l.launchers(
        4.2,
        [0.0, 0.0, -1.0],
        &[[2.2, 0.0, -38.8], [-2.2, 0.0, -38.8]],
    );
    for (x, y) in [
        (1.0, 0.0),
        (-1.0, 0.0),
        (0.0, 1.0),
        (0.0, -1.0),
        (0.7, 0.7),
        (-0.7, 0.7),
        (0.7, -0.7),
        (-0.7, -0.7),
    ] {
        l.pdc([x * 14.6, y * 14.6, 0.0], [x, y, 0.0]);
    }
    l.launch(
        ShipClass::Aino,
        "Fragata antimíssil",
        80.0,
        arms(Missile::Urutu, Rail::Agulha, Cannon::Libelula),
    )
    .guns(6.1, 50)
    .missiles(7.0, 12)
}

/// Swallow: a forked tail with a drive in each half, made to run rings around convoys.
pub(super) fn niobe() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -22.0], [4.8, 3.8, 27.0], 43.0);
    l.hull([0.0, 0.0, 10.0], [9.0, 4.4, 10.0], 43.0);
    l.hull([11.6, 0.0, 30.0], [3.8, 3.8, 14.0], 41.0);
    l.hull([-11.6, 0.0, 30.0], [3.8, 3.8, 14.0], 41.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -34.0, [2.8, 2.2, 4.0]),
            (K::Bridge, -22.0, [3.4, 2.6, 2.7]),
            (K::Quarters, -13.0, [3.4, 2.6, 3.2]),
            (K::Engineering, 4.6, [4.0, 3.0, 2.4]),
        ],
    );
    l.mirrored(K::Reactor, [11.6, 0.0, 29.0], [2.7, 2.7, 4.0]);
    l.mirrored(K::Drive, [11.6, 0.0, 48.0], [3.6, 3.6, 5.4]);
    l.mirrored(K::Tank, [5.2, 0.0, 12.0], [2.4, 2.8, 5.4]);
    l.module(K::Sensors, [0.0, 5.8, -24.0], [0.9, 2.0, 0.9]);
    l.jets(0.95, &[[5.4, 0.0, -34.0], [16.0, 0.0, 36.0]]);
    l.mirrored(K::Radiator, [11.6, 9.6, 30.0], [0.28, 5.4, 9.0]);
    l.turret(0.0, 3.8, -8.0, 0.75);
    l.turret(0.0, -3.8, -28.0, 0.75);
    l.launchers(
        5.0,
        [0.0, 0.0, -1.0],
        &[
            [2.6, 0.0, -49.8],
            [-2.6, 0.0, -49.8],
            [7.0, 0.0, -0.8],
            [-7.0, 0.0, -0.8],
        ],
    );
    for z in [-38.0, -16.0] {
        l.guns([4.8, 0.0, z], [1.0, 0.0, 0.0]);
    }
    l.guns([15.4, 0.0, 22.0], [1.0, 0.0, 0.0]);
    l.guns([11.6, -3.8, 26.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, 4.4, 14.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -4.4, 10.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Niobe,
        "Caçadora de comboios",
        104.0,
        arms(Missile::Aspide, Rail::Florete, Cannon::Libelula),
    )
    .guns(6.4, 70)
    .missiles(7.0, 18)
    .engines(1.06, 1.01)
}

/// The fastest hull of its size ever launched: a needle in front of four engines.
pub(super) fn atalanta() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -26.0], [4.4, 3.6, 33.0], 46.0);
    l.hull([0.0, 0.0, 20.0], [6.6, 5.4, 14.0], 48.0);
    for (x, y) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        l.hull([x * 10.0, y * 7.0, 34.0], [3.6, 3.6, 12.0], 41.0);
        l.module(K::Drive, [x * 10.0, y * 7.0, 51.0], [3.4, 3.4, 6.4]);
        l.module(K::Tank, [x * 10.0, y * 7.0, 34.0], [2.2, 2.2, 8.0]);
        l.pdc([x * 13.6, y * 7.0, 28.0], [x, y * 0.2, 0.0]);
    }
    l.rooms(
        0.0,
        &[
            (K::Magazine, -40.0, [2.6, 2.0, 4.6]),
            (K::Bridge, -26.0, [3.1, 2.4, 2.8]),
            (K::Quarters, -16.0, [3.1, 2.4, 3.6]),
            (K::Engineering, 10.6, [4.0, 3.4, 2.6]),
            (K::Reactor, 22.0, [4.4, 4.2, 5.4]),
        ],
    );
    l.module(K::Sensors, [0.0, 5.6, -30.0], [1.0, 2.1, 1.0]);
    l.jets(1.0, &[[5.0, 0.0, -44.0], [7.2, 0.0, 26.0]]);
    l.module(K::Radiator, [0.0, 12.0, 20.0], [0.3, 6.8, 9.4]);
    l.module(K::Radiator, [0.0, -12.0, 20.0], [0.3, 6.8, 9.4]);
    l.turret(0.0, 3.6, -8.0, 0.8);
    l.turret(0.0, -3.6, -8.0, 0.8);
    l.launchers(
        5.0,
        [0.0, 0.0, -1.0],
        &[
            [2.4, 0.0, -60.0],
            [-2.4, 0.0, -60.0],
            [4.4, 3.0, 5.0],
            [-4.4, 3.0, 5.0],
        ],
    );
    l.guns([4.4, 0.0, -36.0], [1.0, 0.0, 0.0]);
    l.guns([4.4, 0.0, -14.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, 3.6, -44.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -3.6, -44.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Atalanta,
        "Cruzador rápido",
        118.0,
        arms(Missile::Basilisco, Rail::Florete, Cannon::Libelula),
    )
    .guns(6.4, 90)
    .missiles(8.0, 22)
    .engines(1.35, 1.15)
}

/// Sniper's first ship: a barrel with a fin under it.
pub(super) fn rusalka() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -4.0], [2.2, 1.8, 14.0], 28.0);
    l.hull([0.0, -4.0, 4.0], [0.7, 2.8, 5.4], 23.0);
    l.hull([0.0, 0.0, 12.0], [3.0, 2.4, 3.6], 25.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -7.0, [1.6, 1.3, 1.5]),
            (K::Quarters, -3.8, [1.6, 1.3, 1.3]),
            (K::Engineering, 0.4, [1.6, 1.3, 1.1]),
            (K::Reactor, 11.0, [2.0, 1.9, 2.4]),
            (K::Drive, 17.2, [2.4, 2.4, 2.8]),
        ],
    );
    l.module(K::Magazine, [0.0, -3.6, 1.6], [0.5, 1.2, 1.4]);
    l.mirrored(K::Tank, [2.8, 0.0, 4.4], [1.0, 1.1, 3.6]);
    l.module(K::Sensors, [0.0, 2.9, -5.0], [0.5, 1.1, 0.5]);
    l.jets(0.52, &[[2.7, 0.0, -10.0], [3.5, 0.0, 12.6]]);
    l.module(K::Radiator, [0.0, 5.6, 11.4], [0.18, 3.2, 3.4]);
    l.keel([0.0, 0.0, -21.0], 11.0, 0.5);
    l.launchers(2.6, [0.0, 0.0, -1.0], &[[0.0, -5.4, -1.8]]);
    l.guns([2.2, 0.0, 0.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, 2.0, 2.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -6.8, 6.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Rusalka,
        "Atiradora leve",
        40.0,
        arms(Missile::Naja, Rail::Agulha, Cannon::Vespa),
    )
    .guns(4.8, 40)
    .missiles(6.0, 3)
}

/// Lopsided on purpose: gun to starboard, crew to port, so a hit on one spares the other.
pub(super) fn nokomis() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([3.0, 0.0, -7.0], [2.4, 2.2, 19.0], 37.0);
    l.hull([-4.6, 0.6, -2.0], [2.3, 2.1, 8.0], 34.0);
    l.hull([0.0, 0.0, 15.0], [5.0, 2.9, 5.6], 32.0);
    l.module(K::Bridge, [-4.6, 0.6, -6.4], [1.7, 1.5, 1.7]);
    l.module(K::Quarters, [-4.6, 0.6, -2.4], [1.7, 1.5, 1.6]);
    l.module(K::Engineering, [-4.6, 0.6, 2.4], [1.6, 1.4, 1.4]);
    l.module(K::Magazine, [3.0, 0.0, 6.0], [1.5, 1.4, 2.0]);
    l.module(K::Reactor, [0.0, 0.0, 14.6], [2.7, 2.3, 3.0]);
    l.module(K::Drive, [0.0, 0.0, 23.0], [3.0, 3.0, 3.6]);
    l.module(K::Tank, [-1.0, -3.6, 7.0], [1.8, 1.6, 4.6]);
    l.module(K::Sensors, [-4.6, 3.8, -4.0], [0.6, 1.4, 0.6]);
    l.jets(0.62, &[[5.9, 0.0, 1.0], [5.6, 0.0, 16.0]]);
    l.module(K::Radiator, [0.0, 6.6, 14.6], [0.2, 3.8, 4.6]);
    l.module(K::Radiator, [0.0, -6.8, 14.6], [0.2, 3.6, 4.6]);
    l.keel([3.0, 0.0, -28.0], 24.0, 0.7);
    l.launchers(3.0, [0.0, 0.0, -1.0], &[[-4.6, -0.6, -10.8]]);
    l.pdc([5.4, 0.0, -6.0], [1.0, 0.0, 0.0]);
    l.pdc([-6.9, 0.6, 0.0], [-1.0, 0.0, 0.0]);
    l.pdc([3.0, 2.2, 4.0], [0.0, 1.0, 0.0]);
    l.pdc([3.0, -2.2, -6.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Nokomis,
        "Atiradora",
        54.0,
        arms(Missile::Naja, Rail::Florete, Cannon::Vespa),
    )
    .guns(2.9, 54)
    .missiles(6.0, 5)
}

/// Archer: two limbs bent forward like a drawn bow, and the gun is the arrow.
pub(super) fn diana() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -16.0], [3.6, 3.2, 40.0], 57.0);
    for x in [1.0, -1.0] {
        l.hull([x * 9.0, 0.0, 6.0], [5.6, 1.6, 7.0], 46.0);
        l.hull([x * 18.0, 0.0, -6.0], [4.0, 1.4, 9.0], 46.0);
    }
    l.hull([0.0, 0.0, 34.0], [7.0, 5.4, 11.0], 51.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -10.0, [2.4, 2.0, 3.6]),
            (K::Bridge, 0.0, [2.7, 2.3, 2.6]),
            (K::Quarters, 8.0, [2.7, 2.3, 2.8]),
            (K::Engineering, 16.0, [2.7, 2.3, 2.4]),
            (K::Reactor, 33.0, [4.6, 4.2, 5.4]),
            (K::Drive, 51.0, [5.6, 5.6, 7.0]),
        ],
    );
    l.mirrored(K::Tank, [6.6, 0.0, 24.0], [2.2, 2.6, 7.0]);
    l.module(K::Sensors, [0.0, 5.0, -4.0], [1.0, 2.0, 1.0]);
    l.jets(1.0, &[[22.6, 0.0, -10.0], [7.6, 0.0, 38.0]]);
    l.module(K::Radiator, [0.0, 13.0, 32.0], [0.3, 7.6, 9.4]);
    l.module(K::Radiator, [0.0, -13.0, 32.0], [0.3, 7.6, 9.4]);
    l.keel([0.0, 0.0, -59.0], 44.0, 1.2);
    l.launchers(
        4.6,
        [0.0, 0.0, -1.0],
        &[[17.0, 0.0, -15.8], [-17.0, 0.0, -15.8]],
    );
    l.guns([18.0, 1.4, -4.0], [0.3, 1.0, 0.0]);
    l.guns([18.0, -1.4, -4.0], [0.3, -1.0, 0.0]);
    l.guns([7.0, 0.0, 30.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, 3.2, 14.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -3.2, 6.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Diana,
        "Atiradora pesada",
        118.0,
        arms(Missile::Urutu, Rail::Estoque, Cannon::Vespa),
    )
    .guns(3.5, 100)
    .missiles(9.0, 8)
    .engines(1.05, 1.05)
}

/// Tuning fork: twin prows with the barrel floating in the field between them.
pub(super) fn latona() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([8.6, 0.0, -36.0], [3.4, 5.0, 33.0], 87.0);
    l.hull([-8.6, 0.0, -36.0], [3.4, 5.0, 33.0], 87.0);
    l.hull([0.0, 0.0, 14.0], [12.0, 6.0, 19.0], 79.0);
    l.hull([0.0, 0.0, 44.0], [8.6, 7.0, 12.0], 75.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, 2.0, [5.0, 3.8, 3.2]),
            (K::Quarters, 12.0, [5.6, 3.8, 4.2]),
            (K::Engineering, 23.0, [5.2, 4.2, 3.4]),
            (K::Reactor, 42.0, [5.6, 5.4, 6.4]),
            (K::Drive, 63.0, [7.0, 7.0, 8.0]),
        ],
    );
    l.mirrored(K::Magazine, [8.6, 0.0, -18.0], [2.0, 3.0, 5.4]);
    l.mirrored(K::Tank, [11.0, 0.0, 34.0], [2.8, 4.0, 11.0]);
    l.module(K::Sensors, [0.0, 9.2, 4.0], [1.3, 3.0, 1.3]);
    l.jets(1.15, &[[12.7, 0.0, -58.0], [9.4, 4.0, 48.0]]);
    l.module(K::Radiator, [0.0, 16.4, 42.0], [0.34, 9.0, 12.0]);
    l.module(K::Radiator, [0.0, -16.4, 42.0], [0.34, 9.0, 12.0]);
    l.keel([0.0, 0.0, -64.0], 60.0, 1.6);
    l.turret(0.0, 6.0, 20.0, 0.9);
    l.launchers(
        5.0,
        [0.0, 0.0, -1.0],
        &[
            [8.6, 2.0, -69.8],
            [-8.6, 2.0, -69.8],
            [8.6, -2.0, -69.8],
            [-8.6, -2.0, -69.8],
        ],
    );
    l.guns([12.0, 0.0, -44.0], [1.0, 0.0, 0.0]);
    l.guns([12.0, 0.0, -20.0], [1.0, 0.0, 0.0]);
    l.guns([8.6, 5.0, -32.0], [0.2, 1.0, 0.0]);
    l.guns([8.6, -5.0, -32.0], [0.2, -1.0, 0.0]);
    l.pdc([0.0, -6.0, 10.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Latona,
        "Cruzador de precisão",
        142.0,
        arms(Missile::Aspide, Rail::Estoque, Cannon::Vespa),
    )
    .guns(2.5, 130)
    .missiles(9.0, 14)
}

/// Halberd: taller than it is wide, so a frontal shot has almost nothing to find.
pub(super) fn sekhmet() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -44.0], [4.6, 11.0, 34.0], 112.0);
    l.hull([0.0, 0.0, 14.0], [8.0, 16.0, 26.0], 97.0);
    l.hull([0.0, 0.0, 52.0], [9.6, 11.0, 13.0], 93.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -50.0, [3.0, 5.4, 7.0]),
            (K::Bridge, -26.0, [3.4, 5.0, 4.0]),
            (K::Quarters, -4.0, [5.4, 6.0, 4.8]),
            (K::Engineering, 14.0, [5.6, 6.0, 4.0]),
            (K::Reactor, 49.0, [6.6, 6.6, 7.6]),
        ],
    );
    l.module(K::Drive, [0.0, 6.4, 74.0], [6.0, 6.0, 10.0]);
    l.module(K::Drive, [0.0, -6.4, 74.0], [6.0, 6.0, 10.0]);
    l.mirrored(K::Tank, [9.6, 0.0, 24.0], [2.8, 7.4, 15.0]);
    l.module(K::Sensors, [0.0, 19.4, 0.0], [1.6, 4.0, 1.6]);
    l.jets(1.3, &[[5.4, 0.0, -66.0], [10.6, 6.0, 56.0]]);
    l.mirrored(K::Radiator, [20.0, 6.4, 50.0], [9.6, 0.4, 13.0]);
    l.mirrored(K::Radiator, [20.0, -6.4, 50.0], [9.6, 0.4, 13.0]);
    l.keel([0.0, 0.0, -81.0], 26.0, 1.5);
    l.turret(0.0, 11.0, -30.0, 1.05);
    l.turret(0.0, -11.0, -30.0, 1.05);
    l.turret(0.0, 16.0, 24.0, 1.05);
    l.launchers(
        6.0,
        [0.0, 0.0, -1.0],
        &[
            [0.0, 7.0, -78.8],
            [0.0, -7.0, -78.8],
            [2.4, 4.0, -78.8],
            [-2.4, -4.0, -78.8],
        ],
    );
    l.guns([4.6, 7.0, -54.0], [1.0, 0.0, 0.0]);
    l.guns([4.6, -7.0, -54.0], [1.0, 0.0, 0.0]);
    l.guns([8.0, 11.0, 2.0], [1.0, 0.0, 0.0]);
    l.guns([8.0, -11.0, 2.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -16.0, 14.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, -16.0, 32.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Sekhmet,
        "Cruzador de caça",
        168.0,
        arms(Missile::Basilisco, Rail::Estoque, Cannon::Vespao),
    )
    .guns(3.4, 160)
    .missiles(10.0, 18)
}

/// Spear of the Directorate: the longest barrel ever built, behind a flower of armour.
pub(super) fn aphrodite() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -48.0], [5.4, 5.4, 48.0], 168.0);
    l.hull([0.0, 0.0, -10.0], [17.0, 17.0, 7.0], 204.0);
    l.hull([0.0, 0.0, 22.0], [11.0, 9.0, 26.0], 149.0);
    l.hull([0.0, 0.0, 62.0], [14.0, 12.0, 15.0], 139.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, 4.0, [6.6, 5.2, 4.0]),
            (K::Quarters, 17.0, [7.0, 5.4, 5.4]),
            (K::Engineering, 33.0, [6.8, 5.8, 4.4]),
            (K::Reactor, 60.0, [7.8, 7.8, 8.8]),
        ],
    );
    l.module(K::Magazine, [0.0, 0.0, -10.0], [8.0, 6.0, 4.4]);
    l.mirrored(K::Drive, [8.0, 0.0, 86.0], [7.0, 7.0, 11.0]);
    l.mirrored(K::Tank, [14.0, 0.0, 26.0], [3.6, 6.0, 18.0]);
    l.module(K::Sensors, [0.0, 13.8, 20.0], [2.0, 4.6, 2.0]);
    l.jets(1.5, &[[6.4, 0.0, -84.0], [15.2, 7.0, 66.0]]);
    l.mirrored(K::Radiator, [27.0, 0.0, 60.0], [12.0, 0.45, 15.0]);
    l.module(K::Radiator, [0.0, -23.0, 60.0], [0.45, 11.0, 15.0]);
    l.keel([0.0, 0.0, -100.0], 80.0, 2.0);
    l.turret(0.0, 9.0, 34.0, 1.2);
    l.turret(0.0, -9.0, 20.0, 1.2);
    l.launchers(
        6.0,
        [0.0, 0.0, -1.0],
        &[
            [10.0, 0.0, -17.6],
            [-10.0, 0.0, -17.6],
            [0.0, 10.0, -17.6],
            [0.0, -10.0, -17.6],
        ],
    );
    for spot in 0..8 {
        let (y, x) = ((f64::from(spot) + 0.5) * std::f64::consts::FRAC_PI_4).sin_cos();
        l.pdc([x * 18.0, y * 18.0, -9.0], [x, y, 0.0]);
    }
    l.guns([14.0, 0.0, 56.0], [1.0, 0.0, 0.0]);
    l.guns([5.4, 0.0, -46.0], [1.0, 0.0, 0.0]);
    l.launch(
        ShipClass::Aphrodite,
        "Lança do Diretório",
        198.0,
        arms(Missile::Basilisco, Rail::Rapieira, Cannon::Vespao),
    )
    .guns(2.8, 150)
    .missiles(10.0, 20)
}

/// Four missiles on four arms, and a very small ship between them.
pub(super) fn kali() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -3.0], [2.0, 1.7, 13.0], 24.0);
    l.hull([0.0, 0.0, 11.6], [2.8, 2.4, 3.6], 24.0);
    for (x, y) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        l.hull([x * 4.6, y * 2.8, 0.0], [1.3, 1.1, 5.0], 22.0);
        l.launchers(3.4, [0.0, 0.0, -1.0], &[[x * 4.6, y * 2.8, -5.6]]);
    }
    l.rooms(
        0.0,
        &[
            (K::Bridge, -8.4, [1.4, 1.1, 1.4]),
            (K::Quarters, -5.2, [1.4, 1.2, 1.2]),
            (K::Magazine, -1.8, [1.3, 1.1, 1.6]),
            (K::Engineering, 2.2, [1.4, 1.2, 1.1]),
            (K::Reactor, 10.8, [1.9, 1.8, 2.3]),
            (K::Drive, 15.8, [2.2, 2.2, 2.4]),
        ],
    );
    l.mirrored(K::Tank, [2.4, 0.0, 5.6], [0.9, 1.0, 2.6]);
    l.module(K::Sensors, [0.0, 2.7, -7.0], [0.4, 1.0, 0.4]);
    l.jets(0.5, &[[2.5, 0.0, -11.6], [3.3, 0.0, 12.0]]);
    l.module(K::Radiator, [0.0, 5.2, 11.0], [0.16, 2.8, 3.2]);
    l.module(K::Radiator, [0.0, -5.2, 11.0], [0.16, 2.8, 3.2]);
    l.keel([0.0, 0.0, -18.0], 5.0, 0.4);
    l.guns([5.9, 2.8, 1.6], [1.0, 0.4, 0.0]);
    l.guns([5.9, -2.8, 1.6], [1.0, -0.4, 0.0]);
    l.launch(
        ShipClass::Kali,
        "Lancha de mísseis",
        36.0,
        arms(Missile::Naja, Rail::Agulha, Cannon::Vespa),
    )
    .guns(6.9, 16)
    .missiles(6.0, 14)
    .engines(1.0, 1.05)
}

/// Half-open shell: the launchers sit along the hinge and fire up and forward.
pub(super) fn innini() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, -0.8, -4.0], [5.0, 2.0, 17.0], 32.0);
    l.hull([0.0, 2.6, 2.0], [2.6, 1.6, 9.0], 30.0);
    l.hull([0.0, 0.0, 16.4], [3.8, 3.0, 5.0], 30.0);
    l.rooms(
        -0.8,
        &[
            (K::Bridge, -14.0, [2.3, 1.5, 1.8]),
            (K::Quarters, -9.6, [2.8, 1.5, 1.6]),
            (K::Magazine, -4.0, [3.0, 1.3, 2.8]),
            (K::Engineering, 5.6, [2.7, 1.5, 1.6]),
        ],
    );
    l.rooms(
        0.0,
        &[
            (K::Reactor, 15.4, [2.7, 2.4, 3.0]),
            (K::Drive, 23.0, [3.1, 3.1, 3.2]),
        ],
    );
    l.mirrored(K::Tank, [4.6, -0.8, 7.4], [1.3, 1.4, 4.4]);
    l.module(K::Sensors, [0.0, 2.6, -14.0], [0.6, 1.5, 0.6]);
    l.jets(0.62, &[[4.4, -0.8, -17.0], [4.5, 0.0, 18.0]]);
    l.mirrored(K::Radiator, [8.6, 0.0, 15.6], [4.2, 0.2, 4.8]);
    l.keel([0.0, -1.2, -23.8], 7.0, 0.5);
    for z in [-5.0, -0.6, 3.8, 8.2] {
        l.launchers(3.0, [0.0, 0.6, -1.0], &[[0.0, 4.6, z]]);
    }
    l.guns([5.0, -0.8, -6.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -2.8, -8.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, -2.8, 6.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Innini,
        "Corveta de mísseis",
        52.0,
        arms(Missile::Serpe, Rail::Agulha, Cannon::Vespa),
    )
    .guns(5.8, 24)
    .missiles(8.0, 22)
}

/// Three faces, three rows of doors: it never has to turn to bring some to bear.
pub(super) fn hecate() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -28.0], [3.4, 3.4, 9.0], 55.0);
    l.hull([0.0, -4.8, 0.0], [7.4, 2.6, 19.0], 57.0);
    l.hull([0.0, -0.4, 0.0], [4.6, 3.0, 19.0], 57.0);
    l.hull([0.0, 4.0, 0.0], [2.0, 2.0, 19.0], 57.0);
    l.hull([0.0, 0.0, 25.0], [5.0, 4.8, 6.4], 53.0);
    l.rooms(
        -1.4,
        &[
            (K::Bridge, -27.0, [2.2, 1.6, 2.2]),
            (K::Quarters, -15.0, [3.6, 2.6, 2.2]),
            (K::Magazine, -4.0, [4.2, 3.0, 5.6]),
            (K::Engineering, 10.0, [3.8, 2.8, 2.2]),
        ],
    );
    l.rooms(
        0.0,
        &[
            (K::Reactor, 24.0, [3.6, 3.4, 4.0]),
            (K::Drive, 34.4, [4.4, 4.4, 4.8]),
        ],
    );
    l.mirrored(K::Tank, [6.4, -2.6, 21.0], [2.0, 2.0, 6.4]);
    l.module(K::Sensors, [0.0, 5.0, -26.0], [0.8, 1.8, 0.8]);
    l.jets(0.82, &[[4.0, 0.0, -30.0], [5.8, 1.6, 26.6]]);
    l.module(K::Radiator, [0.0, 10.6, 24.0], [0.25, 6.0, 7.0]);
    l.mirrored(K::Radiator, [11.0, -5.4, 26.0], [5.4, 0.25, 5.4]);
    l.turret(0.0, -3.4, -28.0, 0.6);
    for z in [-12.0, -4.0, 4.0, 12.0] {
        l.launchers(4.0, [0.0, -1.0, 0.0], &[[0.0, -7.8, z]]);
        l.launchers(4.0, [0.87, 0.5, 0.0], &[[4.7, 2.3, z]]);
        l.launchers(4.0, [-0.87, 0.5, 0.0], &[[-4.7, 2.3, z]]);
    }
    l.guns([8.4, -6.2, -8.0], [1.0, -0.6, 0.0]);
    l.guns([8.4, -6.2, 8.0], [1.0, -0.6, 0.0]);
    l.pdc([0.0, 6.0, -8.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, 6.0, 8.0], [0.0, 1.0, 0.0]);
    l.launch(
        ShipClass::Hecate,
        "Fragata de mísseis",
        78.0,
        arms(Missile::Urutu, Rail::Agulha, Cannon::Vespa),
    )
    .guns(3.3, 40)
    .missiles(14.0, 38)
}

/// Harp: two curved ribs with the missile racks strung between them.
pub(super) fn lavinia() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -6.0], [3.6, 3.4, 40.0], 54.0);
    l.hull([0.0, 10.4, -4.0], [2.4, 1.6, 24.0], 58.0);
    l.hull([0.0, -10.4, -4.0], [2.4, 1.6, 24.0], 58.0);
    l.hull([0.0, 0.0, 34.0], [6.6, 6.0, 9.0], 56.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -34.0, [2.6, 2.3, 2.8]),
            (K::Quarters, -24.0, [2.7, 2.4, 3.2]),
            (K::Magazine, -6.0, [2.6, 2.4, 9.0]),
            (K::Engineering, 16.0, [2.7, 2.5, 2.6]),
            (K::Reactor, 33.0, [4.6, 4.4, 5.2]),
            (K::Drive, 47.0, [5.4, 5.4, 6.4]),
        ],
    );
    l.mirrored(K::Tank, [5.8, 0.0, 14.0], [1.9, 2.4, 9.0]);
    l.module(K::Sensors, [0.0, 5.0, -37.0], [0.9, 1.8, 0.9]);
    l.jets(0.95, &[[4.2, 0.0, -40.0], [7.3, 0.0, 36.0]]);
    l.mirrored(K::Radiator, [15.0, 0.0, 33.0], [7.6, 0.3, 8.6]);
    l.turret(0.0, -12.0, -20.0, 0.7);
    for z in [-18.0, -9.0, 0.0, 9.0] {
        for y in [6.9, -6.9] {
            let side = if z < 0.0 { 1.0 } else { -1.0 };
            l.launchers(3.0, [side, 0.0, -0.3], &[[side * 1.6, y, z - 1.4]]);
        }
        l.launchers(3.0, [1.0, 0.0, -0.4], &[[4.2, 0.0, z - 7.0]]);
        l.launchers(3.0, [-1.0, 0.0, -0.4], &[[-4.2, 0.0, z - 7.0]]);
    }
    l.pdc([0.0, 12.0, -16.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, 12.0, 8.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -12.0, 8.0], [0.0, -1.0, 0.0]);
    l.guns([3.6, 0.0, -30.0], [1.0, 0.0, 0.0]);
    l.guns([6.6, 0.0, 30.0], [1.0, 0.3, 0.0]);
    l.launch(
        ShipClass::Lavinia,
        "Destróier de mísseis",
        106.0,
        arms(Missile::Aspide, Rail::Florete, Cannon::Vespa),
    )
    .guns(5.4, 50)
    .missiles(16.0, 48)
}

/// Deep-bellied cruiser: the cells open downwards, out of sight from above.
pub(super) fn sedna() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 3.0, -14.0], [7.0, 4.0, 42.0], 77.0);
    l.hull([0.0, -5.0, -4.0], [5.4, 5.6, 26.0], 75.0);
    l.hull([0.0, 0.0, 40.0], [8.4, 7.0, 13.0], 72.0);
    l.rooms(
        3.0,
        &[
            (K::Bridge, -40.0, [4.0, 2.6, 3.2]),
            (K::Quarters, -28.0, [4.6, 2.8, 4.2]),
            (K::Engineering, 16.0, [4.8, 2.9, 3.2]),
        ],
    );
    l.module(K::Magazine, [0.0, -4.0, -4.0], [3.8, 3.4, 16.0]);
    l.rooms(
        0.0,
        &[
            (K::Reactor, 38.0, [5.4, 5.2, 6.4]),
            (K::Drive, 60.0, [6.6, 6.6, 8.6]),
        ],
    );
    l.mirrored(K::Tank, [9.0, 2.6, 10.0], [2.6, 3.2, 14.0]);
    l.module(K::Sensors, [0.0, 9.6, -34.0], [1.2, 2.8, 1.2]);
    l.jets(1.1, &[[7.8, 3.0, -44.0], [9.2, 0.0, 44.0]]);
    l.module(K::Radiator, [0.0, 15.6, 38.0], [0.34, 8.6, 12.0]);
    l.mirrored(K::Radiator, [17.0, -3.0, 42.0], [8.0, 0.34, 10.0]);
    l.turret(0.0, 7.0, -18.0, 0.9);
    l.turret(0.0, 7.0, 8.0, 0.9);
    for z in [-22.0, -13.0, -4.0, 5.0, 14.0] {
        l.launchers(5.4, [0.0, -1.0, 0.0], &[[2.6, -11.2, z], [-2.6, -11.2, z]]);
    }
    l.guns([7.0, 3.0, -30.0], [1.0, 0.2, 0.0]);
    l.guns([7.0, 3.0, -10.0], [1.0, 0.2, 0.0]);
    l.guns([5.4, -6.0, -20.0], [1.0, -0.5, 0.0]);
    l.guns([5.4, -6.0, 12.0], [1.0, -0.5, 0.0]);
    l.pdc([0.0, 7.0, -48.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -7.0, 44.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Sedna,
        "Cruzador furtivo",
        124.0,
        arms(Missile::Serpe, Rail::Florete, Cannon::Libelula),
    )
    .guns(4.6, 70)
    .missiles(16.0, 56)
}

/// Wheel of fortune: twelve tubes around a ring, all loaded, all pointing at you.
pub(super) fn fortuna() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -34.0], [6.0, 5.4, 32.0], 79.0);
    for (x, y, half) in [
        (0.0, 18.0, [13.0, 4.0, 8.0]),
        (0.0, -18.0, [13.0, 4.0, 8.0]),
        (18.0, 0.0, [4.0, 13.0, 8.0]),
        (-18.0, 0.0, [4.0, 13.0, 8.0]),
    ] {
        l.hull([x, y, 4.0], half, 84.0);
        l.module(
            K::Magazine,
            [x, y, 6.0],
            half.map(|side| (side - 1.6).min(5.0)),
        );
    }
    l.hull([0.0, 0.0, 24.0], [9.4, 8.0, 26.0], 77.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -46.0, [4.2, 3.6, 3.6]),
            (K::Quarters, -30.0, [4.4, 3.8, 5.0]),
            (K::Engineering, 8.0, [5.0, 4.6, 3.8]),
            (K::Reactor, 34.0, [6.2, 6.0, 7.2]),
            (K::Drive, 60.0, [7.6, 7.6, 10.0]),
        ],
    );
    l.mirrored(K::Tank, [9.0, 0.0, 26.0], [2.8, 5.0, 14.0]);
    l.module(K::Sensors, [0.0, 8.6, -44.0], [1.4, 3.0, 1.4]);
    l.jets(1.2, &[[6.8, 0.0, -56.0], [10.2, 4.0, 44.0]]);
    l.module(K::Radiator, [0.0, 18.4, 36.0], [0.38, 10.0, 12.0]);
    l.module(K::Radiator, [0.0, -18.4, 36.0], [0.38, 10.0, 12.0]);
    l.turret(0.0, 5.4, -24.0, 0.95);
    l.turret(0.0, -5.4, -24.0, 0.95);
    for spot in 0..12 {
        let (y, x) = ((f64::from(spot) + 0.5) * std::f64::consts::FRAC_PI_6).sin_cos();
        l.launchers(7.0, [0.0, 0.0, -1.0], &[[x * 18.4, y * 18.4, -5.0]]);
        if spot % 2 == 0 {
            l.pdc([x * 22.0, y * 22.0, 4.0], [x, y, 0.0]);
        }
    }
    l.guns([6.0, 0.0, -40.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, 8.0, 14.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -8.0, 14.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Fortuna,
        "Cruzador de mísseis",
        140.0,
        arms(Missile::Basilisco, Rail::Florete, Cannon::Libelula),
    )
    .guns(5.9, 80)
    .missiles(18.0, 60)
}

/// Seed pod: paired capsules along the keel, each with its own missiles and its own fire.
pub(super) fn tellus() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -10.0], [6.4, 6.0, 68.0], 80.0);
    for z in [-46.0, -16.0, 14.0] {
        for x in [14.0, -14.0] {
            l.hull([x, 0.0, z], [6.0, 6.4, 11.0], 78.0);
            l.module(K::Magazine, [x, 0.0, z + 2.0], [3.8, 4.0, 5.4]);
            l.launchers(
                6.0,
                [x, 0.0, -9.0],
                &[
                    [x + x.signum() * 5.0, 3.0, z - 7.4],
                    [x + x.signum() * 5.0, -3.0, z - 7.4],
                ],
            );
            l.pdc([x + x.signum() * 6.0, 0.0, z + 3.0], [x, 0.0, 0.0]);
        }
        l.pdc([0.0, 6.0, z + 14.0], [0.0, 1.0, 0.0]);
        l.pdc([0.0, -6.0, z + 14.0], [0.0, -1.0, 0.0]);
    }
    l.hull([0.0, 0.0, 50.0], [10.0, 9.0, 14.0], 78.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -66.0, [4.4, 4.0, 4.2]),
            (K::Quarters, -46.0, [4.6, 4.2, 6.0]),
            (K::Engineering, 22.0, [4.6, 4.4, 4.2]),
            (K::Reactor, 48.0, [6.8, 6.6, 7.8]),
            (K::Drive, 73.0, [8.6, 8.6, 10.0]),
        ],
    );
    l.mirrored(K::Tank, [10.6, 0.0, 40.0], [3.4, 5.4, 13.0]);
    l.module(K::Sensors, [0.0, 9.4, -66.0], [1.6, 3.4, 1.6]);
    l.jets(1.3, &[[7.4, 0.0, -73.0], [10.9, 5.0, 55.0]]);
    l.module(K::Radiator, [0.0, 20.0, 48.0], [0.42, 11.0, 14.0]);
    l.module(K::Radiator, [0.0, -20.0, 48.0], [0.42, 11.0, 14.0]);
    l.turret(0.0, 6.0, -52.0, 1.0);
    l.turret(0.0, 6.0, -18.0, 1.0);
    l.turret(0.0, -6.0, -52.0, 1.0);
    l.launch(
        ShipClass::Tellus,
        "Cruzador-arsenal",
        166.0,
        arms(Missile::Surucucu, Rail::Estoque, Cannon::Libelula),
    )
    .guns(8.4, 90)
    .missiles(16.0, 66)
}

/// Three decks of missiles stacked like the steps of a temple.
pub(super) fn lada() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -28.0], [15.0, 6.0, 64.0], 122.0);
    l.hull([0.0, 9.4, -10.0], [11.0, 3.6, 40.0], 114.0);
    l.hull([0.0, 16.4, 6.0], [7.0, 3.6, 20.0], 107.0);
    l.hull([0.0, -9.0, -6.0], [10.0, 3.4, 34.0], 114.0);
    l.hull([0.0, 0.0, 56.0], [17.0, 12.0, 20.0], 114.0);
    l.rooms(
        0.0,
        &[
            (K::Quarters, -56.0, [8.0, 3.8, 6.0]),
            (K::Magazine, -24.0, [10.0, 3.8, 18.0]),
            (K::Engineering, 16.0, [8.0, 4.2, 4.6]),
            (K::Reactor, 54.0, [8.0, 8.0, 9.0]),
        ],
    );
    l.module(K::Bridge, [0.0, 16.4, -2.0], [4.4, 2.4, 4.4]);
    for x in [-11.0, 0.0, 11.0] {
        l.module(K::Drive, [x, 0.0, 85.0], [5.6, 7.4, 10.0]);
    }
    l.mirrored(K::Tank, [19.0, 0.0, 40.0], [4.4, 6.0, 20.0]);
    l.module(K::Sensors, [0.0, 25.0, 0.0], [2.2, 5.2, 2.2]);
    l.jets(1.5, &[[15.6, 0.0, -76.0], [18.2, 7.0, 64.0]]);
    l.mirrored(K::Radiator, [33.0, 0.0, 52.0], [12.0, 0.45, 17.0]);
    l.module(K::Radiator, [0.0, -23.0, 54.0], [0.45, 11.0, 17.0]);
    for z in [-42.0, -30.0, -18.0] {
        l.launchers(6.0, [0.0, 1.0, 0.0], &[[7.0, 13.6, z], [-7.0, 13.6, z]]);
        l.launchers(
            6.0,
            [0.0, -1.0, 0.0],
            &[[6.0, -13.0, z + 6.0], [-6.0, -13.0, z + 6.0]],
        );
    }
    l.launchers(
        6.0,
        [0.0, 0.0, -1.0],
        &[
            [9.0, 0.0, -92.8],
            [-9.0, 0.0, -92.8],
            [3.0, 0.0, -92.8],
            [-3.0, 0.0, -92.8],
        ],
    );
    l.turret(0.0, 6.0, -72.0, 1.15);
    l.turret(0.0, -6.0, -66.0, 1.15);
    l.turret(0.0, 13.0, 34.0, 1.15);
    for z in [-60.0, -30.0, 0.0] {
        l.guns([15.0, 0.0, z], [1.0, 0.0, 0.0]);
    }
    l.guns([11.0, 9.4, 14.0], [1.0, 0.5, 0.0]);
    l.guns([10.0, -9.0, 14.0], [1.0, -0.5, 0.0]);
    l.guns([10.0, 12.0, 60.0], [0.3, 1.0, 0.0]);
    l.launch(
        ShipClass::Lada,
        "Nave-arsenal",
        190.0,
        arms(Missile::Surucucu, Rail::Estoque, Cannon::Libelula),
    )
    .guns(5.7, 110)
    .missiles(18.0, 92)
}

/// Delta corvette: one clean triangle from the muzzle to the engine.
pub(super) fn eistla() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -20.0], [3.4, 2.4, 13.0], 41.0);
    l.hull([0.0, 0.0, 4.0], [8.6, 3.2, 11.0], 37.0);
    l.hull([0.0, 0.0, 20.0], [11.0, 3.4, 5.0], 36.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -18.0, [2.1, 1.5, 2.8]),
            (K::Bridge, -10.6, [2.4, 1.7, 2.0]),
            (K::Quarters, -3.0, [3.6, 2.1, 2.2]),
            (K::Engineering, 4.0, [3.4, 2.1, 1.8]),
            (K::Reactor, 14.0, [3.4, 2.9, 3.8]),
        ],
    );
    l.mirrored(K::Drive, [4.2, 0.0, 28.6], [3.2, 3.2, 4.6]);
    l.mirrored(K::Tank, [7.0, 0.0, 12.0], [2.0, 2.0, 6.0]);
    l.module(K::Sensors, [0.0, 4.6, 0.0], [0.7, 1.6, 0.7]);
    l.jets(0.74, &[[3.9, 0.0, -22.0], [11.6, 0.0, 20.0]]);
    l.mirrored(K::Radiator, [6.0, 8.0, 18.0], [0.24, 4.6, 6.0]);
    l.keel([0.0, 0.0, -33.8], 14.0, 0.8);
    l.launchers(
        3.8,
        [0.0, 0.0, -1.0],
        &[[6.0, 0.0, -7.8], [-6.0, 0.0, -7.8]],
    );
    l.guns([3.4, 2.2, 6.0], [0.5, 1.0, 0.0]);
    l.guns([3.4, -2.2, 6.0], [0.5, -1.0, 0.0]);
    l.guns([3.4, 0.0, -14.0], [1.0, 0.0, 0.0]);
    l.launch(
        ShipClass::Eistla,
        "Corveta pesada",
        68.0,
        arms(Missile::Urutu, Rail::Florete, Cannon::Vespa),
    )
    .guns(5.6, 50)
    .missiles(6.0, 10)
}

/// Trimaran frigate: outriggers hold the missiles away from the people.
pub(super) fn thetis() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -12.0], [4.8, 3.8, 28.0], 56.0);
    l.hull([12.0, -1.0, -4.0], [2.3, 2.3, 14.0], 52.0);
    l.hull([-12.0, -1.0, -4.0], [2.3, 2.3, 14.0], 52.0);
    l.hull([0.0, 0.0, 25.0], [7.0, 5.0, 9.0], 54.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -24.0, [3.3, 2.5, 2.6]),
            (K::Quarters, -15.0, [3.4, 2.6, 2.8]),
            (K::Engineering, 4.0, [3.4, 2.7, 2.3]),
            (K::Reactor, 24.0, [4.2, 3.9, 4.8]),
            (K::Drive, 38.0, [4.9, 4.9, 5.6]),
        ],
    );
    l.mirrored(K::Magazine, [12.0, -1.0, 0.0], [1.6, 1.6, 4.4]);
    l.mirrored(K::Tank, [6.0, 0.0, 14.0], [1.9, 2.4, 7.4]);
    l.module(K::Sensors, [0.0, 5.8, -20.0], [0.9, 2.0, 0.9]);
    l.jets(0.88, &[[5.4, 0.0, -33.0], [7.7, 0.0, 27.0]]);
    l.module(K::Radiator, [0.0, 12.0, 24.0], [0.28, 7.0, 8.0]);
    l.module(K::Radiator, [0.0, -12.0, 24.0], [0.28, 7.0, 8.0]);
    l.turret(0.0, 3.8, -8.0, 0.8);
    l.launchers(
        4.6,
        [0.0, 0.0, -1.0],
        &[
            [12.0, 0.0, -18.8],
            [-12.0, 0.0, -18.8],
            [12.0, -2.0, -18.8],
            [-12.0, -2.0, -18.8],
        ],
    );
    l.guns([14.3, -1.0, -6.0], [1.0, 0.0, 0.0]);
    l.guns([12.0, 1.3, 5.0], [0.0, 1.0, 0.0]);
    l.guns([4.8, 0.0, -28.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -3.8, -14.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, 5.0, 20.0], [0.0, 1.0, 0.0]);
    l.launch(
        ShipClass::Thetis,
        "Fragata",
        88.0,
        arms(Missile::Urutu, Rail::Florete, Cannon::Vespa),
    )
    .guns(4.4, 70)
    .missiles(7.0, 14)
}

/// Sword: a long straight edge with a crossguard that carries the engines.
pub(super) fn guinevere() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -16.0], [5.6, 4.0, 40.0], 64.0);
    l.hull([0.0, 0.0, 28.0], [21.0, 3.0, 5.4], 62.0);
    l.hull([0.0, 0.0, 41.0], [5.4, 5.0, 8.0], 60.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -40.0, [3.4, 2.4, 5.0]),
            (K::Bridge, -24.0, [3.9, 2.7, 3.0]),
            (K::Quarters, -12.0, [3.9, 2.8, 3.8]),
            (K::Engineering, 6.0, [3.9, 2.9, 2.8]),
            (K::Reactor, 26.0, [4.4, 2.8, 5.0]),
            (K::Drive, 50.0, [4.6, 4.6, 5.4]),
        ],
    );
    l.mirrored(K::Drive, [16.0, 0.0, 37.6], [3.2, 3.2, 5.0]);
    l.mirrored(K::Tank, [6.6, 0.0, 14.0], [2.0, 2.6, 8.0]);
    l.module(K::Sensors, [0.0, 6.2, -20.0], [1.0, 2.2, 1.0]);
    l.jets(1.0, &[[6.2, 0.0, -44.0], [21.6, 0.0, 28.0]]);
    l.module(K::Radiator, [0.0, 13.0, 38.0], [0.3, 7.8, 9.0]);
    l.module(K::Radiator, [0.0, -13.0, 38.0], [0.3, 7.8, 9.0]);
    l.turret(0.0, 4.0, -36.0, 0.85);
    l.turret(0.0, -4.0, -10.0, 0.85);
    l.launchers(
        5.0,
        [0.0, 0.0, -1.0],
        &[
            [12.0, 0.0, 21.8],
            [-12.0, 0.0, 21.8],
            [16.0, 0.0, 21.8],
            [-16.0, 0.0, 21.8],
        ],
    );
    l.guns([5.6, 0.0, -32.0], [1.0, 0.0, 0.0]);
    l.guns([5.6, 0.0, -8.0], [1.0, 0.0, 0.0]);
    l.guns([19.0, 3.0, 28.0], [0.4, 1.0, 0.0]);
    l.guns([19.0, -3.0, 28.0], [0.4, -1.0, 0.0]);
    l.launch(
        ShipClass::Guinevere,
        "Contratorpedeiro",
        110.0,
        arms(Missile::Aspide, Rail::Florete, Cannon::Vespa),
    )
    .guns(5.1, 90)
    .missiles(8.0, 18)
    .engines(1.12, 1.05)
}

/// Flagship of the Directorate: three prows, and each of them would be a cruiser.
pub(super) fn ovda() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -54.0], [8.0, 7.0, 50.0], 183.0);
    for x in [1.0, -1.0] {
        l.hull([x * 24.0, 0.0, -30.0], [6.0, 5.4, 42.0], 160.0);
        l.hull([x * 24.0, 0.0, 36.0], [6.4, 6.0, 24.0], 149.0);
    }
    l.hull([0.0, 0.0, 28.0], [18.0, 9.0, 32.0], 160.0);
    l.hull([0.0, 12.4, 22.0], [7.0, 4.0, 16.0], 142.0);
    l.hull([0.0, 0.0, 72.0], [13.0, 11.0, 13.0], 149.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -60.0, [5.4, 4.6, 9.0]),
            (K::Quarters, -28.0, [5.6, 4.8, 7.0]),
            (K::Engineering, 22.0, [8.0, 5.8, 5.0]),
            (K::Reactor, 46.0, [8.6, 8.0, 9.6]),
            (K::Drive, 93.0, [10.0, 10.0, 11.0]),
        ],
    );
    l.module(K::Bridge, [0.0, 12.4, 16.0], [4.8, 2.8, 4.4]);
    l.mirrored(K::Drive, [24.0, 0.0, 69.0], [5.6, 5.6, 10.0]);
    l.mirrored(K::Tank, [24.0, 0.0, 36.0], [4.2, 4.2, 18.0]);
    l.module(K::Sensors, [0.0, 21.4, 14.0], [2.4, 5.0, 2.4]);
    l.jets(1.7, &[[9.0, 0.0, -92.0], [31.4, 0.0, 44.0]]);
    l.module(K::Radiator, [0.0, 26.0, 70.0], [0.5, 14.0, 15.0]);
    l.module(K::Radiator, [0.0, -26.0, 66.0], [0.5, 14.0, 18.0]);
    l.keel([0.0, 0.0, -105.6], 34.0, 1.8);
    l.turret(24.0, 5.4, -24.0, 1.25);
    l.turret(-24.0, 5.4, -24.0, 1.25);
    l.turret(0.0, -9.0, 8.0, 1.25);
    l.launchers(
        6.4,
        [0.0, 0.0, -1.0],
        &[
            [24.0, 2.6, -72.8],
            [-24.0, 2.6, -72.8],
            [24.0, -2.6, -72.8],
            [-24.0, -2.6, -72.8],
        ],
    );
    l.launchers(
        6.0,
        [0.0, -1.0, 0.0],
        &[
            [10.0, -9.8, 28.0],
            [-10.0, -9.8, 28.0],
            [10.0, -9.8, 42.0],
            [-10.0, -9.8, 42.0],
        ],
    );
    for z in [-60.0, -34.0] {
        l.guns([8.0, 3.0, z], [1.0, 0.6, 0.0]);
        l.guns([8.0, -3.0, z], [1.0, -0.6, 0.0]);
    }
    l.guns([30.4, 0.0, -44.0], [1.0, 0.0, 0.0]);
    l.guns([30.4, 0.0, 26.0], [1.0, 0.0, 0.0]);
    l.guns([24.0, -5.4, -40.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Ovda,
        "Nave capitânia",
        214.0,
        arms(Missile::Basilisco, Rail::Rapieira, Cannon::Vespao),
    )
    .guns(4.2, 180)
    .missiles(9.0, 40)
}

/// Axe-head: a tall bow plate that hides the whole ship from the front.
pub(super) fn gula() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -11.0], [2.0, 6.0, 4.6], 133.0);
    l.hull([0.0, 0.0, 1.0], [2.6, 2.4, 8.4], 42.0);
    l.hull([0.0, 0.0, 12.0], [3.2, 2.8, 3.6], 38.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -9.0, [1.3, 1.8, 1.7]),
            (K::Bridge, -4.6, [1.9, 1.7, 1.5]),
            (K::Quarters, -1.2, [1.9, 1.7, 1.4]),
            (K::Engineering, 2.6, [1.9, 1.7, 1.2]),
            (K::Reactor, 11.0, [2.2, 2.1, 2.5]),
            (K::Drive, 16.8, [2.6, 2.6, 2.8]),
        ],
    );
    l.mirrored(K::Tank, [3.4, 0.0, 4.4], [1.0, 1.4, 3.4]);
    l.module(K::Sensors, [0.0, 3.6, 0.6], [0.5, 1.2, 0.5]);
    l.jets(0.55, &[[3.2, 0.0, -5.0], [3.8, 0.0, 12.6]]);
    l.mirrored(K::Radiator, [6.8, 0.0, 11.0], [3.2, 0.18, 3.4]);
    l.keel([0.0, 0.0, -16.8], 9.0, 0.5);
    l.launchers(
        2.8,
        [0.0, 0.0, -1.0],
        &[[0.0, 3.6, -16.4], [0.0, -3.6, -16.4]],
    );
    l.guns([2.0, 4.2, -10.4], [1.0, 0.0, 0.0]);
    l.guns([2.0, -4.2, -10.4], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -2.4, 3.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Gula,
        "Interceptadora blindada",
        38.0,
        arms(Missile::Naja, Rail::Agulha, Cannon::Vespa),
    )
    .guns(4.2, 28)
    .missiles(5.0, 6)
    .engines(1.0, 1.05)
}

/// Shield-maiden: two armoured wings swept forward past the bow.
pub(super) fn maat() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -4.0], [3.4, 2.8, 17.0], 48.0);
    l.hull([6.6, 0.0, -14.0], [1.5, 5.0, 10.0], 132.0);
    l.hull([-6.6, 0.0, -14.0], [1.5, 5.0, 10.0], 132.0);
    l.hull([0.0, 0.0, 17.0], [4.6, 3.8, 5.0], 42.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -15.0, [2.0, 1.7, 2.4]),
            (K::Bridge, -8.6, [2.4, 1.9, 1.9]),
            (K::Quarters, -3.4, [2.4, 1.9, 1.8]),
            (K::Engineering, 3.6, [2.4, 1.9, 1.6]),
            (K::Reactor, 16.0, [2.9, 2.7, 3.3]),
            (K::Drive, 24.4, [3.5, 3.5, 3.8]),
        ],
    );
    l.mirrored(K::Tank, [4.6, 0.0, 6.6], [1.3, 1.8, 4.6]);
    l.module(K::Sensors, [0.0, 4.2, -5.0], [0.7, 1.5, 0.7]);
    l.jets(0.68, &[[8.6, 0.0, -12.0], [5.3, 0.0, 17.6]]);
    l.module(K::Radiator, [0.0, 8.4, 16.0], [0.22, 4.6, 5.0]);
    l.module(K::Radiator, [0.0, -8.4, 16.0], [0.22, 4.6, 5.0]);
    l.keel([0.0, 0.0, -21.8], 7.0, 0.7);
    l.launchers(
        3.4,
        [0.0, 0.0, -1.0],
        &[[2.2, -1.0, -21.6], [-2.2, -1.0, -21.6]],
    );
    l.guns([8.1, 2.6, -17.0], [1.0, 0.2, 0.0]);
    l.guns([8.1, -2.6, -17.0], [1.0, -0.2, 0.0]);
    l.guns([6.6, 5.0, -9.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -3.0, 4.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Maat,
        "Corveta de choque",
        56.0,
        arms(Missile::Naja, Rail::Florete, Cannon::Vespa),
    )
    .guns(5.5, 40)
    .missiles(5.0, 10)
}

/// Mantis: two forward claws, each a gun wrapped in plate.
pub(super) fn anat() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([7.4, 0.0, -18.0], [2.3, 3.6, 17.0], 107.0);
    l.hull([-7.4, 0.0, -18.0], [2.3, 3.6, 17.0], 107.0);
    l.hull([0.0, 0.0, 2.0], [9.6, 3.6, 8.0], 74.0);
    l.hull([0.0, 0.0, 19.0], [6.0, 4.4, 9.4], 52.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -1.6, [3.0, 2.4, 2.2]),
            (K::Quarters, 5.0, [3.4, 2.4, 2.3]),
            (K::Engineering, 12.0, [3.4, 2.8, 2.0]),
            (K::Reactor, 20.4, [3.8, 3.4, 4.2]),
            (K::Drive, 33.0, [4.4, 4.4, 5.0]),
        ],
    );
    l.mirrored(K::Magazine, [7.0, 0.0, 2.0], [1.6, 1.9, 2.8]);
    l.mirrored(K::Tank, [7.0, 0.0, 18.0], [1.8, 2.6, 6.0]);
    l.module(K::Sensors, [0.0, 5.4, 0.0], [0.8, 1.9, 0.8]);
    l.jets(0.82, &[[10.3, 0.0, -28.0], [6.7, 2.4, 24.0]]);
    l.module(K::Radiator, [0.0, 10.0, 20.0], [0.26, 5.6, 7.0]);
    l.module(K::Radiator, [0.0, -10.0, 20.0], [0.26, 5.6, 7.0]);
    l.keel([7.4, 0.0, -36.0], 24.0, 0.9);
    l.keel([-7.4, 0.0, -36.0], 24.0, 0.9);
    l.launchers(
        3.8,
        [0.0, 0.0, -1.0],
        &[[4.1, 0.0, -8.4], [-4.1, 0.0, -8.4]],
    );
    l.guns([9.7, 0.0, -14.0], [1.0, 0.0, 0.0]);
    l.guns([7.4, 3.6, -22.0], [0.0, 1.0, 0.0]);
    l.guns([7.4, -3.6, -22.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, 3.6, 7.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -3.6, 3.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Anat,
        "Fragata de assalto",
        76.0,
        arms(Missile::Urutu, Rail::Florete, Cannon::Vespao),
    )
    .guns(8.0, 70)
    .missiles(6.0, 12)
    .engines(0.85, 0.85)
}

/// Horned disc: the great round shield takes the shots, the horns give them back.
pub(super) fn hathor() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -30.0], [12.0, 12.0, 2.6], 164.0);
    l.hull([14.0, 6.0, -32.0], [2.4, 2.4, 16.0], 90.0);
    l.hull([-14.0, 6.0, -32.0], [2.4, 2.4, 16.0], 90.0);
    l.hull([0.0, 0.0, -8.0], [5.6, 4.6, 20.0], 62.0);
    l.hull([0.0, 0.0, 26.0], [7.4, 6.0, 15.0], 59.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -20.0, [3.6, 2.8, 4.0]),
            (K::Bridge, -10.0, [3.9, 3.1, 2.7]),
            (K::Quarters, -1.6, [3.9, 3.1, 3.0]),
            (K::Engineering, 15.0, [4.4, 3.8, 2.6]),
            (K::Reactor, 27.0, [4.8, 4.5, 5.4]),
            (K::Drive, 45.0, [5.6, 5.6, 6.4]),
        ],
    );
    l.mirrored(K::Tank, [8.4, 0.0, 22.0], [2.3, 3.6, 9.4]);
    l.module(K::Sensors, [0.0, 7.0, -4.0], [1.0, 2.4, 1.0]);
    l.jets(0.95, &[[12.8, -3.0, -30.0], [8.2, 3.0, 32.0]]);
    l.module(K::Radiator, [0.0, 13.6, 28.0], [0.3, 7.4, 9.4]);
    l.module(K::Radiator, [0.0, -13.6, 28.0], [0.3, 7.4, 9.4]);
    l.keel([14.0, 6.0, -49.0], 26.0, 1.0);
    l.keel([-14.0, 6.0, -49.0], 26.0, 1.0);
    l.launchers(
        4.4,
        [0.0, 0.0, -1.0],
        &[[6.0, -5.0, -33.2], [-6.0, -5.0, -33.2], [0.0, 0.0, -33.2]],
    );
    l.guns([16.4, 6.0, -28.0], [1.0, 0.3, 0.0]);
    l.pdc([0.0, -12.0, -29.4], [0.0, -1.0, -0.2]);
    l.guns([9.0, -9.0, -29.4], [1.0, -1.0, 0.0]);
    l.guns([5.6, 0.0, -4.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, 6.0, 18.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -6.0, 24.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Hathor,
        "Destróier de choque",
        100.0,
        arms(Missile::Urutu, Rail::Estoque, Cannon::Vespao),
    )
    .guns(9.0, 80)
    .missiles(7.0, 14)
}

/// Scarab: overlapping shells along the back, each hinged on the one behind.
pub(super) fn ozza() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, -1.0, -46.0], [9.0, 6.0, 9.0], 154.0);
    l.hull([0.0, 0.0, -14.0], [11.0, 6.0, 24.0], 94.0);
    l.hull([0.0, 7.6, -10.0], [12.0, 2.6, 26.0], 163.0);
    l.hull([0.0, 0.0, 28.0], [9.6, 7.4, 18.0], 79.0);
    l.rooms(
        -0.6,
        &[
            (K::Magazine, -32.0, [6.0, 3.8, 5.4]),
            (K::Bridge, -18.0, [5.6, 3.8, 3.2]),
            (K::Quarters, -6.0, [6.0, 3.8, 4.4]),
            (K::Engineering, 14.0, [5.6, 4.4, 3.2]),
            (K::Reactor, 30.0, [5.8, 5.4, 6.4]),
        ],
    );
    l.mirrored(K::Drive, [5.4, 0.0, 53.0], [5.0, 5.0, 7.0]);
    l.mirrored(K::Tank, [10.6, 0.0, 24.0], [2.8, 4.2, 12.0]);
    l.module(K::Sensors, [0.0, 13.0, 4.0], [1.2, 3.0, 1.2]);
    l.jets(1.1, &[[9.8, -1.0, -46.0], [10.5, 3.0, 36.0]]);
    l.mirrored(K::Radiator, [19.0, -2.0, 32.0], [8.6, 0.34, 11.0]);
    l.module(K::Radiator, [0.0, -15.6, 30.0], [0.34, 8.0, 11.0]);
    l.turret(0.0, -7.0, -30.0, 0.95);
    l.turret(0.0, 10.2, -24.0, 0.95);
    l.launchers(
        5.2,
        [0.0, 0.0, -1.0],
        &[
            [5.4, 0.0, -55.6],
            [-5.4, 0.0, -55.6],
            [5.4, -4.0, -55.6],
            [-5.4, -4.0, -55.6],
        ],
    );
    for z in [-28.0, -10.0, 8.0] {
        l.guns([12.0, 7.0, z], [1.0, 0.5, 0.0]);
    }
    l.guns([11.0, -3.0, -20.0], [1.0, -0.4, 0.0]);
    l.guns([6.0, -6.0, 0.0], [0.2, -1.0, 0.0]);
    l.launch(
        ShipClass::Ozza,
        "Cruzador couraçado",
        120.0,
        arms(Missile::Aspide, Rail::Estoque, Cannon::Vespao),
    )
    .guns(9.1, 90)
    .missiles(8.0, 18)
}

/// Hammerhead: a visor of armour wider than the ship is tall, guns at both ends.
pub(super) fn theia() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -52.0], [28.0, 5.4, 9.0], 190.0);
    l.hull([0.0, 0.0, -18.0], [8.0, 6.4, 28.0], 100.0);
    l.hull([0.0, 0.0, 28.0], [12.0, 7.4, 20.0], 90.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -32.0, [5.0, 4.0, 6.0]),
            (K::Bridge, -16.0, [5.4, 4.2, 3.4]),
            (K::Quarters, -4.0, [5.6, 4.2, 4.6]),
            (K::Engineering, 16.0, [6.0, 4.8, 3.6]),
            (K::Reactor, 32.0, [6.4, 5.8, 7.2]),
        ],
    );
    l.mirrored(K::Drive, [7.6, 0.0, 60.0], [6.2, 6.2, 9.0]);
    l.mirrored(K::Tank, [14.0, 0.0, 26.0], [3.2, 4.6, 14.0]);
    l.module(K::Sensors, [0.0, 9.6, -14.0], [1.4, 3.2, 1.4]);
    l.jets(1.2, &[[28.8, 0.0, -50.0], [12.8, 5.0, 40.0]]);
    l.module(K::Radiator, [0.0, 17.0, 32.0], [0.38, 9.6, 13.0]);
    l.module(K::Radiator, [0.0, -17.0, 32.0], [0.38, 9.6, 13.0]);
    l.turret(20.0, 5.4, -50.0, 1.1);
    l.turret(-20.0, 5.4, -50.0, 1.1);
    l.turret(0.0, -5.4, -50.0, 1.1);
    l.launchers(
        5.4,
        [0.0, 0.0, -1.0],
        &[
            [9.0, 0.0, -61.8],
            [-9.0, 0.0, -61.8],
            [14.0, 0.0, -61.8],
            [-14.0, 0.0, -61.8],
        ],
    );
    l.guns([22.0, -5.4, -50.0], [0.2, -1.0, 0.0]);
    l.guns([10.0, 5.4, -50.0], [0.0, 1.0, 0.0]);
    l.guns([8.0, 0.0, -13.0], [1.0, 0.0, 0.0]);
    l.guns([8.0, 0.0, 2.0], [1.0, 0.0, 0.0]);
    l.guns([6.0, 7.4, 16.0], [0.2, 1.0, 0.0]);
    l.guns([6.0, -7.4, 16.0], [0.2, -1.0, 0.0]);
    l.launch(
        ShipClass::Theia,
        "Cruzador de ruptura",
        140.0,
        arms(Missile::Surucucu, Rail::Estoque, Cannon::Vespao),
    )
    .guns(7.7, 110)
    .missiles(9.0, 20)
}

/// Winged victory: thick folded wings, three plates deep, around a fast hull.
pub(super) fn nike() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -30.0], [8.4, 7.0, 46.0], 117.0);
    for x in [1.0, -1.0] {
        l.hull([x * 14.0, 4.0, 4.0], [5.0, 5.0, 30.0], 175.0);
        l.hull([x * 22.0, 10.0, 14.0], [4.0, 6.0, 24.0], 175.0);
    }
    l.hull([0.0, 0.0, 38.0], [11.0, 9.0, 22.0], 109.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -54.0, [5.0, 4.4, 7.0]),
            (K::Bridge, -34.0, [5.6, 4.6, 3.8]),
            (K::Quarters, -18.0, [5.8, 4.6, 5.4]),
            (K::Engineering, 20.0, [6.4, 5.6, 4.2]),
            (K::Reactor, 40.0, [7.0, 6.8, 8.0]),
            (K::Drive, 70.0, [9.0, 9.0, 10.0]),
        ],
    );
    l.mirrored(K::Tank, [14.0, 4.0, 10.0], [3.2, 3.2, 16.0]);
    l.module(K::Sensors, [0.0, 10.4, -36.0], [1.6, 3.6, 1.6]);
    l.jets(1.3, &[[9.3, 0.0, -62.0], [26.8, 12.0, 20.0]]);
    l.module(K::Radiator, [0.0, 20.0, 40.0], [0.42, 11.0, 15.0]);
    l.module(K::Radiator, [0.0, -20.0, 40.0], [0.42, 11.0, 15.0]);
    l.turret(0.0, 7.0, -56.0, 1.1);
    l.turret(0.0, -7.0, -46.0, 1.1);
    l.turret(0.0, -7.0, -10.0, 1.1);
    l.launchers(
        6.0,
        [0.0, 0.0, -1.0],
        &[
            [14.0, 4.0, -26.8],
            [-14.0, 4.0, -26.8],
            [22.0, 10.0, -10.8],
            [-22.0, 10.0, -10.8],
            [4.0, 0.0, -76.8],
            [-4.0, 0.0, -76.8],
        ],
    );
    l.guns([24.6, 11.7, 8.0], [0.84, -0.54, 0.0]);
    l.guns([21.4, 13.7, 14.0], [-0.84, 0.54, 0.0]);
    l.guns([14.0, -1.0, 4.0], [0.6, -1.0, 0.0]);
    l.guns([8.4, 0.0, -44.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -9.0, 30.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, 9.0, 22.0], [0.0, 1.0, 0.0]);
    l.launch(
        ShipClass::Nike,
        "Cruzador de assalto",
        160.0,
        arms(Missile::Surucucu, Rail::Estoque, Cannon::Vespao),
    )
    .guns(6.1, 130)
    .missiles(9.0, 26)
    .engines(1.1, 1.05)
}

/// Bastion: a diamond keep with a blade of armour along each edge.
pub(super) fn atla() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -62.0], [11.0, 11.0, 26.0], 192.0);
    l.hull([0.0, 0.0, 0.0], [15.0, 4.6, 38.0], 137.0);
    l.hull([0.0, 0.0, 0.0], [4.6, 15.0, 38.0], 137.0);
    l.hull([0.0, 0.0, 0.0], [8.8, 8.8, 38.0], 137.0);
    for (x, y, half) in [
        (0.0, 21.0, [3.0, 6.0, 40.0]),
        (0.0, -21.0, [3.0, 6.0, 40.0]),
        (21.0, 0.0, [6.0, 3.0, 40.0]),
        (-21.0, 0.0, [6.0, 3.0, 40.0]),
    ] {
        l.hull([x, y, -8.0], half, 240.0);
    }
    l.hull([0.0, 0.0, 54.0], [13.0, 13.0, 18.0], 128.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -54.0, [6.0, 6.0, 8.0]),
            (K::Bridge, -26.0, [6.8, 6.0, 4.4]),
            (K::Quarters, -8.0, [7.4, 6.4, 6.0]),
            (K::Engineering, 16.0, [7.4, 6.8, 4.8]),
            (K::Reactor, 52.0, [8.0, 8.0, 9.2]),
            (K::Drive, 83.0, [10.4, 10.4, 12.0]),
        ],
    );
    l.mirrored(K::Tank, [12.0, 12.0, 34.0], [4.0, 4.0, 15.0]);
    l.mirrored(K::Tank, [12.0, -12.0, 34.0], [4.0, 4.0, 15.0]);
    l.module(K::Sensors, [0.0, 30.6, 10.0], [2.2, 4.6, 2.2]);
    l.jets(1.45, &[[12.2, 0.0, -72.0], [14.4, 0.0, 60.0]]);
    l.mirrored(K::Radiator, [25.0, 0.0, 56.0], [11.0, 0.46, 15.0]);
    l.module(K::Radiator, [0.0, -25.0, 56.0], [0.46, 11.0, 15.0]);
    l.turret(0.0, 27.0, -20.0, 1.25);
    l.turret(0.0, -27.0, -20.0, 1.25);
    l.turret(0.0, 11.0, -62.0, 1.25);
    l.launchers(
        6.4,
        [0.0, 0.0, -1.0],
        &[
            [5.0, 0.0, -88.8],
            [-5.0, 0.0, -88.8],
            [0.0, 5.0, -88.8],
            [0.0, -5.0, -88.8],
        ],
    );
    for z in [-34.0, 0.0] {
        l.guns([27.0, 0.0, z], [1.0, 0.0, 0.0]);
        l.guns([9.2, 9.2, z + 10.0], [1.0, 1.0, 0.0]);
        l.guns([9.2, -9.2, z + 10.0], [1.0, -1.0, 0.0]);
    }
    l.pdc([0.0, -11.0, -66.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Atla,
        "Couraçado de assalto",
        190.0,
        arms(Missile::Surucucu, Rail::Rapieira, Cannon::Vespao),
    )
    .guns(9.9, 140)
    .missiles(10.0, 34)
}
