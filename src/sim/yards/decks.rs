//! Carriers and the craft they launch. A carrier is a hangar that flies: every nation puts
//! the doors where its own habits allow.

use super::super::arms::{Cannon, Missile, Rail, Special};
use super::super::fit::Fit;
use super::super::passages::Passages;
use super::super::spec::{Faction, ModuleKind as K, Role, ShipClass, ShipSpec};
use super::{Layout, arms, turn_acceleration, turn_rate};
use bevy::math::DVec3;

const AHEAD: [f64; 3] = [0.0, 0.0, -1.0];

/// Coalition light carrier: a box of two hangars behind the usual bow plate, with three doors
/// on each side.
pub(super) fn labrador() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -78.5], [20.0, 11.4, 3.5], 150.0);
    l.hull([0.0, 0.0, -38.0], [17.0, 11.0, 36.0], 92.0);
    l.hull([0.0, 14.0, -12.0], [4.0, 4.0, 9.0], 60.0);
    l.hull([0.0, 0.0, 6.0], [8.0, 8.0, 8.0], 60.0);
    l.hull([0.0, 0.0, 38.0], [12.0, 11.0, 26.0], 66.0);
    l.mirrored(K::Hangar, [10.0, 0.0, -36.0], [5.6, 7.4, 28.0]);
    l.module(K::Magazine, [0.0, -5.0, -44.0], [3.4, 4.0, 10.0]);
    l.module(K::Bridge, [0.0, 14.0, -14.0], [3.0, 2.8, 4.0]);
    l.rooms(
        0.0,
        &[
            (K::Quarters, 5.0, [5.4, 5.4, 5.0]),
            (K::Engineering, 21.0, [6.0, 6.0, 4.4]),
            (K::Reactor, 44.0, [6.8, 6.8, 7.6]),
        ],
    );
    l.mirrored(K::Drive, [6.6, 0.0, 74.0], [6.2, 6.2, 10.0]);
    l.mirrored(K::Tank, [14.6, 0.0, 38.0], [4.0, 5.6, 16.0]);
    l.module(K::Sensors, [0.0, 20.4, -9.0], [1.6, 3.4, 1.6]);
    l.jets(1.3, &[[18.2, 0.0, -68.0], [12.6, 5.0, 56.0]]);
    l.module(K::Radiator, [0.0, 21.0, 40.0], [0.42, 10.0, 14.0]);
    l.module(K::Radiator, [0.0, -21.0, 40.0], [0.42, 10.0, 14.0]);
    l.turret(0.0, 11.0, -58.0, 0.85);
    l.turret(0.0, -11.0, -58.0, 0.85);
    l.launchers(
        7.0,
        AHEAD,
        &[
            [12.0, 6.0, -83.0],
            [-12.0, 6.0, -83.0],
            [12.0, -6.0, -83.0],
            [-12.0, -6.0, -83.0],
        ],
    );
    for z in [-60.0, -36.0, -12.0] {
        l.doors([17.4, -1.0, z], [1.0, 0.0, 0.0]);
    }
    for z in [-66.0, -8.0] {
        l.guns([14.0, 11.0, z], [0.3, 1.0, 0.0]);
        l.guns([14.0, -11.0, z], [0.3, -1.0, 0.0]);
    }
    l.guns([12.0, 0.0, 18.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, 11.0, 22.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -11.0, 22.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Labrador,
        "Porta-naves de escolta",
        172.0,
        arms(Missile::Zonda, Rail::Forte, Cannon::Sentinela),
    )
    .guns(7.2, 60)
    .missiles(9.0, 16)
    .engines(0.94, 0.86)
    .carrying(6)
}

