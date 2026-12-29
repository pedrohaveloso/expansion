//! Directorate giants: still blades, only longer.

use super::super::super::arms::{Cannon, Missile, Rail};
use super::super::super::spec::{ModuleKind as K, ShipClass, ShipSpec};
use super::super::{Layout, arms};

/// A needle with two swept wings that carry nothing but guns.
pub(in super::super) fn asteria() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -56.0], [8.0, 7.0, 78.0], 78.0);
    l.hull([0.0, 0.0, 64.0], [17.0, 12.0, 46.0], 84.0);
    for x in [1.0, -1.0] {
        l.hull([x * 38.0, 0.0, 44.0], [5.0, 5.0, 40.0], 80.0);
        l.module(K::Drive, [x * 38.0, 0.0, 94.0], [5.4, 5.4, 11.0]);
    }
    l.rooms(
        0.0,
        &[
            (K::Magazine, -104.0, [4.4, 4.2, 10.0]),
            (K::Bridge, -78.0, [5.0, 4.4, 6.0]),
            (K::Quarters, -52.0, [5.4, 4.8, 12.0]),
            (K::Quarters, -18.0, [5.4, 4.8, 12.0]),
            (K::Magazine, 30.0, [9.0, 7.0, 9.0]),
            (K::Engineering, 48.0, [9.0, 7.0, 6.0]),
            (K::Reactor, 74.0, [9.6, 9.0, 11.0]),
            (K::Drive, 126.0, [11.0, 11.0, 16.0]),
        ],
    );
    l.mirrored(K::Tank, [20.4, 0.0, 78.0], [4.6, 5.0, 24.0]);
    l.module(K::Sensors, [0.0, 10.6, -70.0], [2.2, 6.0, 2.2]);
    l.jets(1.9, &[[8.8, 0.0, -124.0], [43.0, 0.0, 62.0]]);
    l.module(K::Radiator, [0.0, 27.0, 74.0], [0.5, 14.0, 24.0]);
    l.module(K::Radiator, [0.0, -27.0, 74.0], [0.5, 14.0, 24.0]);
    l.both_decks(0.0, 7.0, 1.2, 0.0, &[-34.0]);
    l.bow_cells(6.0, &[(12.0, 3.0), (12.0, -3.0)]);
    l.flank(43.0, 0.0, 0.0, &[16.0, 38.0]);
    for z in [14.0, 38.0, 62.0] {
        l.guns([38.0, 5.0, z], [0.0, 1.0, 0.0]);
        l.guns([38.0, -5.0, z], [0.0, -1.0, 0.0]);
    }
    for z in [-108.0, -84.0, -58.0, -12.0] {
        l.flank(8.0, 0.0, 0.0, &[z]);
    }
    for z in [40.0, 90.0] {
        l.guns([6.0, 12.0, z], [0.3, 1.0, 0.0]);
        l.guns([6.0, -12.0, z], [0.3, -1.0, 0.0]);
    }
    l.launch(
        ShipClass::Asteria,
        "Cruzador de caça",
        284.0,
        arms(Missile::Aspide, Rail::Rapieira, Cannon::Libelula),
    )
    .guns(6.4, 150)
    .missiles(9.0, 44)
    .engines(1.42, 1.02)
}

