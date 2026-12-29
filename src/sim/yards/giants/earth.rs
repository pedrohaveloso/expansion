//! Coalition giants: the same drums and plates, with a whole port behind them.

use super::super::super::arms::{Cannon, Missile, Rail};
use super::super::super::spec::{ModuleKind as K, ShipClass, ShipSpec};
use super::super::{Layout, arms};

/// Three gun drums on one shaft, so that no missile finds a side with fewer cannons.
pub(in super::super) fn celebes() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -130.0], [19.0, 19.0, 5.0], 190.0);
    l.hull([0.0, 0.0, -38.0], [11.0, 11.0, 88.0], 92.0);
    for z in [-92.0, -38.0, 16.0] {
        l.round([0.0, 0.0, z], 20.0, 9.0, 112.0);
        l.collar(21.0, z, 12);
    }
    l.hull([0.0, 0.0, 78.0], [19.0, 19.0, 30.0], 105.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -112.0, [7.6, 7.6, 9.0]),
            (K::Bridge, -90.0, [10.0, 9.0, 6.0]),
            (K::Quarters, -64.0, [8.0, 8.0, 12.0]),
            (K::Quarters, -36.0, [10.0, 10.0, 7.0]),
            (K::Magazine, -10.0, [7.6, 7.6, 10.0]),
            (K::Engineering, 16.0, [10.0, 10.0, 7.0]),
            (K::Reactor, 76.0, [11.0, 11.0, 12.0]),
        ],
    );
    for (x, y) in [(9.4, 9.4), (-9.4, 9.4), (-9.4, -9.4), (9.4, -9.4)] {
        l.module(K::Drive, [x, y, 122.0], [8.0, 8.0, 15.0]);
    }
    for z in [-65.0, -11.0] {
        l.mirrored(K::Tank, [16.4, 0.0, z], [5.0, 5.0, 14.0]);
    }
    l.module(K::Sensors, [0.0, 26.0, 70.0], [3.0, 7.4, 3.0]);
    l.jets(2.0, &[[19.8, 0.0, -124.0], [19.8, 9.0, 98.0]]);
    l.mirrored(K::Radiator, [36.0, 0.0, 80.0], [15.0, 0.6, 22.0]);
    l.module(K::Radiator, [0.0, -36.0, 80.0], [0.6, 15.0, 22.0]);
    l.both_decks(0.0, 20.0, 1.4, 0.0, &[-92.0, 16.0]);
    l.bow_cells(
        -135.8,
        &[(5.0, 4.4), (5.0, -4.4), (11.0, 4.4), (11.0, -4.4)],
    );
    l.flank(19.0, 0.0, 0.0, &[60.0]);
    l.launch(
        ShipClass::Celebes,
        "Cruzador de barragem",
        280.0,
        arms(Missile::Zonda, Rail::Bastiao, Cannon::Sentinela),
    )
    .guns(9.0, 150)
    .missiles(9.0, 60)
    .engines(1.34, 1.0)
}

