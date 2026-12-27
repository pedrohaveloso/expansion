//! Ships that go with a fleet instead of leading it: electronic warfare, tenders, and the
//! civilians and stations that operations are about.

use super::super::arms::{Cannon, Missile, Rail};
use super::super::spec::{ModuleKind as K, ShipClass, ShipSpec};
use super::{Layout, arms};

const AHEAD: [f64; 3] = [0.0, 0.0, -1.0];
const UP: [f64; 3] = [0.0, 1.0, 0.0];
const DOWN: [f64; 3] = [0.0, -1.0, 0.0];
const ASIDE: [f64; 3] = [1.0, 0.0, 0.0];

/// Coalition jammer: two towers of flat arrays, above and below a cruiser's stern.
pub(super) fn tyrrhenian() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -53.0], [6.8, 6.6, 2.4], 140.0);
    l.hull([0.0, 0.0, -27.0], [5.6, 5.6, 24.0], 92.0);
    l.hull([0.0, 0.0, 22.0], [8.4, 8.4, 21.0], 84.0);
    l.hull([0.0, 11.4, -14.0], [2.4, 6.0, 10.0], 36.0);
    l.hull([0.0, -11.4, -14.0], [2.4, 6.0, 10.0], 36.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -42.0, [3.8, 3.8, 3.8]),
            (K::Quarters, -31.0, [4.0, 4.0, 4.4]),
            (K::Magazine, -18.0, [3.8, 3.8, 4.6]),
            (K::Engineering, 6.6, [5.2, 5.2, 3.6]),
            (K::Reactor, 24.0, [6.0, 6.0, 7.0]),
        ],
    );
    l.mirrored(K::Drive, [4.8, 0.0, 51.0], [4.5, 4.5, 8.0]);
    l.mirrored(K::Tank, [9.8, 0.0, 22.0], [3.0, 4.2, 11.0]);
    l.module(K::Sensors, [0.0, 19.6, -8.0], [1.4, 2.6, 1.4]);
    l.jets(1.1, &[[7.0, 0.0, -46.0], [8.8, 4.0, 38.0]]);
    l.module(K::Radiator, [0.0, 16.4, 27.0], [0.4, 8.0, 11.0]);
    l.module(K::Radiator, [0.0, -16.4, 27.0], [0.4, 8.0, 11.0]);
    l.raised_turret(0.0, -5.6, -38.0, 0.72, 1.4);
    l.launchers(6.0, AHEAD, &[[2.6, 0.0, -56.2], [-2.6, 0.0, -56.2]]);
    l.pdc([0.0, 17.4, -20.0], UP);
    l.pdc([0.0, -17.4, -20.0], DOWN);
    l.guns([5.6, 0.0, -37.0], ASIDE);
    l.guns([5.6, 0.0, -9.0], ASIDE);
    l.pdc([0.0, 8.4, 6.0], UP);
    l.pdc([0.0, -8.4, 6.0], DOWN);
    l.guns([8.4, 0.0, 6.4], ASIDE);
    l.launch(
        ShipClass::Tyrrhenian,
        "Nave de guerra eletrônica",
        118.0,
        arms(Missile::Zonda, Rail::Forte, Cannon::Sentinela),
    )
    .guns(6.4, 40)
    .missiles(9.0, 14)
    .engines(1.0, 0.92)
}

