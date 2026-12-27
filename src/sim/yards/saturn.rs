//! Free Front classes. Most began as something else, and the layout still says what: tugs,
//! tankers, refineries, a drilling rig, a hollow rock.

use super::super::arms::{Cannon, Missile, Rail};
use super::super::fit::Fit;
use super::super::passages::Passages;
use super::super::spec::{Faction, ModuleKind as K, Role, ShipClass, ShipSpec};
use super::{Layout, arms, turn_acceleration, turn_rate};
use Role::{Engineer, Gunner, Pilot, Sensors};

/// Saturn raider: a converted ice tug with a truss spine and bolted-on armament.
pub(super) fn prometheus() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.5, -20.0], [5.0, 4.2, 7.5], 35.0);
    l.hull([0.0, 0.0, 0.0], [1.7, 1.7, 13.0], 21.0);
    l.hull([6.2, -0.5, -2.0], [2.6, 3.0, 6.0], 23.0);
    l.hull([0.0, 0.0, 17.5], [5.2, 5.2, 5.0], 31.0);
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
        class: ShipClass::Prometheus,
        faction: Faction::Saturn,
        name: ShipClass::Prometheus.name(),
        role: "Corveta de ataque",
        length: 62.0,
        radius: 33.0,
        cruise_g: 4.2,
        max_g: 8.0,
        strafe_g: 1.0,
        turn_acceleration: turn_acceleration(62.0, 1.0),
        turn_rate: turn_rate(62.0, 1.0),
        delta_v: 28_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 2000,
        rail_reload: 5.6,
        rail_slugs: 30,
        torpedoes: 12,
        tube_reload: 4.0,
        decoys: 6,
        arms: arms(Missile::Arpao, Rail::Pua, Cannon::Prego),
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

/// Saturn arsenal ship: an ore carrier whose container racks now hold torpedoes.
pub(super) fn iapetus() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 1.0, -58.0], [10.0, 8.0, 14.0], 94.0);
    l.hull([0.0, 0.0, -5.0], [3.6, 3.6, 39.0], 54.0);
    l.hull([12.0, 0.0, -18.0], [6.5, 7.0, 16.0], 58.0);
    l.hull([-12.0, 0.0, -18.0], [6.5, 7.0, 16.0], 58.0);
    l.hull([0.0, 0.0, 46.0], [11.0, 11.0, 13.0], 74.0);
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
            [x.signum() * 0.3, 0.0, -1.0],
        );
    }
    l.tube(
        [9.5, -4.6, -28.0],
        [0.9, 0.9, 5.0],
        [9.5, -4.6, -36.5],
        [0.3, 0.0, -1.0],
    );
    l.tube(
        [-9.5, -4.6, -28.0],
        [0.9, 0.9, 5.0],
        [-9.5, -4.6, -36.5],
        [-0.3, 0.0, -1.0],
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
        class: ShipClass::Iapetus,
        faction: Faction::Saturn,
        name: ShipClass::Iapetus.name(),
        role: "Cruzador lança-mísseis",
        length: 156.0,
        radius: 82.0,
        cruise_g: 2.4,
        max_g: 5.0,
        strafe_g: 0.4,
        turn_acceleration: turn_acceleration(156.0, 1.0),
        turn_rate: turn_rate(156.0, 1.0),
        delta_v: 24_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 2600,
        rail_reload: 3.8,
        rail_slugs: 50,
        torpedoes: 36,
        tube_reload: 8.0,
        decoys: 8,
        arms: arms(Missile::Picareta, Rail::Malho, Cannon::Lixa),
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

/// Saturn torpedo boat: an engine, a cabin and as many launchers as the frame would take.
pub(super) fn daphnis() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.6, -13.0], [2.8, 2.4, 4.6], 33.0);
    l.hull([0.0, 0.0, -1.0], [1.0, 1.0, 8.0], 20.0);
    l.hull([4.2, 0.0, -1.0], [2.0, 2.2, 5.6], 21.0);
    l.hull([-4.2, 0.0, -1.0], [2.0, 2.2, 5.6], 21.0);
    l.hull([0.0, 0.0, 10.4], [3.4, 3.4, 3.6], 28.0);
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
            [x.signum() * 0.3, 0.0, -1.0],
        );
    }
    l.pdc([0.0, 3.0, -9.6], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -3.4, 10.0], [0.0, -1.0, 0.1]);
    l.crew(bridge, &[Pilot, Gunner, Sensors]);
    l.crew(engineering, &[Engineer, Engineer]);
    ShipSpec {
        class: ShipClass::Daphnis,
        faction: Faction::Saturn,
        name: ShipClass::Daphnis.name(),
        role: "Lancha de mísseis",
        length: 41.0,
        radius: 23.0,
        cruise_g: 5.5,
        max_g: 10.0,
        strafe_g: 1.3,
        turn_acceleration: turn_acceleration(41.0, 1.0),
        turn_rate: turn_rate(41.0, 1.0),
        delta_v: 30_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 1500,
        rail_reload: 4.8,
        rail_slugs: 18,
        torpedoes: 14,
        tube_reload: 6.0,
        decoys: 4,
        arms: arms(Missile::Rebite, Rail::Pua, Cannon::Prego),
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

/// Saturn fortress: a mining station that learned to move, crew ring and all.
pub(super) fn titan() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -66.0], [12.0, 11.0, 16.0], 115.0);
    l.hull([0.0, 0.0, -4.0], [4.6, 4.6, 48.0], 72.0);
    l.hull([15.0, 0.0, 16.0], [7.0, 8.0, 15.0], 67.0);
    l.hull([-15.0, 0.0, 16.0], [7.0, 8.0, 15.0], 67.0);
    l.hull([0.0, 0.0, 58.0], [14.0, 14.0, 15.0], 101.0);
    // Crew ring.
    l.hull([25.0, 0.0, -32.0], [3.8, 17.0, 4.4], 26.0);
    l.hull([-25.0, 0.0, -32.0], [3.8, 17.0, 4.4], 26.0);
    l.hull([0.0, 25.0, -32.0], [17.0, 3.8, 4.4], 26.0);
    l.hull([0.0, -25.0, -32.0], [17.0, 3.8, 4.4], 26.0);
    // Tunnels where the galleries meet.
    for (x, y) in [(21.0, 21.0), (-21.0, 21.0), (21.0, -21.0), (-21.0, -21.0)] {
        l.hull([x, y, -32.0], [5.4, 5.4, 2.6], 22.0);
    }
    for side in [13.0, -13.0] {
        l.hull([side, 0.0, -32.0], [9.0, 1.6, 1.6], 20.0);
        l.hull([0.0, side, -32.0], [1.6, 9.0, 1.6], 20.0);
    }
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
        l.tube(
            [x, y, 4.0],
            [0.9, 0.9, 5.0],
            [x, y, -0.4],
            [0.07, y * 0.04, -1.0],
        );
        l.tube(
            [-x, y, 4.0],
            [0.9, 0.9, 5.0],
            [-x, y, -0.4],
            [-0.07, y * 0.04, -1.0],
        );
    }
    for z in [-74.0, -56.0] {
        l.pdc([12.0, 4.0, z], [1.0, 0.2, 0.0]);
        l.pdc([-12.0, 4.0, z], [-1.0, 0.2, 0.0]);
    }
    l.pdc([22.0, 0.0, 20.0], [1.0, 0.0, 0.0]);
    l.pdc([-22.0, 0.0, 20.0], [-1.0, 0.0, 0.0]);
    l.pdc([14.0, 0.0, 46.0], [1.0, 0.0, 0.0]);
    l.pdc([-14.0, 0.0, 46.0], [-1.0, 0.0, 0.0]);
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
        class: ShipClass::Titan,
        faction: Faction::Saturn,
        name: ShipClass::Titan.name(),
        role: "Nave-fortaleza",
        length: 182.0,
        radius: 100.0,
        cruise_g: 1.7,
        max_g: 3.4,
        strafe_g: 0.3,
        turn_acceleration: turn_acceleration(182.0, 1.0),
        turn_rate: turn_rate(182.0, 1.0),
        delta_v: 20_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 3000,
        rail_reload: 3.2,
        rail_slugs: 110,
        torpedoes: 56,
        tube_reload: 9.0,
        decoys: 12,
        arms: arms(Missile::Cascalho, Rail::Malho, Cannon::Lixa),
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

/// Ore carrier: a cab, a long truss of holds and one tired drive.
pub(super) fn hauler() -> ShipSpec {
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
        faction: Faction::Saturn,
        name: ShipClass::Hauler.name(),
        role: "Cargueiro",
        length: 124.0,
        radius: 66.0,
        cruise_g: 1.0,
        max_g: 1.8,
        strafe_g: 0.2,
        turn_acceleration: turn_acceleration(124.0, 0.5),
        turn_rate: turn_rate(124.0, 0.5),
        delta_v: 18_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 1200,
        rail_reload: 9.0,
        rail_slugs: 0,
        torpedoes: 0,
        tube_reload: 9.0,
        decoys: 6,
        arms: arms(Missile::Rebite, Rail::Pua, Cannon::Prego),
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

/// Armed depot: crew ring, ore racks and guns, with only thrusters to turn itself.
pub(super) fn depot() -> ShipSpec {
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
    for (x, y) in [(24.0, 24.0), (-24.0, 24.0), (24.0, -24.0), (-24.0, -24.0)] {
        l.hull([x, y, -20.0], [6.4, 6.4, 2.6], 24.0);
    }
    for side in [15.0, -15.0] {
        l.hull([side, 0.0, -20.0], [10.6, 1.6, 1.6], 20.0);
        l.hull([0.0, side, -20.0], [1.6, 10.6, 1.6], 20.0);
    }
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
            [x.signum() * 0.07, 0.14, -1.0],
        );
    }
    for z in [-58.0, -46.0] {
        l.pdc([13.0, 4.0, z], [1.0, 0.2, 0.0]);
        l.pdc([-13.0, 4.0, z], [-1.0, 0.2, 0.0]);
    }
    for x in [1.0, -1.0] {
        l.pdc([x * 25.0, 0.0, 22.0], [x, 0.0, 0.0]);
        l.pdc([x * 15.0, 0.0, 45.0], [x, 0.0, 0.0]);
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
        faction: Faction::Saturn,
        name: ShipClass::Depot.name(),
        role: "Estação de abastecimento",
        length: 146.0,
        radius: 84.0,
        cruise_g: 0.02,
        max_g: 0.04,
        strafe_g: 0.05,
        turn_acceleration: 0.05,
        turn_rate: 0.12,
        delta_v: 2_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 4000,
        rail_reload: 7.5,
        rail_slugs: 240,
        torpedoes: 40,
        tube_reload: 8.0,
        decoys: 10,
        arms: arms(Missile::Arpao, Rail::Malho, Cannon::Prego),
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

/// Saturn gunboat: a tug cab with a cannon mount wherever there was room.
pub(super) fn pan() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.4, -10.4], [2.6, 2.2, 4.0], 36.0);
    l.hull([0.0, 0.0, -0.6], [1.1, 1.1, 6.6], 20.0);
    l.hull([0.0, 0.0, 8.6], [3.4, 3.4, 3.4], 31.0);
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
        class: ShipClass::Pan,
        faction: Faction::Saturn,
        name: ShipClass::Pan.name(),
        role: "Canhoneira leve",
        length: 35.0,
        radius: 20.0,
        cruise_g: 6.0,
        max_g: 11.0,
        strafe_g: 1.4,
        turn_acceleration: turn_acceleration(35.0, 1.0),
        turn_rate: turn_rate(35.0, 1.0),
        delta_v: 30_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 2600,
        rail_reload: 3.0,
        rail_slugs: 16,
        torpedoes: 3,
        tube_reload: 6.0,
        decoys: 4,
        arms: arms(Missile::Rebite, Rail::Pua, Cannon::Prego),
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