/// A drawn bow: two horns sweep forward and the arrow is the ship.
pub(in super::super) fn penthesilea() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -78.0], [10.0, 9.0, 112.0], 92.0);
    l.hull([0.0, 0.0, 88.0], [26.0, 15.0, 66.0], 96.0);
    for x in [1.0, -1.0] {
        for (reach, z, half) in [(38.0, 36.0, 20.0), (52.0, -2.0, 22.0), (58.0, -46.0, 26.0)] {
            l.hull([x * reach, 0.0, z], [8.0, 6.0, half], 104.0);
            for y in [6.0, -6.0] {
                l.pdc([x * reach, y, z], [0.0, y, 0.0]);
            }
            l.pdc([x * (reach + 8.0), 0.0, z], [x, 0.0, 0.0]);
        }
        l.module(K::Magazine, [x * 52.0, 0.0, -2.0], [5.0, 4.0, 13.0]);
        l.launchers(8.0, super::AHEAD, &[[x * 58.0, 0.0, -72.8]]);
    }
    l.rooms(
        0.0,
        &[
            (K::Magazine, -150.0, [6.0, 5.6, 13.0]),
            (K::Bridge, -118.0, [6.6, 6.0, 8.0]),
            (K::Quarters, -88.0, [6.6, 6.0, 15.0]),
            (K::Quarters, -46.0, [6.6, 6.0, 15.0]),
            (K::Engineering, -8.0, [6.6, 6.0, 9.0]),
            (K::Quarters, 46.0, [14.0, 9.4, 13.0]),
            (K::Engineering, 76.0, [14.0, 9.4, 8.0]),
            (K::Reactor, 110.0, [13.0, 12.0, 15.0]),
        ],
    );
    l.module(K::Drive, [0.0, 0.0, 174.0], [15.0, 13.0, 20.0]);
    l.mirrored(K::Drive, [23.0, 0.0, 168.0], [8.0, 8.0, 16.0]);
    l.mirrored(K::Tank, [33.0, 0.0, 108.0], [7.0, 7.0, 32.0]);
    l.module(K::Sensors, [0.0, 14.6, -104.0], [2.8, 7.4, 2.8]);
    l.jets(2.3, &[[11.0, 0.0, -170.0], [25.0, 8.0, 142.0]]);
    l.module(K::Radiator, [0.0, 36.0, 106.0], [0.6, 19.0, 36.0]);
    l.module(K::Radiator, [0.0, -36.0, 106.0], [0.6, 19.0, 36.0]);
    l.both_decks(0.0, 9.0, 1.6, 0.0, &[-136.0, -66.0]);
    l.flank(10.0, 0.0, 0.0, &[-154.0, -106.0, -58.0]);
    for z in [52.0, 100.0] {
        l.guns([9.0, 15.0, z], [0.3, 1.0, 0.0]);
        l.guns([9.0, -15.0, z], [0.3, -1.0, 0.0]);
    }
    l.launch(
        ShipClass::Penthesilea,
        "Arco de esquadra",
        404.0,
        arms(Missile::Basilisco, Rail::Rapieira, Cannon::Libelula),
    )
    .guns(5.4, 260)
    .missiles(7.0, 60)
    .engines(1.44, 0.98)
}

/// A tuning fork: two barrels, and the ship is the handle.
pub(in super::super) fn devana() -> ShipSpec {
    let mut l = Layout::new();
    for x in [17.0, -17.0] {
        l.hull([x, 0.0, -54.0], [7.0, 7.0, 104.0], 150.0);
        l.keel([x, 0.0, -166.0], 118.0, 3.0);
        l.module(K::Magazine, [x, 0.0, 20.0], [4.4, 4.4, 14.0]);
        l.flank_one(x.signum() * 24.0, &[-140.0, -104.0, -68.0, -32.0]);
    }
    l.hull([0.0, 0.0, 22.0], [13.0, 10.0, 34.0], 130.0);
    l.hull([0.0, 0.0, 98.0], [26.0, 16.0, 44.0], 134.0);
    l.hull([0.0, 19.0, 90.0], [8.0, 5.0, 22.0], 120.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, 0.0, [8.0, 6.4, 8.0]),
            (K::Quarters, 26.0, [8.6, 6.8, 13.0]),
            (K::Quarters, 68.0, [14.0, 10.0, 11.0]),
            (K::Engineering, 90.0, [14.0, 10.0, 7.0]),
            (K::Reactor, 116.0, [13.0, 12.0, 13.0]),
        ],
    );
    l.module(K::Bridge, [0.0, 19.0, 78.0], [5.4, 3.4, 6.0]);
    l.mirrored(K::Drive, [13.0, 0.0, 154.0], [11.0, 11.0, 17.0]);
    l.mirrored(K::Tank, [32.0, 0.0, 96.0], [6.4, 7.0, 32.0]);
    l.module(K::Sensors, [0.0, 30.6, 92.0], [2.8, 7.0, 2.8]);
    l.jets(2.1, &[[25.0, 0.0, -152.0], [26.0, 8.0, 130.0]]);
    l.mirrored(K::Radiator, [56.0, 0.0, 100.0], [17.0, 0.6, 32.0]);
    l.module(K::Radiator, [0.0, -36.0, 100.0], [0.6, 18.0, 32.0]);
    l.both_decks(17.0, 7.0, 1.4, 0.0, &[20.0]);
    l.both_decks(-17.0, 7.0, 1.4, 0.0, &[20.0]);
    l.bow_cells(-12.8, &[(3.4, 4.0), (3.4, -4.0)]);
    l.flank(26.0, 0.0, 0.0, &[62.0]);
    for z in [70.0, 118.0] {
        l.guns([9.0, -16.0, z], [0.3, -1.0, 0.0]);
    }
    l.guns([7.0, 21.0, 104.0], [0.5, 1.0, 0.0]);
    l.launch(
        ShipClass::Devana,
        "Diapasão",
        340.0,
        arms(Missile::Aspide, Rail::Rapieira, Cannon::Vespao),
    )
    .guns(2.4, 260)
    .missiles(9.0, 40)
    .engines(1.36, 0.96)
}