/// Gun decks in terraces above and below a wide hull, like a hill with cannons.
pub(in super::super) fn okhotsk() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -188.0], [30.0, 16.0, 6.0], 220.0);
    l.hull([0.0, 0.0, -110.0], [17.0, 12.0, 74.0], 112.0);
    l.hull([0.0, 0.0, 30.0], [26.0, 15.0, 66.0], 118.0);
    for up in [1.0, -1.0] {
        l.hull([0.0, up * 20.0, 30.0], [18.0, 6.0, 50.0], 100.0);
        l.hull([0.0, up * 30.0, 26.0], [11.0, 5.0, 30.0], 92.0);
        l.flank(18.0, up * 20.0, up * 0.5, &[-8.0, 18.0, 44.0, 70.0]);
        l.flank(11.0, up * 30.0, up * 0.7, &[4.0, 26.0, 48.0]);
    }
    l.hull([0.0, 0.0, 130.0], [24.0, 20.0, 36.0], 115.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -156.0, [10.0, 8.0, 12.0]),
            (K::Quarters, -116.0, [11.0, 8.0, 16.0]),
            (K::Engineering, -76.0, [11.0, 8.0, 8.0]),
            (K::Quarters, -6.0, [17.0, 11.0, 14.0]),
            (K::Magazine, 38.0, [15.0, 11.0, 14.0]),
            (K::Engineering, 78.0, [14.0, 11.0, 9.0]),
            (K::Reactor, 128.0, [14.0, 14.0, 16.0]),
        ],
    );
    l.module(K::Bridge, [0.0, 30.0, 8.0], [7.6, 3.8, 7.0]);
    for (x, y) in [(13.0, 10.4), (-13.0, 10.4), (-13.0, -10.4), (13.0, -10.4)] {
        l.module(K::Drive, [x, y, 183.0], [9.8, 9.8, 17.0]);
    }
    l.mirrored(K::Tank, [33.4, 0.0, 34.0], [7.0, 8.0, 36.0]);
    l.module(K::Sensors, [0.0, 42.0, 30.0], [3.4, 7.4, 3.4]);
    l.jets(2.4, &[[31.0, 0.0, -186.0], [25.0, 9.0, 150.0]]);
    l.mirrored(K::Radiator, [46.0, 0.0, 130.0], [20.0, 0.7, 30.0]);
    l.both_decks(0.0, 12.0, 1.7, 6.0, &[-150.0, -92.0]);
    l.bow_cells(
        -194.8,
        &[
            (6.0, 5.0),
            (6.0, -5.0),
            (14.0, 5.0),
            (14.0, -5.0),
            (22.0, 0.0),
        ],
    );
    l.flank(17.0, 0.0, 0.0, &[-140.0, -112.0, -84.0]);
    l.flank(24.0, 0.0, 0.0, &[104.0, 156.0]);
    l.launch(
        ShipClass::Okhotsk,
        "Muralha antimíssil",
        400.0,
        arms(Missile::Harmata, Rail::Bastiao, Cannon::Sentinela),
    )
    .guns(9.0, 220)
    .missiles(9.0, 110)
    .engines(1.36, 0.96)
}

/// Six turrets along one long deck; everything else stands behind them.
pub(in super::super) fn beaufort() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -153.0], [26.0, 13.0, 6.0], 300.0);
    l.hull([0.0, 0.0, -50.0], [21.0, 11.0, 98.0], 145.0);
    l.hull([0.0, 0.0, 92.0], [28.0, 16.0, 46.0], 132.0);
    l.hull([0.0, 23.0, 82.0], [10.0, 8.0, 22.0], 112.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -128.0, [12.0, 7.0, 11.0]),
            (K::Quarters, -96.0, [13.0, 7.0, 13.0]),
            (K::Magazine, -60.0, [12.0, 7.0, 11.0]),
            (K::Quarters, -20.0, [13.0, 7.0, 13.0]),
            (K::Engineering, 26.0, [13.0, 7.6, 8.0]),
            (K::Reactor, 88.0, [13.0, 12.0, 15.0]),
        ],
    );
    l.module(K::Bridge, [0.0, 23.0, 68.0], [6.8, 5.4, 6.4]);
    l.mirrored(K::Drive, [14.0, 0.0, 152.0], [12.0, 12.0, 16.0]);
    l.mirrored(K::Tank, [28.6, 0.0, -4.0], [7.0, 7.4, 36.0]);
    l.module(K::Sensors, [0.0, 38.0, 84.0], [3.4, 7.4, 3.4]);
    l.jets(2.2, &[[27.0, 0.0, -150.0], [29.0, 7.0, 124.0]]);
    l.module(K::Radiator, [0.0, -36.0, 94.0], [0.7, 20.0, 32.0]);
    l.mirrored(K::Radiator, [19.0, 33.0, 108.0], [0.7, 17.0, 22.0]);
    for z in [-122.0, -80.0, -38.0, 4.0] {
        l.turret(0.0, 11.0, z, 2.0);
    }
    l.turret(0.0, -11.0, -102.0, 2.0);
    l.turret(0.0, -11.0, -52.0, 2.0);
    l.bow_cells(-159.8, &[(7.0, 0.0), (14.0, 4.0), (14.0, -4.0)]);
    l.flank(28.0, 0.0, 0.0, &[64.0, 112.0]);
    l.flank(21.0, 3.6, 0.4, &[-132.0, -98.0, -62.0]);
    l.flank(21.0, -3.6, -0.4, &[-132.0, -98.0, -62.0]);
    l.flank(10.0, 23.0, 0.4, &[66.0, 82.0]);
    for z in [60.0, 116.0] {
        l.guns([15.0, -16.0, z], [0.2, -1.0, 0.0]);
    }
    l.launch(
        ShipClass::Beaufort,
        "Bateria de linha",
        330.0,
        arms(Missile::Zonda, Rail::Cidadela, Cannon::Baluarte),
    )
    .guns(10.5, 300)
    .missiles(10.0, 44)
    .engines(1.3, 0.94)
}