/// Directorate jammer: a slender hull through the middle of its own antenna.
pub(super) fn metis() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -25.0], [4.6, 3.9, 27.0], 78.0);
    l.hull([0.0, 0.0, 21.0], [7.6, 6.2, 23.0], 74.0);
    for (x, y, half) in [
        (0.0, 16.4, [9.0, 1.4, 2.6]),
        (0.0, -16.4, [9.0, 1.4, 2.6]),
        (16.4, 0.0, [1.4, 9.0, 2.6]),
        (-16.4, 0.0, [1.4, 9.0, 2.6]),
    ] {
        l.hull([x, y, -4.0], half, 26.0);
    }
    l.rooms(
        0.0,
        &[
            (K::Bridge, -36.0, [3.2, 2.7, 3.4]),
            (K::Quarters, -26.0, [3.4, 2.9, 4.0]),
            (K::Magazine, -14.0, [3.4, 2.9, 4.6]),
            (K::Engineering, 4.0, [4.8, 4.0, 3.6]),
            (K::Reactor, 21.0, [5.4, 4.8, 6.4]),
            (K::Drive, 52.0, [6.2, 6.2, 8.4]),
        ],
    );
    l.mirrored(K::Tank, [7.8, 0.0, 30.0], [2.5, 3.8, 9.0]);
    l.module(K::Sensors, [0.0, 6.2, -34.0], [1.2, 2.4, 1.2]);
    l.jets(1.0, &[[5.0, 0.0, -44.0], [8.4, 3.2, 38.0]]);
    l.mirrored(K::Radiator, [15.4, 0.0, 34.0], [7.0, 0.34, 9.6]);
    l.turret(0.0, -3.9, -24.0, 0.7);
    l.launchers(5.0, AHEAD, &[[1.9, 0.0, -52.8], [-1.9, 0.0, -52.8]]);
    l.pdc([0.0, 17.8, -4.0], UP);
    l.pdc([0.0, -17.8, -4.0], DOWN);
    l.guns([17.8, 0.0, -4.0], ASIDE);
    l.guns([4.6, 0.0, -28.0], ASIDE);
    l.pdc([0.0, 6.2, 8.0], UP);
    l.pdc([0.0, -6.2, 8.0], DOWN);
    l.launch(
        ShipClass::Metis,
        "Nave de guerra eletrônica",
        114.0,
        arms(Missile::Serpe, Rail::Florete, Cannon::Libelula),
    )
    .guns(4.8, 40)
    .missiles(8.0, 14)
    .engines(1.06, 0.98)
}

/// Free Front jammer: an observatory that was cut from its moon and given an engine.
pub(super) fn tarqeq() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -47.0], [6.4, 5.6, 9.0], 58.0);
    l.hull([0.0, 0.0, -10.0], [3.0, 3.0, 29.0], 40.0);
    l.hull([0.0, 21.0, -14.0], [13.0, 13.0, 3.4], 20.0);
    l.hull([0.0, 0.0, 32.0], [9.6, 9.6, 13.0], 66.0);
    l.module(K::Bridge, [0.0, 0.0, -50.6], [4.6, 3.8, 3.6]);
    l.module(K::Quarters, [0.0, 0.0, -42.0], [4.6, 3.8, 3.4]);
    l.module(K::Magazine, [0.0, 0.0, -28.0], [2.4, 2.4, 6.0]);
    l.rooms(
        0.0,
        &[
            (K::Engineering, 23.6, [5.8, 5.8, 3.2]),
            (K::Reactor, 35.0, [6.4, 6.4, 6.8]),
            (K::Drive, 55.0, [7.6, 7.6, 9.0]),
        ],
    );
    l.mirrored(K::Tank, [7.6, 0.0, 0.0], [4.2, 4.2, 9.0]);
    l.module(K::Sensors, [0.0, 21.0, -31.0], [1.4, 1.4, 2.6]);
    l.jets(1.2, &[[7.6, 0.0, -48.0], [10.8, 0.0, 36.0]]);
    l.mirrored(K::Radiator, [17.4, 0.0, 34.0], [7.6, 0.36, 10.4]);
    l.turret(0.0, -5.6, -46.0, 0.8);
    l.launchers(5.5, AHEAD, &[[3.6, -2.6, -56.6], [-3.6, -2.6, -56.6]]);
    l.pdc([0.0, 5.6, -50.0], UP);
    l.pdc([0.0, -9.6, 28.0], DOWN);
    l.guns([6.4, 0.0, -44.0], ASIDE);
    l.guns([11.8, 0.0, 0.0], ASIDE);
    l.guns([9.6, 0.0, 26.0], ASIDE);
    l.pdc([0.0, 9.6, 36.0], UP);
    l.launch(
        ShipClass::Tarqeq,
        "Nave de guerra eletrônica",
        122.0,
        arms(Missile::Arpao, Rail::Pua, Cannon::Lixa),
    )
    .guns(5.6, 36)
    .missiles(9.0, 12)
    .engines(0.96, 0.9)
}

