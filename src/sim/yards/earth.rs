//! Coalition classes: a plate across the bow, pressure drums behind it, tanks in a frame.

use super::super::arms::{Cannon, Missile, Rail};
use super::super::fit::Fit;
use super::super::passages::Passages;
use super::super::spec::{Faction, ModuleKind as K, Role, ShipClass, ShipSpec};
use super::{Layout, arms, turn_acceleration, turn_rate};
use Role::{Engineer, Gunner, Pilot, Sensors};

/// Earth corvette: broad bow shield, four tanks clustered around the spine.
pub(super) fn gibraltar() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -28.5], [8.5, 8.5, 2.0], 107.0);
    l.hull([0.0, 0.0, -13.5], [5.5, 5.5, 13.0], 37.0);
    l.hull([0.0, 0.0, 9.0], [8.0, 8.0, 10.0], 25.0);
    l.hull([0.0, 0.0, 23.0], [5.0, 5.0, 4.5], 31.0);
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
        class: ShipClass::Gibraltar,
        faction: Faction::Earth,
        name: ShipClass::Gibraltar.name(),
        role: "Corveta",
        length: 66.0,
        radius: 36.0,
        cruise_g: 4.0,
        max_g: 8.0,
        strafe_g: 0.9,
        turn_acceleration: turn_acceleration(66.0, 0.94),
        turn_rate: turn_rate(66.0, 0.94),
        delta_v: 26_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 2200,
        rail_reload: 5.3,
        rail_slugs: 40,
        torpedoes: 8,
        tube_reload: 5.0,
        decoys: 5,
        arms: arms(Missile::Brisa, Rail::Forte, Cannon::Guarda),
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

/// Earth cruiser: the same shield-and-cluster logic, scaled up with two turreted railguns.
pub(super) fn adriatic() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -68.0], [17.0, 17.0, 3.5], 156.0);
    l.hull([0.0, 0.0, -36.0], [11.0, 11.0, 28.5], 66.0);
    l.hull([0.0, 0.0, 18.0], [16.0, 16.0, 25.5], 45.0);
    l.hull([0.0, 0.0, 52.5], [10.5, 10.5, 9.0], 57.0);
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
        [0.0, 16.1, -34.0],
        [2.6, 2.4, 4.0],
        [0.0, 18.4, -34.0],
        105.0,
    );
    l.railgun(
        [0.0, -16.1, -34.0],
        [2.6, 2.4, 4.0],
        [0.0, -18.4, -34.0],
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
        class: ShipClass::Adriatic,
        faction: Faction::Earth,
        name: ShipClass::Adriatic.name(),
        role: "Cruzador",
        length: 150.0,
        radius: 80.0,
        cruise_g: 2.5,
        max_g: 5.0,
        strafe_g: 0.4,
        turn_acceleration: turn_acceleration(150.0, 0.94),
        turn_rate: turn_rate(150.0, 0.94),
        delta_v: 22_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 3000,
        rail_reload: 11.2,
        rail_slugs: 90,
        torpedoes: 20,
        tube_reload: 9.0,
        decoys: 8,
        arms: arms(Missile::Siroco, Rail::Bastiao, Cannon::Guarda),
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

/// Earth gunboat: two armoured booms around a gun deck, so either half can die alone.
pub(super) fn bosporus() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -4.0], [6.0, 4.6, 24.0], 74.0);
    l.hull([13.5, 0.0, -4.0], [5.4, 6.0, 38.0], 94.0);
    l.hull([-13.5, 0.0, -4.0], [5.4, 6.0, 38.0], 94.0);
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
        class: ShipClass::Bosporus,
        faction: Faction::Earth,
        name: ShipClass::Bosporus.name(),
        role: "Canhoneira pesada",
        length: 94.0,
        radius: 52.0,
        cruise_g: 3.4,
        max_g: 6.5,
        strafe_g: 0.7,
        turn_acceleration: turn_acceleration(94.0, 0.94),
        turn_rate: turn_rate(94.0, 0.94),
        delta_v: 24_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 2400,
        rail_reload: 3.0,
        rail_slugs: 70,
        torpedoes: 10,
        tube_reload: 7.0,
        decoys: 6,
        arms: arms(Missile::Minuano, Rail::Forte, Cannon::Guarda),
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

/// Earth battleship: six tanks around the spine, four drives, four turrets.
pub(super) fn atlantic() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -98.0], [24.0, 24.0, 5.0], 214.0);
    l.hull([0.0, 0.0, -52.0], [15.0, 15.0, 41.0], 99.0);
    l.hull([0.0, 0.0, 26.0], [23.0, 23.0, 36.0], 64.0);
    l.hull([0.0, 0.0, 76.0], [17.0, 17.0, 14.0], 91.0);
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
        l.railgun([0.0, 23.1, z], [2.8, 2.6, 4.4], [0.0, 25.4, z], 105.0);
        l.railgun([0.0, -23.1, z], [2.8, 2.6, 4.4], [0.0, -25.4, z], 105.0);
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
        class: ShipClass::Atlantic,
        faction: Faction::Earth,
        name: ShipClass::Atlantic.name(),
        role: "Encouraçado",
        length: 216.0,
        radius: 116.0,
        cruise_g: 1.8,
        max_g: 3.6,
        strafe_g: 0.3,
        turn_acceleration: turn_acceleration(216.0, 0.94),
        turn_rate: turn_rate(216.0, 0.94),
        delta_v: 20_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 3600,
        rail_reload: 14.4,
        rail_slugs: 180,
        torpedoes: 36,
        tube_reload: 9.0,
        decoys: 12,
        arms: arms(Missile::Harmata, Rail::Cidadela, Cannon::Baluarte),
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

/// Earth patrol craft: the corvette's shield on a hull two thirds the size.
pub(super) fn bering() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -20.0], [6.4, 6.4, 1.6], 90.0);
    l.hull([0.0, 0.0, -8.6], [3.8, 3.8, 10.0], 32.0);
    l.hull([0.0, 0.0, 9.6], [4.8, 4.8, 8.4], 30.0);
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
        class: ShipClass::Bering,
        faction: Faction::Earth,
        name: ShipClass::Bering.name(),
        role: "Nave de patrulha",
        length: 46.0,
        radius: 26.0,
        cruise_g: 5.0,
        max_g: 9.5,
        strafe_g: 1.2,
        turn_acceleration: turn_acceleration(46.0, 0.94),
        turn_rate: turn_rate(46.0, 0.94),
        delta_v: 28_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 1800,
        rail_reload: 4.4,
        rail_slugs: 28,
        torpedoes: 5,
        tube_reload: 5.0,
        decoys: 4,
        arms: arms(Missile::Brisa, Rail::Aldeia, Cannon::Sentinela),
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

/// Earth torpedo frigate: a slim spine between two slabs of launch cells.
pub(super) fn magellan() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -10.0], [5.0, 5.0, 28.0], 56.0);
    l.hull([13.0, 0.0, -8.0], [5.0, 8.0, 17.0], 62.0);
    l.hull([-13.0, 0.0, -8.0], [5.0, 8.0, 17.0], 62.0);
    l.hull([0.0, 0.0, 28.0], [8.0, 8.0, 10.0], 48.0);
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
        class: ShipClass::Magellan,
        faction: Faction::Earth,
        name: ShipClass::Magellan.name(),
        role: "Fragata lança-mísseis",
        length: 92.0,
        radius: 52.0,
        cruise_g: 3.2,
        max_g: 6.2,
        strafe_g: 0.6,
        turn_acceleration: turn_acceleration(92.0, 0.94),
        turn_rate: turn_rate(92.0, 0.94),
        delta_v: 24_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 2200,
        rail_reload: 8.1,
        rail_slugs: 35,
        torpedoes: 32,
        tube_reload: 10.0,
        decoys: 6,
        arms: arms(Missile::Minuano, Rail::Aldeia, Cannon::Guarda),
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

/// Earth escort: a broad collar crowded with defence cannons around a plain hull.
pub(super) fn hormuz() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -30.0], [7.4, 7.4, 28.0], 68.0);
    l.hull([0.0, 0.0, -16.0], [19.0, 19.0, 4.6], 93.0);
    l.hull([0.0, 0.0, 20.0], [11.0, 11.0, 22.0], 50.0);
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
        class: ShipClass::Hormuz,
        faction: Faction::Earth,
        name: ShipClass::Hormuz.name(),
        role: "Fragata de escolta",
        length: 116.0,
        radius: 64.0,
        cruise_g: 3.0,
        max_g: 5.8,
        strafe_g: 0.5,
        turn_acceleration: turn_acceleration(116.0, 0.94),
        turn_rate: turn_rate(116.0, 0.94),
        delta_v: 24_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 3800,
        rail_reload: 7.6,
        rail_slugs: 50,
        torpedoes: 8,
        tube_reload: 10.0,
        decoys: 14,
        arms: arms(Missile::Minuano, Rail::Forte, Cannon::Sentinela),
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

/// Earth artillery ship: three keel guns most of the hull long, and little else.
pub(super) fn indian() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -44.0], [13.0, 6.4, 42.0], 123.0);
    l.hull([0.0, 0.0, 14.0], [15.0, 12.0, 17.0], 75.0);
    l.hull([0.0, 0.0, 50.0], [13.0, 13.0, 19.0], 69.0);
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
        class: ShipClass::Indian,
        faction: Faction::Earth,
        name: ShipClass::Indian.name(),
        role: "Monitor de artilharia",
        length: 178.0,
        radius: 98.0,
        cruise_g: 2.0,
        max_g: 4.0,
        strafe_g: 0.3,
        turn_acceleration: turn_acceleration(178.0, 0.94),
        turn_rate: turn_rate(178.0, 0.94),
        delta_v: 21_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 3000,
        rail_reload: 12.8,
        rail_slugs: 150,
        torpedoes: 12,
        tube_reload: 10.0,
        decoys: 9,
        arms: arms(Missile::Mistral, Rail::Cidadela, Cannon::Guarda),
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

/// Escort launch: a chevron plate with a cannon sponson on each side.
pub(super) fn dover() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -14.0], [6.4, 3.0, 1.2], 95.0);
    l.hull([0.0, 0.0, -4.0], [2.9, 2.6, 8.6], 34.0);
    l.hull([5.4, 0.0, -1.0], [2.2, 1.7, 4.0], 32.0);
    l.hull([-5.4, 0.0, -1.0], [2.2, 1.7, 4.0], 32.0);
    l.hull([0.0, 0.0, 8.6], [3.6, 3.2, 4.4], 32.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -8.0, [1.9, 1.7, 1.5]),
            (K::Quarters, -4.6, [1.9, 1.7, 1.2]),
            (K::Magazine, -1.6, [1.4, 1.2, 1.3]),
            (K::Engineering, 2.0, [1.8, 1.6, 1.2]),
            (K::Reactor, 8.0, [2.1, 2.1, 2.2]),
            (K::Drive, 15.4, [2.7, 2.7, 2.9]),
        ],
    );
    l.mirrored(K::Tank, [4.6, 0.0, 7.4], [1.2, 1.2, 3.4]);
    l.module(K::Sensors, [0.0, 3.8, -7.0], [0.5, 1.1, 0.5]);
    l.jets(0.55, &[[4.0, 1.7, -13.0], [4.0, 1.9, 11.0]]);
    l.module(K::Radiator, [0.0, 6.6, 8.0], [0.2, 3.0, 3.6]);
    l.module(K::Radiator, [0.0, -6.6, 8.0], [0.2, 3.0, 3.6]);
    l.keel([0.0, -1.9, -16.4], 9.0, 0.5);
    l.launchers(
        3.0,
        [0.0, 0.0, -1.0],
        &[[1.9, 1.5, -15.4], [-1.9, 1.5, -15.4]],
    );
    l.guns([7.6, 0.0, -1.0], [1.0, 0.0, 0.0]);
    l.guns([5.4, 1.7, -2.6], [0.2, 1.0, 0.0]);
    l.guns([5.4, -1.7, 0.6], [0.2, -1.0, 0.0]);
    l.launch(
        ShipClass::Dover,
        "Lancha de escolta",
        38.0,
        arms(Missile::Brisa, Rail::Aldeia, Cannon::Sentinela),
    )
    .guns(4.5, 22)
    .missiles(6.0, 4)
    .engines(1.12, 1.15)
}