/// Coalition fleet carrier: two flight decks around a spine, with catapults that open ahead.
pub(super) fn mediterranean() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -101.0], [13.0, 11.0, 4.0], 190.0);
    l.hull([0.0, 0.0, -40.0], [7.4, 7.4, 58.0], 118.0);
    l.hull([0.0, 14.0, -30.0], [18.0, 4.6, 52.0], 112.0);
    l.hull([0.0, -14.0, -30.0], [18.0, 4.6, 52.0], 112.0);
    l.hull([0.0, 0.0, 50.0], [15.0, 14.0, 33.0], 98.0);
    l.module(K::Hangar, [0.0, 14.0, -24.0], [14.0, 3.4, 34.0]);
    l.module(K::Hangar, [0.0, -14.0, -24.0], [14.0, 3.4, 34.0]);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -78.0, [5.0, 5.0, 4.4]),
            (K::Quarters, -56.0, [5.4, 5.4, 5.6]),
            (K::Magazine, -26.0, [5.0, 5.0, 10.0]),
            (K::Engineering, 26.0, [7.0, 7.0, 4.6]),
            (K::Reactor, 54.0, [8.2, 8.2, 9.0]),
        ],
    );
    l.mirrored(K::Drive, [8.0, 0.0, 94.0], [7.4, 7.4, 11.4]);
    l.mirrored(K::Tank, [18.0, 0.0, 50.0], [4.4, 7.4, 20.0]);
    l.module(K::Sensors, [0.0, 22.0, 12.0], [1.9, 3.6, 1.9]);
    l.jets(1.5, &[[8.6, 0.0, -90.0], [15.6, 8.0, 74.0]]);
    l.module(K::Radiator, [0.0, 27.0, 56.0], [0.5, 13.0, 18.0]);
    l.module(K::Radiator, [0.0, -27.0, 56.0], [0.5, 13.0, 18.0]);
    l.turret(0.0, 18.6, -62.0, 0.95);
    l.turret(0.0, -18.6, -62.0, 0.95);
    for x in [-8.6, 8.6] {
        l.launchers(
            8.0,
            AHEAD,
            &[[x, 6.0, -106.0], [x, 0.0, -106.0], [x, -6.0, -106.0]],
        );
    }
    for y in [14.0, -14.0] {
        l.doors([9.0, y, -83.4], AHEAD);
        for z in [-70.0, -34.0, 2.0] {
            l.guns([18.0, y, z], [1.0, 0.0, 0.0]);
        }
    }
    l.guns([15.0, 0.0, 26.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, 14.0, 34.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -14.0, 34.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Mediterranean,
        "Porta-naves de esquadra",
        214.0,
        arms(Missile::Zonda, Rail::Bastiao, Cannon::Sentinela),
    )
    .guns(8.0, 90)
    .missiles(9.0, 30)
    .engines(0.92, 0.82)
    .carrying(8)
}

/// Directorate light carrier: craft sleep in two nacelles, under a fan of plates that shows
/// their enemies something other than the nacelles.
pub(super) fn juno() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -46.0], [5.4, 4.6, 32.0], 86.0);
    l.hull([0.0, 0.0, 16.0], [9.4, 7.4, 40.0], 78.0);
    l.hull([15.0, 0.0, 0.0], [5.6, 4.6, 27.0], 74.0);
    l.hull([-15.0, 0.0, 0.0], [5.6, 4.6, 27.0], 74.0);
    l.mirrored(K::Hangar, [15.0, 0.0, 2.0], [4.4, 3.4, 20.0]);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -56.0, [3.6, 3.2, 3.6]),
            (K::Quarters, -40.0, [4.0, 3.6, 4.6]),
            (K::Magazine, -8.0, [4.8, 4.0, 8.0]),
            (K::Engineering, 12.0, [5.2, 4.6, 4.0]),
            (K::Reactor, 32.0, [6.4, 6.0, 7.2]),
            (K::Drive, 66.0, [7.6, 7.6, 10.0]),
        ],
    );
    l.mirrored(K::Tank, [9.6, 0.0, 42.0], [2.8, 4.6, 11.0]);
    l.module(K::Sensors, [0.0, 7.4, -48.0], [1.4, 2.8, 1.4]);
    l.jets(1.2, &[[6.2, 0.0, -66.0], [10.4, 4.0, 50.0]]);
    l.mirrored(K::Radiator, [19.4, 0.0, 44.0], [8.4, 0.36, 11.0]);
    l.turret(0.0, 4.6, -24.0, 0.8);
    l.turret(0.0, -4.6, -24.0, 0.8);
    l.launchers(6.0, AHEAD, &[[2.8, 0.0, -79.6], [-2.8, 0.0, -79.6]]);
    l.doors([15.0, 0.0, -27.6], AHEAD);
    l.doors([15.0, -4.8, 12.0], [0.0, -1.0, 0.0]);
    l.guns([5.4, 0.0, -34.0], [1.0, 0.0, 0.0]);
    l.guns([20.6, 0.0, -12.0], [1.0, 0.0, 0.0]);
    l.guns([20.6, 0.0, 12.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, 7.4, 2.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -7.4, 2.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, -7.4, 38.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Juno,
        "Porta-naves rápido",
        160.0,
        arms(Missile::Urutu, Rail::Florete, Cannon::Libelula),
    )
    .guns(5.0, 60)
    .missiles(8.0, 16)
    .engines(0.98, 0.92)
    .carrying(6)
}