/// Saturn brawler: the bow is a slab of mining shield meant to face the enemy.
pub(super) fn mimas() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -27.0], [12.0, 11.0, 9.0], 349.0);
    l.hull([0.0, 0.0, -4.0], [3.0, 3.0, 15.0], 47.0);
    l.hull([9.0, 0.0, -4.0], [4.4, 5.0, 10.0], 70.0);
    l.hull([-9.0, 0.0, -4.0], [4.4, 5.0, 10.0], 70.0);
    l.hull([0.0, 0.0, 20.0], [8.4, 8.4, 9.0], 81.0);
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
        [-7.4, -3.0, -31.0],
        [0.8, 0.8, 4.4],
        [-7.4, -3.0, -38.0],
        [0.0, 0.0, -1.0],
    );
    l.tube(
        [-10.0, -7.0, -31.0],
        [0.8, 0.8, 4.4],
        [-10.0, -7.0, -38.0],
        [0.0, 0.0, -1.0],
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
        class: ShipClass::Mimas,
        faction: Faction::Saturn,
        name: ShipClass::Mimas.name(),
        role: "Fragata de assalto",
        length: 80.0,
        radius: 46.0,
        cruise_g: 3.4,
        max_g: 6.6,
        strafe_g: 0.7,
        turn_acceleration: turn_acceleration(80.0, 1.0),
        turn_rate: turn_rate(80.0, 1.0),
        delta_v: 23_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 3000,
        rail_reload: 3.8,
        rail_slugs: 60,
        torpedoes: 8,
        tube_reload: 8.0,
        decoys: 6,
        arms: arms(Missile::Arpao, Rail::Britadeira, Cannon::Prego),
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

/// Saturn missile barge: four racks, twelve tubes and a crew that sleeps between them.
pub(super) fn hyperion() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.6, -36.0], [6.4, 5.4, 9.0], 53.0);
    l.hull([0.0, 0.0, -2.0], [2.8, 2.8, 26.0], 36.0);
    for (x, y) in [(8.6, 6.4), (-8.6, 6.4), (8.6, -6.4), (-8.6, -6.4)] {
        l.hull([x, y, -4.0], [4.6, 4.4, 15.0], 48.0);
    }
    l.hull([0.0, 0.0, 30.0], [7.6, 7.6, 9.0], 55.0);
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
        class: ShipClass::Hyperion,
        faction: Faction::Saturn,
        name: ShipClass::Hyperion.name(),
        role: "Nave lança-mísseis",
        length: 98.0,
        radius: 54.0,
        cruise_g: 3.4,
        max_g: 6.7,
        strafe_g: 0.7,
        turn_acceleration: turn_acceleration(98.0, 1.0),
        turn_rate: turn_rate(98.0, 1.0),
        delta_v: 24_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 2000,
        rail_reload: 4.0,
        rail_slugs: 24,
        torpedoes: 60,
        tube_reload: 16.0,
        decoys: 6,
        arms: arms(Missile::Rebite, Rail::Pua, Cannon::Prego),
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

/// Saturn cruiser: a yard ship that kept its cranes and added guns between them.
pub(super) fn enceladus() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 1.0, -56.0], [9.0, 7.4, 12.0], 106.0);
    l.hull([0.0, 0.0, -4.0], [4.4, 4.4, 42.0], 67.0);
    l.hull([13.0, 0.0, -14.0], [6.0, 7.6, 14.0], 74.0);
    l.hull([-13.0, 0.0, 8.0], [6.0, 7.6, 14.0], 74.0);
    l.hull([0.0, 0.0, 47.0], [11.4, 11.4, 13.0], 89.0);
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
        class: ShipClass::Enceladus,
        faction: Faction::Saturn,
        name: ShipClass::Enceladus.name(),
        role: "Cruzador auxiliar",
        length: 150.0,
        radius: 82.0,
        cruise_g: 2.6,
        max_g: 5.2,
        strafe_g: 0.45,
        turn_acceleration: turn_acceleration(150.0, 1.0),
        turn_rate: turn_rate(150.0, 1.0),
        delta_v: 24_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 2800,
        rail_reload: 3.2,
        rail_slugs: 95,
        torpedoes: 18,
        tube_reload: 9.0,
        decoys: 8,
        arms: arms(Missile::Broca, Rail::Malho, Cannon::Prego),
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

/// Harbour tug: a cage of girders with a tank bolted to each side.
pub(super) fn atlas() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.6, -14.0], [3.0, 2.6, 4.4], 38.0);
    l.hull([0.0, 0.0, 0.0], [1.6, 1.6, 10.0], 24.0);
    l.hull([0.0, 0.0, 12.0], [4.2, 4.2, 4.4], 36.0);
    l.module(K::Bridge, [0.0, 0.8, -15.4], [2.0, 1.7, 1.7]);
    l.module(K::Quarters, [0.0, 0.6, -11.8], [2.0, 1.6, 1.3]);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -5.0, [1.1, 1.1, 1.6]),
            (K::Engineering, 9.0, [2.4, 2.4, 1.1]),
            (K::Reactor, 12.6, [2.4, 2.4, 2.4]),
            (K::Drive, 19.0, [2.9, 2.9, 3.0]),
        ],
    );
    l.mirrored(K::Tank, [5.2, 0.0, 1.0], [2.8, 2.8, 2.8]);
    l.module(K::Sensors, [1.4, 4.4, -13.0], [0.5, 1.3, 0.5]);
    l.jets(0.6, &[[3.6, 0.6, -15.6], [4.8, 0.0, 13.0]]);
    l.module(K::Radiator, [0.0, 7.6, 11.6], [0.2, 3.4, 3.8]);
    l.module(K::Radiator, [0.0, -7.6, 11.6], [0.2, 3.4, 3.8]);
    l.keel([-1.6, -2.8, -20.6], 9.0, 0.6);
    l.launchers(2.8, [0.0, 0.0, -1.0], &[[1.6, -2.8, -17.4]]);
    l.guns([3.0, 0.6, -12.6], [1.0, 0.0, 0.0]);
    l.pdc([0.0, 3.2, -11.0], [0.0, 1.0, 0.0]);
    l.guns([4.2, 0.0, 10.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -4.2, 9.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Atlas,
        "Rebocador armado",
        44.0,
        arms(Missile::Rebite, Rail::Pua, Cannon::Lixa),
    )
    .guns(3.7, 24)
    .missiles(6.0, 8)
    .engines(1.15, 1.1)
}

/// Survey boat: a dish larger than the cabin, on a boom that keeps it out of the way.
pub(super) fn telesto() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -17.0], [3.4, 3.0, 6.4], 39.0);
    l.hull([0.0, 0.0, 0.0], [1.7, 1.7, 11.0], 25.0);
    l.hull([-6.0, 1.0, -3.0], [2.4, 2.4, 5.0], 35.0);
    l.hull([0.0, 0.0, 15.6], [4.6, 4.6, 5.0], 39.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -19.4, [2.4, 2.0, 1.9]),
            (K::Quarters, -14.8, [2.4, 2.0, 1.7]),
            (K::Engineering, 12.6, [2.8, 2.8, 1.4]),
            (K::Reactor, 16.8, [2.8, 2.8, 2.8]),
            (K::Drive, 24.2, [3.4, 3.4, 3.6]),
        ],
    );
    l.module(K::Magazine, [-6.0, 1.0, -2.4], [1.6, 1.6, 2.4]);
    l.module(K::Tank, [0.0, -5.0, 2.0], [3.2, 3.2, 3.2]);
    l.module(K::Sensors, [8.4, 3.0, -6.0], [2.6, 2.6, 1.2]);
    l.jets(0.68, &[[4.1, 0.0, -19.0], [5.3, 0.0, 16.0]]);
    l.module(K::Radiator, [0.0, 9.0, 15.4], [0.22, 4.2, 4.6]);
    l.mirrored(K::Radiator, [9.4, -3.0, 15.4], [4.0, 0.22, 4.2]);
    l.keel([0.0, 3.6, -25.0], 12.0, 0.6);
    l.launchers(
        3.2,
        [0.0, 0.0, -1.0],
        &[[-7.0, 1.0, -8.6], [-5.0, 1.0, -8.6]],
    );
    l.guns([3.4, 0.0, -14.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -3.0, -17.0], [0.0, -1.0, 0.0]);
    l.pdc([-6.0, 3.4, -3.0], [-0.2, 1.0, 0.0]);
    l.pdc([-8.4, 1.0, -2.0], [-1.0, 0.0, 0.0]);
    l.guns([4.6, 0.0, 13.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -4.6, 17.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Telesto,
        "Nave de levantamento",
        56.0,
        arms(Missile::Arpao, Rail::Pua, Cannon::Lixa),
    )
    .guns(4.3, 28)
    .missiles(7.0, 10)
    .engines(1.1, 1.05)
}

/// Flak drum: a spinning habitat somebody ringed with eight cannons.
pub(super) fn helene() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.8, -28.0], [4.2, 3.6, 5.4], 46.0);
    l.hull([0.0, 0.0, -13.0], [2.0, 2.0, 11.0], 31.0);
    l.hull([0.0, 0.0, 2.0], [8.0, 8.0, 5.6], 50.0);
    l.hull([0.0, 0.0, 20.0], [5.6, 5.6, 7.0], 46.0);
    l.module(K::Bridge, [0.0, 1.0, -29.0], [2.9, 2.4, 2.4]);
    l.module(K::Quarters, [0.0, 0.0, 1.0], [5.0, 5.0, 2.6]);
    l.module(K::Magazine, [0.0, 0.0, -11.0], [1.4, 1.4, 2.6]);
    l.rooms(
        0.0,
        &[
            (K::Engineering, 15.6, [3.4, 3.4, 1.7]),
            (K::Reactor, 21.0, [3.5, 3.5, 3.6]),
            (K::Drive, 30.6, [4.4, 4.4, 4.6]),
        ],
    );
    l.mirrored(K::Tank, [5.8, 0.0, -13.4], [3.4, 3.4, 3.4]);
    l.module(K::Sensors, [-2.0, 6.0, -26.0], [0.8, 1.9, 0.8]);
    l.jets(0.78, &[[4.9, 0.8, -29.6], [6.3, 0.0, 22.0]]);
    l.module(K::Radiator, [0.0, 11.4, 21.0], [0.26, 5.6, 6.0]);
    l.module(K::Radiator, [0.0, -11.4, 21.0], [0.26, 5.6, 6.0]);
    l.turret(0.0, -2.8, -28.0, 0.6);
    l.launchers(
        4.0,
        [0.0, 0.0, -1.0],
        &[[2.0, -2.0, -34.4], [-2.0, -2.0, -34.4]],
    );
    for spot in 0..8 {
        let (y, x) = ((f64::from(spot) + 0.5) * std::f64::consts::FRAC_PI_4).sin_cos();
        l.pdc([x * 8.4, y * 8.4, 2.0], [x, y, 0.0]);
    }
    l.pdc([0.0, 4.4, -29.0], [0.0, 1.0, 0.0]);
    l.launch(
        ShipClass::Helene,
        "Escolta antimíssil",
        70.0,
        arms(Missile::Arpao, Rail::Pua, Cannon::Lixa),
    )
    .guns(3.9, 34)
    .missiles(7.0, 12)
}

/// Two lighters welded side by side: either half can bring the other home.
pub(super) fn polydeuces() -> ShipSpec {
    let mut l = Layout::new();
    for x in [10.0, -10.0] {
        l.hull([x, 0.6, -28.0], [4.4, 3.8, 8.0], 45.0);
        l.hull([x, 0.0, -4.0], [2.2, 2.2, 17.0], 27.0);
        l.hull([x, 0.0, 22.0], [5.4, 5.4, 9.0], 43.0);
        l.module(K::Reactor, [x, 0.0, 22.6], [3.4, 3.4, 3.8]);
        l.module(K::Drive, [x, 0.0, 36.0], [4.6, 4.6, 5.4]);
        l.module(K::Tank, [x, 7.0, 4.0], [4.2, 4.2, 4.2]);
        l.pdc([x, 4.4, -29.0], [0.0, 1.0, 0.0]);
        l.pdc([x + x.signum() * 4.4, 0.6, -25.0], [x, 0.0, 0.0]);
        l.pdc([x, -5.4, 20.0], [0.0, -1.0, 0.0]);
        l.pdc([x + x.signum() * 5.4, 0.0, 22.0], [x, 0.0, 0.0]);
    }
    l.hull([0.0, 0.0, -10.0], [8.0, 2.4, 3.4], 39.0);
    l.module(K::Bridge, [10.0, 0.8, -31.0], [3.0, 2.5, 2.5]);
    l.module(K::Quarters, [-10.0, 0.8, -31.0], [3.0, 2.5, 2.5]);
    l.module(K::Engineering, [0.0, 0.0, -10.0], [4.4, 1.7, 2.4]);
    l.mirrored(K::Magazine, [10.0, 0.0, -13.0], [1.6, 1.6, 3.0]);
    l.module(K::Sensors, [0.0, 5.0, -10.0], [1.0, 2.4, 1.0]);
    l.jets(0.88, &[[15.1, 0.6, -33.0], [16.1, 0.0, 28.0]]);
    l.module(K::Radiator, [0.0, 0.0, 22.0], [3.6, 0.28, 8.0]);
    l.mirrored(K::Radiator, [10.0, 11.4, 23.0], [0.28, 5.4, 7.0]);
    l.turret(0.0, 2.4, -11.0, 0.75);
    l.launchers(
        4.4,
        [0.0, 0.0, -1.0],
        &[
            [12.0, -2.0, -37.0],
            [8.0, -2.0, -37.0],
            [-12.0, -2.0, -37.0],
            [-8.0, -2.0, -37.0],
        ],
    );
    l.launch(
        ShipClass::Polydeuces,
        "Patrulha geminada",
        86.0,
        arms(Missile::Arpao, Rail::Malho, Cannon::Lixa),
    )
    .guns(6.5, 46)
    .missiles(7.0, 18)
    .engines(1.12, 1.0)
}