/// Coalition tender: a floating dock with cranes over an open deck of crates.
pub(super) fn hudson() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -57.0], [8.4, 7.6, 7.0], 88.0);
    l.hull([0.0, -5.6, -6.0], [6.4, 3.2, 44.0], 58.0);
    l.hull([0.0, 3.0, -10.0], [11.4, 5.4, 27.0], 32.0);
    l.hull([0.0, 0.0, 50.0], [10.4, 10.4, 13.0], 70.0);
    l.module(K::Bridge, [0.0, 0.0, -60.4], [5.6, 5.0, 3.0]);
    l.module(K::Quarters, [0.0, 0.0, -53.8], [5.6, 5.0, 3.0]);
    l.module(K::Engineering, [0.0, 2.6, -28.0], [7.6, 3.8, 6.0]);
    l.mirrored(K::Magazine, [5.6, 2.6, -8.0], [3.6, 3.6, 8.0]);
    l.module(K::Quarters, [0.0, 2.6, 9.0], [7.6, 3.8, 5.0]);
    l.module(K::Reactor, [0.0, 0.0, 49.0], [6.8, 6.8, 7.6]);
    l.mirrored(K::Drive, [5.6, 0.0, 71.0], [5.2, 5.2, 8.4]);
    l.mirrored(K::Tank, [12.0, 0.0, 50.0], [3.2, 5.0, 10.4]);
    l.module(K::Sensors, [0.0, 10.4, -57.0], [1.4, 2.8, 1.4]);
    l.jets(1.3, &[[9.6, 0.0, -58.0], [11.0, 6.0, 60.0]]);
    l.module(K::Radiator, [0.0, 19.0, 51.0], [0.42, 8.6, 11.4]);
    l.module(K::Radiator, [0.0, -19.0, 51.0], [0.42, 8.6, 11.4]);
    l.turret(0.0, -8.8, -34.0, 0.8);
    l.launchers(6.0, AHEAD, &[[3.4, 4.4, -65.0], [-3.4, 4.4, -65.0]]);
    l.guns([8.4, 0.0, -53.0], ASIDE);
    l.guns([11.4, 3.0, -30.0], ASIDE);
    l.guns([11.4, 3.0, 10.0], ASIDE);
    l.pdc([0.0, 10.4, 40.0], UP);
    l.pdc([0.0, -10.4, 40.0], DOWN);
    l.launch(
        ShipClass::Hudson,
        "Nave de apoio",
        146.0,
        arms(Missile::Minuano, Rail::Aldeia, Cannon::Guarda),
    )
    .guns(4.6, 50)
    .missiles(10.0, 16)
    .engines(0.86, 0.8)
}