/// Two gun hulls with a siege gun as long as a cruiser between them.
pub(in super::super) fn laptev() -> ShipSpec {
    let mut l = Layout::new();
    for x in [31.0, -31.0] {
        l.hull([x, 0.0, -176.0], [18.0, 18.0, 6.0], 330.0);
        l.hull([x, 0.0, -64.0], [14.0, 14.0, 108.0], 150.0);
        l.module(K::Magazine, [x, 0.0, -140.0], [9.0, 9.0, 13.0]);
        l.module(K::Quarters, [x, 0.0, -92.0], [9.0, 9.0, 17.0]);
        l.module(K::Magazine, [x, 0.0, -40.0], [9.0, 9.0, 13.0]);
        for z in [-140.0, -84.0, -28.0] {
            l.raised_turret(x, 14.0, z, 2.0, 2.6);
        }
        l.raised_turret(x, -14.0, -112.0, 2.0, 2.6);
        l.raised_turret(x, -14.0, -56.0, 2.0, 2.6);
    }
    l.hull([0.0, 0.0, 12.0], [17.0, 12.0, 60.0], 140.0);
    l.hull([0.0, 0.0, 132.0], [45.0, 22.0, 62.0], 135.0);
    l.hull([0.0, 30.0, 116.0], [12.0, 9.0, 28.0], 120.0);
    l.rooms(
        0.0,
        &[
            (K::Quarters, 22.0, [12.0, 8.0, 16.0]),
            (K::Engineering, 56.0, [12.0, 8.0, 9.0]),
            (K::Reactor, 126.0, [16.0, 15.0, 18.0]),
        ],
    );
    l.mirrored(K::Engineering, [31.0, 0.0, 90.0], [9.0, 10.0, 9.0]);
    l.module(K::Bridge, [0.0, 30.0, 98.0], [8.4, 6.0, 7.6]);
    for x in [-29.0, 0.0, 29.0] {
        l.module(K::Drive, [x, 0.0, 211.0], [13.0, 13.0, 19.0]);
    }
    for y in [23.0, -23.0] {
        l.module(K::Tank, [0.0, y, 20.0], [10.0, 9.0, 40.0]);
    }
    l.module(K::Sensors, [0.0, 47.0, 120.0], [4.0, 8.6, 4.0]);
    l.jets(2.7, &[[50.0, 0.0, -172.0], [46.6, 9.0, 176.0]]);
    l.mirrored(K::Radiator, [68.0, 0.0, 132.0], [22.0, 0.8, 40.0]);
    l.module(K::Radiator, [0.0, -46.0, 136.0], [0.8, 23.0, 38.0]);
    l.keel([0.0, 0.0, -206.0], 150.0, 3.6);
    l.bow_cells(
        -182.8,
        &[(26.0, 5.0), (26.0, -5.0), (36.0, 5.0), (36.0, -5.0)],
    );
    l.flank(45.0, 0.0, 0.0, &[-150.0, -116.0, -82.0, -48.0, -14.0, 20.0]);
    l.flank(45.0, 7.0, 0.3, &[92.0, 126.0, 160.0]);
    l.flank(45.0, -7.0, -0.3, &[92.0, 126.0, 160.0]);
    l.flank(12.0, 30.0, 0.5, &[104.0, 132.0]);
    for z in [88.0, 164.0] {
        l.guns([28.0, -22.0, z], [0.2, -1.0, 0.0]);
    }
    l.launch(
        ShipClass::Laptev,
        "Fortaleza de artilharia",
        460.0,
        arms(Missile::Mistral, Rail::Cidadela, Cannon::Baluarte),
    )
    .guns(10.5, 420)
    .missiles(10.0, 70)
    .engines(1.34, 0.9)
}