/// Directorate fleet carrier: a ring of eight doors around the hull, all facing the enemy.
pub(super) fn vesta() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -56.0], [6.6, 5.8, 40.0], 102.0);
    for (x, y, half) in [
        (0.0, 19.0, [14.0, 4.6, 12.0]),
        (0.0, -19.0, [14.0, 4.6, 12.0]),
        (19.0, 0.0, [4.6, 14.0, 12.0]),
        (-19.0, 0.0, [4.6, 14.0, 12.0]),
    ] {
        l.hull([x, y, -2.0], half, 92.0);
        l.module(K::Hangar, [x, y, 0.0], half.map(|side| side - 1.4));
    }
    l.hull([0.0, 0.0, 34.0], [10.6, 9.0, 40.0], 96.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -76.0, [4.4, 3.8, 4.0]),
            (K::Quarters, -56.0, [4.8, 4.2, 5.6]),
            (K::Magazine, -32.0, [4.6, 4.2, 9.0]),
            (K::Engineering, 10.0, [6.0, 5.4, 4.4]),
            (K::Reactor, 44.0, [7.0, 6.6, 8.4]),
        ],
    );
    l.mirrored(K::Drive, [6.4, 0.0, 86.0], [6.6, 6.6, 11.0]);
    l.mirrored(K::Tank, [10.6, 0.0, 36.0], [3.2, 5.6, 16.0]);
    l.module(K::Sensors, [0.0, 9.0, -66.0], [1.6, 3.4, 1.6]);
    l.jets(1.4, &[[7.4, 0.0, -84.0], [11.6, 5.0, 64.0]]);
    l.module(K::Radiator, [0.0, 21.0, 50.0], [0.42, 11.0, 15.0]);
    l.module(K::Radiator, [0.0, -21.0, 50.0], [0.42, 11.0, 15.0]);
    l.turret(0.0, 5.8, -46.0, 0.95);
    l.turret(0.0, -5.8, -46.0, 0.95);
    l.launchers(
        8.0,
        AHEAD,
        &[
            [3.4, 1.8, -97.6],
            [-3.4, 1.8, -97.6],
            [3.4, -1.8, -97.6],
            [-3.4, -1.8, -97.6],
        ],
    );
    for spot in 0..8 {
        let (y, x) = ((f64::from(spot) + 0.5) * std::f64::consts::FRAC_PI_4).sin_cos();
        l.door([x * 19.0, y * 19.0, -15.0], AHEAD);
        l.pdc([x * 23.6, y * 23.6, 0.0], [x, y, 0.0]);
    }
    l.guns([6.6, 0.0, -62.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, 9.0, 24.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -9.0, 24.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Vesta,
        "Porta-naves de comando",
        200.0,
        arms(Missile::Basilisco, Rail::Estoque, Cannon::Libelula),
    )
    .guns(6.4, 90)
    .missiles(9.0, 24)
    .engines(0.96, 0.88)
    .carrying(8)
}