/// Four hundred metres of aim: a lance, its guard and the hand that holds it.
pub(in super::super) fn parvati() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -96.0], [9.0, 9.0, 124.0], 180.0);
    l.round([0.0, 0.0, 30.0], 40.0, 9.0, 300.0);
    l.hull([0.0, 0.0, 84.0], [22.0, 17.0, 46.0], 165.0);
    l.hull([0.0, 0.0, 162.0], [31.0, 24.0, 34.0], 160.0);
    l.keel([0.0, 0.0, -234.0], 220.0, 4.6);
    l.module(K::Magazine, [0.0, 0.0, 30.0], [14.0, 14.0, 6.0]);
    l.mirrored(K::Magazine, [23.0, 0.0, 30.0], [6.0, 11.0, 6.0]);
    l.rooms(
        0.0,
        &[
            (K::Quarters, 56.0, [14.0, 11.0, 13.0]),
            (K::Bridge, 80.0, [13.0, 10.0, 7.6]),
            (K::Quarters, 106.0, [14.0, 11.0, 14.0]),
            (K::Engineering, 138.0, [16.0, 13.0, 8.0]),
            (K::Reactor, 166.0, [17.0, 16.0, 18.0]),
        ],
    );
    l.mirrored(K::Drive, [17.0, 0.0, 216.0], [14.0, 14.0, 21.0]);
    l.mirrored(K::Tank, [31.0, 0.0, 88.0], [8.0, 11.0, 36.0]);
    l.module(K::Sensors, [0.0, 25.0, 74.0], [3.4, 8.0, 3.4]);
    l.jets(2.7, &[[10.0, 0.0, -204.0], [23.4, 12.0, 158.0]]);
    l.mirrored(K::Radiator, [54.0, 0.0, 160.0], [22.0, 0.8, 34.0]);
    l.module(K::Radiator, [0.0, -48.0, 160.0], [0.8, 23.0, 34.0]);
    l.both_decks(0.0, 17.0, 1.9, 26.0, &[58.0]);
    l.both_decks(0.0, 24.0, 1.9, 21.0, &[150.0]);
    l.bow_cells(
        20.0,
        &[
            (24.0, 0.0),
            (0.0, 24.0),
            (0.0, -24.0),
            (17.0, 17.0),
            (17.0, -17.0),
        ],
    );
    l.collar(41.0, 32.0, 12);
    l.flank(9.0, 0.0, 0.0, &[-190.0, -150.0, -110.0, -70.0, -30.0]);
    l.flank(31.0, 0.0, 0.0, &[142.0, 180.0]);
    l.launch(
        ShipClass::Parvati,
        "Lança estelar",
        476.0,
        arms(Missile::Basilisco, Rail::Rapieira, Cannon::Vespao),
    )
    .guns(1.7, 420)
    .missiles(10.0, 60)
    .engines(1.4, 0.92)
}