/// Directorate tender: three pressure spheres in a cage, workshop, hospital and garden.
pub(super) fn hestia() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -45.0], [4.6, 4.0, 15.0], 72.0);
    for z in [-20.0, 0.0, 20.0] {
        l.hull([0.0, 0.0, z], [7.6, 7.6, 7.6], 46.0);
    }
    l.hull([0.0, 0.0, 42.0], [8.4, 7.0, 16.0], 68.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -48.0, [3.2, 2.8, 3.4]),
            (K::Magazine, -37.0, [3.4, 3.0, 5.0]),
            (K::Quarters, -20.0, [5.4, 5.4, 5.4]),
            (K::Engineering, 0.0, [5.4, 5.4, 5.4]),
            (K::Quarters, 20.0, [5.4, 5.4, 5.4]),
            (K::Reactor, 41.0, [5.8, 5.4, 6.8]),
            (K::Drive, 67.0, [6.8, 6.8, 8.6]),
        ],
    );
    l.mirrored(K::Tank, [8.8, 0.0, 43.0], [2.8, 4.2, 9.6]);
    l.module(K::Sensors, [0.0, 6.4, -42.0], [1.2, 2.4, 1.2]);
    l.jets(1.1, &[[5.2, 0.0, -52.0], [9.0, 4.0, 52.0]]);
    l.mirrored(K::Radiator, [17.0, 0.0, 46.0], [7.6, 0.36, 10.4]);
    l.turret(0.0, -4.0, -46.0, 0.72);
    l.launchers(5.0, AHEAD, &[[1.9, 0.0, -61.0], [-1.9, 0.0, -61.0]]);
    l.guns([4.6, 0.0, -40.0], ASIDE);
    l.guns([11.0, 0.0, -10.0], ASIDE);
    l.guns([11.0, 0.0, 10.0], ASIDE);
    l.pdc([0.0, 7.0, 34.0], UP);
    l.pdc([0.0, -7.0, 34.0], DOWN);
    l.launch(
        ShipClass::Hestia,
        "Nave de apoio",
        136.0,
        arms(Missile::Urutu, Rail::Agulha, Cannon::Vespa),
    )
    .guns(3.4, 50)
    .missiles(9.0, 14)
    .engines(0.9, 0.86)
}

/// Free Front tender: three brewery vats on a spine, and a crane for each.
pub(super) fn suttung() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 1.0, -57.0], [7.0, 6.0, 9.0], 58.0);
    l.hull([0.0, 0.0, -6.0], [3.2, 3.2, 44.0], 40.0);
    for z in [-30.0, -4.0, 22.0] {
        l.hull([0.0, 0.0, z], [10.0, 10.0, 9.0], 40.0);
    }
    l.hull([0.0, 0.0, 48.0], [10.6, 10.6, 12.0], 66.0);
    l.module(K::Bridge, [0.0, 1.4, -60.6], [5.0, 4.0, 3.4]);
    l.module(K::Quarters, [0.0, 1.0, -52.6], [5.0, 4.0, 3.2]);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -30.0, [6.4, 6.4, 6.6]),
            (K::Engineering, -4.0, [6.4, 6.4, 6.6]),
            (K::Quarters, 22.0, [6.4, 6.4, 6.6]),
            (K::Reactor, 48.0, [6.8, 6.8, 7.4]),
            (K::Drive, 69.0, [8.2, 8.2, 9.4]),
        ],
    );
    l.mirrored(K::Tank, [13.4, 0.0, 48.0], [4.4, 4.4, 9.0]);
    l.module(K::Sensors, [-3.0, 10.0, -56.0], [1.2, 3.0, 1.2]);
    l.jets(1.3, &[[8.2, 1.0, -60.0], [11.4, 6.0, 56.0]]);
    l.module(K::Radiator, [0.0, 19.4, 50.0], [0.42, 8.8, 11.4]);
    l.module(K::Radiator, [0.0, -19.4, 50.0], [0.42, 8.8, 11.4]);
    l.turret(0.0, -5.0, -56.0, 0.85);
    l.launchers(5.5, AHEAD, &[[4.2, -2.0, -66.6], [-4.2, -2.0, -66.6]]);
    l.guns([10.0, 0.0, -30.0], ASIDE);
    l.guns([10.0, 0.0, -4.0], ASIDE);
    l.guns([10.0, 0.0, 22.0], ASIDE);
    l.pdc([0.0, 10.0, -30.0], UP);
    l.pdc([0.0, -10.0, 22.0], DOWN);
    l.launch(
        ShipClass::Suttung,
        "Nave de apoio",
        146.0,
        arms(Missile::Rebite, Rail::Pua, Cannon::Prego),
    )
    .guns(4.0, 44)
    .missiles(9.0, 14)
    .engines(0.86, 0.82)
}