/// Free Front carrier: an ore train whose sheds learned to open sideways.
pub(super) fn farbauti() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 1.0, -70.0], [7.4, 6.2, 11.0], 62.0);
    l.hull([0.0, 0.0, -8.0], [3.6, 3.6, 52.0], 44.0);
    for z in [-38.0, -2.0] {
        for x in [13.0, -13.0] {
            l.hull([x, 0.0, z], [6.4, 6.8, 14.0], 58.0);
            l.module(K::Hangar, [x, 0.0, z], [5.0, 5.4, 12.0]);
        }
    }
    l.hull([0.0, 0.0, 56.0], [11.0, 11.0, 14.0], 70.0);
    l.module(K::Bridge, [0.0, 1.4, -74.0], [5.0, 4.0, 4.0]);
    l.module(K::Quarters, [0.0, 1.0, -64.4], [5.0, 4.0, 3.6]);
    l.rooms(
        0.0,
        &[
            (K::Engineering, 47.0, [6.0, 6.0, 3.0]),
            (K::Reactor, 58.0, [6.6, 6.6, 6.8]),
            (K::Drive, 78.0, [8.2, 8.2, 9.4]),
        ],
    );
    l.module(K::Magazine, [0.0, 0.0, -48.0], [2.6, 2.6, 6.0]);
    l.module(K::Tank, [0.0, 11.0, 28.0], [6.4, 6.4, 6.4]);
    l.module(K::Tank, [0.0, -11.0, 28.0], [6.4, 6.4, 6.4]);
    l.module(K::Sensors, [-3.0, 10.4, -68.0], [1.3, 3.2, 1.3]);
    l.jets(1.3, &[[8.4, 1.0, -74.0], [12.0, 0.0, 60.0]]);
    l.mirrored(K::Radiator, [20.4, 0.0, 56.0], [9.0, 0.4, 12.0]);
    l.turret(0.0, -5.2, -70.0, 0.85);
    l.turret(0.0, 11.0, 58.0, 0.85);
    l.launchers(6.0, AHEAD, &[[4.4, -2.0, -82.4], [-4.4, -2.0, -82.4]]);
    for z in [-38.0, -2.0] {
        l.doors([19.8, 0.0, z], [1.0, 0.0, 0.0]);
        l.guns([13.0, 6.8, z], [0.0, 1.0, 0.0]);
        l.guns([13.0, -6.8, z], [0.0, -1.0, 0.0]);
    }
    l.guns([11.0, 0.0, 50.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -11.0, 58.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Farbauti,
        "Trem de minério convertido",
        168.0,
        arms(Missile::Arpao, Rail::Malho, Cannon::Lixa),
    )
    .guns(7.0, 50)
    .missiles(9.0, 14)
    .engines(0.92, 0.86)
    .carrying(8)
}