/// Six silos around a shaft, all looking ahead past a small bow plate.
pub(in super::super) fn arafura() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -146.0], [15.0, 15.0, 6.0], 220.0);
    l.hull([0.0, 0.0, -34.0], [12.0, 12.0, 108.0], 100.0);
    for spot in 0..6 {
        let (y, x) = (f64::from(spot) * std::f64::consts::FRAC_PI_3).sin_cos();
        let (x, y) = (x * 27.0, y * 27.0);
        l.hull([x, y, -32.0], [9.0, 9.0, 46.0], 120.0);
        l.module(K::Magazine, [x, y, -24.0], [6.0, 6.0, 20.0]);
        for side in [4.0, -4.0] {
            l.launchers(12.0, super::AHEAD, &[[x + side, y, -78.8]]);
        }
        let out = [x / 27.0, y / 27.0, 0.0];
        for z in [-56.0, -10.0] {
            l.pdc([x + out[0] * 9.0, y + out[1] * 9.0, z], out);
        }
    }
    l.hull([0.0, 0.0, 104.0], [25.0, 20.0, 34.0], 112.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -122.0, [8.0, 8.0, 7.0]),
            (K::Quarters, -96.0, [8.0, 8.0, 13.0]),
            (K::Quarters, -50.0, [8.0, 8.0, 13.0]),
            (K::Engineering, 40.0, [8.0, 8.0, 9.0]),
            (K::Reactor, 100.0, [13.0, 13.0, 14.0]),
        ],
    );
    l.module(K::Drive, [0.0, 10.4, 154.0], [10.0, 10.0, 16.0]);
    l.mirrored(K::Drive, [12.6, -8.4, 154.0], [10.0, 10.0, 16.0]);
    l.mirrored(K::Tank, [20.0, 0.0, 44.0], [7.0, 7.0, 20.0]);
    l.module(K::Sensors, [0.0, 27.4, 92.0], [3.0, 7.4, 3.0]);
    l.jets(2.1, &[[16.4, 0.0, -140.0], [26.0, 8.0, 126.0]]);
    l.mirrored(K::Radiator, [44.0, 0.0, 104.0], [17.0, 0.6, 26.0]);
    l.module(K::Radiator, [0.0, -38.0, 104.0], [0.6, 17.0, 26.0]);
    l.both_decks(0.0, 12.0, 1.5, 4.0, &[-114.0]);
    l.flank(12.0, 0.0, 0.0, &[-126.0, -98.0]);
    l.flank(25.0, 0.0, 0.0, &[84.0, 124.0]);
    l.launch(
        ShipClass::Arafura,
        "Cruzador-arsenal",
        320.0,
        arms(Missile::Harmata, Rail::Bastiao, Cannon::Sentinela),
    )
    .guns(7.0, 120)
    .missiles(13.0, 190)
    .engines(1.32, 0.94)
}

/// Four magazines the size of frigates strung on one spine.
pub(in super::super) fn mirovia() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -204.0], [18.0, 14.0, 24.0], 200.0);
    l.hull([0.0, 0.0, -40.0], [10.0, 10.0, 142.0], 100.0);
    for (index, z) in [-134.0, -66.0, 2.0, 70.0].into_iter().enumerate() {
        l.hull([0.0, 0.0, z], [34.0, 14.0, 26.0], 128.0);
        l.mirrored(K::Magazine, [22.0, 0.0, z], [8.0, 8.6, 17.0]);
        for (x, dz) in [(13.0, -12.0), (25.0, 10.0)] {
            for up in [1.0, -1.0] {
                let y = up * 14.8;
                l.launchers(8.0, [0.0, up, 0.0], &[[x, y, z + dz], [-x, y, z + dz]]);
            }
        }
        let up = if index % 2 == 0 { 14.0 } else { -14.0 };
        l.turret(0.0, up, z, 1.7);
        l.flank(34.0, 0.0, 0.0, &[z - 16.0, z + 16.0]);
        l.pdc([0.0, -up, z - 14.0], [0.0, -up, 0.0]);
        l.pdc([0.0, -up, z + 14.0], [0.0, -up, 0.0]);
    }
    l.hull([0.0, 0.0, 150.0], [31.0, 22.0, 44.0], 120.0);
    l.module(K::Bridge, [0.0, 3.0, -212.0], [10.0, 7.0, 8.0]);
    l.rooms(
        0.0,
        &[
            (K::Quarters, -190.0, [12.0, 9.0, 9.0]),
            (K::Quarters, -100.0, [7.0, 7.0, 13.0]),
            (K::Quarters, -32.0, [7.0, 7.0, 13.0]),
            (K::Engineering, 36.0, [7.0, 7.0, 13.0]),
            (K::Engineering, 118.0, [14.0, 13.0, 8.0]),
            (K::Reactor, 150.0, [16.0, 15.0, 17.0]),
        ],
    );
    for (x, y) in [(16.0, 11.0), (-16.0, 11.0), (-16.0, -11.0), (16.0, -11.0)] {
        l.module(K::Drive, [x, y, 212.0], [10.6, 10.6, 19.0]);
    }
    l.mirrored(K::Tank, [40.0, 0.0, 146.0], [8.4, 9.0, 34.0]);
    l.module(K::Sensors, [0.0, 21.0, -196.0], [3.4, 7.6, 3.4]);
    l.jets(2.6, &[[19.4, 0.0, -212.0], [32.6, 13.0, 178.0]]);
    l.module(K::Radiator, [0.0, 46.0, 150.0], [0.8, 23.0, 36.0]);
    l.module(K::Radiator, [0.0, -46.0, 150.0], [0.8, 23.0, 36.0]);
    l.bow_cells(-229.0, &[(6.0, -6.0), (12.0, -6.0)]);
    l.flank(18.0, 0.0, 0.0, &[-206.0]);
    l.launch(
        ShipClass::Mirovia,
        "Arsenal oceânico",
        470.0,
        arms(Missile::Harmata, Rail::Bastiao, Cannon::Sentinela),
    )
    .guns(8.0, 180)
    .missiles(26.0, 320)
    .engines(1.36, 0.9)
}