/// Flak tanker: four spheres in a row, with a belt of guns in every gap.
pub(super) fn calypso() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.8, -44.0], [5.4, 4.6, 7.4], 48.0);
    l.hull([0.0, 0.0, -4.0], [2.6, 2.6, 34.0], 34.0);
    for z in [-17.0, 1.0] {
        l.hull([0.0, 0.0, z], [9.0, 9.0, 2.0], 52.0);
        for spot in 0..6 {
            let (y, x) = (f64::from(spot) * std::f64::consts::FRAC_PI_3).sin_cos();
            l.pdc([x * 9.0, y * 9.0, z], [x, y, 0.0]);
        }
    }
    l.hull([0.0, 0.0, 35.0], [7.4, 7.4, 9.0], 48.0);
    for z in [-26.0, -8.0, 10.0] {
        l.mirrored(K::Tank, [6.4, 0.0, z], [5.6, 5.6, 5.6]);
    }
    l.module(K::Bridge, [0.0, 1.2, -46.0], [3.7, 3.0, 2.9]);
    l.module(K::Quarters, [0.0, 0.8, -39.6], [3.7, 3.0, 2.6]);
    l.module(K::Magazine, [0.0, 0.0, -28.0], [1.9, 1.9, 4.6]);
    l.rooms(
        0.0,
        &[
            (K::Engineering, 29.4, [4.2, 4.2, 2.4]),
            (K::Reactor, 36.0, [4.6, 4.6, 4.8]),
            (K::Drive, 49.0, [5.8, 5.8, 6.2]),
        ],
    );
    l.module(K::Sensors, [2.6, 7.4, -42.0], [1.0, 2.4, 1.0]);
    l.jets(0.95, &[[6.3, 0.8, -46.0], [8.3, 0.0, 38.0]]);
    l.module(K::Radiator, [0.0, 14.6, 36.0], [0.3, 7.0, 8.0]);
    l.module(K::Radiator, [0.0, -14.6, 36.0], [0.3, 7.0, 8.0]);
    l.turret(0.0, -3.8, -44.0, 0.8);
    l.launchers(
        4.8,
        [0.0, 0.0, -1.0],
        &[[3.0, -2.0, -52.2], [-3.0, -2.0, -52.2]],
    );
    l.launch(
        ShipClass::Calypso,
        "Petroleiro antimíssil",
        106.0,
        arms(Missile::Arpao, Rail::Malho, Cannon::Lixa),
    )
    .guns(6.6, 54)
    .missiles(8.0, 16)
    .engines(1.0, 0.95)
}

/// Two-faced picket: a cabin at each end and engines on outriggers, no back to attack.
pub(super) fn janus() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -54.0], [7.0, 6.0, 9.0], 58.0);
    l.hull([0.0, 0.0, 0.0], [3.2, 3.2, 45.0], 37.0);
    l.hull([0.0, 0.0, 54.0], [7.0, 6.0, 9.0], 58.0);
    for x in [17.0, -17.0] {
        l.hull([x, 0.0, 12.0], [5.6, 5.6, 11.0], 52.0);
        l.module(K::Reactor, [x, 0.0, 11.0], [3.8, 3.8, 4.8]);
        l.module(K::Drive, [x, 0.0, 28.6], [5.6, 5.6, 6.4]);
    }
    l.hull([0.0, 0.0, 10.0], [12.0, 3.0, 4.0], 47.0);
    l.module(K::Bridge, [0.0, 0.0, -56.0], [4.6, 3.6, 3.4]);
    l.module(K::Quarters, [0.0, 0.0, 54.0], [4.8, 3.8, 5.0]);
    l.module(K::Engineering, [0.0, 0.0, 10.0], [6.0, 2.1, 2.8]);
    l.module(K::Magazine, [0.0, 0.0, -30.0], [2.2, 2.2, 5.0]);
    l.module(K::Tank, [0.0, 8.6, -14.0], [5.6, 5.6, 5.6]);
    l.module(K::Tank, [0.0, -8.6, -14.0], [5.6, 5.6, 5.6]);
    l.mirrored(K::Tank, [8.6, 0.0, -14.0], [5.6, 5.6, 5.6]);
    l.module(K::Sensors, [0.0, 9.0, -53.0], [1.3, 3.0, 1.3]);
    l.jets(1.05, &[[8.0, 0.0, -58.0], [8.0, 0.0, 58.0]]);
    l.mirrored(K::Radiator, [17.0, 13.0, 12.0], [0.34, 7.0, 10.0]);
    l.mirrored(K::Radiator, [17.0, -13.0, 12.0], [0.34, 7.0, 10.0]);
    l.turret(0.0, -6.0, -53.0, 0.85);
    l.turret(0.0, 6.0, 53.0, 0.85);
    l.launchers(
        5.2,
        [0.0, 0.0, -1.0],
        &[
            [4.0, 2.4, -63.8],
            [-4.0, 2.4, -63.8],
            [4.0, -2.4, -63.8],
            [-4.0, -2.4, -63.8],
        ],
    );
    for z in [-50.0, 50.0] {
        l.guns([7.0, 0.0, z], [1.0, 0.0, 0.0]);
        l.guns([4.6, 6.0, z * 1.14], [0.4, 1.0, 0.0]);
        l.guns([4.6, -6.0, z * 1.14], [0.4, -1.0, 0.0]);
    }
    l.guns([22.6, 0.0, 8.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, 3.2, 26.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -3.2, 26.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Janus,
        "Fragata de duas faces",
        128.0,
        arms(Missile::Cascalho, Rail::Malho, Cannon::Lixa),
    )
    .guns(7.5, 70)
    .missiles(9.0, 22)
}

/// Fortified habitat: people live in the square ring, and the ring shoots back.
pub(super) fn epimetheus() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -60.0], [8.4, 7.0, 10.0], 69.0);
    l.hull([0.0, 0.0, -6.0], [4.0, 4.0, 46.0], 47.0);
    l.hull([0.0, 24.0, -10.0], [22.0, 3.6, 6.4], 65.0);
    l.hull([0.0, -24.0, -10.0], [22.0, 3.6, 6.4], 65.0);
    l.hull([24.0, 0.0, -10.0], [3.6, 20.0, 6.4], 65.0);
    l.hull([-24.0, 0.0, -10.0], [3.6, 20.0, 6.4], 65.0);
    l.hull([0.0, 0.0, 48.0], [11.0, 11.0, 12.0], 71.0);
    l.module(K::Bridge, [0.0, 0.0, -62.0], [5.4, 4.2, 3.8]);
    l.module(K::Quarters, [0.0, 24.0, -10.0], [10.0, 2.3, 4.0]);
    l.module(K::Magazine, [0.0, 0.0, -40.0], [2.8, 2.8, 6.0]);
    l.rooms(
        0.0,
        &[
            (K::Engineering, 40.0, [6.0, 6.0, 3.0]),
            (K::Reactor, 49.0, [6.4, 6.4, 6.6]),
            (K::Drive, 66.6, [8.2, 8.2, 8.4]),
        ],
    );
    l.mirrored(K::Tank, [10.0, 0.0, 18.0], [6.4, 6.4, 6.4]);
    l.module(K::Tank, [0.0, 10.0, 18.0], [6.4, 6.4, 6.4]);
    l.module(K::Tank, [0.0, -10.0, 18.0], [6.4, 6.4, 6.4]);
    l.module(K::Sensors, [4.0, 11.0, -58.0], [1.6, 4.0, 1.6]);
    l.jets(1.2, &[[9.5, 0.0, -64.0], [12.1, 4.0, 52.0]]);
    l.mirrored(K::Radiator, [21.0, 0.0, 50.0], [9.0, 0.4, 11.0]);
    l.turret(0.0, -7.0, -59.0, 0.95);
    l.turret(0.0, 11.0, 50.0, 0.95);
    l.launchers(
        6.0,
        [0.0, 0.0, -1.0],
        &[
            [4.6, 0.0, -70.8],
            [-4.6, 0.0, -70.8],
            [16.0, -24.0, -17.2],
            [-16.0, -24.0, -17.2],
        ],
    );
    for at in [-15.0, 0.0, 15.0] {
        l.pdc([at, 27.6, -10.0], [0.0, 1.0, 0.0]);
        l.pdc([at, -27.6, -10.0], [0.0, -1.0, 0.0]);
        l.guns([27.6, at, -10.0], [1.0, 0.0, 0.0]);
    }
    l.guns([8.4, 0.0, -56.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -11.0, 44.0], [0.0, -1.0, 0.0]);
    l.guns([11.0, 0.0, 41.0], [1.0, 0.0, 0.0]);
    l.launch(
        ShipClass::Epimetheus,
        "Habitat fortificado",
        148.0,
        arms(Missile::Cascalho, Rail::Malho, Cannon::Lixa),
    )
    .guns(6.8, 86)
    .missiles(9.0, 30)
    .engines(1.0, 0.95)
}

/// Prospector's gun: a mass driver with a cabin slung underneath like a gondola.
pub(super) fn methone() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 1.8, -5.0], [1.3, 1.3, 16.0], 45.0);
    l.hull([0.0, -2.4, -4.0], [2.4, 2.0, 6.0], 36.0);
    l.hull([0.0, 0.0, 10.4], [3.6, 3.6, 4.4], 33.0);
    l.rooms(
        -2.4,
        &[
            (K::Bridge, -7.6, [1.6, 1.3, 1.5]),
            (K::Quarters, -4.4, [1.6, 1.3, 1.3]),
            (K::Magazine, -1.0, [1.3, 1.1, 1.3]),
        ],
    );
    l.rooms(
        0.0,
        &[
            (K::Engineering, 7.8, [2.2, 2.2, 1.0]),
            (K::Reactor, 11.2, [2.2, 2.2, 2.2]),
            (K::Drive, 17.0, [2.7, 2.7, 2.8]),
        ],
    );
    l.mirrored(K::Tank, [4.0, 1.4, 1.0], [2.2, 2.2, 2.2]);
    l.module(K::Sensors, [1.0, -5.4, -6.0], [0.5, 1.0, 0.5]);
    l.jets(0.56, &[[3.0, -2.4, -8.4], [4.2, 0.0, 11.0]]);
    l.module(K::Radiator, [0.0, 6.6, 10.6], [0.18, 3.0, 3.6]);
    l.module(K::Radiator, [0.0, -6.6, 10.6], [0.18, 3.0, 3.6]);
    l.keel([0.0, 1.8, -21.6], 20.0, 0.8);
    l.launchers(2.6, [0.0, 0.0, -1.0], &[[0.0, -3.2, -10.6]]);
    l.guns([2.4, -2.4, -3.0], [1.0, -0.2, 0.0]);
    l.pdc([0.0, 3.6, 11.6], [0.0, 1.0, 0.3]);
    l.pdc([0.0, -3.6, 9.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Methone,
        "Canhoneira garimpeira",
        40.0,
        arms(Missile::Rebite, Rail::Malho, Cannon::Prego),
    )
    .guns(2.5, 34)
    .missiles(7.0, 4)
}

/// Gun derrick: one turret on a tower of girders, above everything that could block it.
pub(super) fn anthe() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -19.0], [3.4, 2.8, 5.4], 41.0);
    l.hull([0.0, 0.0, -2.0], [2.0, 2.0, 12.0], 31.0);
    l.hull([0.0, 7.4, -4.0], [2.4, 1.2, 3.6], 53.0);
    l.hull([0.0, 0.0, 15.0], [4.8, 4.8, 5.8], 43.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -20.6, [2.4, 1.9, 1.8]),
            (K::Quarters, -16.4, [2.4, 1.9, 1.6]),
            (K::Magazine, -6.0, [1.4, 1.4, 2.6]),
            (K::Engineering, 11.6, [2.9, 2.9, 1.5]),
            (K::Reactor, 16.0, [2.9, 2.9, 3.0]),
            (K::Drive, 24.4, [3.7, 3.7, 3.9]),
        ],
    );
    l.mirrored(K::Tank, [5.0, 0.0, 2.6], [3.0, 3.0, 3.0]);
    l.module(K::Sensors, [-1.8, 5.0, -20.0], [0.7, 1.7, 0.7]);
    l.jets(0.7, &[[4.1, 0.0, -21.0], [5.5, 0.0, 16.4]]);
    l.mirrored(K::Radiator, [9.6, 0.0, 15.6], [4.6, 0.22, 5.0]);
    l.turret(0.0, 8.6, -4.0, 0.75);
    l.launchers(
        3.2,
        [0.0, 0.0, -1.0],
        &[[1.8, -1.6, -25.4], [-1.8, -1.6, -25.4]],
    );
    l.guns([3.4, 0.0, -17.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -2.8, -19.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, 4.8, 17.0], [0.0, 1.0, 0.3]);
    l.pdc([0.0, -4.8, 13.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Anthe,
        "Torre volante",
        58.0,
        arms(Missile::Rebite, Rail::Malho, Cannon::Prego),
    )
    .guns(2.7, 50)
    .missiles(7.0, 8)
}