/// Free Front mother ship: a drilled-out drum with its whole bow open, and a swarm inside.
pub(super) fn hyrrokkin() -> ShipSpec {
    let mut l = Layout::new();
    for (x, y, half) in [
        (0.0, 19.0, [15.0, 4.6, 40.0]),
        (0.0, -19.0, [15.0, 4.6, 40.0]),
        (19.0, 0.0, [4.6, 15.0, 40.0]),
        (-19.0, 0.0, [4.6, 15.0, 40.0]),
    ] {
        l.hull([x, y, -62.0], half, 104.0);
        l.module(
            K::Hangar,
            [x, y, -58.0],
            half.map(|side: f64| (side - 1.4).min(30.0)),
        );
    }
    l.hull([0.0, 0.0, -14.0], [20.0, 20.0, 8.0], 80.0);
    l.hull([0.0, 0.0, 22.0], [4.6, 4.6, 30.0], 50.0);
    l.hull([0.0, 0.0, 66.0], [14.0, 14.0, 17.0], 84.0);
    l.module(K::Bridge, [0.0, 0.0, -17.0], [6.0, 5.0, 4.0]);
    l.module(K::Quarters, [0.0, 12.0, -14.0], [6.0, 4.0, 5.0]);
    l.module(K::Magazine, [0.0, -12.0, -14.0], [7.0, 5.0, 5.4]);
    l.rooms(
        0.0,
        &[
            (K::Engineering, 55.0, [8.0, 8.0, 4.0]),
            (K::Reactor, 68.0, [8.4, 8.4, 8.0]),
        ],
    );
    l.module(K::Drive, [0.0, 8.4, 94.0], [7.0, 7.0, 11.0]);
    l.mirrored(K::Drive, [8.6, -6.6, 94.0], [7.0, 7.0, 11.0]);
    for (x, y) in [(12.0, 0.0), (-12.0, 0.0), (0.0, 12.0)] {
        l.module(K::Tank, [x, y, 26.0], [7.0, 7.0, 7.0]);
    }
    l.module(K::Sensors, [0.0, 27.4, -44.0], [1.9, 3.8, 1.9]);
    l.jets(1.6, &[[24.6, 0.0, -88.0], [15.4, 0.0, 70.0]]);
    l.mirrored(K::Radiator, [25.4, 0.0, 68.0], [11.0, 0.5, 15.0]);
    l.turret(-7.0, 23.6, -76.0, 1.0);
    l.turret(7.0, -23.6, -76.0, 1.0);
    l.turret(0.0, 14.0, 62.0, 0.95);
    for x in [-1.0, 1.0] {
        l.launchers(
            9.0,
            AHEAD,
            &[
                [x * 19.0, 9.0, -103.0],
                [x * 19.0, 0.0, -103.0],
                [x * 19.0, -9.0, -103.0],
            ],
        );
    }
    l.door([0.0, 6.0, -100.0], AHEAD);
    l.door([0.0, -6.0, -100.0], AHEAD);
    for z in [-84.0, -56.0, -30.0] {
        l.guns([23.6, 8.0, z], [1.0, 0.0, 0.0]);
        l.guns([23.6, -8.0, z], [1.0, 0.0, 0.0]);
    }
    l.guns([14.0, 0.0, 54.0], [1.0, 0.0, 0.0]);
    l.pdc([0.0, -14.0, 60.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Hyrrokkin,
        "Nave-mãe",
        216.0,
        arms(Missile::Cascalho, Rail::Malho, Cannon::Lixa),
    )
    .guns(6.4, 90)
    .missiles(10.0, 26)
    .engines(0.90, 0.84)
    .carrying(12)
}

/// Figures every small craft shares; there is no room aboard for anything else.
fn craft(l: Layout, class: ShipClass, role: &'static str, length: f64, cruise: f64) -> ShipSpec {
    use Cannon::{Guarda, Libelula, Prego, Sentinela, Vespa};
    use Missile::{Brisa, Marreta, Naja, Rebite, Siroco, Surucucu};
    let faction = class.faction();
    let (missile, cannon) = match class {
        ShipClass::Petrel => (Brisa, Guarda),
        ShipClass::Swallow => (Brisa, Sentinela),
        ShipClass::Albatross => (Siroco, Guarda),
        ShipClass::Harpy => (Naja, Vespa),
        ShipClass::Sylph => (Naja, Libelula),
        ShipClass::Erinys => (Surucucu, Vespa),
        ShipClass::Beetle => (Marreta, Prego),
        _ => (Rebite, Prego),
    };
    // Nothing aboard fires slugs; the lightest railgun of the nation fills the field.
    let rail = match faction {
        Faction::Earth => Rail::Aldeia,
        Faction::Venus => Rail::Agulha,
        Faction::Saturn => Rail::Pua,
    };
    ShipSpec {
        class,
        faction,
        name: class.name(),
        role,
        length,
        radius: length * 0.62,
        cruise_g: cruise,
        max_g: cruise * 1.8,
        strafe_g: 1.6,
        turn_acceleration: turn_acceleration(length, 1.2),
        turn_rate: turn_rate(length, 1.0),
        delta_v: 15_000.0,
        mass: 0.0,
        fit: Fit::default(),
        phantoms: 0,
        pdc_rounds: 900,
        rail_reload: 5.0,
        rail_slugs: 0,
        torpedoes: 4,
        tube_reload: 2.0,
        decoys: 6,
        arms: arms(missile, rail, cannon),
        hull: l.hull,
        modules: l.modules,
        crew: l.crew,
        pdcs: l.pdcs,
        railguns: l.railguns,
        tubes: l.tubes,
        specials: Vec::new(),
        bays: Vec::new(),
        wing: 0,
        passages: Passages::default(),
    }
}

/// Compartments of a craft, all in one pressure shell around `z`.
fn cockpit(l: &mut Layout, wide: f64, z: f64) {
    let seat = l.module(K::Bridge, [0.0, 0.2, z - 3.6], [wide * 0.62, 0.8, 1.6]);
    l.module(K::Magazine, [0.0, -0.5, z - 0.6], [wide * 0.6, 0.5, 1.0]);
    l.module(K::Reactor, [0.0, 0.0, z + 2.2], [wide * 0.62, 0.9, 1.3]);
    l.crew(seat, &[Role::Pilot, Role::Gunner]);
}

/// Coalition strike craft: a pressure can behind its own small bow plate.
pub(super) fn petrel() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -6.6], [2.0, 1.7, 0.5], 46.0);
    l.hull([0.0, 0.0, -0.6], [1.5, 1.4, 5.6], 16.0);
    cockpit(&mut l, 1.5, 0.0);
    l.module(K::Drive, [0.0, 0.0, 6.4], [1.5, 1.5, 1.9]);
    l.mirrored(K::Tank, [2.1, 0.0, 1.6], [0.7, 0.7, 2.6]);
    l.module(K::Sensors, [0.0, 1.7, -1.6], [0.3, 0.5, 0.4]);
    l.mirrored(K::Thrusters, [1.8, 0.0, -4.6], [0.3, 0.3, 0.4]);
    l.mirrored(K::Radiator, [3.6, 0.0, 3.0], [0.9, 0.08, 1.5]);
    l.launchers(3.0, AHEAD, &[[1.5, -1.6, -4.6], [-1.5, -1.6, -4.6]]);
    l.pdc([0.0, -1.4, -2.6], [0.0, -1.0, 0.0]);
    let mut ship = craft(l, ShipClass::Petrel, "Nave de ataque", 16.0, 6.4);
    ship.arms.special = Some(Special::Granizo);
    ship
}