/// Radar picket: an array on a mast above a collar of four cannons.
pub(super) fn skagerrak() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -23.6], [5.6, 5.6, 1.4], 105.0);
    l.hull([0.0, 0.0, -11.0], [3.6, 3.6, 11.4], 38.0);
    l.hull([0.0, 0.0, 5.0], [6.8, 6.8, 3.0], 50.0);
    l.hull([0.0, 0.0, 14.6], [4.4, 4.4, 6.8], 36.0);
    l.hull([0.0, 7.4, -8.0], [1.0, 4.2, 3.0], 23.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -18.4, [2.0, 1.8, 2.0]),
            (K::Bridge, -13.0, [2.5, 2.4, 1.9]),
            (K::Quarters, -8.4, [2.5, 2.4, 1.7]),
            (K::Engineering, 5.0, [2.8, 2.8, 1.6]),
            (K::Reactor, 14.4, [2.9, 2.9, 3.2]),
            (K::Drive, 25.0, [3.6, 3.6, 3.9]),
        ],
    );
    l.mirrored(K::Tank, [5.2, 0.0, -2.8], [1.7, 1.7, 4.4]);
    l.module(K::Sensors, [0.0, 14.0, -8.0], [2.6, 2.4, 0.9]);
    l.jets(0.7, &[[4.2, 0.0, -20.0], [5.0, 0.0, 18.0]]);
    l.module(K::Radiator, [0.0, 9.6, 14.8], [0.22, 5.0, 5.4]);
    l.module(K::Radiator, [0.0, -9.6, 14.8], [0.22, 5.0, 5.4]);
    l.keel([0.0, -2.2, -26.4], 12.0, 0.6);
    l.launchers(
        3.6,
        [0.0, 0.0, -1.0],
        &[[2.4, 1.8, -25.4], [-2.4, 1.8, -25.4]],
    );
    for (x, y) in [(6.8, 0.0), (-6.8, 0.0), (0.0, 6.8), (0.0, -6.8)] {
        l.pdc([x, y, 5.0], [x, y, 0.0]);
    }
    l.guns([3.6, 0.0, -14.6], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -3.6, -12.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Skagerrak,
        "Piquete de radar",
        58.0,
        arms(Missile::Minuano, Rail::Aldeia, Cannon::Sentinela),
    )
    .guns(4.4, 30)
    .missiles(6.0, 8)
}

/// Long-range scout: a listening dome on a thin neck, between two tanks longer than itself.
pub(super) fn cook() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -31.0], [4.2, 4.2, 4.2], 28.0);
    l.hull([0.0, 0.0, -13.0], [2.4, 2.4, 14.0], 33.0);
    l.hull([0.0, 0.0, 8.0], [4.2, 5.4, 8.0], 33.0);
    l.hull([0.0, 0.0, 22.0], [5.4, 4.6, 6.4], 33.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -12.0, [1.6, 1.6, 2.8]),
            (K::Bridge, 3.6, [2.9, 2.6, 2.0]),
            (K::Quarters, 8.4, [2.9, 2.6, 1.9]),
            (K::Engineering, 13.0, [2.7, 2.6, 1.7]),
            (K::Reactor, 21.8, [3.2, 3.2, 3.4]),
        ],
    );
    l.mirrored(K::Drive, [3.4, 0.0, 32.4], [3.0, 3.0, 4.2]);
    l.mirrored(K::Tank, [9.4, 0.0, 6.0], [3.6, 3.6, 17.0]);
    l.module(K::Sensors, [0.0, 0.0, -36.6], [3.0, 3.0, 1.2]);
    l.jets(0.8, &[[3.0, 0.0, -24.0], [5.9, 3.2, 25.0]]);
    l.module(K::Radiator, [0.0, 11.0, 20.0], [0.25, 6.0, 7.4]);
    l.module(K::Radiator, [0.0, -11.0, 20.0], [0.25, 6.0, 7.4]);
    l.keel([0.0, 5.2, -38.0], 24.0, 0.6);
    l.launchers(
        4.4,
        [0.0, -0.36, -1.0],
        &[[0.0, -4.0, -16.0], [2.8, -3.0, -16.0], [-2.8, -3.0, -16.0]],
    );
    l.guns([4.2, 3.2, 6.0], [1.0, 0.8, 0.0]);
    l.guns([4.2, -3.2, 6.0], [1.0, -0.8, 0.0]);
    l.pdc([0.0, 5.4, 11.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -5.4, 11.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Cook,
        "Batedor de longo curso",
        74.0,
        arms(Missile::Mistral, Rail::Forte, Cannon::Sentinela),
    )
    .guns(7.4, 36)
    .missiles(8.0, 9)
    .engines(1.25, 1.1)
}

/// Missile screen: four gun arms in a cross, so no approach is out of reach.
pub(super) fn malacca() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -39.0], [8.0, 8.0, 2.0], 123.0);
    l.hull([0.0, 0.0, -20.0], [5.2, 5.2, 17.0], 44.0);
    for (x, y) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        l.hull([x * 8.6, y * 8.6, 3.0], [3.4, 3.4, 5.6], 43.0);
    }
    l.hull([0.0, 0.0, 6.0], [5.6, 5.6, 9.0], 44.0);
    l.hull([0.0, 0.0, 27.0], [7.4, 7.4, 9.0], 48.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -29.0, [3.0, 2.8, 4.0]),
            (K::Bridge, -18.0, [3.4, 3.2, 2.4]),
            (K::Quarters, -11.0, [3.4, 3.2, 2.6]),
            (K::Engineering, 8.0, [3.4, 3.4, 2.6]),
            (K::Reactor, 26.0, [4.6, 4.6, 5.0]),
            (K::Drive, 43.0, [5.8, 5.8, 6.0]),
        ],
    );
    l.mirrored(K::Tank, [9.4, 0.0, 20.0], [2.8, 2.8, 8.0]);
    l.module(K::Sensors, [0.0, 7.6, -18.0], [1.1, 2.4, 1.1]);
    l.jets(0.95, &[[5.9, 0.0, -31.0], [8.1, 3.0, 32.0]]);
    l.module(K::Radiator, [0.0, 15.6, 27.0], [0.3, 8.0, 8.4]);
    l.module(K::Radiator, [0.0, -15.6, 27.0], [0.3, 8.0, 8.4]);
    l.raised_turret(0.0, 5.2, -29.0, 0.72, 2.3);
    l.launchers(
        5.0,
        [0.0, 0.0, -1.0],
        &[
            [3.4, -3.4, -41.6],
            [-3.4, -3.4, -41.6],
            [3.4, 3.4, -41.6],
            [-3.4, 3.4, -41.6],
        ],
    );
    for (x, y) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        l.pdc([x * 12.0, y * 8.6, 0.6], [x, 0.0, -0.1]);
        l.pdc([x * 8.6, y * 12.0, 5.4], [0.0, y, 0.1]);
    }
    l.guns([5.2, 0.0, -22.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -5.2, -20.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, 5.6, 10.0], [0.0, 1.0, 0.0]);
    l.launch(
        ShipClass::Malacca,
        "Fragata antimíssil",
        98.0,
        arms(Missile::Zonda, Rail::Forte, Cannon::Sentinela),
    )
    .guns(9.0, 50)
    .missiles(8.0, 16)
}

/// Twin-collar escort: a cannon ring at each end of a long spine.
pub(super) fn sunda() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -53.0], [6.4, 6.4, 5.0], 74.0);
    l.hull([0.0, 0.0, -40.0], [12.0, 12.0, 6.0], 69.0);
    l.hull([0.0, 0.0, -9.0], [5.4, 5.4, 26.0], 54.0);
    l.hull([0.0, 0.0, 24.0], [12.0, 12.0, 6.6], 69.0);
    l.hull([0.0, 0.0, 41.0], [8.4, 8.4, 11.0], 59.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -52.0, [3.6, 3.6, 3.4]),
            (K::Bridge, -40.0, [5.6, 4.4, 3.4]),
            (K::Quarters, -26.0, [3.6, 3.6, 4.0]),
            (K::Engineering, 24.0, [5.4, 5.4, 3.4]),
            (K::Reactor, 40.0, [5.4, 5.4, 6.0]),
            (K::Drive, 60.0, [6.8, 6.8, 6.8]),
        ],
    );
    l.mirrored(K::Tank, [8.6, 4.4, -8.0], [3.0, 3.0, 13.0]);
    l.mirrored(K::Tank, [8.6, -4.4, -8.0], [3.0, 3.0, 13.0]);
    l.module(K::Sensors, [0.0, 8.2, -24.0], [1.4, 2.8, 1.4]);
    l.jets(1.1, &[[7.1, 0.0, -55.0], [9.2, 0.0, 47.0]]);
    l.mirrored(K::Radiator, [19.0, 0.0, 42.0], [9.4, 0.35, 9.4]);
    l.turret(0.0, 6.4, -53.0, 0.75);
    l.turret(0.0, -8.4, 42.0, 0.75);
    l.launchers(
        6.0,
        [0.0, 0.0, -1.0],
        &[
            [3.2, 3.2, -58.6],
            [-3.2, 3.2, -58.6],
            [3.2, -3.2, -58.6],
            [-3.2, -3.2, -58.6],
        ],
    );
    for spot in 0..8 {
        let (y, x) = (f64::from(spot) * std::f64::consts::FRAC_PI_4).sin_cos();
        l.pdc([x * 12.0, y * 12.0, -40.0], [x, y, 0.0]);
        l.pdc([x * 12.0, y * 12.0, 24.0], [x, y, 0.0]);
    }
    l.launch(
        ShipClass::Sunda,
        "Contratorpedeiro de escolta",
        132.0,
        arms(Missile::Zonda, Rail::Forte, Cannon::Sentinela),
    )
    .guns(8.6, 70)
    .missiles(8.0, 20)
    .engines(0.92, 0.92)
}