/// The Atlantic drawn again half as long: shield, gun drum, citadel and engines.
pub(in super::super) fn levantine() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -158.0], [27.0, 27.0, 7.0], 290.0);
    l.hull([0.0, 0.0, -98.0], [17.0, 17.0, 54.0], 135.0);
    l.hull([0.0, 0.0, 2.0], [24.0, 22.0, 46.0], 140.0);
    l.hull([0.0, 31.0, 10.0], [10.0, 11.0, 17.0], 120.0);
    l.hull([0.0, 0.0, 100.0], [28.0, 24.0, 46.0], 132.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -128.0, [11.0, 11.0, 12.0]),
            (K::Quarters, -92.0, [11.0, 11.0, 14.0]),
            (K::Magazine, -26.0, [14.0, 13.0, 12.0]),
            (K::Quarters, 8.0, [15.0, 14.0, 14.0]),
            (K::Engineering, 40.0, [14.0, 13.0, 9.0]),
            (K::Reactor, 96.0, [15.0, 15.0, 16.0]),
        ],
    );
    l.module(K::Bridge, [0.0, 34.0, 4.0], [6.8, 6.0, 8.0]);
    for (x, y) in [(13.0, 12.0), (-13.0, 12.0), (-13.0, -12.0), (13.0, -12.0)] {
        l.module(K::Drive, [x, y, 160.0], [11.0, 11.0, 17.0]);
    }
    for y in [13.0, -13.0] {
        l.mirrored(K::Tank, [35.0, y, 84.0], [7.6, 7.6, 34.0]);
    }
    l.module(K::Sensors, [0.0, 50.0, 14.0], [3.6, 8.0, 3.6]);
    l.jets(2.3, &[[28.4, 0.0, -152.0], [29.4, 0.0, 132.0]]);
    l.module(K::Radiator, [0.0, 47.0, 102.0], [0.7, 22.0, 30.0]);
    l.module(K::Radiator, [0.0, -47.0, 102.0], [0.7, 22.0, 30.0]);
    l.both_decks(0.0, 17.0, 1.9, 7.0, &[-126.0, -78.0]);
    l.bow_cells(
        -165.8,
        &[(7.0, 7.0), (7.0, -7.0), (15.0, 7.0), (15.0, -7.0)],
    );
    l.flank(24.0, 0.0, 0.0, &[-28.0, 0.0, 28.0]);
    l.flank(17.0, 0.0, 0.0, &[-134.0, -106.0, -78.0]);
    l.flank(10.0, 31.0, 0.3, &[0.0, 20.0]);
    for z in [-34.0, 34.0] {
        l.guns([7.0, 22.0, z], [0.2, 1.0, 0.0]);
        l.guns([7.0, -22.0, z], [0.2, -1.0, 0.0]);
    }
    l.launch(
        ShipClass::Levantine,
        "Cruzador de linha pesado",
        340.0,
        arms(Missile::Harmata, Rail::Cidadela, Cannon::Baluarte),
    )
    .guns(9.0, 230)
    .missiles(9.0, 80)
    .engines(1.32, 0.94)
}