/// Directorate strike craft: wings swept forward, four darts under them.
pub(super) fn harpy() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -1.0], [1.4, 1.1, 6.4], 14.0);
    cockpit(&mut l, 1.4, 0.0);
    l.module(K::Drive, [0.0, 0.0, 6.4], [1.4, 1.4, 2.0]);
    l.mirrored(K::Tank, [1.5, 0.0, 2.4], [0.5, 0.6, 2.2]);
    l.module(K::Sensors, [0.0, 1.3, -4.0], [0.3, 0.4, 0.5]);
    l.mirrored(K::Thrusters, [1.5, 0.0, -5.4], [0.25, 0.25, 0.4]);
    l.module(K::Radiator, [0.0, 2.3, 3.4], [0.08, 1.0, 1.4]);
    l.launchers(
        2.8,
        AHEAD,
        &[
            [2.4, -0.7, -2.0],
            [-2.4, -0.7, -2.0],
            [3.6, -0.7, -3.0],
            [-3.6, -0.7, -3.0],
        ],
    );
    l.pdc([0.0, -1.1, -1.0], [0.0, -1.0, 0.0]);
    let mut ship = craft(l, ShipClass::Harpy, "Nave de ataque", 15.0, 7.4);
    ship.torpedoes = 6;
    ship
}

/// Free Front strike craft: a mining pod with rocket pods where its claws used to be.
pub(super) fn tick() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -3.2], [2.0, 2.0, 2.4], 30.0);
    l.hull([0.0, 0.0, 1.8], [1.3, 1.3, 3.4], 18.0);
    cockpit(&mut l, 1.5, 0.0);
    l.module(K::Drive, [0.0, 0.0, 6.4], [1.6, 1.6, 1.9]);
    l.module(K::Tank, [0.0, 1.9, 2.4], [0.9, 0.9, 0.9]);
    l.module(K::Sensors, [0.0, 2.3, -2.6], [0.3, 0.6, 0.3]);
    l.mirrored(K::Thrusters, [2.2, 0.0, -3.4], [0.35, 0.35, 0.4]);
    l.mirrored(K::Radiator, [2.6, 0.0, 3.6], [0.9, 0.08, 1.3]);
    l.launchers(2.8, AHEAD, &[[1.0, 1.6, -5.4], [-1.0, 1.6, -5.4]]);
    l.pdc([0.0, -2.0, -2.8], [0.0, -1.0, 0.0]);
    let mut ship = craft(l, ShipClass::Tick, "Nave de ataque", 16.0, 5.6);
    ship.arms.special = Some(Special::Chuvisco);
    ship
}