/// Ore launcher turned gun: the whole ship hangs from four open rails.
pub(super) fn pallene() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -12.0], [2.6, 2.6, 28.0], 72.0);
    l.hull([0.0, -6.0, -4.0], [4.0, 2.8, 8.0], 53.0);
    l.hull([0.0, 0.0, 20.0], [6.0, 6.0, 7.0], 53.0);
    l.rooms(
        -6.0,
        &[
            (K::Bridge, -8.6, [2.8, 1.9, 2.1]),
            (K::Quarters, -4.0, [2.8, 1.9, 1.9]),
            (K::Magazine, 1.0, [2.4, 1.7, 2.0]),
        ],
    );
    l.rooms(
        0.0,
        &[
            (K::Engineering, 15.4, [3.7, 3.7, 1.8]),
            (K::Reactor, 21.0, [3.7, 3.7, 3.8]),
            (K::Drive, 31.6, [4.7, 4.7, 5.0]),
        ],
    );
    l.mirrored(K::Tank, [7.4, 1.0, 3.0], [4.2, 4.2, 4.2]);
    l.module(K::Sensors, [2.4, -10.6, -7.0], [0.8, 1.8, 0.8]);
    l.jets(0.82, &[[3.4, 0.0, -34.0], [6.8, 0.0, 22.0]]);
    l.module(K::Radiator, [0.0, 12.0, 20.6], [0.26, 5.8, 6.4]);
    l.module(K::Radiator, [0.0, -12.0, 20.6], [0.26, 5.8, 6.4]);
    l.keel([0.0, 0.0, -41.6], 40.0, 1.3);
    l.launchers(
        3.8,
        [0.0, 0.0, -1.0],
        &[[2.0, -7.0, -12.8], [-2.0, -7.0, -12.8]],
    );
    l.guns([4.0, -6.0, -3.0], [1.0, -0.2, 0.0]);
    l.pdc([0.0, 2.6, -10.0], [0.0, 1.0, 0.0]);
    l.guns([6.0, 0.0, 17.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, 6.0, 15.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -8.8, -1.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Pallene,
        "Lançador de minério",
        80.0,
        arms(Missile::Arpao, Rail::Bigorna, Cannon::Prego),
    )
    .guns(3.5, 36)
    .missiles(8.0, 8)
}

/// Crane ship: turrets where the hooks used to hang, one high to port, one low to starboard.
pub(super) fn narvi() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -38.0], [5.4, 4.6, 8.0], 60.0);
    l.hull([0.0, 0.0, -4.0], [3.0, 3.0, 27.0], 46.0);
    l.hull([-10.6, 6.0, -12.0], [3.4, 2.6, 5.4], 70.0);
    l.hull([10.6, -6.0, 4.0], [3.4, 2.6, 5.4], 70.0);
    l.hull([0.0, 0.0, 30.0], [7.4, 7.4, 8.4], 62.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -41.0, [3.8, 3.1, 2.8]),
            (K::Quarters, -34.6, [3.8, 3.1, 2.7]),
            (K::Magazine, -14.0, [2.1, 2.1, 4.4]),
            (K::Engineering, 25.0, [4.4, 4.4, 2.2]),
            (K::Reactor, 31.4, [4.6, 4.6, 4.6]),
            (K::Drive, 44.0, [5.8, 5.8, 6.0]),
        ],
    );
    l.module(K::Tank, [9.4, 5.0, -12.0], [4.8, 4.8, 4.8]);
    l.module(K::Tank, [-9.4, -5.0, 4.0], [4.8, 4.8, 4.8]);
    l.module(K::Sensors, [2.0, 7.4, -36.0], [1.0, 2.4, 1.0]);
    l.jets(0.95, &[[6.3, 0.0, -42.0], [8.3, 0.0, 33.0]]);
    l.module(K::Radiator, [0.0, 14.6, 31.0], [0.3, 7.0, 7.6]);
    l.module(K::Radiator, [0.0, -14.6, 31.0], [0.3, 7.0, 7.6]);
    l.turret(-10.6, 8.6, -12.0, 0.95);
    l.turret(10.6, -8.6, 4.0, 0.95);
    l.launchers(
        4.8,
        [0.0, 0.0, -1.0],
        &[[3.2, 0.0, -46.8], [-3.2, 0.0, -46.8]],
    );
    l.guns([5.4, 0.0, -35.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -4.6, -38.0], [0.0, -1.0, 0.0]);
    l.pdc([-14.0, 6.0, -11.0], [-1.0, 0.0, 0.0]);
    l.pdc([14.0, -6.0, 5.0], [1.0, 0.0, 0.0]);
    l.guns([7.4, 0.0, 27.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -7.4, 24.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Narvi,
        "Guindaste de guerra",
        100.0,
        arms(Missile::Arpao, Rail::Malho, Cannon::Prego),
    )
    .guns(2.9, 90)
    .missiles(8.0, 12)
}

/// Siege driver: a coilgun fed from an ore hopper hanging off one side.
pub(super) fn kiviuq() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 3.0, -20.0], [3.4, 3.4, 40.0], 101.0);
    l.hull([0.0, -5.0, -26.0], [5.0, 3.8, 11.0], 70.0);
    l.hull([10.0, 0.0, 6.0], [5.0, 7.0, 9.0], 72.0);
    l.hull([0.0, 0.0, 37.0], [9.0, 9.0, 10.0], 74.0);
    l.hull([0.0, 0.0, 14.0], [3.4, 3.4, 14.0], 53.0);
    l.rooms(
        -5.0,
        &[
            (K::Bridge, -32.0, [3.6, 2.6, 3.0]),
            (K::Quarters, -25.0, [3.6, 2.6, 3.0]),
            (K::Magazine, -18.4, [3.2, 2.3, 2.6]),
        ],
    );
    l.rooms(
        0.0,
        &[
            (K::Engineering, 31.0, [5.2, 5.2, 2.6]),
            (K::Reactor, 38.6, [5.4, 5.4, 5.4]),
            (K::Drive, 54.0, [6.8, 6.8, 7.2]),
        ],
    );
    l.module(K::Tank, [-9.4, 1.0, 14.0], [5.6, 5.6, 5.6]);
    l.module(K::Tank, [-9.4, 1.0, 1.0], [5.6, 5.6, 5.6]);
    l.module(K::Sensors, [2.6, -12.0, -28.0], [1.2, 2.8, 1.2]);
    l.jets(1.08, &[[6.0, -5.0, -33.0], [10.0, 0.0, 40.0]]);
    l.module(K::Radiator, [0.0, 17.4, 38.0], [0.34, 8.0, 9.0]);
    l.module(K::Radiator, [0.0, -17.4, 38.0], [0.34, 8.0, 9.0]);
    l.keel([0.0, 3.0, -61.6], 62.0, 2.0);
    l.turret(10.0, 7.0, 4.0, 0.9);
    l.launchers(
        5.0,
        [0.0, 0.0, -1.0],
        &[[3.0, -6.0, -37.8], [-3.0, -6.0, -37.8]],
    );
    l.guns([5.0, -5.0, -24.0], [1.0, -0.2, 0.0]);
    l.pdc([0.0, 6.4, -30.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -8.8, -22.0], [0.0, -1.0, 0.0]);
    l.pdc([15.0, 0.0, 6.0], [1.0, 0.0, 0.0]);
    l.pdc([10.0, -7.0, 8.0], [0.0, -1.0, 0.0]);
    l.guns([9.0, 0.0, 33.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -9.0, 32.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Kiviuq,
        "Canhão de cerco",
        124.0,
        arms(Missile::Arpao, Rail::Bigorna, Cannon::Prego),
    )
    .guns(3.4, 60)
    .missiles(8.0, 12)
    .engines(1.15, 1.15)
}

/// Trident of girders with a heavy turret on every prong.
pub(super) fn skathi() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -60.0], [8.0, 7.0, 13.0], 103.0);
    l.hull([0.0, 0.0, -10.0], [5.0, 5.0, 38.0], 64.0);
    l.hull([20.0, 0.0, -32.0], [5.4, 5.0, 11.0], 103.0);
    l.hull([-20.0, 0.0, -32.0], [5.4, 5.0, 11.0], 103.0);
    l.hull([0.0, 0.0, -4.0], [22.0, 3.0, 4.6], 75.0);
    l.hull([0.0, 0.0, 48.0], [12.0, 12.0, 15.0], 90.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -64.0, [5.6, 4.6, 4.2]),
            (K::Quarters, -53.0, [5.6, 4.6, 5.0]),
            (K::Magazine, -26.0, [3.6, 3.6, 7.0]),
            (K::Engineering, 38.6, [7.0, 7.0, 3.8]),
            (K::Reactor, 50.0, [7.4, 7.4, 7.6]),
            (K::Drive, 73.0, [9.4, 9.4, 10.0]),
        ],
    );
    l.mirrored(K::Tank, [11.4, 0.0, 16.0], [7.0, 7.0, 7.0]);
    l.module(K::Tank, [0.0, 11.4, 16.0], [7.0, 7.0, 7.0]);
    l.module(K::Tank, [0.0, -11.4, 16.0], [7.0, 7.0, 7.0]);
    l.module(K::Sensors, [5.0, 11.4, -56.0], [1.7, 4.4, 1.7]);
    l.jets(1.32, &[[9.2, 0.0, -68.0], [13.3, 5.0, 54.0]]);
    l.mirrored(K::Radiator, [22.0, 0.0, 50.0], [9.4, 0.44, 13.0]);
    l.module(K::Radiator, [0.0, -22.0, 50.0], [0.44, 9.4, 13.0]);
    l.turret(20.0, 5.0, -32.0, 1.2);
    l.turret(-20.0, 5.0, -32.0, 1.2);
    l.turret(0.0, -7.0, -60.0, 1.2);
    l.launchers(
        6.0,
        [0.0, 0.0, -1.0],
        &[[5.0, 0.0, -73.8], [-5.0, 0.0, -73.8], [0.0, 3.6, -73.8]],
    );
    l.guns([25.4, 0.0, -34.0], [1.0, 0.0, 0.0]);
    l.guns([20.0, -5.0, -34.0], [0.0, -1.0, 0.0]);
    l.guns([8.0, 0.0, -56.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, 7.0, -64.0], [0.0, 1.0, 0.0]);
    l.guns([8.4, 8.4, 42.0], [1.0, 1.0, 0.0]);
    l.guns([8.4, -8.4, 42.0], [1.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Skathi,
        "Tridente de artilharia",
        166.0,
        arms(Missile::Broca, Rail::Bigorna, Cannon::Marrao),
    )
    .guns(4.3, 130)
    .missiles(9.0, 18)
}