/// Propellant tanker: eight spheres around a spine, and a crew that lives far from them.
pub(super) fn tanker() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -70.0], [6.4, 5.6, 7.0], 20.0);
    l.hull([0.0, 0.0, -4.0], [2.8, 2.8, 60.0], 16.0);
    l.hull([0.0, 0.0, 62.0], [8.0, 8.0, 8.0], 22.0);
    l.module(K::Bridge, [0.0, 0.0, -72.4], [4.4, 3.6, 3.0]);
    l.module(K::Quarters, [0.0, 0.0, -66.4], [4.4, 3.6, 2.6]);
    l.module(K::Engineering, [0.0, 0.0, 57.6], [4.6, 4.6, 2.4]);
    l.module(K::Reactor, [0.0, 0.0, 64.4], [5.0, 5.0, 4.0]);
    l.module(K::Drive, [0.0, 0.0, 78.0], [6.6, 6.6, 7.4]);
    for z in [-40.0, -14.0, 12.0, 38.0] {
        l.mirrored(K::Tank, [12.6, 0.0, z], [10.0, 10.0, 10.0]);
    }
    l.module(K::Sensors, [3.0, 8.4, -69.0], [1.0, 2.4, 1.0]);
    l.jets(0.9, &[[7.4, 0.0, -72.0], [9.0, 0.0, 62.0]]);
    l.module(K::Radiator, [0.0, 15.0, 60.0], [0.34, 6.8, 7.0]);
    l.module(K::Radiator, [0.0, -15.0, 60.0], [0.34, 6.8, 7.0]);
    l.pdc([0.0, 5.6, -72.0], UP);
    l.pdc([0.0, -5.6, -72.0], DOWN);
    l.launch(
        ShipClass::Tanker,
        "Petroleiro",
        164.0,
        arms(Missile::Rebite, Rail::Pua, Cannon::Prego),
    )
    .guns(9.0, 0)
    .missiles(9.0, 0)
    .engines(0.42, 0.4)
}

/// Passenger liner: decks of cabins behind a promenade that turns.
pub(super) fn liner() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -76.0], [7.0, 6.0, 10.0], 18.0);
    l.hull([0.0, 0.0, -40.0], [9.0, 8.0, 26.0], 16.0);
    l.hull([0.0, 0.0, 26.0], [10.0, 9.0, 30.0], 16.0);
    l.hull([0.0, 0.0, 70.0], [8.0, 8.0, 14.0], 20.0);
    for (x, y, half) in [
        (0.0, 22.0, [12.0, 2.6, 4.0]),
        (0.0, -22.0, [12.0, 2.6, 4.0]),
        (22.0, 0.0, [2.6, 12.0, 4.0]),
        (-22.0, 0.0, [2.6, 12.0, 4.0]),
    ] {
        l.hull([x, y, -9.0], half, 12.0);
    }
    l.rooms(
        0.0,
        &[
            (K::Bridge, -78.0, [4.8, 3.8, 4.0]),
            (K::Quarters, -50.0, [6.6, 5.6, 10.0]),
            (K::Quarters, -26.0, [6.6, 5.6, 9.0]),
            (K::Quarters, 14.0, [7.4, 6.4, 11.0]),
            (K::Quarters, 40.0, [7.4, 6.4, 10.0]),
            (K::Engineering, 61.0, [5.4, 5.4, 3.0]),
            (K::Reactor, 71.0, [5.4, 5.4, 5.6]),
            (K::Drive, 92.0, [6.8, 6.8, 8.0]),
        ],
    );
    l.mirrored(K::Tank, [10.6, 0.0, 68.0], [3.4, 5.0, 10.0]);
    l.module(K::Sensors, [0.0, 8.6, -76.0], [1.0, 2.6, 1.0]);
    l.jets(1.0, &[[7.8, 0.0, -80.0], [9.0, 4.0, 78.0]]);
    l.module(K::Radiator, [0.0, 16.0, 72.0], [0.34, 7.6, 10.0]);
    l.module(K::Radiator, [0.0, -16.0, 72.0], [0.34, 7.6, 10.0]);
    l.pdc([0.0, 9.0, 50.0], UP);
    l.pdc([0.0, -9.0, 50.0], DOWN);
    l.launch(
        ShipClass::Liner,
        "Nave de passageiros",
        188.0,
        arms(Missile::Rebite, Rail::Pua, Cannon::Prego),
    )
    .guns(9.0, 0)
    .missiles(9.0, 0)
    .engines(0.5, 0.36)
}