/// The largest thing the Coalition ever launched: a fleet in a single hull.
pub(in super::super) fn panthalassa() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -238.0], [35.0, 35.0, 9.0], 340.0);
    l.hull([0.0, 0.0, -164.0], [23.0, 23.0, 66.0], 155.0);
    l.hull([0.0, 0.0, -34.0], [31.0, 28.0, 66.0], 160.0);
    for x in [48.0, -48.0] {
        l.hull([x, 0.0, 8.0], [11.0, 15.0, 88.0], 170.0);
        l.module(K::Magazine, [x, 0.0, -46.0], [7.0, 10.0, 15.0]);
        l.module(K::Quarters, [x, 0.0, 6.0], [7.0, 10.0, 17.0]);
        for z in [-50.0, 14.0] {
            l.turret(x, 15.0, z, 2.2);
            l.turret(x, -15.0, z + 24.0, 2.2);
        }
    }
    l.hull([0.0, 40.0, -30.0], [13.0, 13.0, 25.0], 140.0);
    l.hull([0.0, 0.0, 118.0], [35.0, 31.0, 86.0], 150.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -206.0, [15.0, 15.0, 14.0]),
            (K::Quarters, -162.0, [15.0, 15.0, 18.0]),
            (K::Engineering, -120.0, [14.0, 14.0, 10.0]),
            (K::Quarters, -62.0, [20.0, 18.0, 18.0]),
            (K::Magazine, -14.0, [20.0, 18.0, 15.0]),
            (K::Quarters, 48.0, [20.0, 18.0, 14.0]),
            (K::Engineering, 82.0, [20.0, 18.0, 11.0]),
            (K::Reactor, 132.0, [19.0, 19.0, 21.0]),
        ],
    );
    l.module(K::Bridge, [0.0, 43.0, -38.0], [9.0, 7.6, 11.0]);
    for (x, y) in [
        (20.0, 17.0),
        (-20.0, 17.0),
        (-20.0, -17.0),
        (20.0, -17.0),
        (0.0, 0.0),
    ] {
        l.module(K::Drive, [x, y, 226.0], [12.4, 12.4, 22.0]);
    }
    for y in [13.0, -13.0] {
        l.mirrored(K::Tank, [46.0, y, 144.0], [10.0, 10.0, 44.0]);
    }
    l.module(K::Sensors, [0.0, 62.0, -24.0], [4.4, 9.4, 4.4]);
    l.jets(3.0, &[[37.0, 0.0, -230.0], [36.8, 0.0, 196.0]]);
    l.module(K::Radiator, [0.0, 58.0, 122.0], [0.9, 26.0, 50.0]);
    l.module(K::Radiator, [0.0, -58.0, 122.0], [0.9, 26.0, 50.0]);
    l.both_decks(0.0, 23.0, 2.3, 9.0, &[-196.0, -134.0]);
    l.bow_cells(
        -247.8,
        &[
            (8.0, 8.0),
            (8.0, -8.0),
            (17.0, 8.0),
            (17.0, -8.0),
            (12.0, 18.0),
            (12.0, -18.0),
        ],
    );
    l.flank(59.0, 0.0, 0.0, &[-66.0, -34.0, -2.0, 30.0, 62.0, 90.0]);
    l.flank(23.0, 0.0, 0.0, &[-192.0, -168.0, -144.0, -118.0]);
    l.flank(13.0, 40.0, 0.3, &[-44.0, -14.0]);
    for z in [-84.0, 10.0] {
        l.guns([9.0, 28.0, z], [0.2, 1.0, 0.0]);
        l.guns([9.0, -28.0, z], [0.2, -1.0, 0.0]);
    }
    l.pdc([0.0, -28.0, -52.0], [0.0, -1.0, 0.0]);
    l.pdc([0.0, -28.0, -22.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Panthalassa,
        "Encouraçado supremo",
        500.0,
        arms(Missile::Harmata, Rail::Cidadela, Cannon::Baluarte),
    )
    .guns(8.0, 460)
    .missiles(9.0, 160)
    .engines(1.4, 0.9)
}