/// The mountain gun: the largest calibre in the system, and a ship to carry it.
pub(super) fn fornjot() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -40.0], [6.4, 6.4, 54.0], 180.0);
    l.hull([0.0, 12.4, -36.0], [9.0, 5.6, 18.0], 125.0);
    l.hull([0.0, 0.0, -6.0], [16.0, 16.0, 5.0], 156.0);
    l.hull([0.0, 0.0, 26.0], [7.0, 7.0, 28.0], 101.0);
    l.hull([0.0, 0.0, 66.0], [14.0, 14.0, 14.0], 125.0);
    l.rooms(
        12.4,
        &[
            (K::Bridge, -46.0, [6.4, 3.8, 4.4]),
            (K::Quarters, -34.0, [6.6, 3.8, 5.6]),
        ],
    );
    l.module(K::Magazine, [0.0, -9.8, -6.0], [7.0, 3.6, 3.4]);
    l.rooms(
        0.0,
        &[
            (K::Engineering, 56.4, [8.4, 8.4, 3.8]),
            (K::Reactor, 68.0, [8.4, 8.4, 8.4]),
        ],
    );
    l.mirrored(K::Drive, [7.8, 0.0, 88.0], [7.2, 7.2, 8.6]);
    for (x, y) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        l.module(K::Tank, [x * 11.6, y * 11.6, 22.0], [8.0, 8.0, 8.0]);
    }
    l.module(K::Sensors, [5.4, 23.0, -36.0], [2.0, 5.0, 2.0]);
    l.jets(1.5, &[[10.2, 12.4, -50.0], [15.4, 7.0, 72.0]]);
    l.mirrored(K::Radiator, [26.0, 0.0, 66.0], [11.0, 0.48, 14.0]);
    l.module(K::Radiator, [0.0, -26.0, 66.0], [0.48, 11.0, 14.0]);
    l.keel([0.0, 0.0, -96.0], 92.0, 2.8);
    l.turret(0.0, -16.0, -6.0, 1.3);
    l.turret(0.0, 14.0, 62.0, 1.3);
    l.launchers(
        6.0,
        [0.0, 0.0, -1.0],
        &[
            [5.0, 12.4, -54.8],
            [-5.0, 12.4, -54.8],
            [11.0, 0.0, -11.8],
            [-11.0, 0.0, -11.8],
        ],
    );
    l.guns([9.0, 12.4, -34.0], [1.0, 0.2, 0.0]);
    l.guns([6.4, -2.0, -60.0], [1.0, -0.3, 0.0]);
    l.guns([16.0, 0.0, -6.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -6.4, -50.0], [0.0, -1.0, 0.0]);
    l.guns([14.0, 0.0, 60.0], [1.0, 0.0, 0.0]);
    l.guns([10.0, -14.0, 62.0], [0.3, -1.0, 0.0]);
    l.launch(
        ShipClass::Fornjot,
        "Canhão da montanha",
        192.0,
        arms(Missile::Broca, Rail::Bigorna, Cannon::Marrao),
    )
    .guns(2.8, 150)
    .missiles(10.0, 24)
}

/// Container ship that kept the containers and changed what is inside.
pub(super) fn paaliaq() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.8, -32.0], [4.6, 4.0, 6.0], 34.0);
    l.hull([0.0, 0.0, -2.0], [2.2, 2.2, 25.0], 25.0);
    for z in [-15.0, 2.0] {
        l.hull([7.0, 0.0, z], [3.4, 6.0, 7.4], 36.0);
        l.hull([-7.0, 0.0, z], [3.4, 6.0, 7.4], 36.0);
        l.mirrored(K::Magazine, [7.0, 0.0, z + 2.0], [2.2, 4.0, 3.0]);
    }
    l.hull([0.0, 0.0, 24.0], [6.0, 6.0, 7.6], 34.0);
    l.module(K::Bridge, [0.0, 1.0, -34.0], [3.2, 2.6, 2.4]);
    l.module(K::Quarters, [0.0, 0.8, -28.6], [3.2, 2.6, 2.0]);
    l.rooms(
        0.0,
        &[
            (K::Engineering, 19.4, [3.6, 3.6, 1.8]),
            (K::Reactor, 25.0, [3.7, 3.7, 3.8]),
            (K::Drive, 35.6, [4.6, 4.6, 5.0]),
        ],
    );
    l.module(K::Tank, [0.0, 7.4, 5.0], [3.8, 3.8, 3.8]);
    l.module(K::Tank, [0.0, -7.4, 5.0], [3.8, 3.8, 3.8]);
    l.module(K::Sensors, [-2.0, 6.8, -31.0], [0.9, 2.1, 0.9]);
    l.jets(0.85, &[[5.4, 0.8, -34.0], [6.8, 0.0, 27.0]]);
    l.mirrored(K::Radiator, [12.0, 0.0, 25.0], [5.4, 0.26, 6.6]);
    l.turret(0.0, -3.2, -32.0, 0.65);
    for x in [7.0, -7.0] {
        for y in [3.6, 0.0, -3.6] {
            l.launchers(5.0, [0.0, 0.0, -1.0], &[[x, y, -23.0]]);
        }
    }
    l.guns([10.4, 0.0, -15.0], [1.0, 0.0, 0.0]);
    l.guns([10.4, 0.0, 2.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, 6.0, 22.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -6.0, 22.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Paaliaq,
        "Porta-contêineres armado",
        82.0,
        arms(Missile::Cascalho, Rail::Pua, Cannon::Prego),
    )
    .guns(11.2, 26)
    .missiles(12.0, 42)
}

/// Rotary silos: three drums of missiles abreast, turning like the cylinders of a press.
pub(super) fn tarvos() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 1.0, -50.0], [6.4, 5.4, 9.0], 52.0);
    l.hull([0.0, 0.0, -6.0], [3.4, 3.4, 36.0], 37.0);
    for (x, y) in [(13.0, 0.0), (-13.0, 0.0), (0.0, -12.0)] {
        l.hull([x, y, -12.0], [6.0, 6.0, 15.0], 54.0);
        l.module(K::Magazine, [x, y, -6.0], [4.0, 4.0, 6.4]);
        for spot in 0..4 {
            let (sin, cos) = ((f64::from(spot) + 0.5) * std::f64::consts::FRAC_PI_2).sin_cos();
            l.launchers(
                6.0,
                [0.0, 0.0, -1.0],
                &[[x + cos * 3.4, y + sin * 3.4, -27.8]],
            );
        }
    }
    l.hull([0.0, 0.0, 36.0], [9.0, 9.0, 11.0], 54.0);
    l.module(K::Bridge, [0.0, 1.4, -52.0], [4.4, 3.5, 3.4]);
    l.module(K::Quarters, [0.0, 1.0, -44.6], [4.4, 3.5, 3.0]);
    l.rooms(
        0.0,
        &[
            (K::Engineering, 29.4, [5.2, 5.2, 2.6]),
            (K::Reactor, 37.4, [5.6, 5.6, 5.6]),
            (K::Drive, 54.0, [7.0, 7.0, 8.0]),
        ],
    );
    l.mirrored(K::Tank, [9.0, 0.0, 14.0], [5.4, 5.4, 5.4]);
    l.module(K::Tank, [0.0, 9.0, 8.0], [5.4, 5.4, 5.4]);
    l.module(K::Sensors, [3.0, 9.4, -48.0], [1.2, 3.0, 1.2]);
    l.jets(1.08, &[[7.4, 1.0, -53.0], [10.0, 0.0, 40.0]]);
    l.module(K::Radiator, [0.0, 17.6, 37.0], [0.34, 8.2, 10.0]);
    l.module(K::Radiator, [0.0, -17.6, 37.0], [0.34, 8.2, 10.0]);
    l.turret(0.0, 6.4, -50.0, 0.85);
    l.guns([19.0, 0.0, -14.0], [1.0, 0.0, 0.0]);
    l.guns([13.0, 6.0, -6.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -18.0, -12.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, -4.4, -50.0], [0.0, -1.0, 0.0]);
    l.guns([9.0, 0.0, 32.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, 9.0, 29.0], [0.0, 1.0, 0.0]);
    l.launch(
        ShipClass::Tarvos,
        "Lança-mísseis rotativo",
        124.0,
        arms(Missile::Marreta, Rail::Malho, Cannon::Lixa),
    )
    .guns(8.2, 50)
    .missiles(16.0, 54)
}

/// Hollow rock: a small moon with tubes drilled through it and engines on the back.
pub(super) fn ymir() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -38.0], [27.0, 24.0, 36.0], 310.0);
    l.hull([0.0, 0.0, 14.0], [8.0, 8.0, 20.0], 91.0);
    l.hull([0.0, 0.0, 52.0], [14.0, 14.0, 18.0], 115.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -40.0, [6.4, 5.4, 4.4]),
            (K::Quarters, -26.0, [7.4, 5.8, 6.0]),
            (K::Engineering, 12.0, [5.4, 5.4, 4.4]),
            (K::Reactor, 50.0, [8.2, 8.2, 8.4]),
        ],
    );
    l.mirrored(K::Magazine, [15.0, 0.0, -32.0], [5.0, 7.0, 9.0]);
    l.mirrored(K::Drive, [8.0, 0.0, 78.0], [7.0, 7.0, 10.0]);
    l.mirrored(K::Tank, [14.0, 0.0, 16.0], [7.6, 7.6, 7.6]);
    l.module(K::Tank, [0.0, 14.0, 16.0], [7.6, 7.6, 7.6]);
    l.module(K::Tank, [0.0, -14.0, 16.0], [7.6, 7.6, 7.6]);
    l.module(K::Sensors, [6.0, 28.0, -30.0], [2.2, 5.0, 2.2]);
    l.jets(1.45, &[[27.0, 4.0, -34.0], [15.4, 6.0, 58.0]]);
    l.module(K::Radiator, [0.0, 26.0, 52.0], [0.48, 11.0, 16.0]);
    l.module(K::Radiator, [0.0, -26.0, 52.0], [0.48, 11.0, 16.0]);
    l.mirrored(K::Radiator, [26.0, 0.0, 52.0], [11.0, 0.48, 16.0]);
    l.turret(-8.0, 23.0, -44.0, 1.15);
    l.turret(4.0, -23.0, -40.0, 1.15);
    for x in [-15.0, -5.0, 5.0, 15.0] {
        l.launchers(9.0, [0.0, 0.0, -1.0], &[[x, 6.0, -72.6], [x, -6.0, -72.6]]);
    }
    l.launchers(
        9.0,
        [0.0, 0.0, -1.0],
        &[[10.0, 0.0, -73.6], [-10.0, 0.0, -73.6]],
    );
    l.guns([26.0, 0.0, -44.0], [1.0, 0.0, 0.0]);
    l.guns([25.0, -8.0, -20.0], [1.0, -0.4, 0.0]);
    l.guns([14.0, 21.0, -20.0], [0.4, 1.0, 0.0]);
    l.guns([14.0, -21.0, -56.0], [0.4, -1.0, 0.0]);
    l.guns([10.0, 14.0, 44.0], [0.3, 1.0, 0.0]);
    l.guns([10.0, -14.0, 44.0], [0.3, -1.0, 0.0]);
    l.launch(
        ShipClass::Ymir,
        "Rocha oca",
        178.0,
        arms(Missile::Cascalho, Rail::Malho, Cannon::Lixa),
    )
    .guns(4.7, 80)
    .missiles(20.0, 80)
    .engines(0.9, 0.85)
}

/// The wolf: racks of missiles hang from a long gantry like the ribs of something starved.
pub(super) fn fenrir() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 2.0, -86.0], [10.0, 8.0, 14.0], 132.0);
    l.hull([0.0, 4.0, -14.0], [5.6, 5.6, 60.0], 91.0);
    for z in [-56.0, -34.0, -12.0, 10.0] {
        for x in [16.0, -16.0] {
            l.hull([x, -3.0, z], [6.0, 9.0, 7.4], 115.0);
            l.launchers(
                7.0,
                [x, 0.0, 0.0],
                &[
                    [x + x.signum() * 6.6, 3.0, z - 4.0],
                    [x + x.signum() * 6.6, 3.0, z + 4.0],
                    [x + x.signum() * 6.6, -9.0, z],
                ],
            );
            l.pdc([x + x.signum() * 6.0, -3.0, z], [x, 0.0, 0.0]);
        }
        l.mirrored(K::Magazine, [16.0, -3.0, z + 1.6], [3.8, 5.6, 3.6]);
    }
    l.hull([0.0, 0.0, 62.0], [15.0, 15.0, 17.0], 125.0);
    l.module(K::Bridge, [0.0, 2.6, -90.0], [6.8, 5.2, 4.8]);
    l.module(K::Quarters, [0.0, 2.0, -78.6], [6.8, 5.2, 4.8]);
    l.rooms(
        0.0,
        &[
            (K::Engineering, 50.6, [8.6, 8.6, 3.8]),
            (K::Reactor, 63.0, [8.8, 8.8, 8.8]),
            (K::Drive, 91.0, [12.0, 12.0, 12.6]),
        ],
    );
    l.mirrored(K::Tank, [13.0, 6.0, 32.0], [8.0, 8.0, 8.0]);
    l.module(K::Tank, [0.0, -9.0, 32.0], [8.0, 8.0, 8.0]);
    l.module(K::Sensors, [5.0, 15.0, -82.0], [2.2, 5.4, 2.2]);
    l.jets(1.6, &[[11.6, 2.0, -92.0], [16.6, 7.0, 70.0]]);
    l.module(K::Radiator, [0.0, 27.0, 62.0], [0.5, 12.0, 16.0]);
    l.module(K::Radiator, [0.0, -27.0, 62.0], [0.5, 12.0, 16.0]);
    l.mirrored(K::Radiator, [27.0, 0.0, 62.0], [12.0, 0.5, 16.0]);
    l.turret(0.0, -6.0, -86.0, 1.2);
    l.turret(0.0, 9.6, -46.0, 1.2);
    l.turret(0.0, 9.6, -4.0, 1.2);
    l.guns([10.0, 0.0, -84.0], [1.0, -0.2, 0.0]);
    l.pdc([0.0, 10.0, -92.0], [0.0, 1.0, 0.0]);
    l.guns([10.6, 10.6, 54.0], [1.0, 1.0, 0.0]);
    l.guns([10.6, -10.6, 54.0], [1.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Fenrir,
        "Nave-matilha",
        206.0,
        arms(Missile::Picareta, Rail::Malho, Cannon::Lixa),
    )
    .guns(3.5, 120)
    .missiles(24.0, 120)
}