/// A hand of five fingers, and every finger is a magazine.
pub(in super::super) fn louhi() -> ShipSpec {
    let mut l = Layout::new();
    for (x, z) in [
        (0.0, -104.0),
        (19.0, -86.0),
        (-19.0, -86.0),
        (38.0, -62.0),
        (-38.0, -62.0),
    ] {
        l.hull([x, 0.0, z], [7.0, 6.0, 46.0], 104.0);
        l.module(K::Magazine, [x, 0.0, z + 8.0], [4.8, 4.2, 20.0]);
        l.launchers(
            10.0,
            super::AHEAD,
            &[
                [x + 2.6, 0.0, z - 46.8],
                [x - 2.6, 0.0, z - 46.8],
                [x, 2.4, z - 46.8],
            ],
        );
        l.pdc([x, 6.0, z - 22.0], [0.0, 1.0, 0.0]);
        l.pdc([x, -6.0, z - 22.0], [0.0, -1.0, 0.0]);
    }
    l.flank(45.0, 0.0, 0.0, &[-84.0, -48.0]);
    l.hull([0.0, 0.0, 10.0], [40.0, 9.0, 36.0], 100.0);
    l.hull([0.0, 0.0, 86.0], [25.0, 14.0, 42.0], 104.0);
    l.rooms(
        0.0,
        &[
            (K::Quarters, -10.0, [22.0, 6.0, 9.0]),
            (K::Bridge, 8.0, [14.0, 6.0, 6.0]),
            (K::Quarters, 28.0, [22.0, 6.0, 10.0]),
            (K::Engineering, 58.0, [14.0, 9.0, 8.0]),
            (K::Reactor, 88.0, [12.6, 11.4, 13.0]),
        ],
    );
    l.mirrored(K::Drive, [12.0, 0.0, 142.0], [10.4, 10.4, 16.0]);
    l.mirrored(K::Tank, [32.0, 0.0, 82.0], [6.4, 6.4, 28.0]);
    l.module(K::Sensors, [0.0, 15.6, 14.0], [2.8, 7.2, 2.8]);
    l.jets(2.1, &[[41.0, 0.0, 34.0], [26.0, 8.0, 112.0]]);
    l.module(K::Radiator, [0.0, 34.0, 90.0], [0.6, 18.0, 30.0]);
    l.module(K::Radiator, [0.0, -34.0, 90.0], [0.6, 18.0, 30.0]);
    l.both_decks(22.0, 9.0, 1.5, 0.0, &[-4.0]);
    l.both_decks(-22.0, 9.0, 1.5, 0.0, &[-4.0]);
    for z in [66.0, 106.0] {
        l.guns([8.0, 14.0, z], [0.3, 1.0, 0.0]);
        l.guns([8.0, -14.0, z], [0.3, -1.0, 0.0]);
    }
    l.launch(
        ShipClass::Louhi,
        "Mão de mísseis",
        316.0,
        arms(Missile::Surucucu, Rail::Estoque, Cannon::Libelula),
    )
    .guns(6.0, 140)
    .missiles(22.0, 150)
    .engines(1.34, 0.96)
}

/// Decks piled like the seats of a theatre, with launchers in every row.
pub(in super::super) fn tahmina() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -60.0], [30.0, 9.0, 150.0], 135.0);
    for up in [1.0, -1.0] {
        l.hull([0.0, up * 14.0, -20.0], [22.0, 5.0, 104.0], 125.0);
        l.hull([0.0, up * 23.4, 20.0], [14.0, 4.4, 58.0], 118.0);
        for z in [-104.0, -84.0, -64.0] {
            l.launchers(
                8.0,
                [0.0, up, 0.0],
                &[[15.0, up * 19.8, z], [-15.0, up * 19.8, z]],
            );
        }
        for z in [-26.0, -6.0, 14.0, 34.0] {
            l.launchers(
                8.0,
                [0.0, up, 0.0],
                &[[9.0, up * 28.6, z], [-9.0, up * 28.6, z]],
            );
        }
        l.flank(
            22.0,
            up * 14.0,
            up * 0.6,
            &[-94.0, -54.0, -14.0, 26.0, 66.0],
        );
        l.flank(14.0, up * 23.4, up * 0.7, &[-10.0, 46.0]);
        l.mirrored(K::Magazine, [11.0, up * 13.0, -80.0], [7.0, 4.0, 20.0]);
    }
    l.hull([0.0, 0.0, 142.0], [34.0, 22.0, 52.0], 132.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -176.0, [16.0, 6.0, 13.0]),
            (K::Quarters, -138.0, [18.0, 6.0, 16.0]),
            (K::Quarters, -64.0, [18.0, 6.0, 16.0]),
            (K::Magazine, 6.0, [18.0, 6.0, 24.0]),
            (K::Engineering, 58.0, [18.0, 6.0, 12.0]),
            (K::Quarters, 104.0, [18.0, 13.0, 11.0]),
            (K::Reactor, 144.0, [17.0, 16.0, 18.0]),
        ],
    );
    l.module(K::Bridge, [0.0, 23.4, 64.0], [8.0, 3.2, 8.0]);
    for x in [-22.0, 0.0, 22.0] {
        l.module(K::Drive, [x, 0.0, 206.0], [10.6, 13.0, 20.0]);
    }
    l.mirrored(K::Tank, [44.0, 0.0, 128.0], [9.0, 10.0, 40.0]);
    l.module(K::Sensors, [0.0, 35.0, 60.0], [3.4, 7.8, 3.4]);
    l.jets(2.6, &[[31.0, 0.0, -190.0], [35.0, 12.0, 174.0]]);
    l.mirrored(K::Radiator, [68.0, 0.0, 144.0], [13.0, 0.8, 34.0]);
    l.module(K::Radiator, [0.0, -44.0, 146.0], [0.8, 22.0, 40.0]);
    l.both_decks(0.0, 9.0, 1.7, 0.0, &[-184.0, -146.0]);
    l.bow_cells(-211.0, &[(6.0, 0.0), (14.0, 0.0)]);
    l.flank(30.0, 0.0, 0.0, &[-176.0, -130.0]);
    l.launch(
        ShipClass::Tahmina,
        "Anfiteatro de mísseis",
        452.0,
        arms(Missile::Surucucu, Rail::Estoque, Cannon::Libelula),
    )
    .guns(6.0, 200)
    .missiles(30.0, 250)
    .engines(1.38, 0.92)
}