/// Two cannons and little else: fast enough to get between a carrier and what is coming.
fn interceptor(l: Layout, class: ShipClass, length: f64, cruise: f64) -> ShipSpec {
    ShipSpec {
        torpedoes: 2,
        pdc_rounds: 2_200,
        ..craft(l, class, "Interceptadora", length, cruise)
    }
}

/// Two missiles meant for capital ships and the patience to deliver them.
fn bomber(l: Layout, class: ShipClass, length: f64, cruise: f64) -> ShipSpec {
    ShipSpec {
        torpedoes: 2,
        decoys: 10,
        ..craft(l, class, "Bombardeira", length, cruise)
    }
}

/// Coalition interceptor: bent wings and a forked tail.
pub(super) fn swallow() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -0.8], [1.2, 1.1, 5.4], 13.0);
    cockpit(&mut l, 1.2, -0.4);
    l.module(K::Drive, [0.0, 0.0, 5.8], [1.3, 1.3, 1.8]);
    l.mirrored(K::Tank, [1.6, 0.0, 1.8], [0.5, 0.5, 1.9]);
    l.module(K::Sensors, [0.0, 1.4, -4.4], [0.25, 0.4, 0.3]);
    l.mirrored(K::Thrusters, [1.4, 0.0, -4.4], [0.25, 0.25, 0.4]);
    l.mirrored(K::Radiator, [3.4, 0.0, 2.2], [1.0, 0.08, 1.2]);
    l.launchers(2.6, AHEAD, &[[2.0, -0.6, -1.6], [-2.0, -0.6, -1.6]]);
    l.pdc([0.0, 1.1, -1.2], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -1.1, -1.2], [0.0, -1.0, 0.0]);
    interceptor(l, ShipClass::Swallow, 14.0, 8.4)
}

/// Directorate interceptor: a needle through a ring of armour.
pub(super) fn sylph() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -0.8], [1.1, 1.0, 5.8], 11.0);
    cockpit(&mut l, 1.1, -0.4);
    l.module(K::Drive, [0.0, 0.0, 5.9], [1.2, 1.2, 1.7]);
    l.mirrored(K::Tank, [1.3, 0.0, 1.6], [0.4, 0.5, 1.8]);
    l.module(K::Sensors, [0.0, 1.2, -4.6], [0.25, 0.35, 0.4]);
    l.mirrored(K::Thrusters, [1.2, 0.0, -5.0], [0.22, 0.22, 0.4]);
    l.module(K::Radiator, [0.0, 2.0, 4.0], [0.08, 0.9, 1.1]);
    l.launchers(2.6, AHEAD, &[[2.2, 0.0, -1.6], [-2.2, 0.0, -1.6]]);
    l.pdc([0.0, 1.0, -1.4], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -1.0, -1.4], [0.0, -1.0, 0.0]);
    interceptor(l, ShipClass::Sylph, 14.0, 9.4)
}

/// Free Front interceptor: two tanks with a waist between them.
pub(super) fn hornet() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -3.4], [1.7, 1.6, 2.2], 22.0);
    l.hull([0.0, 0.0, 1.6], [1.2, 1.2, 3.2], 14.0);
    cockpit(&mut l, 1.4, -0.2);
    l.module(K::Drive, [0.0, 0.0, 5.8], [1.4, 1.4, 1.8]);
    l.mirrored(K::Tank, [1.9, 0.0, 2.2], [0.8, 0.8, 0.8]);
    l.module(K::Sensors, [0.6, 1.9, -3.6], [0.25, 0.5, 0.25]);
    l.mirrored(K::Thrusters, [1.9, 0.0, -3.8], [0.3, 0.3, 0.4]);
    l.module(K::Radiator, [0.0, 2.1, 3.4], [0.08, 0.9, 1.1]);
    l.launchers(2.6, AHEAD, &[[2.3, -0.4, -4.4], [-2.3, -0.4, -4.4]]);
    l.pdc([0.0, 1.6, -2.0], [0.0, 1.0, 0.0]);
    l.pdc([0.0, -1.6, -2.6], [0.0, -1.0, 0.0]);
    interceptor(l, ShipClass::Hornet, 14.0, 7.6)
}