/// Runabout: a cab, a ladder of girders and whatever fitted between them.
pub(super) fn pandora() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.4, -15.0], [3.0, 2.8, 4.8], 34.0);
    l.hull([2.6, 0.0, 0.0], [1.1, 1.8, 10.4], 26.0);
    l.hull([-2.6, 0.0, 0.0], [1.1, 1.8, 10.4], 26.0);
    l.hull([0.0, 0.0, 12.6], [4.6, 3.8, 4.6], 32.0);
    l.module(K::Bridge, [0.0, 0.8, -16.6], [2.0, 1.8, 1.7]);
    l.module(K::Quarters, [0.0, 0.4, -12.8], [2.0, 1.8, 1.4]);
    l.module(K::Magazine, [-2.6, 0.0, -4.0], [0.8, 1.3, 2.2]);
    l.rooms(
        0.0,
        &[
            (K::Engineering, 9.6, [2.6, 2.4, 1.1]),
            (K::Reactor, 13.2, [2.5, 2.5, 2.4]),
            (K::Drive, 19.8, [3.1, 3.1, 3.1]),
        ],
    );
    l.module(K::Tank, [0.0, 4.6, 1.0], [2.8, 2.8, 2.8]);
    l.module(K::Tank, [0.0, -4.6, 1.0], [2.8, 2.8, 2.8]);
    l.module(K::Sensors, [-1.6, 4.6, -14.0], [0.6, 1.4, 0.6]);
    l.jets(0.62, &[[3.7, 0.4, -16.8], [5.3, 0.0, 13.6]]);
    l.mirrored(K::Radiator, [8.8, 0.0, 12.0], [3.6, 0.2, 4.0]);
    l.keel([1.6, -2.8, -21.0], 10.0, 0.6);
    l.launchers(3.0, [0.0, 0.0, -1.0], &[[-1.6, -2.8, -18.6]]);
    l.guns([3.7, 0.0, 2.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, 3.2, -12.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, 3.8, 13.0], [0.0, 1.0, 0.2]);
    l.pdc([0.0, -3.8, 13.0], [0.0, -1.0, 0.2]);
    l.launch(
        ShipClass::Pandora,
        "Lancha remendada",
        46.0,
        arms(Missile::Rebite, Rail::Pua, Cannon::Prego),
    )
    .guns(5.5, 30)
    .missiles(6.0, 8)
}

/// A round habitat on a tug's back half: the crew lives in the ball.
pub(super) fn albiorix() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -20.0], [6.4, 6.4, 6.4], 49.0);
    l.hull([0.0, 0.0, -3.0], [2.4, 2.4, 11.0], 33.0);
    l.hull([0.0, 0.0, 16.4], [5.2, 5.2, 6.8], 42.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -22.4, [3.0, 2.8, 2.0]),
            (K::Quarters, -17.8, [3.2, 3.0, 1.9]),
            (K::Magazine, -7.0, [1.7, 1.7, 2.8]),
            (K::Engineering, 12.4, [3.2, 3.2, 1.7]),
            (K::Reactor, 17.8, [3.3, 3.3, 3.4]),
            (K::Drive, 27.4, [4.2, 4.2, 4.4]),
        ],
    );
    l.mirrored(K::Tank, [5.8, 0.0, 2.6], [3.4, 3.4, 3.4]);
    l.module(K::Sensors, [0.0, 8.4, -19.0], [0.8, 1.8, 0.8]);
    l.jets(0.74, &[[7.0, 0.0, -20.0], [5.9, 0.0, 18.6]]);
    l.module(K::Radiator, [0.0, 10.6, 17.0], [0.24, 5.2, 5.6]);
    l.module(K::Radiator, [0.0, -10.6, 17.0], [0.24, 5.2, 5.6]);
    l.keel([0.0, -7.4, -28.0], 16.0, 0.8);
    l.launchers(
        3.8,
        [0.0, 0.0, -1.0],
        &[[3.4, 3.4, -25.4], [-3.4, 3.4, -25.4]],
    );
    l.guns([4.7, 4.7, -20.0], [1.0, 1.0, 0.0]);
    l.guns([4.7, -4.7, -20.0], [1.0, -1.0, 0.0]);
    l.guns([5.2, 0.0, 14.0], [1.0, 0.0, 0.0]);
    l.launch(
        ShipClass::Albiorix,
        "Corveta de milícia",
        64.0,
        arms(Missile::Arpao, Rail::Malho, Cannon::Prego),
    )
    .guns(4.5, 40)
    .missiles(6.0, 14)
}

/// Refinery: columns, spheres and pipes, all of it now painted in the Front's colours.
pub(super) fn siarnaq() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -33.0], [5.4, 4.6, 6.4], 57.0);
    l.hull([0.0, 0.0, -4.0], [3.0, 3.0, 23.0], 43.0);
    for (x, z) in [(6.4, -13.0), (-6.4, -13.0), (6.4, 3.0), (-6.4, 3.0)] {
        l.hull([x, 1.0, z], [2.6, 9.0, 2.6], 48.0);
    }
    l.hull([0.0, 0.0, 26.0], [7.0, 7.0, 8.0], 57.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -35.4, [3.7, 3.0, 2.5]),
            (K::Quarters, -29.8, [3.7, 3.0, 2.3]),
            (K::Magazine, -15.0, [2.1, 2.1, 4.0]),
            (K::Engineering, 21.4, [4.2, 4.2, 2.0]),
            (K::Reactor, 27.4, [4.3, 4.3, 4.4]),
            (K::Drive, 38.8, [5.4, 5.4, 5.6]),
        ],
    );
    l.module(K::Tank, [0.0, -8.6, -5.0], [5.0, 5.0, 5.0]);
    l.module(K::Tank, [0.0, 8.6, -5.0], [4.4, 4.4, 4.4]);
    l.module(K::Sensors, [-2.4, 7.0, -33.0], [1.0, 2.4, 1.0]);
    l.jets(0.9, &[[6.3, 0.0, -36.0], [7.9, 0.0, 29.0]]);
    l.mirrored(K::Radiator, [14.0, 0.0, 27.0], [6.4, 0.3, 7.0]);
    l.turret(0.0, -4.6, -32.0, 0.8);
    l.launchers(
        4.4,
        [0.0, 0.0, -1.0],
        &[[3.4, 0.0, -40.2], [-3.4, 0.0, -40.2], [0.0, 2.6, -40.2]],
    );
    l.guns([9.0, 4.0, -13.0], [1.0, 0.0, 0.0]);
    l.guns([9.0, -4.0, 3.0], [1.0, 0.0, 0.0]);
    l.guns([6.4, 10.0, 3.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, 7.0, 24.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -7.0, 24.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Siarnaq,
        "Refinaria armada",
        88.0,
        arms(Missile::Arpao, Rail::Malho, Cannon::Prego),
    )
    .guns(4.0, 60)
    .missiles(7.0, 20)
}

/// Ferry: a wide flat deck where the cargo is guns.
pub(super) fn erriapus() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -10.0], [15.0, 2.6, 28.0], 74.0);
    l.hull([0.0, 5.4, -28.0], [6.0, 2.9, 6.0], 65.0);
    l.hull([0.0, -5.0, -2.0], [7.0, 2.6, 14.0], 65.0);
    l.hull([0.0, 0.0, 30.0], [9.4, 6.4, 12.0], 67.0);
    l.module(K::Bridge, [0.0, 5.6, -29.0], [4.0, 1.9, 2.8]);
    l.module(K::Quarters, [0.0, -5.0, -9.0], [4.8, 1.7, 3.6]);
    l.module(K::Magazine, [0.0, -5.0, 3.0], [4.8, 1.6, 4.0]);
    l.rooms(
        0.0,
        &[
            (K::Engineering, 21.4, [5.0, 4.2, 2.4]),
            (K::Reactor, 30.0, [5.0, 4.8, 5.0]),
        ],
    );
    l.mirrored(K::Drive, [5.6, 0.0, 47.0], [4.8, 4.8, 6.0]);
    l.mirrored(K::Tank, [13.4, 0.0, 24.0], [4.2, 4.2, 4.2]);
    l.mirrored(K::Tank, [13.4, -6.6, -2.0], [4.2, 4.2, 4.2]);
    l.module(K::Sensors, [3.0, 11.0, -27.0], [1.1, 2.8, 1.1]);
    l.jets(1.0, &[[15.8, 0.0, -34.0], [10.3, 0.0, 36.0]]);
    l.module(K::Radiator, [0.0, 13.6, 31.0], [0.32, 7.0, 10.0]);
    l.module(K::Radiator, [0.0, -13.6, 31.0], [0.32, 7.0, 10.0]);
    l.turret(-8.0, 2.6, -8.0, 0.9);
    l.turret(8.0, 2.6, 8.0, 0.9);
    l.launchers(
        5.0,
        [0.0, 0.0, -1.0],
        &[
            [9.0, 0.0, -38.8],
            [-9.0, 0.0, -38.8],
            [12.4, 0.0, -38.8],
            [-12.4, 0.0, -38.8],
        ],
    );
    l.guns([15.0, 0.0, -20.0], [1.0, 0.0, 0.0]);
    l.guns([15.0, 0.0, 6.0], [1.0, 0.0, 0.0]);
    l.guns([11.0, -2.6, -26.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, 2.6, 0.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, 6.4, 24.0], [0.0, 1.0, 0.0]);
    l.launch(
        ShipClass::Erriapus,
        "Balsa de guerra",
        106.0,
        arms(Missile::Broca, Rail::Malho, Cannon::Prego),
    )
    .guns(3.2, 76)
    .missiles(8.0, 22)
}

/// Requisitioned liner: the long gallery of windows survived; the ballroom is a magazine.
pub(super) fn dione() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -20.0], [8.0, 8.0, 42.0], 79.0);
    l.hull([0.0, 9.6, -24.0], [4.0, 2.4, 20.0], 72.0);
    l.hull([0.0, 0.0, 30.0], [5.0, 5.0, 9.0], 67.0);
    l.hull([0.0, 0.0, 45.0], [9.6, 9.6, 8.0], 77.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -53.0, [4.8, 4.4, 3.4]),
            (K::Quarters, -38.0, [5.6, 5.2, 7.0]),
            (K::Magazine, -16.0, [5.0, 4.4, 6.0]),
            (K::Engineering, 28.0, [3.4, 3.4, 3.4]),
            (K::Reactor, 45.0, [5.8, 5.8, 5.8]),
            (K::Drive, 61.0, [7.6, 7.6, 7.6]),
        ],
    );
    l.mirrored(K::Tank, [11.0, 0.0, 29.0], [5.6, 5.6, 5.6]);
    l.module(K::Tank, [0.0, -11.0, 29.0], [5.6, 5.6, 5.6]);
    l.module(K::Sensors, [0.0, 15.4, -34.0], [1.3, 3.4, 1.3]);
    l.jets(1.12, &[[8.9, 0.0, -56.0], [10.6, 0.0, 48.0]]);
    l.module(K::Radiator, [0.0, 18.4, 45.0], [0.36, 8.4, 9.4]);
    l.mirrored(K::Radiator, [18.4, 0.0, 47.0], [8.4, 0.36, 8.6]);
    l.turret(0.0, 8.0, -50.0, 1.0);
    l.turret(0.0, -8.0, -40.0, 1.0);
    l.turret(0.0, -8.0, -2.0, 1.0);
    l.launchers(
        5.4,
        [0.0, 0.0, -1.0],
        &[
            [4.0, 3.6, -62.8],
            [-4.0, 3.6, -62.8],
            [4.0, -3.6, -62.8],
            [-4.0, -3.6, -62.8],
        ],
    );
    for z in [-46.0, -26.0, -6.0, 14.0] {
        l.guns([8.0, 0.0, z], [1.0, 0.0, 0.0]);
    }
    l.pdc([0.0, 12.0, -14.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, 8.0, 12.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -9.6, 42.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Dione,
        "Transatlântico requisitado",
        132.0,
        arms(Missile::Broca, Rail::Malho, Cannon::Prego),
    )
    .guns(3.2, 96)
    .missiles(8.0, 28)
}