/// Air-defence cruiser: stepped gun decks above and below, like two facing pyramids.
pub(super) fn tasman() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -62.0], [13.0, 10.0, 3.2], 172.0);
    l.hull([0.0, 0.0, -30.0], [10.0, 7.0, 29.0], 69.0);
    l.hull([0.0, 0.0, 24.0], [13.0, 8.4, 25.0], 69.0);
    l.hull([0.0, 11.0, 18.0], [8.0, 3.4, 17.0], 57.0);
    l.hull([0.0, -11.0, 18.0], [8.0, 3.4, 17.0], 57.0);
    l.hull([0.0, 16.6, 16.0], [4.4, 2.8, 9.0], 49.0);
    l.hull([0.0, -16.6, 16.0], [4.4, 2.8, 9.0], 49.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -46.0, [6.0, 4.0, 6.0]),
            (K::Bridge, -26.0, [6.0, 4.0, 3.6]),
            (K::Quarters, -14.0, [6.4, 4.0, 4.4]),
            (K::Engineering, 14.0, [6.0, 5.0, 3.8]),
            (K::Reactor, 34.0, [6.4, 6.4, 7.0]),
        ],
    );
    l.mirrored(K::Drive, [7.4, 0.0, 61.0], [6.4, 6.4, 9.0]);
    l.mirrored(K::Tank, [16.4, 0.0, 22.0], [3.6, 5.4, 18.0]);
    l.module(K::Sensors, [0.0, 22.8, 14.0], [2.4, 3.6, 1.8]);
    l.jets(1.25, &[[11.0, 0.0, -52.0], [13.8, 5.0, 44.0]]);
    l.mirrored(K::Radiator, [29.0, 0.0, 26.0], [9.0, 0.4, 16.0]);
    l.raised_turret(0.0, 7.0, -40.0, 0.95, 2.4);
    l.raised_turret(0.0, -7.0, -40.0, 0.95, 2.4);
    l.launchers(
        6.4,
        [0.0, 0.0, -1.0],
        &[
            [6.0, 3.0, -65.6],
            [-6.0, 3.0, -65.6],
            [6.0, -3.0, -65.6],
            [-6.0, -3.0, -65.6],
            [0.0, 4.6, -65.6],
            [0.0, -4.6, -65.6],
        ],
    );
    for up in [1.0, -1.0] {
        l.guns([8.0, up * 11.0, 6.0], [1.0, up * 0.5, 0.0]);
        l.guns([8.0, up * 11.0, 30.0], [1.0, up * 0.5, 0.0]);
        l.guns([4.4, up * 17.0, 16.0], [0.7, up, 0.0]);
        l.pdc([0.0, up * 7.0, -14.0], [0.0, up, 0.0]);
    }
    l.guns([10.0, 0.0, -38.0], [1.0, 0.0, 0.0]);
    l.launch(
        ShipClass::Tasman,
        "Cruzador antimíssil",
        150.0,
        arms(Missile::Harmata, Rail::Bastiao, Cannon::Sentinela),
    )
    .guns(11.2, 90)
    .missiles(9.0, 28)
    .engines(1.12, 1.0)
}

/// A gun with a cabin: the barrel is longer than the ship behind it.
pub(super) fn bass() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -2.0], [3.0, 3.0, 8.0], 34.0);
    l.hull([0.0, 0.0, 11.0], [3.8, 3.8, 5.0], 32.0);
    l.hull([0.0, 4.4, -6.0], [1.4, 1.4, 14.6], 69.0);
    l.rooms(
        -0.2,
        &[
            (K::Bridge, -7.6, [2.0, 1.8, 1.5]),
            (K::Quarters, -4.0, [2.0, 1.8, 1.3]),
            (K::Magazine, -0.6, [1.6, 1.3, 1.3]),
            (K::Engineering, 3.0, [1.9, 1.8, 1.2]),
            (K::Reactor, 10.6, [2.3, 2.3, 2.5]),
            (K::Drive, 18.4, [3.0, 3.0, 3.2]),
        ],
    );
    l.mirrored(K::Tank, [4.4, -1.4, 3.4], [1.7, 1.7, 4.6]);
    l.module(K::Sensors, [2.0, 4.6, 4.6], [0.6, 1.4, 0.6]);
    l.jets(0.6, &[[3.5, 0.6, -8.6], [4.3, 0.0, 12.4]]);
    l.module(K::Radiator, [0.0, 8.6, 11.6], [0.2, 4.6, 4.2]);
    l.module(K::Radiator, [0.0, -7.0, 11.6], [0.2, 3.0, 4.2]);
    l.keel([0.0, 4.4, -22.0], 24.0, 0.9);
    l.launchers(3.0, [0.0, 0.0, -1.0], &[[0.0, -2.0, -10.6]]);
    l.guns([3.0, -0.2, -5.0], [1.0, -0.3, 0.0]);
    l.pdc([0.0, -3.0, -4.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, 3.8, 14.0], [0.0, 1.0, 0.5]);
    l.launch(
        ShipClass::Bass,
        "Canhoneira leve",
        44.0,
        arms(Missile::Brisa, Rail::Forte, Cannon::Guarda),
    )
    .guns(2.9, 44)
    .missiles(7.0, 3)
}

/// Two guns stacked in one tall slab, with everybody living between them.
pub(super) fn torres() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -9.0], [3.4, 6.6, 18.0], 44.0);
    l.hull([0.0, 0.0, 16.0], [5.0, 5.0, 7.4], 32.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -19.0, [2.0, 2.0, 2.6]),
            (K::Bridge, -12.0, [2.2, 2.6, 2.0]),
            (K::Quarters, -6.6, [2.2, 2.6, 1.9]),
            (K::Engineering, 4.0, [2.4, 2.6, 1.7]),
            (K::Reactor, 15.6, [3.2, 3.2, 3.6]),
            (K::Drive, 26.8, [3.9, 3.9, 4.2]),
        ],
    );
    l.mirrored(K::Tank, [6.0, 0.0, 1.0], [2.2, 2.2, 7.6]);
    l.module(K::Sensors, [0.0, 8.4, -2.0], [0.8, 1.6, 0.8]);
    l.jets(0.72, &[[4.0, 0.0, -22.0], [5.6, 0.0, 19.0]]);
    l.mirrored(K::Radiator, [11.4, 0.0, 16.0], [5.8, 0.24, 6.0]);
    l.keel([0.0, 4.6, -29.6], 18.0, 0.8);
    l.keel([0.0, -4.6, -29.6], 18.0, 0.8);
    l.launchers(3.8, [0.0, 0.0, -1.0], &[[0.0, 0.0, -27.6]]);
    l.guns([3.4, 3.6, -8.0], [1.0, 0.2, 0.0]);
    l.guns([3.4, -3.6, -8.0], [1.0, -0.2, 0.0]);
    l.pdc([0.0, 5.0, 18.0], [0.0, 1.0, 0.3]);
    l.pdc([0.0, -5.0, 18.0], [0.0, -1.0, 0.3]);
    l.launch(
        ShipClass::Torres,
        "Canhoneira",
        62.0,
        arms(Missile::Brisa, Rail::Forte, Cannon::Guarda),
    )
    .guns(5.6, 64)
    .missiles(8.0, 4)
}

/// Long gun: three field rings hold a barrel that sticks far out of the bow.
pub(super) fn drake() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -24.0], [2.6, 2.6, 25.0], 98.0);
    for z in [-42.0, -29.0, -16.0] {
        l.hull([0.0, 0.0, z], [6.4, 6.4, 1.3], 77.0);
    }
    l.hull([0.0, 0.0, 9.0], [7.4, 6.6, 11.0], 68.0);
    l.hull([0.0, 0.0, 28.0], [8.0, 8.0, 8.6], 66.0);
    l.rooms(
        2.6,
        &[
            (K::Bridge, 1.8, [4.0, 2.4, 2.2]),
            (K::Quarters, 7.4, [4.0, 2.4, 2.6]),
            (K::Engineering, 14.4, [4.0, 2.4, 2.4]),
        ],
    );
    l.rooms(
        0.0,
        &[
            (K::Reactor, 28.0, [4.8, 4.8, 5.2]),
            (K::Drive, 45.0, [6.2, 6.2, 6.6]),
        ],
    );
    l.module(K::Magazine, [0.0, -3.4, 10.0], [3.4, 1.8, 3.4]);
    l.mirrored(K::Tank, [11.0, 0.0, 16.0], [3.4, 3.4, 11.0]);
    l.module(K::Sensors, [0.0, 9.0, 5.0], [1.1, 2.2, 1.1]);
    l.jets(1.0, &[[6.9, 0.0, -29.0], [8.6, 0.0, 33.0]]);
    l.module(K::Radiator, [0.0, 17.0, 28.0], [0.3, 8.8, 9.0]);
    l.module(K::Radiator, [0.0, -17.0, 28.0], [0.3, 8.8, 9.0]);
    l.keel([0.0, 0.0, -51.0], 46.0, 1.4);
    l.launchers(4.8, [0.5, -0.3, -1.0], &[[5.6, -3.6, -2.6]]);
    l.launchers(4.8, [-0.5, -0.3, -1.0], &[[-5.6, -3.6, -2.6]]);
    l.guns([7.4, 2.0, 2.0], [1.0, 0.0, 0.0]);
    l.guns([7.4, 2.0, 15.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -6.6, 3.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, -8.0, 26.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, 8.0, 22.6], [0.0, 1.0, 0.0]);
    l.launch(
        ShipClass::Drake,
        "Destróier de artilharia",
        104.0,
        arms(Missile::Minuano, Rail::Bastiao, Cannon::Guarda),
    )
    .guns(2.7, 70)
    .missiles(9.0, 8)
}

/// Gun cruiser: turrets one above the other on a stepped deck, and a third underneath.
pub(super) fn marmara() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -50.0], [10.0, 9.0, 2.6], 178.0);
    l.hull([0.0, 0.0, -22.0], [7.4, 6.0, 26.0], 75.0);
    l.hull([0.0, 8.6, -14.0], [5.0, 2.8, 12.0], 71.0);
    l.hull([0.0, 0.0, 22.0], [9.4, 7.4, 18.6], 71.0);
    l.hull([0.0, 9.6, 14.0], [4.4, 3.6, 7.0], 65.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -38.0, [4.6, 3.6, 4.8]),
            (K::Bridge, -16.0, [4.8, 3.6, 3.0]),
            (K::Quarters, -6.0, [4.8, 3.6, 3.6]),
            (K::Engineering, 12.0, [5.0, 4.4, 3.2]),
            (K::Reactor, 28.0, [5.6, 5.6, 6.0]),
            (K::Drive, 51.0, [7.4, 7.4, 10.0]),
        ],
    );
    l.mirrored(K::Tank, [12.6, 0.0, 18.0], [3.6, 3.6, 14.0]);
    l.module(K::Sensors, [0.0, 16.0, 14.0], [1.4, 3.0, 1.4]);
    l.jets(1.1, &[[8.2, 0.0, -42.0], [10.2, 3.0, 36.0]]);
    l.mirrored(K::Radiator, [25.4, 0.0, 20.0], [9.6, 0.36, 12.0]);
    l.raised_turret(0.0, 6.0, -36.0, 0.95, 2.4);
    l.raised_turret(0.0, 11.4, -13.0, 0.95, 1.6);
    l.raised_turret(0.0, -6.0, -26.0, 0.95, 2.4);
    l.launchers(
        5.4,
        [0.0, 0.0, -1.0],
        &[[4.4, 0.0, -53.2], [-4.4, 0.0, -53.2]],
    );
    l.guns([7.4, 0.0, -30.0], [1.0, 0.0, 0.0]);
    l.guns([7.4, 0.0, -6.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -7.4, 10.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, -7.4, 32.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, 7.4, 32.0], [0.0, 1.0, 0.2]);
    l.launch(
        ShipClass::Marmara,
        "Cruzador de artilharia",
        126.0,
        arms(Missile::Minuano, Rail::Forte, Cannon::Guarda),
    )
    .guns(4.2, 120)
    .missiles(10.0, 10)
}