/// Coalition bomber: long level wings with a missile under each.
pub(super) fn albatross() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -9.0], [2.3, 1.9, 0.6], 56.0);
    l.hull([0.0, 0.0, -1.0], [1.8, 1.6, 7.6], 20.0);
    cockpit(&mut l, 1.8, -2.0);
    l.module(K::Drive, [0.0, 0.0, 8.8], [1.8, 1.8, 2.2]);
    l.mirrored(K::Tank, [2.5, 0.0, 3.6], [0.9, 0.9, 3.2]);
    l.module(K::Sensors, [0.0, 2.0, -4.0], [0.35, 0.6, 0.4]);
    l.mirrored(K::Thrusters, [2.1, 0.0, -7.2], [0.35, 0.35, 0.5]);
    l.mirrored(K::Radiator, [4.9, 0.0, 1.0], [1.9, 0.08, 1.8]);
    l.launchers(5.0, AHEAD, &[[3.4, -1.2, -4.0], [-3.4, -1.2, -4.0]]);
    l.pdc([0.0, 1.6, 2.0], [0.0, 1.0, 0.0]);
    bomber(l, ShipClass::Albatross, 22.0, 4.6)
}

/// Directorate bomber: one long blade with its two lances along the back.
pub(super) fn erinys() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -1.0], [1.7, 1.3, 9.0], 18.0);
    cockpit(&mut l, 1.6, -2.4);
    l.module(K::Drive, [0.0, 0.0, 9.0], [1.7, 1.7, 2.2]);
    l.mirrored(K::Tank, [1.9, 0.0, 4.0], [0.6, 0.8, 2.8]);
    l.module(K::Sensors, [0.0, 1.6, -7.2], [0.3, 0.5, 0.5]);
    l.mirrored(K::Thrusters, [1.7, 0.0, -7.6], [0.3, 0.3, 0.5]);
    l.module(K::Radiator, [0.0, -2.7, 5.0], [0.08, 1.2, 2.0]);
    l.launchers(5.4, AHEAD, &[[1.1, 1.7, -4.6], [-1.1, 1.7, -4.6]]);
    l.pdc([0.0, -1.3, -1.0], [0.0, -1.0, 0.0]);
    bomber(l, ShipClass::Erinys, 22.0, 5.4)
}

/// Free Front bomber: whatever plate was left over, folded into a shell.
pub(super) fn beetle() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.6, -0.4], [2.8, 1.6, 6.4], 62.0);
    l.hull([0.0, 0.0, -7.2], [1.7, 1.4, 1.6], 34.0);
    cockpit(&mut l, 1.9, -1.6);
    l.module(K::Drive, [0.0, 0.0, 8.6], [1.9, 1.9, 2.2]);
    l.mirrored(K::Tank, [2.3, -1.4, 3.4], [1.1, 1.1, 1.1]);
    l.module(K::Sensors, [-1.0, 1.9, -7.0], [0.3, 0.6, 0.3]);
    l.mirrored(K::Thrusters, [3.1, 0.4, -4.4], [0.35, 0.35, 0.5]);
    l.mirrored(K::Radiator, [4.4, 0.6, 3.4], [1.3, 0.08, 1.8]);
    l.launchers(5.0, AHEAD, &[[1.6, -1.9, -4.6], [-1.6, -1.9, -4.6]]);
    l.pdc([0.0, 2.2, 0.6], [0.0, 1.0, 0.0]);
    bomber(l, ShipClass::Beetle, 21.0, 4.2)
}

/// Pods a craft carries for its rockets, one on each side.
pub(super) fn pods(ship: &mut ShipSpec) {
    let side = match ship.class {
        ShipClass::Petrel => DVec3::new(3.2, -0.9, -2.0),
        ShipClass::Tick => DVec3::new(3.0, -0.8, -3.0),
        _ => return,
    };
    for x in [1.0, -1.0] {
        let position = side * DVec3::new(x, 1.0, 1.0);
        ship.add_special(position, DVec3::NEG_Z, 12.0);
    }
}