/// Icebreaker: a wedge of armour that the rest of the ship pushes.
pub(in super::super) fn amundsen() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -118.0], [30.0, 21.0, 32.0], 400.0);
    l.hull([0.0, 0.0, -8.0], [21.0, 16.0, 78.0], 160.0);
    for x in [34.0, -34.0] {
        l.hull([x, 0.0, -10.0], [8.0, 13.0, 58.0], 210.0);
        l.module(K::Magazine, [x, 0.0, -30.0], [5.0, 8.0, 14.0]);
    }
    l.hull([0.0, 0.0, 104.0], [27.0, 20.0, 38.0], 145.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -106.0, [12.0, 9.0, 10.0]),
            (K::Bridge, -66.0, [12.0, 9.0, 7.6]),
            (K::Quarters, -36.0, [13.0, 10.0, 13.0]),
            (K::Quarters, 10.0, [13.0, 10.0, 13.0]),
            (K::Engineering, 48.0, [13.0, 10.0, 9.0]),
            (K::Reactor, 102.0, [14.0, 13.0, 15.0]),
        ],
    );
    l.mirrored(K::Drive, [14.6, 0.0, 156.0], [12.0, 12.0, 17.0]);
    l.mirrored(K::Tank, [36.0, 0.0, 92.0], [8.0, 9.0, 28.0]);
    l.module(K::Sensors, [0.0, 23.4, 60.0], [3.2, 7.4, 3.2]);
    l.jets(2.2, &[[31.0, 0.0, -100.0], [28.0, 9.0, 128.0]]);
    l.module(K::Radiator, [0.0, 41.0, 106.0], [0.7, 20.0, 28.0]);
    l.module(K::Radiator, [0.0, -41.0, 106.0], [0.7, 20.0, 28.0]);
    l.both_decks(0.0, 16.0, 1.9, 6.0, &[-56.0, -8.0]);
    l.mirrored_turrets(34.0, 13.0, -34.0, 1.7);
    l.bow_cells(-151.0, &[(5.0, 2.6), (5.0, -2.6), (10.0, 0.0)]);
    l.flank(42.0, 0.0, 0.0, &[-52.0, -26.0, 0.0, 26.0]);
    l.flank(20.0, 21.0, 1.5, &[-104.0]);
    l.flank(20.0, -21.0, -1.5, &[-104.0]);
    l.flank(30.0, 0.0, 0.0, &[-92.0]);
    for z in [80.0, 124.0] {
        l.guns([14.0, 20.0, z], [0.2, 1.0, 0.0]);
        l.guns([14.0, -20.0, z], [0.2, -1.0, 0.0]);
    }
    l.launch(
        ShipClass::Amundsen,
        "Cruzador quebra-gelo",
        310.0,
        arms(Missile::Siroco, Rail::Cidadela, Cannon::Baluarte),
    )
    .guns(13.0, 220)
    .missiles(10.0, 50)
    .engines(1.38, 0.92)
}

/// Two walls with a ship behind them. The guns stand on the walls.
pub(in super::super) fn rheic() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -184.0], [46.0, 30.0, 28.0], 430.0);
    l.hull([0.0, 0.0, -114.0], [24.0, 18.0, 42.0], 160.0);
    l.hull([0.0, 0.0, -58.0], [42.0, 28.0, 14.0], 300.0);
    l.hull([0.0, 0.0, 36.0], [28.0, 21.0, 80.0], 165.0);
    l.hull([0.0, 0.0, 152.0], [35.0, 26.0, 36.0], 155.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -178.0, [18.0, 14.0, 14.0]),
            (K::Quarters, -126.0, [15.0, 11.0, 14.0]),
            (K::Engineering, -92.0, [15.0, 11.0, 9.0]),
            (K::Bridge, -58.0, [14.0, 10.0, 9.0]),
            (K::Quarters, -14.0, [18.0, 13.0, 17.0]),
            (K::Magazine, 30.0, [18.0, 13.0, 15.0]),
            (K::Quarters, 70.0, [18.0, 13.0, 13.0]),
            (K::Engineering, 100.0, [18.0, 13.0, 10.0]),
            (K::Reactor, 150.0, [18.0, 17.0, 19.0]),
        ],
    );
    for x in [-24.0, 0.0, 24.0] {
        l.module(K::Drive, [x, 0.0, 208.0], [11.4, 13.0, 19.0]);
    }
    l.mirrored(K::Tank, [38.0, 9.6, 48.0], [9.0, 9.0, 50.0]);
    l.mirrored(K::Tank, [38.0, -9.6, 48.0], [9.0, 9.0, 50.0]);
    l.module(K::Sensors, [0.0, 29.4, 60.0], [4.0, 8.6, 4.0]);
    l.jets(2.7, &[[47.6, 0.0, -190.0], [36.6, 11.0, 176.0]]);
    l.module(K::Radiator, [0.0, 50.0, 146.0], [0.8, 24.0, 38.0]);
    l.module(K::Radiator, [0.0, -50.0, 146.0], [0.8, 24.0, 38.0]);
    for x in [24.0, -24.0] {
        l.both_decks(x, 30.0, 2.1, 0.0, &[-182.0]);
        l.both_decks(x, 28.0, 2.1, 8.0, &[-58.0]);
    }
    l.bow_cells(
        -212.8,
        &[(8.0, 0.0), (18.0, 10.0), (18.0, -10.0), (30.0, 0.0)],
    );
    l.flank(46.0, 10.0, 0.3, &[-196.0, -170.0]);
    l.flank(46.0, -10.0, -0.3, &[-196.0, -170.0]);
    l.flank(42.0, 9.0, 0.3, &[-58.0]);
    l.flank(42.0, -9.0, -0.3, &[-58.0]);
    for z in [-22.0, 10.0, 42.0, 86.0] {
        l.guns([13.0, 21.0, z], [0.3, 1.0, 0.0]);
        l.guns([13.0, -21.0, z], [0.3, -1.0, 0.0]);
    }
    l.flank(35.0, 0.0, 0.0, &[132.0, 170.0]);
    l.launch(
        ShipClass::Rheic,
        "Aríete de esquadra",
        440.0,
        arms(Missile::Siroco, Rail::Cidadela, Cannon::Baluarte),
    )
    .guns(15.0, 340)
    .missiles(10.0, 90)
    .engines(1.42, 0.88)
}