/// Siege ship: one enormous gun below the keel, balanced by drums of propellant on top.
pub(super) fn caspian() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, -6.0, -18.0], [4.4, 4.4, 50.0], 129.0);
    l.hull([0.0, 3.6, -24.0], [7.0, 5.0, 20.0], 80.0);
    l.hull([0.0, 0.0, 24.0], [10.4, 11.0, 14.0], 84.0);
    l.hull([0.0, 0.0, 46.0], [9.0, 9.0, 8.6], 80.0);
    l.rooms(
        3.6,
        &[
            (K::Magazine, -37.0, [4.4, 2.8, 4.0]),
            (K::Bridge, -26.0, [4.8, 3.2, 3.2]),
            (K::Quarters, -14.0, [4.8, 3.2, 4.0]),
        ],
    );
    l.rooms(
        0.0,
        &[
            (K::Engineering, 17.0, [5.6, 4.6, 3.4]),
            (K::Reactor, 42.0, [6.0, 6.0, 6.6]),
            (K::Drive, 63.6, [8.0, 8.0, 9.4]),
        ],
    );
    for (x, z) in [(6.4, -20.0), (-6.4, -20.0), (6.4, 2.0), (-6.4, 2.0)] {
        l.module(K::Tank, [x, 13.4, z], [4.4, 4.4, 9.4]);
    }
    l.module(K::Sensors, [0.0, 11.4, -38.0], [1.6, 3.2, 1.6]);
    l.jets(1.2, &[[7.8, 3.6, -38.0], [11.2, 0.0, 30.0]]);
    l.mirrored(K::Radiator, [21.0, 0.0, 40.0], [10.0, 0.4, 13.0]);
    l.keel([0.0, -6.0, -72.0], 88.0, 2.6);
    l.launchers(
        5.6,
        [0.0, 0.0, -1.0],
        &[[4.4, 4.6, -44.6], [-4.4, 4.6, -44.6]],
    );
    l.guns([7.0, 3.6, -30.0], [1.0, 0.1, 0.0]);
    l.guns([7.0, 3.6, -10.0], [1.0, 0.1, 0.0]);
    l.guns([4.4, -6.0, -50.0], [1.0, -0.3, 0.0]);
    l.pdc([0.0, -11.0, 24.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, 11.0, 30.0], [0.0, 1.0, 0.0]);
    l.launch(
        ShipClass::Caspian,
        "Nave de cerco",
        148.0,
        arms(Missile::Minuano, Rail::Cidadela, Cannon::Guarda),
    )
    .guns(4.2, 70)
    .missiles(10.0, 10)
}

/// Battleship of the line: four heavy turrets along a single flat deck.
pub(super) fn austral() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -88.0], [16.0, 9.0, 4.0], 255.0);
    l.hull([0.0, 0.0, -20.0], [13.0, 7.0, 64.0], 118.0);
    l.hull([0.0, 0.0, 62.0], [18.0, 10.0, 20.0], 109.0);
    l.hull([0.0, 13.6, 56.0], [6.0, 4.6, 11.0], 91.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -74.0, [7.0, 4.2, 6.0]),
            (K::Bridge, -34.0, [6.6, 4.4, 3.8]),
            (K::Quarters, -10.0, [7.4, 4.4, 5.4]),
            (K::Engineering, 30.0, [7.0, 4.8, 4.4]),
            (K::Reactor, 60.0, [7.6, 7.4, 8.4]),
        ],
    );
    l.mirrored(K::Drive, [9.6, 0.0, 91.0], [8.0, 8.0, 11.0]);
    l.mirrored(K::Tank, [17.4, 0.0, -6.0], [4.4, 5.0, 22.0]);
    l.mirrored(K::Tank, [22.4, 0.0, 58.0], [4.6, 6.4, 15.0]);
    l.module(K::Sensors, [0.0, 22.4, 54.0], [2.4, 4.4, 2.0]);
    l.jets(1.6, &[[14.4, 0.0, -78.0], [19.4, 7.0, 74.0]]);
    l.module(K::Radiator, [0.0, -24.0, 58.0], [0.45, 14.0, 20.0]);
    l.mirrored(K::Radiator, [12.0, 22.0, 66.0], [0.45, 12.0, 14.0]);
    l.turret(0.0, 7.0, -60.0, 1.35);
    l.turret(0.0, 7.0, -24.0, 1.35);
    l.turret(0.0, 7.0, 12.0, 1.35);
    l.turret(0.0, -7.0, -40.0, 1.35);
    l.launchers(
        6.0,
        [0.0, 0.0, -1.0],
        &[
            [9.0, 0.0, -92.6],
            [-9.0, 0.0, -92.6],
            [4.5, 0.0, -92.6],
            [-4.5, 0.0, -92.6],
        ],
    );
    for z in [-66.0, -40.0] {
        l.guns([13.0, 3.0, z], [1.0, 0.4, 0.0]);
        l.guns([13.0, -3.0, z], [1.0, -0.4, 0.0]);
    }
    l.pdc([0.0, -7.0, -4.0], [0.0, -1.0, 0.0]);
    l.guns([10.0, 10.0, 50.0], [0.6, 1.0, 0.0]);
    l.guns([10.0, -10.0, 50.0], [0.6, -1.0, 0.0]);
    l.launch(
        ShipClass::Austral,
        "Couraçado de artilharia",
        206.0,
        arms(Missile::Zonda, Rail::Cidadela, Cannon::Baluarte),
    )
    .guns(8.3, 170)
    .missiles(10.0, 24)
}

/// Missile boat: a slanted two-cell box on each shoulder.
pub(super) fn palk() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -8.0], [2.7, 2.4, 9.4], 31.0);
    l.hull([0.0, 0.0, 8.0], [3.6, 3.4, 6.4], 31.0);
    l.hull([4.8, 2.2, -1.0], [1.9, 1.7, 4.6], 35.0);
    l.hull([-4.8, 2.2, -1.0], [1.9, 1.7, 4.6], 35.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -13.0, [1.8, 1.6, 1.6]),
            (K::Quarters, -9.2, [1.8, 1.6, 1.4]),
            (K::Engineering, 3.4, [2.0, 1.8, 1.2]),
            (K::Reactor, 8.6, [2.3, 2.3, 2.5]),
            (K::Drive, 16.8, [2.8, 2.8, 3.1]),
        ],
    );
    l.mirrored(K::Magazine, [4.8, 2.2, 1.0], [1.4, 1.2, 1.8]);
    l.module(K::Tank, [0.0, -4.4, 0.0], [2.0, 2.0, 5.4]);
    l.module(K::Sensors, [0.0, 3.8, -9.0], [0.6, 1.4, 0.6]);
    l.jets(0.56, &[[3.2, 0.0, -14.0], [4.1, 0.0, 10.6]]);
    l.mirrored(K::Radiator, [8.6, -0.8, 8.6], [4.4, 0.2, 4.4]);
    l.keel([0.0, -1.7, -18.6], 9.0, 0.5);
    l.launchers(
        3.4,
        [0.0, 0.0, -1.0],
        &[
            [3.9, 2.2, -6.2],
            [5.7, 2.2, -6.2],
            [-3.9, 2.2, -6.2],
            [-5.7, 2.2, -6.2],
        ],
    );
    l.guns([2.7, 0.0, -9.0], [1.0, -0.2, 0.0]);
    l.pdc([0.0, 3.4, 9.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -3.4, 10.4], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Palk,
        "Lancha de mísseis",
        40.0,
        arms(Missile::Brisa, Rail::Aldeia, Cannon::Guarda),
    )
    .guns(5.6, 18)
    .missiles(7.0, 12)
    .engines(1.05, 1.0)
}

/// Revolver: six tubes around the neck of a corvette, fed by a rotating drum.
pub(super) fn corinth() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -21.0], [3.4, 3.4, 7.0], 39.0);
    l.hull([0.0, 0.0, -7.0], [7.4, 7.4, 7.0], 40.0);
    l.hull([0.0, 0.0, 7.4], [4.4, 4.4, 7.4], 32.0);
    l.hull([0.0, 0.0, 18.0], [5.2, 5.2, 4.6], 30.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -23.0, [2.2, 2.2, 1.9]),
            (K::Quarters, -18.6, [2.2, 2.2, 1.7]),
            (K::Magazine, -6.0, [4.6, 4.6, 3.2]),
            (K::Engineering, 4.4, [2.8, 2.8, 1.7]),
            (K::Reactor, 16.4, [3.2, 3.2, 3.6]),
            (K::Drive, 26.0, [4.0, 4.0, 4.2]),
        ],
    );
    l.mirrored(K::Tank, [6.4, 0.0, 7.4], [2.0, 2.0, 5.6]);
    l.module(K::Sensors, [0.0, 5.2, -20.0], [0.8, 1.8, 0.8]);
    l.jets(0.72, &[[4.0, 0.0, -24.0], [5.9, 1.6, 18.6]]);
    l.module(K::Radiator, [0.0, 10.4, 16.4], [0.24, 5.2, 5.6]);
    l.module(K::Radiator, [0.0, -10.4, 16.4], [0.24, 5.2, 5.6]);
    l.keel([0.0, 0.0, -30.0], 5.0, 0.7);
    for spot in 0..6 {
        let (y, x) = (f64::from(spot) * std::f64::consts::FRAC_PI_3).sin_cos();
        l.launchers(4.6, [0.0, 0.0, -1.0], &[[x * 5.6, y * 5.6, -14.6]]);
    }
    l.guns([7.4, 0.0, -7.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, 7.4, -7.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -7.4, -7.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Corinth,
        "Corveta lança-mísseis",
        60.0,
        arms(Missile::Minuano, Rail::Aldeia, Cannon::Guarda),
    )
    .guns(9.6, 24)
    .missiles(9.0, 24)
}

/// Arsenal barge: a flat deck of vertical cells, fired broadside.
pub(super) fn bahama() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -42.0], [7.0, 5.4, 4.0], 92.0);
    l.hull([0.0, 0.0, -10.0], [10.4, 4.6, 28.0], 61.0);
    l.hull([0.0, 6.2, 12.0], [5.0, 2.4, 6.0], 49.0);
    l.hull([0.0, 0.0, 28.0], [8.4, 6.6, 10.0], 57.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -14.0, [7.6, 2.6, 9.0]),
            (K::Quarters, 2.0, [5.0, 2.8, 2.8]),
            (K::Engineering, 19.6, [4.4, 3.6, 2.2]),
            (K::Reactor, 28.4, [4.8, 4.8, 5.2]),
        ],
    );
    l.module(K::Bridge, [0.0, 6.2, 11.0], [3.2, 1.7, 2.6]);
    l.mirrored(K::Drive, [5.0, 0.0, 43.0], [4.4, 4.4, 6.0]);
    l.mirrored(K::Tank, [12.4, 0.0, 22.0], [3.2, 3.2, 11.0]);
    l.module(K::Sensors, [0.0, 11.6, 13.0], [1.2, 3.0, 1.2]);
    l.jets(0.95, &[[7.7, 0.0, -40.0], [9.0, 3.4, 33.0]]);
    l.module(K::Radiator, [0.0, -14.6, 26.0], [0.3, 8.0, 11.0]);
    l.turret(0.0, 5.4, -41.0, 0.7);
    for z in [-26.0, -18.0, -10.0] {
        l.launchers(
            5.4,
            [0.0, 1.0, 0.0],
            &[[6.0, 5.2, z], [-6.0, 5.2, z], [2.0, 5.2, z], [-2.0, 5.2, z]],
        );
    }
    l.guns([10.4, 0.0, -30.0], [1.0, 0.0, 0.0]);
    l.guns([10.4, 0.0, 4.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -4.6, -28.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, -4.6, 2.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, 6.6, 32.0], [0.0, 1.0, 0.2]);
    l.launch(
        ShipClass::Bahama,
        "Barcaça-arsenal",
        100.0,
        arms(Missile::Mistral, Rail::Forte, Cannon::Guarda),
    )
    .guns(6.3, 36)
    .missiles(18.0, 44)
    .engines(0.95, 0.9)
}