/// Dry dock that learned to move: a hull lies inside the frame and never leaves it.
pub(super) fn ijiraq() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -20.0], [8.6, 8.0, 48.0], 98.0);
    for (x, y) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        l.hull([x * 18.0, y * 16.0, -12.0], [2.2, 2.2, 46.0], 87.0);
    }
    l.hull([0.0, 0.0, 46.0], [14.0, 13.0, 14.0], 96.0);
    // Crossbeams of the dock: thin, but a slug would still wreck one.
    for z in [-56.0, -34.0, -12.0, 10.0, 32.0] {
        for side in [1.0, -1.0] {
            l.hull([0.0, side * 16.0, z], [16.0, 0.9, 0.9], 20.0);
            l.hull([side * 18.0, 0.0, z], [0.9, 14.0, 0.9], 20.0);
        }
    }
    l.rooms(
        0.0,
        &[
            (K::Bridge, -60.0, [5.4, 4.6, 4.0]),
            (K::Quarters, -46.0, [6.0, 5.2, 6.0]),
            (K::Magazine, -26.0, [5.6, 4.8, 7.0]),
            (K::Engineering, 14.0, [5.8, 5.4, 4.0]),
            (K::Reactor, 46.0, [7.4, 7.4, 7.6]),
        ],
    );
    l.mirrored(K::Drive, [7.4, 0.0, 69.0], [6.8, 6.8, 9.0]);
    l.mirrored(K::Tank, [18.0, 0.0, 10.0], [6.6, 6.6, 6.6]);
    l.mirrored(K::Tank, [18.0, 0.0, -10.0], [6.6, 6.6, 6.6]);
    l.module(K::Sensors, [0.0, 12.0, -56.0], [1.7, 4.0, 1.7]);
    l.jets(1.25, &[[9.8, 0.0, -64.0], [15.2, 6.0, 52.0]]);
    l.module(K::Radiator, [0.0, 23.0, 46.0], [0.42, 9.6, 13.0]);
    l.module(K::Radiator, [0.0, -23.0, 46.0], [0.42, 9.6, 13.0]);
    l.turret(0.0, 8.0, -36.0, 1.1);
    l.turret(0.0, -8.0, -46.0, 1.1);
    l.turret(0.0, 8.0, 0.0, 1.1);
    l.launchers(
        6.4,
        [0.0, 0.0, -1.0],
        &[
            [5.0, 0.0, -68.8],
            [-5.0, 0.0, -68.8],
            [18.0, 16.0, -58.8],
            [-18.0, 16.0, -58.8],
            [18.0, -16.0, -58.8],
            [-18.0, -16.0, -58.8],
        ],
    );
    for z in [-44.0, -14.0, 16.0] {
        l.guns([20.2, 16.0, z], [1.0, 0.6, 0.0]);
        l.guns([20.2, -16.0, z], [1.0, -0.6, 0.0]);
    }
    l.pdc([0.0, 13.0, 38.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -13.0, 38.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Ijiraq,
        "Estaleiro de combate",
        156.0,
        arms(Missile::Marreta, Rail::Malho, Cannon::Lixa),
    )
    .guns(5.3, 130)
    .missiles(9.0, 36)
}

/// Foundry: it made the fleet's armour for ten years, and wears what was left over.
pub(super) fn surtur() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -84.0], [14.0, 12.0, 18.0], 221.0);
    l.hull([0.0, 0.0, -30.0], [9.0, 9.0, 38.0], 139.0);
    for (x, z) in [(20.0, -36.0), (-20.0, -36.0), (20.0, 4.0), (-20.0, 4.0)] {
        l.hull([x, 0.0, z], [7.0, 11.0, 13.0], 174.0);
    }
    l.hull([0.0, 0.0, 42.0], [18.0, 16.0, 36.0], 151.0);
    l.hull([0.0, 20.0, 34.0], [7.0, 5.0, 14.0], 135.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -82.0, [8.0, 6.6, 9.0]),
            (K::Quarters, -46.0, [6.4, 6.0, 7.0]),
            (K::Engineering, 16.0, [8.6, 7.4, 5.0]),
            (K::Reactor, 46.0, [9.4, 9.4, 9.6]),
        ],
    );
    l.module(K::Bridge, [0.0, 20.0, 28.0], [4.8, 3.4, 4.6]);
    for (x, y) in [(9.4, 7.6), (-9.4, 7.6), (0.0, -8.4)] {
        l.module(K::Drive, [x, y, 93.0], [8.2, 8.2, 13.0]);
    }
    l.mirrored(K::Tank, [27.0, 0.0, 44.0], [9.0, 9.0, 9.0]);
    l.mirrored(K::Tank, [27.0, 0.0, 66.0], [9.0, 9.0, 9.0]);
    l.module(K::Sensors, [3.0, 30.0, 32.0], [2.4, 5.6, 2.4]);
    l.jets(1.7, &[[15.4, 0.0, -94.0], [19.4, 10.0, 72.0]]);
    l.module(K::Radiator, [0.0, 32.0, 62.0], [0.5, 14.0, 14.0]);
    l.module(K::Radiator, [0.0, -30.0, 46.0], [0.5, 14.0, 24.0]);
    l.turret(0.0, 12.0, -82.0, 1.35);
    l.turret(0.0, -12.0, -82.0, 1.35);
    l.turret(20.0, 11.0, -36.0, 1.35);
    l.turret(-20.0, 11.0, -36.0, 1.35);
    l.launchers(
        7.0,
        [0.0, 0.0, -1.0],
        &[
            [9.0, 0.0, -102.8],
            [-9.0, 0.0, -102.8],
            [4.0, 5.0, -102.8],
            [-4.0, 5.0, -102.8],
            [4.0, -5.0, -102.8],
            [-4.0, -5.0, -102.8],
            [20.0, -4.0, -49.8],
            [-20.0, -4.0, -49.8],
        ],
    );
    for z in [-40.0, 0.0] {
        l.guns([27.0, 4.0, z], [1.0, 0.3, 0.0]);
        l.guns([20.0, -11.0, z], [0.0, -1.0, 0.0]);
    }
    l.guns([14.0, 0.0, -76.0], [1.0, 0.0, 0.0]);
    l.guns([14.0, 16.0, 18.0], [0.3, 1.0, 0.0]);
    l.guns([14.0, -16.0, 22.0], [0.3, -1.0, 0.0]);
    l.launch(
        ShipClass::Surtur,
        "Fundição de guerra",
        214.0,
        arms(Missile::Picareta, Rail::Bigorna, Cannon::Marrao),
    )
    .guns(5.6, 170)
    .missiles(9.0, 60)
}

/// Sledgehammer: a block of mining shield with a small, angry ship behind it.
pub(super) fn loge() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -13.0], [5.0, 4.6, 3.6], 177.0);
    l.hull([0.0, 0.0, -2.0], [2.6, 2.4, 7.8], 37.0);
    l.hull([0.0, 0.0, 9.6], [3.8, 3.8, 4.0], 33.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -7.6, [1.8, 1.6, 1.4]),
            (K::Quarters, -4.4, [1.8, 1.6, 1.3]),
            (K::Magazine, -1.2, [1.6, 1.4, 1.3]),
            (K::Engineering, 7.0, [2.4, 2.4, 1.0]),
            (K::Reactor, 10.4, [2.4, 2.4, 2.3]),
            (K::Drive, 16.4, [2.9, 2.9, 2.9]),
        ],
    );
    l.mirrored(K::Tank, [4.0, 0.0, 1.6], [1.9, 1.9, 1.9]);
    l.module(K::Sensors, [1.0, 3.8, -4.0], [0.5, 1.2, 0.5]);
    l.jets(0.58, &[[5.7, 0.0, -12.0], [4.4, 0.0, 10.4]]);
    l.module(K::Radiator, [0.0, 6.8, 10.0], [0.18, 3.0, 3.4]);
    l.module(K::Radiator, [0.0, -6.8, 10.0], [0.18, 3.0, 3.4]);
    l.keel([0.0, 2.0, -17.6], 7.0, 0.7);
    l.launchers(
        3.0,
        [0.0, 0.0, -1.0],
        &[[2.4, -2.0, -17.2], [-2.4, -2.0, -17.2]],
    );
    l.guns([5.0, 2.4, -13.0], [1.0, 0.3, 0.0]);
    l.pdc([0.0, -4.6, -13.0], [0.0, -1.0, 0.0]);
    l.guns([3.8, 0.0, 7.0], [1.0, 0.0, 0.0]);
    l.launch(
        ShipClass::Loge,
        "Marreta voadora",
        38.0,
        arms(Missile::Rebite, Rail::Britadeira, Cannon::Prego),
    )
    .guns(5.9, 26)
    .missiles(5.0, 8)
    .engines(1.05, 1.05)
}

/// Bulldozer: the plough blade cleared landing fields; now it clears the way.
pub(super) fn hati() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -21.0], [10.0, 5.6, 2.4], 218.0);
    l.hull([0.0, 0.0, -8.0], [4.4, 3.6, 11.0], 53.0);
    l.hull([0.0, 0.0, 12.0], [5.6, 5.0, 8.6], 46.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -15.0, [2.6, 2.0, 2.2]),
            (K::Bridge, -9.4, [2.9, 2.3, 2.0]),
            (K::Quarters, -4.4, [2.9, 2.3, 1.8]),
            (K::Engineering, 6.6, [3.3, 3.0, 1.6]),
            (K::Reactor, 12.4, [3.1, 3.1, 3.3]),
            (K::Drive, 24.0, [3.9, 3.9, 4.2]),
        ],
    );
    l.mirrored(K::Tank, [7.0, 0.0, 4.0], [3.0, 3.0, 3.0]);
    l.module(K::Sensors, [-1.6, 5.4, -8.0], [0.7, 1.8, 0.7]);
    l.jets(0.7, &[[10.7, 0.0, -20.4], [6.3, 0.0, 16.0]]);
    l.module(K::Radiator, [0.0, 9.6, 12.6], [0.22, 4.4, 5.4]);
    l.module(K::Radiator, [0.0, -9.6, 12.6], [0.22, 4.4, 5.4]);
    l.raised_turret(0.0, 3.6, -5.0, 0.72, 2.0);
    l.launchers(
        3.6,
        [0.0, 0.0, -1.0],
        &[[6.0, 0.0, -24.2], [-6.0, 0.0, -24.2]],
    );
    l.guns([10.0, 0.0, -21.0], [1.0, 0.0, 0.0]);
    l.guns([6.0, 5.6, -21.0], [0.0, 1.0, 0.0]);
    l.guns([6.0, -5.6, -21.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, -5.0, 8.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Hati,
        "Escavadeira de assalto",
        56.0,
        arms(Missile::Arpao, Rail::Britadeira, Cannon::Prego),
    )
    .guns(5.9, 40)
    .missiles(6.0, 10)
}

/// Ore crusher: three toothed drums across the bow, spinning or not.
pub(super) fn skoll() -> ShipSpec {
    let mut l = Layout::new();
    for (x, y) in [(0.0, 7.4), (7.0, -4.4), (-7.0, -4.4)] {
        l.hull([x, y, -38.0], [5.4, 5.4, 8.0], 287.0);
    }
    l.hull([0.0, 0.0, -12.0], [6.4, 6.0, 19.0], 93.0);
    l.hull([0.0, 0.0, 24.0], [8.4, 8.4, 13.0], 88.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -24.0, [4.0, 3.4, 4.4]),
            (K::Bridge, -13.0, [4.4, 3.8, 2.9]),
            (K::Quarters, -5.4, [4.4, 3.8, 3.0]),
            (K::Engineering, 15.0, [5.0, 5.0, 2.4]),
            (K::Reactor, 24.6, [5.0, 5.0, 5.2]),
            (K::Drive, 42.4, [6.2, 6.2, 6.6]),
        ],
    );
    l.mirrored(K::Tank, [11.0, 0.0, 4.0], [5.0, 5.0, 5.0]);
    l.module(K::Sensors, [2.4, 8.8, -8.0], [1.1, 2.8, 1.1]);
    l.jets(0.95, &[[7.3, 1.0, -24.0], [9.3, 0.0, 30.0]]);
    l.module(K::Radiator, [0.0, 15.6, 25.0], [0.3, 7.0, 9.0]);
    l.module(K::Radiator, [0.0, -15.6, 25.0], [0.3, 7.0, 9.0]);
    l.turret(0.0, -6.0, -12.0, 0.9);
    l.turret(0.0, 8.4, 20.0, 0.9);
    l.launchers(
        4.6,
        [0.0, 0.0, -1.0],
        &[[6.4, 2.6, -31.8], [-6.4, 2.6, -31.8]],
    );
    l.pdc([0.0, 12.8, -37.0], [0.0, 1.0, 0.0]);
    l.guns([12.4, -4.4, -37.0], [1.0, 0.0, 0.0]);
    l.guns([7.0, -9.8, -37.0], [0.0, -1.0, 0.0]);
    l.guns([6.4, 0.0, -12.0], [1.0, 0.0, 0.0]);
    l.guns([8.4, 0.0, 16.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -8.4, 22.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Skoll,
        "Britadeira de guerra",
        98.0,
        arms(Missile::Broca, Rail::Britadeira, Cannon::Marrao),
    )
    .guns(3.7, 80)
    .missiles(8.0, 14)
}