/// Station made of modules: a hub, four arms and a battery at the end of each.
pub(super) fn station() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, 0.0], [15.0, 15.0, 30.0], 120.0);
    l.hull([0.0, 0.0, -44.0], [9.0, 9.0, 14.0], 90.0);
    l.hull([0.0, 0.0, 46.0], [11.0, 11.0, 16.0], 90.0);
    l.module(K::Bridge, [0.0, 0.0, -46.0], [6.4, 6.4, 5.0]);
    l.rooms(
        0.0,
        &[
            (K::Quarters, -20.0, [9.0, 9.0, 6.4]),
            (K::Engineering, -4.0, [9.0, 9.0, 5.0]),
            (K::Reactor, 14.0, [9.0, 9.0, 8.6]),
        ],
    );
    for (x, y) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        // Boxes lie along the axes: the arm is long one way and thin the other two.
        let long = |reach: f64, thin: f64, deep: f64| {
            let side = |along: f64| if f64::abs(along) > 0.5 { reach } else { thin };
            [side(x), side(y), deep]
        };
        l.hull([x * 33.0, y * 33.0, 0.0], long(18.0, 4.0, 4.0), 40.0);
        l.hull([x * 62.0, y * 62.0, 0.0], [12.0, 12.0, 20.0], 96.0);
        l.module(K::Magazine, [x * 62.0, y * 62.0, 8.0], [6.0, 6.0, 7.0]);
        l.module(
            K::Radiator,
            [x * 33.0, y * 33.0, 24.0],
            long(13.0, 0.5, 16.0),
        );
        l.jets_at([x * 62.0, y * 62.0, 22.0], 1.8);
    }
    l.module(K::Tank, [0.0, 0.0, 46.0], [8.0, 8.0, 10.0]);
    l.module(K::Sensors, [0.0, 0.0, -64.0], [2.4, 2.4, 6.0]);
    for y in [1.0, -1.0] {
        l.turret(-6.0, y * 74.0, -8.0, 1.1);
        l.turret(6.0, y * 74.0, 8.0, 1.1);
        l.turret(62.0, y * 12.0, -4.0, 1.1);
        l.turret(-62.0, y * 12.0, -4.0, 1.1);
    }
    for (x, y) in [(62.0, 0.0), (-62.0, 0.0), (0.0, 62.0), (0.0, -62.0)] {
        l.launchers(
            8.0,
            AHEAD,
            &[[x + 4.0, y + 4.0, -21.0], [x - 4.0, y - 4.0, -21.0]],
        );
        let out = [x / 62.0, y / 62.0, 0.0];
        l.pdc(
            [
                x + out[0] * 12.0,
                y + out[1] * 12.0,
                if x == 0.0 { -17.0 } else { 0.0 },
            ],
            out,
        );
        l.pdc([x, y, 20.0], [0.0, 0.0, 1.0]);
    }
    for z in [-24.0, 24.0] {
        l.guns([15.0, 0.0, z], ASIDE);
        l.pdc([0.0, 15.0, z], UP);
        l.pdc([0.0, -15.0, z], DOWN);
    }
    let mut ship = l
        .launch(
            ShipClass::Station,
            "Estação modular",
            148.0,
            arms(Missile::Marreta, Rail::Malho, Cannon::Lixa),
        )
        .guns(8.0, 480)
        .missiles(8.0, 60);
    (ship.cruise_g, ship.max_g, ship.strafe_g) = (0.01, 0.02, 0.03);
    (ship.turn_acceleration, ship.turn_rate) = (0.02, 0.05);
    ship.delta_v = 2_000.0;
    ship.pdc_rounds = 6_000;
    ship
}