/// Four launch nacelles strapped around a crew core, like a bundle of quivers.
pub(super) fn andaman() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -46.0], [6.0, 6.0, 9.0], 72.0);
    l.hull([0.0, 0.0, -8.0], [4.8, 4.8, 30.0], 66.0);
    for (x, y) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        l.hull([x * 9.6, y * 9.6, -8.0], [4.4, 4.4, 21.0], 64.0);
    }
    l.hull([0.0, 0.0, 34.0], [8.6, 8.6, 12.0], 72.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -47.0, [4.0, 3.6, 3.2]),
            (K::Quarters, -36.0, [3.2, 3.2, 3.8]),
            (K::Engineering, 14.0, [3.4, 3.4, 3.4]),
            (K::Reactor, 34.0, [5.6, 5.6, 6.2]),
            (K::Drive, 54.0, [7.0, 7.0, 9.4]),
        ],
    );
    for (x, y) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        l.module(K::Magazine, [x * 9.6, y * 9.6, 3.0], [3.0, 3.0, 7.0]);
        l.launchers(
            8.0,
            [0.0, 0.0, -1.0],
            &[
                [x * 9.6 + 1.9, y * 9.6, -29.6],
                [x * 9.6 - 1.9, y * 9.6, -29.6],
            ],
        );
        l.pdc([x * 14.0, y * 9.6, -14.0], [x, 0.0, 0.0]);
        l.pdc([x * 9.6, y * 14.0, 4.0], [0.0, y, 0.0]);
    }
    l.mirrored(K::Tank, [12.4, 0.0, 34.0], [3.6, 3.6, 11.0]);
    l.module(K::Sensors, [0.0, 8.6, -46.0], [1.3, 2.6, 1.3]);
    l.jets(1.1, &[[6.8, 0.0, -51.0], [9.4, 4.4, 41.0]]);
    l.module(K::Radiator, [0.0, 18.4, 36.0], [0.35, 9.6, 11.0]);
    l.module(K::Radiator, [0.0, -18.4, 36.0], [0.35, 9.6, 11.0]);
    l.turret(0.0, -6.0, -46.0, 0.8);
    l.launch(
        ShipClass::Andaman,
        "Contratorpedeiro de mísseis",
        128.0,
        arms(Missile::Zonda, Rail::Forte, Cannon::Sentinela),
    )
    .guns(7.4, 46)
    .missiles(12.0, 56)
}

/// Missile catamaran: two arsenals fired outwards, with the bridge on the beam between them.
pub(super) fn coral() -> ShipSpec {
    let mut l = Layout::new();
    for x in [18.0, -18.0] {
        l.hull([x, 0.0, -8.0], [6.4, 9.0, 46.0], 98.0);
        l.hull([x, 0.0, 48.0], [6.0, 7.4, 10.0], 89.0);
    }
    l.hull([0.0, 0.0, -16.0], [12.0, 4.0, 9.0], 86.0);
    l.hull([0.0, 0.0, 30.0], [12.0, 5.0, 9.0], 86.0);
    l.module(K::Bridge, [0.0, 0.0, -18.0], [5.6, 2.8, 3.4]);
    l.module(K::Quarters, [0.0, 0.0, -10.6], [6.4, 2.8, 2.8]);
    l.module(K::Engineering, [0.0, 0.0, 26.0], [5.6, 3.2, 3.4]);
    l.mirrored(K::Reactor, [18.0, 0.0, 47.0], [4.4, 4.8, 5.6]);
    l.mirrored(K::Drive, [18.0, 0.0, 65.0], [6.0, 6.0, 8.0]);
    l.mirrored(K::Magazine, [17.0, 0.0, -20.0], [3.4, 6.0, 12.0]);
    l.mirrored(K::Tank, [18.0, 0.0, 18.0], [4.6, 6.4, 12.0]);
    l.module(K::Sensors, [0.0, 7.4, -16.0], [1.8, 3.4, 1.8]);
    l.jets(1.2, &[[25.1, 0.0, -46.0], [24.8, 0.0, 50.0]]);
    l.module(K::Radiator, [0.0, 0.0, 50.0], [10.0, 0.4, 10.0]);
    l.mirrored(K::Radiator, [18.0, 15.6, 30.0], [0.4, 6.4, 14.0]);
    l.turret(0.0, 4.0, -21.0, 0.9);
    l.turret(0.0, -4.0, -21.0, 0.9);
    for x in [1.0, -1.0] {
        for y in [5.4, 0.0, -5.4] {
            for z in [-28.0, -16.0] {
                l.launchers(5.0, [x, 0.0, 0.0], &[[x * 24.8, y, z]]);
            }
        }
        l.pdc([x * 18.0, 9.0, -44.0], [0.0, 1.0, 0.0]);
        l.pdc([x * 18.0, -9.0, -44.0], [0.0, -1.0, 0.0]);
        l.pdc([x * 18.0, 9.0, 4.0], [0.0, 1.0, 0.0]);
        l.pdc([x * 18.0, -9.0, 4.0], [0.0, -1.0, 0.0]);
        l.pdc([x * 24.4, 0.0, 10.0], [x, 0.0, 0.0]);
    }
    l.launch(
        ShipClass::Coral,
        "Catamarã de mísseis",
        146.0,
        arms(Missile::Siroco, Rail::Forte, Cannon::Guarda),
    )
    .guns(3.5, 70)
    .missiles(15.0, 60)
    .engines(1.10, 1.10)
}

/// Missile cruiser with an open bay: the grid of cells in the bow is its whole face.
pub(super) fn sargasso() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -56.0], [16.0, 12.0, 24.0], 147.0);
    l.hull([0.0, 0.0, -8.0], [9.0, 7.0, 25.0], 102.0);
    l.hull([14.0, 0.0, 14.0], [4.0, 8.0, 26.0], 95.0);
    l.hull([-14.0, 0.0, 14.0], [4.0, 8.0, 26.0], 95.0);
    l.hull([0.0, 0.0, 46.0], [12.0, 10.0, 18.0], 109.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -50.0, [11.0, 7.0, 10.0]),
            (K::Bridge, -22.0, [5.8, 4.4, 3.8]),
            (K::Quarters, -10.0, [6.2, 4.4, 4.6]),
            (K::Engineering, 10.0, [6.0, 4.8, 4.0]),
            (K::Reactor, 46.0, [7.0, 7.0, 8.0]),
        ],
    );
    l.mirrored(K::Drive, [8.0, 0.0, 74.0], [7.0, 7.0, 11.0]);
    l.mirrored(K::Tank, [14.0, 0.0, 14.0], [3.2, 6.4, 18.0]);
    l.module(K::Sensors, [0.0, 11.4, -14.0], [2.0, 4.4, 2.0]);
    l.jets(1.4, &[[17.0, 0.0, -66.0], [13.0, 6.0, 54.0]]);
    l.module(K::Radiator, [0.0, 20.0, 46.0], [0.45, 11.0, 16.0]);
    l.module(K::Radiator, [0.0, -20.0, 46.0], [0.45, 11.0, 16.0]);
    l.turret(0.0, 12.0, -52.0, 0.95);
    l.turret(0.0, -12.0, -52.0, 0.95);
    for x in [-10.5, -3.5, 3.5, 10.5] {
        l.launchers(
            9.0,
            [0.0, 0.0, -1.0],
            &[[x, 6.6, -80.6], [x, 0.0, -80.6], [x, -6.6, -80.6]],
        );
    }
    l.guns([16.0, 5.0, -44.0], [1.0, 0.3, 0.0]);
    l.guns([16.0, -5.0, -44.0], [1.0, -0.3, 0.0]);
    l.guns([18.0, 0.0, 2.0], [1.0, 0.0, 0.0]);
    l.guns([18.0, 0.0, 30.0], [1.0, 0.0, 0.0]);
    l.guns([6.0, 10.0, 34.0], [0.2, 1.0, 0.0]);
    l.guns([6.0, -10.0, 34.0], [0.2, -1.0, 0.0]);
    l.launch(
        ShipClass::Sargasso,
        "Cruzador de mísseis",
        172.0,
        arms(Missile::Harmata, Rail::Bastiao, Cannon::Sentinela),
    )
    .guns(5.9, 80)
    .missiles(20.0, 72)
}

/// Arsenal ship: three armoured blocks of cells joined by thin necks, so one can burn
/// without taking the others.
pub(super) fn pacific() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -94.0], [10.0, 10.0, 8.0], 180.0);
    for z in [-62.0, -18.0, 26.0] {
        l.hull([0.0, 0.0, z], [17.0, 12.0, 15.0], 156.0);
    }
    l.hull([0.0, 0.0, -40.0], [6.0, 6.0, 8.0], 96.0);
    l.hull([0.0, 0.0, 4.0], [6.0, 6.0, 8.0], 96.0);
    l.hull([0.0, 0.0, 66.0], [15.0, 13.0, 26.0], 144.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -94.0, [6.4, 5.6, 4.4]),
            (K::Quarters, -40.0, [4.4, 4.4, 5.4]),
            (K::Engineering, 4.0, [4.4, 4.4, 5.0]),
            (K::Reactor, 66.0, [8.4, 8.4, 9.4]),
        ],
    );
    for z in [-62.0, -18.0, 26.0] {
        l.module(K::Magazine, [0.0, 0.0, z], [9.0, 4.4, 9.0]);
        for up in [1.0, -1.0] {
            for x in [-9.6, 9.6] {
                l.launchers(
                    6.0,
                    [0.0, up, 0.0],
                    &[[x, up * 12.6, z - 7.0], [x, up * 12.6, z + 7.0]],
                );
            }
        }
        l.guns([17.0, 0.0, z - 6.0], [1.0, 0.0, 0.0]);
        l.guns([17.0, 0.0, z + 8.0], [1.0, 0.0, 0.0]);
    }
    for (x, y) in [(8.6, 8.0), (-8.6, 8.0), (0.0, -8.0)] {
        l.module(K::Drive, [x, y, 99.0], [7.6, 7.6, 10.0]);
    }
    l.mirrored(K::Tank, [20.4, 0.0, 62.0], [5.4, 7.0, 20.0]);
    l.module(K::Sensors, [0.0, 15.0, -94.0], [2.2, 4.8, 2.2]);
    l.jets(1.6, &[[11.2, 0.0, -98.0], [16.2, 9.0, 82.0]]);
    l.module(K::Radiator, [0.0, 26.0, 62.0], [0.5, 13.0, 20.0]);
    l.mirrored(K::Radiator, [12.0, -24.0, 62.0], [0.5, 11.0, 18.0]);
    l.turret(0.0, 12.0, -62.0, 1.1);
    l.turret(0.0, -12.0, -18.0, 1.1);
    l.turret(0.0, 12.0, 26.0, 1.1);
    l.pdc([0.0, -10.0, -92.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, 13.0, 48.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -13.0, 52.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Pacific,
        "Nave-arsenal",
        218.0,
        arms(Missile::Harmata, Rail::Bastiao, Cannon::Sentinela),
    )
    .guns(4.0, 110)
    .missiles(22.0, 110)
}