/// Three prows on one hull, each with a railgun of its own.
pub(in super::super) fn lachesis() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -96.0], [10.0, 9.0, 74.0], 170.0);
    for x in [1.0, -1.0] {
        l.hull([x * 34.0, 0.0, -40.0], [8.0, 8.0, 74.0], 165.0);
        l.module(K::Magazine, [x * 34.0, 0.0, -34.0], [5.0, 5.0, 16.0]);
        l.keel([x * 34.0, 0.0, -118.8], 62.0, 2.2);
        l.launchers(8.0, [0.0, -1.0, 0.0], &[[x * 34.0, -8.8, 14.0]]);
    }
    l.hull([0.0, 0.0, 30.0], [28.0, 13.0, 54.0], 150.0);
    l.hull([0.0, 17.0, 34.0], [10.0, 5.6, 26.0], 140.0);
    l.hull([0.0, 0.0, 112.0], [24.0, 18.0, 36.0], 150.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -132.0, [6.4, 6.0, 13.0]),
            (K::Quarters, -98.0, [6.8, 6.4, 15.0]),
            (K::Quarters, -54.0, [6.8, 6.4, 15.0]),
            (K::Magazine, 0.0, [14.0, 9.0, 13.0]),
            (K::Quarters, 34.0, [14.0, 9.0, 13.0]),
            (K::Engineering, 64.0, [14.0, 9.0, 9.0]),
            (K::Reactor, 110.0, [14.0, 13.0, 15.0]),
        ],
    );
    l.module(K::Bridge, [0.0, 17.0, 20.0], [6.4, 4.0, 7.0]);
    l.module(K::Drive, [0.0, 0.0, 162.0], [14.0, 14.0, 19.0]);
    l.mirrored(K::Drive, [34.0, 0.0, 88.0], [9.0, 9.0, 16.0]);
    l.mirrored(K::Tank, [34.0, 0.0, 52.0], [6.0, 7.0, 17.0]);
    l.module(K::Sensors, [0.0, 29.0, 38.0], [2.8, 7.4, 2.8]);
    l.jets(2.2, &[[11.0, 0.0, -156.0], [43.0, 0.0, 22.0]]);
    l.module(K::Radiator, [0.0, 39.0, 112.0], [0.7, 20.0, 28.0]);
    l.module(K::Radiator, [0.0, -39.0, 112.0], [0.7, 20.0, 28.0]);
    l.both_decks(0.0, 9.0, 1.7, 0.0, &[-116.0, -62.0]);
    l.bow_cells(-171.4, &[(3.4, 0.0)]);
    l.flank(42.0, 0.0, 0.0, &[-90.0, -56.0, -22.0]);
    for z in [-74.0, -36.0, 0.0] {
        l.guns([34.0, 8.0, z], [0.0, 1.0, 0.0]);
    }
    l.guns([34.0, -8.0, -56.0], [0.0, -1.0, 0.0]);
    for z in [0.0, 60.0] {
        l.guns([11.0, -13.0, z], [0.3, -1.0, 0.0]);
    }
    l.flank(10.0, 0.0, 0.0, &[-140.0, -90.0]);
    l.launch(
        ShipClass::Lachesis,
        "Tridente do Comitê",
        352.0,
        arms(Missile::Basilisco, Rail::Rapieira, Cannon::Vespao),
    )
    .guns(3.6, 280)
    .missiles(8.0, 70)
    .engines(1.38, 0.96)
}