/// Rock carrier: the holds along the flanks are full of ballast, the cheapest armour there is.
pub(super) fn bestla() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -50.0], [11.0, 10.0, 5.0], 200.0);
    l.hull([0.0, 0.0, -12.0], [6.0, 7.0, 34.0], 86.0);
    for z in [-32.0, -10.0, 12.0] {
        l.hull([12.0, 0.0, z], [5.4, 8.4, 9.6], 209.0);
        l.hull([-12.0, 0.0, z], [5.4, 8.4, 9.6], 209.0);
    }
    l.hull([0.0, 0.0, 36.0], [10.0, 10.0, 13.0], 84.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -34.0, [4.0, 4.4, 6.0]),
            (K::Bridge, -18.0, [4.2, 4.4, 3.4]),
            (K::Quarters, -7.0, [4.2, 4.6, 4.4]),
            (K::Engineering, 12.0, [4.2, 4.8, 3.2]),
            (K::Reactor, 36.0, [6.0, 6.0, 6.2]),
            (K::Drive, 57.0, [7.6, 7.6, 8.2]),
        ],
    );
    l.module(K::Tank, [0.0, 12.4, 14.0], [5.6, 5.6, 5.6]);
    l.module(K::Tank, [0.0, -12.4, 14.0], [5.6, 5.6, 5.6]);
    l.module(K::Sensors, [2.0, 10.4, -24.0], [1.4, 3.4, 1.4]);
    l.jets(1.1, &[[12.0, 0.0, -50.0], [11.0, 0.0, 40.0]]);
    l.module(K::Radiator, [0.0, 18.4, 38.0], [0.36, 8.2, 11.0]);
    l.module(K::Radiator, [0.0, -18.4, 38.0], [0.36, 8.2, 11.0]);
    l.turret(0.0, 10.0, -49.0, 1.0);
    l.turret(0.0, -10.0, -49.0, 1.0);
    l.turret(0.0, 7.0, -4.0, 1.0);
    l.launchers(
        5.2,
        [0.0, 0.0, -1.0],
        &[
            [5.0, 0.0, -55.8],
            [-5.0, 0.0, -55.8],
            [5.0, 5.0, -55.8],
            [-5.0, 5.0, -55.8],
        ],
    );
    for z in [-32.0, -10.0, 12.0] {
        l.guns([17.4, 0.0, z], [1.0, 0.0, 0.0]);
    }
    l.guns([12.0, -8.4, -10.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, 10.0, 30.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -10.0, 30.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Bestla,
        "Cargueiro blindado",
        124.0,
        arms(Missile::Broca, Rail::Malho, Cannon::Marrao),
    )
    .guns(7.3, 84)
    .missiles(8.0, 22)
    .engines(0.95, 0.95)
}

/// Tunnel borer: the cutting head is wider than the ship, and nothing gets through it.
pub(super) fn bergelmir() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -58.0], [20.0, 20.0, 7.0], 398.0);
    l.hull([0.0, 0.0, -20.0], [11.0, 11.0, 32.0], 141.0);
    l.hull([0.0, 0.0, 36.0], [13.0, 13.0, 20.0], 127.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -40.0, [6.4, 5.6, 6.4]),
            (K::Bridge, -22.0, [6.4, 5.8, 3.8]),
            (K::Quarters, -9.0, [6.8, 6.0, 5.0]),
            (K::Engineering, 20.0, [7.4, 7.0, 3.8]),
            (K::Reactor, 36.0, [7.2, 7.2, 7.6]),
            (K::Drive, 64.0, [10.0, 10.0, 9.0]),
        ],
    );
    l.mirrored(K::Tank, [17.0, 0.0, 6.0], [6.4, 6.4, 6.4]);
    l.module(K::Tank, [0.0, 17.0, 6.0], [6.4, 6.4, 6.4]);
    l.module(K::Tank, [0.0, -17.0, 6.0], [6.4, 6.4, 6.4]);
    l.module(K::Sensors, [4.0, 14.6, -16.0], [1.6, 3.8, 1.6]);
    l.jets(1.22, &[[21.0, 0.0, -56.0], [14.2, 5.0, 42.0]]);
    l.mirrored(K::Radiator, [22.4, 0.0, 38.0], [9.0, 0.42, 14.0]);
    l.module(K::Radiator, [0.0, -22.4, 38.0], [0.42, 9.0, 14.0]);
    l.turret(0.0, 20.0, -56.0, 1.15);
    l.turret(0.0, -20.0, -56.0, 1.15);
    l.turret(0.0, 13.0, 28.0, 1.15);
    l.launchers(
        5.4,
        [0.0, 0.0, -1.0],
        &[
            [10.0, 0.0, -65.8],
            [-10.0, 0.0, -65.8],
            [0.0, 10.0, -65.8],
            [0.0, -10.0, -65.8],
        ],
    );
    l.guns([20.0, 8.0, -56.0], [1.0, 0.4, 0.0]);
    l.guns([20.0, -8.0, -56.0], [1.0, -0.4, 0.0]);
    l.guns([11.0, 0.0, -30.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, 11.0, -30.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -11.0, -30.0], [0.0, -1.0, 0.0]);
    l.guns([9.2, 9.2, 26.0], [1.0, 1.0, 0.0]);
    l.guns([9.2, -9.2, 26.0], [1.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Bergelmir,
        "Tatuzão de guerra",
        144.0,
        arms(Missile::Marreta, Rail::Britadeira, Cannon::Marrao),
    )
    .guns(3.2, 130)
    .missiles(10.0, 22)
    .engines(0.95, 0.9)
}

/// Ice hulk: slabs cut from a moon and strapped on; they cost nothing and boil off heat.
pub(super) fn thrymr() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -62.0], [14.0, 12.0, 14.0], 245.0);
    l.hull([0.0, 0.0, -14.0], [8.0, 8.0, 36.0], 102.0);
    for (y, z) in [(1.0, -30.0), (1.0, 4.0), (-1.0, -30.0), (-1.0, 4.0)] {
        l.hull([0.0, y * 15.0, z], [13.0, 4.6, 15.0], 276.0);
    }
    for z in [-30.0, 4.0] {
        l.hull([17.4, 0.0, z], [4.4, 9.0, 15.0], 276.0);
        l.hull([-17.4, 0.0, z], [4.4, 9.0, 15.0], 276.0);
    }
    l.hull([0.0, 0.0, 46.0], [14.0, 14.0, 22.0], 115.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -58.0, [7.6, 6.4, 7.0]),
            (K::Bridge, -34.0, [5.6, 5.4, 4.0]),
            (K::Quarters, -18.0, [5.8, 5.6, 6.0]),
            (K::Engineering, 10.0, [5.8, 5.6, 4.2]),
            (K::Reactor, 44.0, [8.0, 8.0, 8.2]),
            (K::Drive, 76.0, [10.4, 10.4, 10.4]),
        ],
    );
    l.mirrored(K::Tank, [21.0, 0.0, 40.0], [7.4, 7.4, 7.4]);
    l.module(K::Sensors, [5.0, 16.6, -58.0], [2.0, 4.6, 2.0]);
    l.jets(1.35, &[[15.2, 0.0, -66.0], [15.3, 7.0, 54.0]]);
    l.module(K::Radiator, [0.0, 24.6, 48.0], [0.46, 10.4, 17.0]);
    l.module(K::Radiator, [0.0, -24.6, 48.0], [0.46, 10.4, 17.0]);
    l.turret(0.0, 19.6, -30.0, 1.2);
    l.turret(0.0, -19.6, -30.0, 1.2);
    l.turret(0.0, 19.6, 6.0, 1.2);
    l.launchers(
        6.0,
        [0.0, 0.0, -1.0],
        &[
            [8.0, 4.0, -76.8],
            [-8.0, 4.0, -76.8],
            [8.0, -4.0, -76.8],
            [-8.0, -4.0, -76.8],
        ],
    );
    for z in [-32.0, 2.0] {
        l.guns([21.8, 4.0, z], [1.0, 0.2, 0.0]);
        l.guns([21.8, -4.0, z], [1.0, -0.2, 0.0]);
    }
    l.guns([14.0, 0.0, -58.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -19.6, 6.0], [0.0, -1.0, 0.0]);
    l.guns([10.0, 14.0, 36.0], [0.3, 1.0, 0.0]);
    l.guns([10.0, -14.0, 36.0], [0.3, -1.0, 0.0]);
    l.launch(
        ShipClass::Thrymr,
        "Geleira armada",
        172.0,
        arms(Missile::Marreta, Rail::Malho, Cannon::Marrao),
    )
    .guns(5.8, 140)
    .missiles(10.0, 30)
    .engines(0.92, 0.9)
}

/// Sea fort: a cross of armoured decks around one furnace, with a siege turret on each arm.
pub(super) fn aegir() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -78.0], [16.0, 14.0, 12.0], 286.0);
    l.hull([0.0, 0.0, -22.0], [12.0, 12.0, 46.0], 139.0);
    l.hull([29.0, 0.0, -16.0], [9.0, 7.0, 18.0], 182.0);
    l.hull([-29.0, 0.0, -16.0], [9.0, 7.0, 18.0], 182.0);
    l.hull([0.0, 25.0, -16.0], [7.0, 7.0, 18.0], 182.0);
    l.hull([0.0, -25.0, -16.0], [7.0, 7.0, 18.0], 182.0);
    l.hull([0.0, 0.0, 52.0], [17.0, 17.0, 26.0], 121.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -54.0, [8.0, 7.4, 8.4]),
            (K::Bridge, -32.0, [7.4, 6.8, 4.6]),
            (K::Quarters, -14.0, [8.0, 7.2, 6.4]),
            (K::Engineering, 10.0, [8.0, 7.6, 5.0]),
            (K::Reactor, 50.0, [9.4, 9.4, 9.6]),
        ],
    );
    for (x, y) in [(8.8, 8.8), (-8.8, 8.8), (8.8, -8.8), (-8.8, -8.8)] {
        l.module(K::Drive, [x, y, 87.0], [7.8, 7.8, 10.0]);
    }
    l.mirrored(K::Tank, [25.4, 0.0, 34.0], [9.0, 9.0, 9.0]);
    l.module(K::Sensors, [6.0, 19.0, -72.0], [2.4, 5.6, 2.4]);
    l.jets(1.6, &[[17.4, 0.0, -82.0], [18.6, 8.0, 64.0]]);
    l.module(K::Radiator, [0.0, 29.0, 52.0], [0.5, 12.0, 20.0]);
    l.module(K::Radiator, [0.0, -29.0, 52.0], [0.5, 12.0, 20.0]);
    l.turret(29.0, 7.0, -20.0, 1.35);
    l.turret(-29.0, 7.0, -20.0, 1.35);
    l.turret(0.0, 32.0, -20.0, 1.35);
    l.turret(0.0, -32.0, -20.0, 1.35);
    l.launchers(
        7.0,
        [0.0, 0.0, -1.0],
        &[
            [9.0, 5.0, -90.8],
            [-9.0, 5.0, -90.8],
            [9.0, -5.0, -90.8],
            [-9.0, -5.0, -90.8],
            [3.0, 0.0, -90.8],
            [-3.0, 0.0, -90.8],
        ],
    );
    l.guns([38.0, 0.0, -22.0], [1.0, 0.0, 0.0]);
    l.guns([38.0, 0.0, -6.0], [1.0, 0.0, 0.0]);
    l.guns([29.0, -7.0, -16.0], [0.0, -1.0, 0.0]);
    l.guns([7.0, 25.0, -10.0], [1.0, 0.4, 0.0]);
    l.guns([7.0, -25.0, -10.0], [1.0, -0.4, 0.0]);
    l.guns([16.0, 0.0, -76.0], [1.0, 0.0, 0.0]);
    l.guns([12.0, 17.0, 40.0], [0.4, 1.0, 0.0]);
    l.guns([12.0, -17.0, 40.0], [0.4, -1.0, 0.0]);
    l.launch(
        ShipClass::Aegir,
        "Forte voador",
        194.0,
        arms(Missile::Marreta, Rail::Bigorna, Cannon::Marrao),
    )
    .guns(12.3, 160)
    .missiles(10.0, 40)
    .engines(0.92, 0.9)
}