/// Heavy corvette: a gun house on each cheek and armour where the older class has frames.
pub(super) fn baltic() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -31.0], [9.0, 7.6, 2.2], 152.0);
    l.hull([0.0, 0.0, -14.0], [5.6, 5.0, 15.0], 54.0);
    l.hull([7.6, 0.0, -10.0], [2.6, 3.2, 8.0], 56.0);
    l.hull([-7.6, 0.0, -10.0], [2.6, 3.2, 8.0], 56.0);
    l.hull([0.0, 0.0, 16.0], [6.6, 6.0, 12.0], 50.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -23.0, [3.4, 2.8, 3.4]),
            (K::Bridge, -13.6, [3.6, 3.2, 2.4]),
            (K::Quarters, -7.6, [3.6, 3.2, 2.2]),
            (K::Engineering, 7.6, [3.4, 3.4, 2.0]),
            (K::Reactor, 18.0, [3.8, 3.8, 4.2]),
            (K::Drive, 32.0, [4.8, 4.8, 5.0]),
        ],
    );
    l.mirrored(K::Tank, [8.6, 0.0, 14.0], [2.6, 2.6, 9.0]);
    l.module(K::Sensors, [0.0, 7.2, -16.0], [1.0, 2.2, 1.0]);
    l.jets(0.8, &[[6.2, 2.6, -24.6], [7.4, 3.0, 23.0]]);
    l.module(K::Radiator, [0.0, 12.0, 17.0], [0.26, 6.0, 7.6]);
    l.module(K::Radiator, [0.0, -12.0, 17.0], [0.26, 6.0, 7.6]);
    l.keel([0.0, 3.0, -34.6], 17.0, 0.9);
    l.launchers(
        4.2,
        [0.0, 0.0, -1.0],
        &[[3.6, -3.4, -33.8], [-3.6, -3.4, -33.8]],
    );
    l.guns([10.2, 0.0, -13.0], [1.0, 0.0, 0.0]);
    l.guns([7.6, 3.2, -7.0], [0.4, 1.0, 0.0]);
    l.guns([7.6, -3.2, -7.0], [0.4, -1.0, 0.0]);
    l.pdc([0.0, -6.0, 9.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Baltic,
        "Corveta pesada",
        74.0,
        arms(Missile::Minuano, Rail::Forte, Cannon::Guarda),
    )
    .guns(4.1, 48)
    .missiles(6.0, 12)
}

/// Frigate: a tall bridge tower over the stern and one turret with a clear view forward.
pub(super) fn aegean() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -36.0], [7.6, 7.0, 2.2], 150.0);
    l.hull([0.0, 0.0, -14.0], [5.6, 4.8, 20.0], 58.0);
    l.hull([0.0, 0.0, 17.0], [8.0, 6.4, 11.0], 56.0);
    l.hull([0.0, 10.4, 11.0], [3.0, 4.2, 4.6], 52.0);
    l.hull([0.0, 0.0, 32.0], [6.0, 6.0, 4.6], 54.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -26.0, [3.4, 2.8, 4.0]),
            (K::Quarters, -10.0, [3.8, 3.2, 3.0]),
            (K::Engineering, 10.0, [4.0, 3.8, 2.4]),
            (K::Reactor, 20.6, [4.6, 4.6, 5.0]),
            (K::Drive, 40.0, [5.6, 5.6, 5.6]),
        ],
    );
    l.module(K::Bridge, [0.0, 11.2, 10.6], [2.1, 2.2, 2.6]);
    l.mirrored(K::Tank, [10.6, 0.0, 15.0], [2.8, 2.8, 10.0]);
    l.module(K::Sensors, [0.0, 17.2, 11.6], [1.2, 2.6, 1.2]);
    l.jets(0.9, &[[6.4, 0.0, -30.0], [8.7, 2.4, 24.0]]);
    l.module(K::Radiator, [0.0, -14.0, 20.0], [0.3, 7.6, 9.6]);
    l.mirrored(K::Radiator, [15.0, 4.6, 27.0], [6.6, 0.28, 6.0]);
    l.raised_turret(0.0, 4.8, -18.0, 0.85, 1.8);
    l.launchers(
        4.8,
        [0.0, 0.0, -1.0],
        &[[4.0, 0.0, -38.8], [-4.0, 0.0, -38.8], [0.0, -4.0, -38.8]],
    );
    l.guns([5.6, 0.0, -22.0], [1.0, 0.0, 0.0]);
    l.guns([5.6, 0.0, -4.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -4.8, -20.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, 6.4, 24.0], [0.0, 1.0, 0.2]);
    l.launch(
        ShipClass::Aegean,
        "Fragata",
        92.0,
        arms(Missile::Minuano, Rail::Forte, Cannon::Guarda),
    )
    .guns(5.4, 60)
    .missiles(7.0, 14)
}

/// Destroyer: long, narrow, two engines and a turret above and below the same deck.
pub(super) fn ionian() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -46.0], [9.0, 7.0, 2.4], 169.0);
    l.hull([0.0, 0.0, -20.0], [6.4, 5.4, 24.0], 66.0);
    l.hull([0.0, 0.0, 20.0], [8.6, 6.0, 16.0], 62.0);
    l.hull([6.8, 0.0, 40.0], [4.6, 4.8, 7.0], 60.0);
    l.hull([-6.8, 0.0, 40.0], [4.6, 4.8, 7.0], 60.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -35.0, [4.2, 3.2, 4.6]),
            (K::Bridge, -22.0, [4.2, 3.4, 2.8]),
            (K::Quarters, -12.0, [4.2, 3.4, 3.4]),
            (K::Engineering, 9.0, [4.6, 3.8, 2.8]),
            (K::Reactor, 23.0, [5.0, 4.8, 5.6]),
        ],
    );
    l.mirrored(K::Drive, [6.8, 0.0, 50.4], [4.4, 4.4, 5.4]);
    l.mirrored(K::Tank, [11.6, 0.0, 14.0], [3.0, 3.0, 13.0]);
    l.module(K::Sensors, [0.0, 7.8, -8.0], [1.2, 2.6, 1.2]);
    l.jets(1.0, &[[7.2, 0.0, -40.0], [12.2, 0.0, 42.0]]);
    l.module(K::Radiator, [0.0, 14.4, 24.0], [0.3, 8.0, 11.0]);
    l.module(K::Radiator, [0.0, -14.4, 24.0], [0.3, 8.0, 11.0]);
    l.raised_turret(0.0, 5.4, -28.0, 0.9, 1.2);
    l.raised_turret(0.0, -5.4, -28.0, 0.9, 1.2);
    l.launchers(
        5.4,
        [0.0, 0.0, -1.0],
        &[
            [4.6, 2.0, -49.0],
            [-4.6, 2.0, -49.0],
            [4.6, -2.0, -49.0],
            [-4.6, -2.0, -49.0],
        ],
    );
    l.guns([6.4, 0.0, -30.0], [1.0, 0.0, 0.0]);
    l.guns([6.4, 0.0, -8.0], [1.0, 0.0, 0.0]);
    l.guns([5.0, 6.0, 12.0], [0.3, 1.0, 0.0]);
    l.guns([5.0, -6.0, 12.0], [0.3, -1.0, 0.0]);
    l.launch(
        ShipClass::Ionian,
        "Contratorpedeiro",
        112.0,
        arms(Missile::Zonda, Rail::Forte, Cannon::Guarda),
    )
    .guns(6.1, 80)
    .missiles(8.0, 18)
    .engines(1.12, 1.05)
}

/// Heavy cruiser: a belt of armour stands off both flanks for most of the hull.
pub(super) fn caribbean() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -68.0], [15.0, 12.0, 3.2], 240.0);
    l.hull([0.0, 0.0, -28.0], [9.6, 8.0, 37.0], 92.0);
    l.hull([14.6, 0.0, -14.0], [1.8, 8.4, 34.0], 160.0);
    l.hull([-14.6, 0.0, -14.0], [1.8, 8.4, 34.0], 160.0);
    l.hull([0.0, 0.0, 34.0], [13.0, 10.0, 26.0], 88.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -52.0, [6.0, 4.4, 6.4]),
            (K::Bridge, -30.0, [5.8, 4.6, 3.6]),
            (K::Quarters, -16.0, [6.2, 4.6, 5.0]),
            (K::Engineering, 16.0, [6.4, 5.4, 4.0]),
            (K::Reactor, 38.0, [7.0, 7.0, 7.6]),
        ],
    );
    l.mirrored(K::Drive, [7.0, 0.0, 68.4], [6.4, 6.4, 9.0]);
    l.mirrored(K::Tank, [16.4, 0.0, 38.0], [3.6, 6.0, 18.0]);
    l.module(K::Sensors, [0.0, 11.8, -18.0], [1.7, 3.8, 1.7]);
    l.jets(1.3, &[[10.8, 5.0, -58.0], [13.9, 6.6, 54.0]]);
    l.module(K::Radiator, [0.0, 20.0, 38.0], [0.42, 11.0, 17.0]);
    l.module(K::Radiator, [0.0, -20.0, 38.0], [0.42, 11.0, 17.0]);
    l.raised_turret(0.0, 8.0, -46.0, 1.1, 3.0);
    l.raised_turret(0.0, 8.0, 0.0, 1.1, 6.6);
    l.raised_turret(0.0, -8.0, -34.0, 1.1, 3.0);
    l.launchers(
        6.4,
        [0.0, 0.0, -1.0],
        &[
            [7.6, 4.0, -71.8],
            [-7.6, 4.0, -71.8],
            [7.6, -4.0, -71.8],
            [-7.6, -4.0, -71.8],
        ],
    );
    for z in [-36.0, -12.0, 12.0] {
        l.guns([16.4, 0.0, z], [1.0, 0.0, 0.0]);
    }
    l.guns([6.0, 10.0, 18.0], [0.2, 1.0, 0.0]);
    l.guns([6.0, -10.0, 18.0], [0.2, -1.0, 0.0]);
    l.pdc([0.0, -8.0, -10.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Caribbean,
        "Cruzador pesado",
        158.0,
        arms(Missile::Siroco, Rail::Bastiao, Cannon::Guarda),
    )
    .guns(7.4, 120)
    .missiles(9.0, 24)
}