/// Shears: two blades ahead of a pivot, and the engines in the rings of the handles.
pub(in super::super) fn atropos() -> ShipSpec {
    let mut l = Layout::new();
    for x in [1.0, -1.0] {
        l.hull([x * 17.0, 0.0, -138.0], [9.0, 16.0, 108.0], 210.0);
        l.module(K::Magazine, [x * 17.0, 0.0, -178.0], [5.4, 9.0, 16.0]);
        l.module(K::Quarters, [x * 17.0, 0.0, -130.0], [5.4, 10.0, 18.0]);
        l.module(K::Quarters, [x * 17.0, 0.0, -78.0], [5.4, 10.0, 18.0]);
        l.launchers(
            9.0,
            super::AHEAD,
            &[[x * 17.0, 6.0, -246.8], [x * 17.0, -6.0, -246.8]],
        );
        l.hull([x * 46.0, 0.0, 92.0], [14.0, 14.0, 84.0], 170.0);
        l.module(K::Magazine, [x * 46.0, 0.0, 50.0], [9.0, 9.0, 16.0]);
        l.module(K::Engineering, [x * 46.0, 0.0, 124.0], [9.0, 9.0, 11.0]);
        l.module(K::Drive, [x * 46.0, 0.0, 200.0], [14.0, 14.0, 22.0]);
        l.turret(x * 46.0, 14.0, 60.0, 2.1);
        l.turret(x * 46.0, -14.0, 60.0, 2.1);
        l.turret(x * 46.0, 14.0, 112.0, 2.1);
    }
    l.hull([0.0, 0.0, 6.0], [34.0, 22.0, 40.0], 230.0);
    l.hull([0.0, 27.0, 8.0], [12.0, 6.0, 24.0], 190.0);
    l.hull([0.0, 0.0, 122.0], [19.0, 17.0, 62.0], 170.0);
    l.keel([0.0, 0.0, -140.0], 96.0, 4.0);
    l.module(K::Bridge, [0.0, 27.0, -4.0], [8.0, 4.4, 8.0]);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -14.0, [18.0, 13.0, 13.0]),
            (K::Quarters, 20.0, [20.0, 14.0, 16.0]),
            (K::Engineering, 80.0, [13.0, 12.0, 11.0]),
            (K::Reactor, 126.0, [14.0, 13.0, 20.0]),
            (K::Drive, 210.0, [15.0, 15.0, 26.0]),
        ],
    );
    l.mirrored(K::Tank, [27.0, 0.0, 88.0], [7.4, 9.0, 34.0]);
    l.module(K::Sensors, [0.0, 41.0, 14.0], [3.8, 8.6, 3.8]);
    l.jets(2.9, &[[27.0, 0.0, -226.0], [61.0, 0.0, 160.0]]);
    l.module(K::Radiator, [0.0, 43.0, 124.0], [0.8, 25.0, 52.0]);
    l.module(K::Radiator, [0.0, -43.0, 124.0], [0.8, 25.0, 52.0]);
    l.both_decks(17.0, 16.0, 2.0, 0.0, &[-170.0, -104.0]);
    l.both_decks(-17.0, 16.0, 2.0, 0.0, &[-170.0, -104.0]);
    l.flank(26.0, 0.0, 0.0, &[-206.0, -168.0, -130.0, -92.0, -54.0]);
    l.flank(60.0, 0.0, 0.0, &[30.0, 66.0, 102.0, 138.0]);
    for z in [-20.0, 30.0] {
        l.guns([13.0, -22.0, z], [0.3, -1.0, 0.0]);
    }
    l.guns([46.0, -14.0, 134.0], [0.0, -1.0, 0.0]);
    l.guns([46.0, -14.0, 24.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Atropos,
        "Tesoura do Diretório",
        496.0,
        arms(Missile::Basilisco, Rail::Rapieira, Cannon::Vespao),
    )
    .guns(3.4, 480)
    .missiles(7.0, 120)
    .engines(1.44, 0.92)
}