/// Four flight decks in a cross, each with a carrier's worth of doors.
pub(in super::super) fn biscay() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -20.0], [19.0, 19.0, 176.0], 120.0);
    for (x, y, half) in [
        (35.0, 0.0, [13.0, 22.0, 104.0]),
        (-35.0, 0.0, [13.0, 22.0, 104.0]),
        (0.0, 35.0, [22.0, 13.0, 104.0]),
        (0.0, -35.0, [22.0, 13.0, 104.0]),
    ] {
        l.hull([x, y, -70.0], half, 118.0);
        l.module(
            K::Hangar,
            [x, y, -76.0],
            [half[0] - 4.0, half[1] - 4.0, 84.0],
        );
        l.door([x, y, -175.0], super::AHEAD);
    }
    l.hull([0.0, 0.0, 144.0], [33.0, 33.0, 46.0], 125.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -168.0, [12.0, 12.0, 16.0]),
            (K::Quarters, -120.0, [13.0, 13.0, 20.0]),
            (K::Magazine, -68.0, [12.0, 12.0, 15.0]),
            (K::Quarters, -16.0, [13.0, 13.0, 20.0]),
            (K::Engineering, 40.0, [13.0, 13.0, 11.0]),
            (K::Quarters, 76.0, [13.0, 13.0, 12.0]),
            (K::Reactor, 140.0, [17.0, 17.0, 19.0]),
        ],
    );
    l.hull([0.0, 45.0, 60.0], [10.0, 9.0, 24.0], 105.0);
    l.module(K::Bridge, [0.0, 46.0, 46.0], [7.0, 6.0, 7.0]);
    for (x, y) in [(16.0, 16.0), (-16.0, 16.0), (-16.0, -16.0), (16.0, -16.0)] {
        l.module(K::Drive, [x, y, 210.0], [13.0, 13.0, 20.0]);
    }
    l.mirrored(K::Tank, [31.0, 0.0, 66.0], [10.0, 12.0, 28.0]);
    l.module(K::Sensors, [0.0, 62.0, 64.0], [4.0, 8.6, 4.0]);
    l.jets(2.8, &[[49.6, 0.0, -160.0], [34.8, 12.0, 176.0]]);
    l.mirrored(K::Radiator, [57.0, 0.0, 146.0], [23.0, 0.8, 38.0]);
    l.module(K::Radiator, [0.0, -56.0, 146.0], [0.8, 23.0, 38.0]);
    l.both_decks(0.0, 48.0, 1.7, 0.0, &[-150.0, -40.0]);
    for z in [-140.0, -96.0, -52.0, -8.0] {
        l.doors([49.0, 0.0, z], [1.0, 0.0, 0.0]);
    }
    l.bow_cells(-196.8, &[(6.0, 6.0), (6.0, -6.0), (12.0, 0.0)]);
    for y in [15.0, -15.0] {
        l.flank(48.0, y, y / 50.0, &[-158.0, -118.0, -74.0, -30.0, 22.0]);
    }
    for z in [-120.0, -70.0, 10.0] {
        l.guns([14.0, 48.0, z], [0.3, 1.0, 0.0]);
        l.guns([14.0, -48.0, z], [0.3, -1.0, 0.0]);
    }
    l.flank(33.0, 0.0, 0.0, &[116.0]);
    l.launch(
        ShipClass::Biscay,
        "Superporta-naves",
        480.0,
        arms(Missile::Zonda, Rail::Bastiao, Cannon::Sentinela),
    )
    .guns(8.0, 180)
    .missiles(9.0, 80)
    .engines(1.34, 0.84)
    .carrying(16)
}