/// Battlecruiser with an icebreaker's stem: the plates part whatever comes from ahead.
pub(super) fn arctic() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -78.0], [7.0, 12.0, 14.0], 359.0);
    l.hull([0.0, 0.0, -30.0], [12.0, 10.0, 34.0], 146.0);
    l.hull([0.0, 0.0, 34.0], [17.0, 11.0, 30.0], 123.0);
    l.hull([0.0, 14.6, 30.0], [6.0, 4.4, 13.0], 112.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -54.0, [7.0, 5.4, 6.8]),
            (K::Bridge, -32.0, [6.6, 5.4, 4.0]),
            (K::Quarters, -14.0, [7.2, 5.4, 5.4]),
            (K::Engineering, 14.0, [7.0, 6.0, 4.4]),
            (K::Reactor, 40.0, [7.8, 7.8, 8.6]),
        ],
    );
    for x in [-11.0, 0.0, 11.0] {
        l.module(K::Drive, [x, 0.0, 78.0], [5.4, 7.0, 14.0]);
    }
    l.mirrored(K::Tank, [21.0, 0.0, 34.0], [4.6, 7.4, 20.0]);
    l.module(K::Sensors, [0.0, 23.4, 26.0], [2.2, 4.4, 2.2]);
    l.jets(1.45, &[[13.0, 0.0, -56.0], [18.2, 7.4, 54.0]]);
    l.mirrored(K::Radiator, [36.6, 0.0, 34.0], [11.0, 0.45, 19.0]);
    l.module(K::Radiator, [0.0, -22.0, 40.0], [0.45, 11.0, 18.0]);
    l.raised_turret(0.0, 10.0, -48.0, 1.25, 1.0);
    l.raised_turret(0.0, 10.0, -14.0, 1.25, 4.6);
    l.raised_turret(0.0, -10.0, -34.0, 1.25, 1.0);
    l.launchers(
        6.4,
        [0.0, 0.0, -1.0],
        &[
            [9.6, 5.0, -64.8],
            [-9.6, 5.0, -64.8],
            [9.6, -5.0, -64.8],
            [-9.6, -5.0, -64.8],
        ],
    );
    for z in [-46.0, -20.0] {
        l.guns([12.0, 5.0, z], [1.0, 0.3, 0.0]);
        l.guns([12.0, -5.0, z], [1.0, -0.3, 0.0]);
    }
    l.guns([10.0, 11.0, 12.0], [0.2, 1.0, 0.0]);
    l.guns([10.0, -11.0, 12.0], [0.2, -1.0, 0.0]);
    l.pdc([0.0, -10.0, -6.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Arctic,
        "Cruzador de batalha",
        186.0,
        arms(Missile::Zonda, Rail::Bastiao, Cannon::Guarda),
    )
    .guns(5.7, 150)
    .missiles(9.0, 30)
    .engines(1.15, 1.0)
}

/// Ram-bowed gunboat: a wedge of plate with just enough ship behind it.
pub(super) fn kiel() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -13.0], [6.6, 5.0, 4.4], 172.0);
    l.hull([0.0, 0.0, 0.0], [3.6, 3.2, 9.0], 45.0);
    l.hull([0.0, 0.0, 12.4], [4.4, 4.0, 4.0], 42.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -9.4, [2.4, 1.8, 1.7]),
            (K::Bridge, -5.0, [2.3, 1.9, 1.6]),
            (K::Quarters, -1.0, [2.3, 1.9, 1.5]),
            (K::Engineering, 3.6, [2.2, 1.9, 1.4]),
            (K::Reactor, 11.6, [2.6, 2.6, 2.9]),
            (K::Drive, 18.6, [3.3, 3.3, 3.2]),
        ],
    );
    l.mirrored(K::Tank, [5.2, 0.0, 3.4], [1.5, 1.8, 5.0]);
    l.module(K::Sensors, [0.0, 4.6, 1.0], [0.6, 1.4, 0.6]);
    l.jets(0.6, &[[4.4, 0.0, -7.0], [5.0, 0.0, 14.0]]);
    l.module(K::Radiator, [0.0, 7.4, 12.0], [0.2, 3.4, 4.0]);
    l.module(K::Radiator, [0.0, -7.4, 12.0], [0.2, 3.4, 4.0]);
    l.keel([0.0, 2.2, -18.4], 9.0, 0.7);
    l.launchers(
        3.2,
        [0.0, 0.0, -1.0],
        &[[2.6, -2.2, -18.0], [-2.6, -2.2, -18.0]],
    );
    l.guns([6.6, 0.0, -12.4], [1.0, 0.0, -0.4]);
    l.guns([3.6, 0.0, -1.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, 5.0, -11.8], [0.0, 1.0, -0.4]);
    l.pdc([0.0, -5.0, -11.8], [0.0, -1.0, -0.4]);
    l.launch(
        ShipClass::Kiel,
        "Canhoneira de assalto",
        42.0,
        arms(Missile::Brisa, Rail::Forte, Cannon::Guarda),
    )
    .guns(7.2, 26)
    .missiles(6.0, 5)
    .engines(1.05, 1.0)
}

/// Assault corvette walking behind two slabs of armour, one on each side.
pub(super) fn dardanelles() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([7.6, 0.0, -10.0], [1.6, 6.6, 19.0], 158.0);
    l.hull([-7.6, 0.0, -10.0], [1.6, 6.6, 19.0], 158.0);
    l.hull([0.0, 0.0, -26.0], [5.6, 5.0, 1.6], 158.0);
    l.hull([0.0, 0.0, -6.0], [4.0, 4.0, 18.0], 56.0);
    l.hull([0.0, 0.0, 18.0], [6.2, 5.8, 7.0], 52.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -18.0, [2.6, 2.4, 2.8]),
            (K::Bridge, -11.0, [2.7, 2.4, 2.0]),
            (K::Quarters, -5.6, [2.7, 2.4, 1.9]),
            (K::Engineering, 6.6, [2.7, 2.4, 1.8]),
            (K::Reactor, 17.6, [3.5, 3.5, 3.8]),
            (K::Drive, 28.6, [4.3, 4.3, 4.6]),
        ],
    );
    l.module(K::Tank, [0.0, 6.4, 3.0], [2.4, 2.4, 7.0]);
    l.module(K::Tank, [0.0, -6.4, 3.0], [2.4, 2.4, 7.0]);
    l.module(K::Sensors, [0.0, 6.0, -13.0], [0.9, 1.9, 0.9]);
    l.jets(0.74, &[[9.8, 0.0, -25.0], [6.9, 0.0, 21.0]]);
    l.mirrored(K::Radiator, [13.0, 0.0, 18.0], [5.4, 0.25, 6.4]);
    l.keel([0.0, -2.4, -29.4], 14.0, 0.9);
    l.launchers(
        3.8,
        [0.0, 0.0, -1.0],
        &[[2.6, 2.0, -28.2], [-2.6, 2.0, -28.2]],
    );
    l.guns([9.2, 3.0, -16.0], [1.0, 0.2, 0.0]);
    l.guns([9.2, -3.0, -16.0], [1.0, -0.2, 0.0]);
    l.guns([9.2, 0.0, 2.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, 5.8, 20.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -5.8, 20.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Dardanelles,
        "Corveta de assalto",
        66.0,
        arms(Missile::Minuano, Rail::Forte, Cannon::Guarda),
    )
    .guns(6.7, 36)
    .missiles(6.0, 8)
}

/// Breacher: three shields one behind the other, each meant to be used up.
pub(super) fn suez() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -38.0], [8.0, 8.0, 1.4], 139.0);
    l.hull([0.0, 0.0, -32.0], [10.6, 10.6, 1.4], 139.0);
    l.hull([0.0, 0.0, -26.0], [13.0, 13.0, 1.6], 139.0);
    l.hull([0.0, 0.0, -10.0], [6.4, 6.4, 14.4], 66.0);
    l.hull([0.0, 0.0, 17.0], [8.4, 8.4, 12.0], 62.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -17.0, [3.8, 3.4, 3.8]),
            (K::Bridge, -8.4, [4.2, 3.6, 2.6]),
            (K::Quarters, -2.0, [4.2, 3.6, 2.6]),
            (K::Engineering, 9.0, [4.2, 4.2, 2.6]),
            (K::Reactor, 20.0, [4.8, 4.8, 5.2]),
            (K::Drive, 34.8, [6.0, 6.0, 6.2]),
        ],
    );
    l.mirrored(K::Tank, [10.8, 0.0, 14.0], [3.0, 4.4, 9.0]);
    l.module(K::Sensors, [0.0, 9.0, -7.0], [1.1, 2.6, 1.1]);
    l.jets(0.9, &[[13.8, 0.0, -25.8], [9.3, 4.0, 23.0]]);
    l.module(K::Radiator, [0.0, 15.0, 19.0], [0.3, 6.8, 9.0]);
    l.module(K::Radiator, [0.0, -15.0, 19.0], [0.3, 6.8, 9.0]);
    l.turret(0.0, 13.0, -25.0, 0.8);
    l.turret(0.0, -13.0, -25.0, 0.8);
    l.launchers(
        4.4,
        [0.0, 0.0, -1.0],
        &[[4.0, 0.0, -40.2], [-4.0, 0.0, -40.2]],
    );
    l.guns([13.0, 5.0, -25.0], [1.0, 0.4, 0.0]);
    l.guns([13.0, -5.0, -25.0], [1.0, -0.4, 0.0]);
    l.guns([6.4, 0.0, -10.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, 8.4, 8.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -8.4, 8.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Suez,
        "Fragata de choque",
        84.0,
        arms(Missile::Minuano, Rail::Forte, Cannon::Baluarte),
    )
    .guns(10.2, 56)
    .missiles(8.0, 10)
    .engines(0.88, 0.88)
}

/// Lock gate: an armoured frame with the engine in the middle and guns at the corners.
pub(super) fn panama() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 14.0, -14.0], [17.0, 3.4, 22.0], 107.0);
    l.hull([0.0, -14.0, -14.0], [17.0, 3.4, 22.0], 107.0);
    l.hull([14.0, 0.0, -14.0], [3.4, 11.0, 22.0], 107.0);
    l.hull([-14.0, 0.0, -14.0], [3.4, 11.0, 22.0], 107.0);
    // Lock gates across the bow: the thickest plate of the class.
    l.hull([0.0, 0.0, -30.0], [10.6, 10.6, 3.0], 190.0);
    l.hull([0.0, 0.0, 14.0], [8.0, 8.0, 24.0], 66.0);
    l.module(K::Bridge, [0.0, 14.0, -20.0], [4.4, 2.2, 3.0]);
    l.module(K::Quarters, [0.0, 14.0, -8.0], [5.0, 2.2, 3.4]);
    l.module(K::Magazine, [0.0, -14.0, -18.0], [6.0, 2.0, 5.0]);
    l.rooms(
        0.0,
        &[
            (K::Engineering, 2.0, [4.4, 4.4, 3.0]),
            (K::Reactor, 22.0, [5.2, 5.2, 5.6]),
            (K::Drive, 45.0, [6.8, 6.8, 7.4]),
        ],
    );
    l.mirrored(K::Tank, [14.0, 0.0, -10.0], [2.4, 8.0, 12.0]);
    l.module(K::Sensors, [9.0, 20.6, -6.0], [1.2, 3.0, 1.2]);
    l.jets(1.0, &[[18.4, 0.0, -30.0], [9.0, 0.0, 32.0]]);
    l.mirrored(K::Radiator, [17.0, 0.0, 26.0], [8.0, 0.34, 9.4]);
    l.turret(0.0, 17.4, -26.0, 0.95);
    l.turret(0.0, -17.4, -26.0, 0.95);
    l.launchers(
        5.4,
        [0.0, 0.0, -1.0],
        &[
            [9.0, -14.0, -36.8],
            [-9.0, -14.0, -36.8],
            [9.0, 14.0, -36.8],
            [-9.0, 14.0, -36.8],
        ],
    );
    for (x, y) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        l.pdc([x * 17.4, y * 8.0, -28.0], [x, y * 0.2, 0.0]);
        l.pdc([x * 12.0, y * 17.4, 2.0], [x * 0.2, y, 0.0]);
    }
    l.pdc([0.0, 8.0, 26.0], [0.0, 1.0, 0.2]);
    l.pdc([0.0, -8.0, 26.0], [0.0, -1.0, 0.2]);
    l.launch(
        ShipClass::Panama,
        "Monitor de assalto",
        104.0,
        arms(Missile::Siroco, Rail::Bastiao, Cannon::Baluarte),
    )
    .guns(12.8, 60)
    .missiles(9.0, 14)
    .engines(0.84, 0.84)
}