/// An axe: one tall edge, and a haft that carries the crew.
pub(in super::super) fn ulfrun() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -112.0], [9.0, 44.0, 26.0], 380.0);
    l.hull([0.0, 0.0, -10.0], [13.0, 12.0, 78.0], 165.0);
    l.hull([0.0, 0.0, 98.0], [23.0, 17.0, 38.0], 160.0);
    l.module(K::Magazine, [0.0, 0.0, -106.0], [5.4, 12.0, 11.0]);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -72.0, [8.4, 7.6, 7.0]),
            (K::Quarters, -46.0, [8.6, 8.0, 14.0]),
            (K::Magazine, -10.0, [8.0, 7.4, 13.0]),
            (K::Quarters, 26.0, [8.6, 8.0, 14.0]),
            (K::Engineering, 70.0, [12.0, 10.0, 8.0]),
            (K::Reactor, 98.0, [13.0, 12.0, 14.0]),
        ],
    );
    l.module(K::Drive, [0.0, 0.0, 150.0], [14.0, 14.0, 18.0]);
    for x in [1.0, -1.0] {
        l.hull([x * 25.0, 0.0, 20.0], [6.0, 7.0, 34.0], 200.0);
        l.module(K::Drive, [x * 24.0, 0.0, 144.0], [8.0, 8.0, 14.0]);
    }
    l.mirrored(K::Tank, [29.0, 0.0, 96.0], [5.6, 6.4, 26.0]);
    l.module(K::Sensors, [0.0, 19.0, -30.0], [2.8, 7.0, 2.8]);
    l.jets(2.1, &[[10.0, 0.0, -118.0], [24.0, 8.0, 122.0]]);
    l.module(K::Radiator, [0.0, 37.0, 98.0], [0.6, 19.0, 28.0]);
    l.module(K::Radiator, [0.0, -37.0, 98.0], [0.6, 19.0, 28.0]);
    l.mirrored_turrets(25.0, 7.0, 6.0, 1.6);
    l.mirrored_turrets(25.0, -7.0, 6.0, 1.6);
    l.mirrored_turrets(25.0, 7.0, 40.0, 1.6);
    for (y, z) in [(16.0, -137.0), (28.0, -131.6)] {
        l.launchers(9.0, super::AHEAD, &[[4.0, y, z], [-4.0, y, z]]);
        l.launchers(9.0, super::AHEAD, &[[4.0, -y, z], [-4.0, -y, z]]);
    }
    for y in [-30.0, -15.0, 15.0, 30.0] {
        l.flank(9.0, y, 0.0, &[-104.0]);
    }
    l.flank(31.0, 0.0, 0.0, &[0.0, 40.0]);
    l.flank(13.0, 0.0, 0.0, &[-62.0, -36.0]);
    for z in [82.0, 114.0] {
        l.guns([8.0, 17.0, z], [0.3, 1.0, 0.0]);
        l.guns([8.0, -17.0, z], [0.3, -1.0, 0.0]);
    }
    l.launch(
        ShipClass::Ulfrun,
        "Machado de guerra",
        300.0,
        arms(Missile::Surucucu, Rail::Rapieira, Cannon::Vespao),
    )
    .guns(5.0, 220)
    .missiles(9.0, 50)
    .engines(1.42, 0.96)
}

/// Four armoured edges around a keep. Whatever it turns to an enemy is a blade.
pub(in super::super) fn nemesis() -> ShipSpec {
    let mut l = Layout::new();
    l.round([0.0, 0.0, -126.0], 21.0, 78.0, 260.0);
    l.hull([0.0, 0.0, 24.0], [27.0, 27.0, 72.0], 240.0);
    for (x, y) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        let half = |z: f64| {
            if y == 0.0 {
                [12.0, 5.0, z]
            } else {
                [5.0, 12.0, z]
            }
        };
        l.hull([x * 38.0, y * 38.0, 6.0], half(58.0), 330.0);
        for z in [-34.0, 0.0, 34.0] {
            l.pdc([x * 50.0, y * 50.0, z], [x, y, 0.0]);
        }
    }
    l.hull([0.0, 0.0, 140.0], [29.0, 29.0, 44.0], 200.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -170.0, [12.0, 12.0, 13.0]),
            (K::Bridge, -138.0, [13.0, 13.0, 9.0]),
            (K::Quarters, -100.0, [13.0, 13.0, 17.0]),
            (K::Engineering, -64.0, [13.0, 13.0, 9.0]),
            (K::Quarters, -22.0, [17.0, 17.0, 16.0]),
            (K::Magazine, 18.0, [17.0, 17.0, 14.0]),
            (K::Quarters, 56.0, [17.0, 17.0, 14.0]),
            (K::Engineering, 106.0, [17.0, 17.0, 9.0]),
            (K::Reactor, 142.0, [18.0, 18.0, 19.0]),
        ],
    );
    for (x, y) in [(15.0, 15.0), (-15.0, 15.0), (-15.0, -15.0), (15.0, -15.0)] {
        l.module(K::Drive, [x, y, 202.0], [12.4, 12.4, 20.0]);
    }
    for (x, y) in [(27.0, 27.0), (-27.0, 27.0), (-27.0, -27.0), (27.0, -27.0)] {
        l.module(K::Tank, [x, y, 46.0], [7.0, 7.0, 34.0]);
    }
    l.module(K::Sensors, [8.0, 35.0, 112.0], [3.4, 8.0, 3.4]);
    l.jets(2.6, &[[22.0, 0.0, -186.0], [30.4, 14.0, 164.0]]);
    l.mirrored(K::Radiator, [53.0, 0.0, 140.0], [22.0, 0.8, 38.0]);
    l.module(K::Radiator, [0.0, -53.0, 140.0], [0.8, 22.0, 38.0]);
    l.both_decks(0.0, 21.0, 2.0, 0.0, &[-172.0, -120.0]);
    l.mirrored_turrets(12.0, 27.0, -40.0, 1.7);
    l.mirrored_turrets(12.0, -27.0, -40.0, 1.7);
    l.bow_cells(-205.0, &[(5.0, 5.0), (5.0, -5.0), (12.0, 0.0)]);
    for z in [-160.0, -106.0] {
        l.guns([15.6, 15.6, z], [1.0, 1.0, 0.0]);
        l.guns([15.6, -15.6, z], [1.0, -1.0, 0.0]);
    }
    l.guns([14.0, 29.0, 146.0], [0.3, 1.0, 0.0]);
    l.guns([14.0, -29.0, 146.0], [0.3, -1.0, 0.0]);
    l.launch(
        ShipClass::Nemesis,
        "Couraçado de quatro gumes",
        430.0,
        arms(Missile::Surucucu, Rail::Rapieira, Cannon::Vespao),
    )
    .guns(5.0, 380)
    .missiles(9.0, 90)
    .engines(1.44, 0.92)
}

/// Three rings of hangars on one spindle.
pub(in super::super) fn moira() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -96.0], [11.0, 10.0, 122.0], 110.0);
    for z in [-120.0, -48.0, 24.0] {
        for (x, y, half) in [
            (1.0, 0.0, [8.0, 32.0, 22.0]),
            (-1.0, 0.0, [8.0, 32.0, 22.0]),
            (0.0, 1.0, [24.0, 8.0, 22.0]),
            (0.0, -1.0, [24.0, 8.0, 22.0]),
        ] {
            l.hull([x * 34.0, y * 34.0, z], half, 112.0);
        }
        l.mirrored(K::Hangar, [34.0, 0.0, z], [6.0, 24.0, 18.0]);
        l.doors([42.8, 8.0, z], [1.0, 0.0, 0.0]);
        l.doors([42.8, -8.0, z], [1.0, 0.0, 0.0]);
        for x in [15.0, -15.0] {
            l.pdc([x, 42.0, z + 8.0], [0.0, 1.0, 0.0]);
            l.pdc([x, -42.0, z + 8.0], [0.0, -1.0, 0.0]);
        }
        l.flank(42.0, 21.0, 0.3, &[z]);
        l.flank(42.0, -21.0, -0.3, &[z]);
    }
    l.hull([0.0, 0.0, 120.0], [28.0, 21.0, 68.0], 122.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -192.0, [6.6, 6.0, 14.0]),
            (K::Bridge, -160.0, [7.6, 6.6, 8.0]),
            (K::Quarters, -122.0, [7.6, 6.6, 18.0]),
            (K::Magazine, -78.0, [7.0, 6.4, 14.0]),
            (K::Quarters, -36.0, [7.6, 6.6, 18.0]),
            (K::Engineering, 2.0, [7.6, 6.6, 10.0]),
            (K::Quarters, 74.0, [16.0, 13.0, 14.0]),
            (K::Engineering, 104.0, [16.0, 13.0, 9.0]),
            (K::Reactor, 142.0, [16.0, 15.0, 18.0]),
        ],
    );
    l.module(K::Drive, [0.0, 0.0, 208.0], [15.0, 15.0, 22.0]);
    l.mirrored(K::Drive, [26.0, 0.0, 200.0], [10.0, 10.0, 18.0]);
    l.mirrored(K::Tank, [36.0, 0.0, 110.0], [7.4, 8.4, 38.0]);
    l.module(K::Sensors, [0.0, 16.0, -178.0], [3.0, 7.6, 3.0]);
    l.jets(2.7, &[[12.0, 0.0, -206.0], [29.0, 11.0, 172.0]]);
    l.module(K::Radiator, [0.0, 44.0, 132.0], [0.8, 23.0, 46.0]);
    l.module(K::Radiator, [0.0, -44.0, 132.0], [0.8, 23.0, 46.0]);
    l.both_decks(0.0, 42.0, 1.6, 0.0, &[-128.0, 16.0]);
    l.bow_cells(-206.0, &[(4.0, 1.6), (4.0, -1.6)]);
    l.launch(
        ShipClass::Moira,
        "Nave-mãe de três anéis",
        468.0,
        arms(Missile::Basilisco, Rail::Estoque, Cannon::Libelula),
    )
    .guns(6.0, 180)
    .missiles(9.0, 70)
    .engines(1.38, 0.86)
    .carrying(16)
}