/// Tortoise: low, wide and sloped on every side, with the guns under the rim.
pub(super) fn bengal() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -12.0], [22.0, 6.4, 34.0], 148.0);
    l.hull([0.0, 7.6, -8.0], [13.0, 3.4, 22.0], 139.0);
    l.hull([0.0, -7.6, -8.0], [13.0, 3.4, 22.0], 139.0);
    l.hull([0.0, 0.0, 34.0], [14.0, 8.0, 13.0], 90.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -32.0, [7.0, 3.6, 6.0]),
            (K::Bridge, -16.0, [5.6, 3.8, 3.2]),
            (K::Quarters, -4.0, [6.0, 3.8, 4.2]),
            (K::Engineering, 12.0, [5.6, 4.2, 3.4]),
            (K::Reactor, 32.0, [6.0, 6.0, 6.6]),
        ],
    );
    l.mirrored(K::Drive, [7.4, 0.0, 55.0], [6.2, 6.2, 8.0]);
    l.mirrored(K::Tank, [14.0, 0.0, -4.0], [4.4, 3.8, 16.0]);
    l.module(K::Sensors, [0.0, 14.4, 6.0], [1.5, 3.4, 1.5]);
    l.jets(1.1, &[[21.4, 0.0, -34.0], [15.0, 0.0, 38.0]]);
    l.module(K::Radiator, [0.0, 16.4, 36.0], [0.38, 8.4, 11.0]);
    l.module(K::Radiator, [0.0, -16.4, 36.0], [0.38, 8.4, 11.0]);
    l.turret(0.0, 11.0, -20.0, 1.05);
    l.turret(0.0, -11.0, -20.0, 1.05);
    l.launchers(
        5.6,
        [0.0, 0.0, -1.0],
        &[
            [10.0, 0.0, -46.8],
            [-10.0, 0.0, -46.8],
            [5.0, 0.0, -46.8],
            [-5.0, 0.0, -46.8],
        ],
    );
    for z in [-28.0, -8.0, 12.0] {
        l.guns([22.0, 0.0, z], [1.0, 0.0, 0.0]);
    }
    l.guns([11.0, 11.0, 4.0], [0.3, 1.0, 0.0]);
    l.guns([11.0, -11.0, 4.0], [0.3, -1.0, 0.0]);
    l.launch(
        ShipClass::Bengal,
        "Cruzador blindado",
        126.0,
        arms(Missile::Siroco, Rail::Bastiao, Cannon::Baluarte),
    )
    .guns(12.5, 80)
    .missiles(10.0, 16)
    .engines(0.84, 0.84)
}

/// Shock cruiser: a double shield and shoulders as thick as other ships' bows.
pub(super) fn weddell() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -66.0], [17.0, 11.6, 2.6], 246.0);
    l.hull([0.0, 0.0, -57.0], [19.0, 13.0, 2.6], 213.0);
    l.hull([14.0, 0.0, -36.0], [5.4, 10.0, 14.0], 164.0);
    l.hull([-14.0, 0.0, -36.0], [5.4, 10.0, 14.0], 164.0);
    l.hull([0.0, 0.0, -16.0], [9.0, 9.0, 38.0], 82.0);
    l.hull([0.0, 0.0, 38.0], [13.0, 12.0, 17.0], 85.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -40.0, [6.0, 5.0, 6.4]),
            (K::Bridge, -20.0, [5.6, 5.0, 3.6]),
            (K::Quarters, -8.0, [6.0, 5.0, 4.6]),
            (K::Engineering, 12.0, [6.0, 5.4, 3.8]),
            (K::Reactor, 36.0, [6.8, 6.8, 7.4]),
            (K::Drive, 65.0, [10.0, 10.0, 10.0]),
        ],
    );
    l.mirrored(K::Tank, [13.4, 0.0, 6.0], [3.8, 5.8, 17.0]);
    l.module(K::Sensors, [0.0, 13.0, -6.0], [1.7, 4.0, 1.7]);
    l.jets(1.25, &[[20.0, 7.0, -57.0], [14.0, 5.0, 44.0]]);
    l.module(K::Radiator, [0.0, 21.4, 36.0], [0.42, 10.0, 14.0]);
    l.module(K::Radiator, [0.0, -21.4, 36.0], [0.42, 10.0, 14.0]);
    l.raised_turret(14.0, 10.0, -36.0, 1.05, 2.0);
    l.raised_turret(-14.0, 10.0, -36.0, 1.05, 2.0);
    l.raised_turret(0.0, -9.0, -22.0, 1.05, 3.0);
    l.launchers(
        5.6,
        [0.0, 0.0, -1.0],
        &[
            [8.0, 6.0, -69.4],
            [-8.0, 6.0, -69.4],
            [8.0, -6.0, -69.4],
            [-8.0, -6.0, -69.4],
        ],
    );
    l.guns([19.4, 4.0, -36.0], [1.0, 0.2, 0.0]);
    l.guns([19.4, -4.0, -36.0], [1.0, -0.2, 0.0]);
    l.guns([14.0, -10.0, -36.0], [0.0, -1.0, 0.0]);
    l.guns([13.0, 0.0, 30.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, 9.0, 2.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -9.0, 8.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Weddell,
        "Cruzador de choque",
        150.0,
        arms(Missile::Siroco, Rail::Bastiao, Cannon::Baluarte),
    )
    .guns(12.8, 100)
    .missiles(10.0, 22)
}

/// Flying fortress: six skirts of armour stand clear of a hexagonal keep.
pub(super) fn ross() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -58.0], [12.0, 12.0, 18.0], 216.0);
    l.hull([0.0, 0.0, -6.0], [14.0, 14.0, 34.0], 118.0);
    for spot in 0..6 {
        let angle = (f64::from(spot) + 0.5) * std::f64::consts::FRAC_PI_3;
        let (y, x) = angle.sin_cos();
        // Boxes cannot turn, so slanted skirts are caught by their bounding box.
        let half = if x.abs() < 0.1 {
            [10.0, 1.8, 26.0]
        } else {
            [4.4, 8.0, 26.0]
        };
        l.hull([x * 21.0, y * 21.0, -10.0], half, 200.0);
    }
    l.hull([0.0, 0.0, 46.0], [15.0, 15.0, 18.0], 118.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -52.0, [7.0, 6.0, 7.0]),
            (K::Bridge, -26.0, [6.8, 6.0, 4.0]),
            (K::Quarters, -10.0, [7.4, 6.0, 5.6]),
            (K::Engineering, 12.0, [7.0, 6.6, 4.4]),
            (K::Reactor, 44.0, [8.0, 8.0, 8.8]),
            (K::Drive, 76.0, [11.0, 11.0, 12.0]),
        ],
    );
    l.mirrored(K::Tank, [18.0, 0.0, 44.0], [4.0, 7.0, 15.0]);
    l.module(K::Sensors, [0.0, 29.0, 4.0], [2.2, 5.0, 2.2]);
    l.jets(1.4, &[[13.2, 0.0, -66.0], [16.2, 8.0, 54.0]]);
    l.module(K::Radiator, [0.0, 26.0, 46.0], [0.48, 11.6, 16.0]);
    l.module(K::Radiator, [0.0, -26.0, 46.0], [0.48, 11.6, 16.0]);
    l.turret(0.0, 12.0, -56.0, 1.2);
    l.turret(0.0, -12.0, -56.0, 1.2);
    l.turret(0.0, 22.8, -12.0, 1.2);
    l.launchers(
        6.4,
        [0.0, 0.0, -1.0],
        &[
            [6.0, 0.0, -76.8],
            [-6.0, 0.0, -76.8],
            [0.0, 6.0, -76.8],
            [0.0, -6.0, -76.8],
        ],
    );
    for z in [-28.0, 8.0] {
        l.guns([22.4, 11.0, z], [1.0, 0.55, 0.0]);
        l.guns([22.4, -11.0, z], [1.0, -0.55, 0.0]);
    }
    l.pdc([0.0, -22.8, -24.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, -22.8, 4.0], [0.0, -1.0, 0.0]);
    l.guns([12.0, 0.0, -58.0], [1.0, 0.0, 0.0]);
    l.launch(
        ShipClass::Ross,
        "Monitor pesado",
        176.0,
        arms(Missile::Siroco, Rail::Cidadela, Cannon::Baluarte),
    )
    .guns(10.0, 110)
    .missiles(10.0, 28)
    .engines(0.95, 0.95)
}

/// Line breaker: three hulls behind one arrowhead of plate, four turrets and no subtlety.
pub(super) fn barents() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -80.0], [22.0, 13.0, 14.0], 312.0);
    l.hull([0.0, 0.0, -14.0], [11.0, 11.0, 52.0], 123.0);
    l.hull([24.0, 0.0, -4.0], [7.4, 9.0, 40.0], 139.0);
    l.hull([-24.0, 0.0, -4.0], [7.4, 9.0, 40.0], 139.0);
    l.hull([0.0, 0.0, 58.0], [17.0, 13.0, 20.0], 115.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -56.0, [7.0, 6.0, 7.6]),
            (K::Bridge, -32.0, [7.0, 6.0, 4.2]),
            (K::Quarters, -14.0, [7.6, 6.0, 5.8]),
            (K::Engineering, 18.0, [7.4, 6.6, 4.6]),
            (K::Reactor, 56.0, [8.6, 8.6, 9.4]),
            (K::Drive, 88.0, [11.0, 11.0, 11.0]),
        ],
    );
    l.mirrored(K::Drive, [24.0, 0.0, 47.0], [6.0, 6.0, 9.0]);
    l.mirrored(K::Tank, [24.0, 0.0, 4.0], [5.4, 6.4, 20.0]);
    l.module(K::Sensors, [0.0, 17.0, 8.0], [2.4, 6.0, 2.4]);
    l.jets(1.6, &[[23.4, 0.0, -82.0], [18.4, 8.0, 68.0]]);
    l.module(K::Radiator, [0.0, 26.0, 58.0], [0.5, 13.0, 19.0]);
    l.module(K::Radiator, [0.0, -26.0, 58.0], [0.5, 13.0, 19.0]);
    l.turret(24.0, 9.0, -20.0, 1.3);
    l.turret(-24.0, 9.0, -20.0, 1.3);
    l.turret(0.0, 11.0, -40.0, 1.3);
    l.turret(0.0, -11.0, -40.0, 1.3);
    l.launchers(
        6.4,
        [0.0, 0.0, -1.0],
        &[
            [12.0, 4.6, -94.8],
            [-12.0, 4.6, -94.8],
            [12.0, -4.6, -94.8],
            [-12.0, -4.6, -94.8],
            [5.0, 0.0, -94.8],
            [-5.0, 0.0, -94.8],
        ],
    );
    for z in [-34.0, -8.0, 18.0] {
        l.guns([31.4, 0.0, z], [1.0, 0.0, 0.0]);
    }
    l.guns([24.0, -9.0, -24.0], [0.0, -1.0, 0.0]);
    l.guns([24.0, -9.0, 14.0], [0.0, -1.0, 0.0]);
    l.guns([28.0, 9.0, 22.0], [0.0, 1.0, 0.0]);
    l.launch(
        ShipClass::Barents,
        "Couraçado de ruptura",
        200.0,
        arms(Missile::Siroco, Rail::Cidadela, Cannon::Baluarte),
    )
    .guns(16.0, 140)
    .missiles(10.0, 36)
}
