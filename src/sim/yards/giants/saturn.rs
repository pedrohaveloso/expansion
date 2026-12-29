//! Free Front giants: nobody builds something this large from nothing, so each of them is
//! made of what was already there.

use super::super::super::arms::{Cannon, Missile, Rail};
use super::super::super::spec::{ModuleKind as K, ShipClass, ShipSpec};
use super::super::{Layout, arms};

/// Eighteen arms around an old ore hauler, with a cannon in every hand.
pub(in super::super) fn aegaeon() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -120.0], [15.0, 12.0, 18.0], 170.0);
    l.hull([0.0, 0.0, -24.0], [11.0, 11.0, 80.0], 92.0);
    for (star, z) in [-78.0, -30.0, 18.0].into_iter().enumerate() {
        for spot in 0..6 {
            let turn =
                (f64::from(spot) + if star == 1 { 0.5 } else { 0.0 }) * std::f64::consts::FRAC_PI_3;
            let (y, x) = turn.sin_cos();
            l.hull([x * 34.0, y * 34.0, z], [5.4, 5.4, 7.0], 88.0);
            l.pdc([x * 40.0, y * 40.0, z], [x, y, 0.0]);
        }
    }
    l.hull([0.0, 0.0, 88.0], [20.0, 18.0, 34.0], 112.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -124.0, [9.0, 7.0, 8.0]),
            (K::Quarters, -92.0, [7.4, 7.4, 10.0]),
            (K::Magazine, -60.0, [7.4, 7.4, 11.0]),
            (K::Quarters, -26.0, [7.4, 7.4, 13.0]),
            (K::Magazine, 6.0, [7.4, 7.4, 11.0]),
            (K::Engineering, 36.0, [7.4, 7.4, 9.0]),
            (K::Reactor, 86.0, [11.4, 11.4, 13.0]),
        ],
    );
    l.mirrored(K::Drive, [9.8, 0.0, 134.0], [9.0, 9.0, 14.0]);
    for (x, y) in [(18.0, 12.0), (-18.0, 12.0), (0.0, -21.0)] {
        l.module(K::Tank, [x, y, 44.0], [9.6, 9.6, 9.6]);
    }
    l.module(K::Sensors, [6.0, 19.0, -116.0], [2.6, 7.0, 2.6]);
    l.jets(2.0, &[[16.0, 0.0, -128.0], [21.0, 8.0, 108.0]]);
    l.mirrored(K::Radiator, [37.0, 0.0, 88.0], [15.0, 0.6, 26.0]);
    l.module(K::Radiator, [0.0, -35.0, 90.0], [0.6, 15.0, 24.0]);
    l.both_decks(0.0, 12.0, 1.4, 0.0, &[-122.0]);
    l.raised_turret(0.0, 18.0, 92.0, 1.4, 0.0);
    l.bow_cells(-139.0, &[(4.0, 0.0), (10.0, 0.0)]);
    l.flank(20.0, 0.0, 0.0, &[74.0, 104.0]);
    l.flank(15.0, 0.0, 0.0, &[-112.0]);
    l.launch(
        ShipClass::Aegaeon,
        "Gigante de cem braços",
        290.0,
        arms(Missile::Cascalho, Rail::Malho, Cannon::Lixa),
    )
    .guns(5.0, 140)
    .missiles(9.0, 50)
    .engines(1.3, 0.98)
}

/// A frontier fort towed off its rock, watchtowers and all.
pub(in super::super) fn eggther() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -170.0], [20.0, 16.0, 24.0], 180.0);
    l.hull([0.0, 0.0, -30.0], [16.0, 16.0, 118.0], 112.0);
    l.hull([0.0, 0.0, 134.0], [27.0, 24.0, 46.0], 122.0);
    for z in [-108.0, -20.0, 66.0] {
        for (x, y) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            let half = if y == 0.0 {
                [15.0, 7.0, 8.0]
            } else {
                [7.0, 15.0, 8.0]
            };
            l.hull([x * 30.0, y * 30.0, z], half, 118.0);
            // One cannon at the top of the tower and one on each side of it.
            l.pdc([x * 45.0, y * 45.0, z], [x, y, 0.0]);
            for side in [1.0, -1.0] {
                let (sx, sy) = (y * side, x * side);
                l.pdc(
                    [x * 38.0 + sx * 7.0, y * 38.0 + sy * 7.0, z],
                    [sx + x * 0.4, sy + y * 0.4, 0.0],
                );
            }
        }
    }
    l.rooms(
        0.0,
        &[
            (K::Bridge, -176.0, [13.0, 10.0, 10.0]),
            (K::Quarters, -134.0, [11.0, 11.0, 12.0]),
            (K::Magazine, -100.0, [11.0, 11.0, 13.0]),
            (K::Quarters, -58.0, [11.0, 11.0, 17.0]),
            (K::Engineering, -16.0, [11.0, 11.0, 11.0]),
            (K::Magazine, 20.0, [11.0, 11.0, 13.0]),
            (K::Quarters, 58.0, [11.0, 11.0, 16.0]),
            (K::Engineering, 104.0, [15.0, 14.0, 9.0]),
            (K::Reactor, 134.0, [15.0, 15.0, 16.0]),
        ],
    );
    for (x, y) in [(13.0, 12.0), (-13.0, 12.0), (0.0, -12.0)] {
        l.module(K::Drive, [x, y, 194.0], [11.0, 11.0, 17.0]);
    }
    for (x, y) in [(21.0, 21.0), (-21.0, 21.0), (-21.0, -21.0), (21.0, -21.0)] {
        l.module(K::Tank, [x, y, 24.0], [11.0, 11.0, 11.0]);
    }
    l.module(K::Sensors, [-8.0, 23.0, -168.0], [3.2, 7.6, 3.2]);
    l.jets(2.4, &[[21.2, 0.0, -184.0], [28.4, 11.0, 164.0]]);
    l.mirrored(K::Radiator, [48.0, 0.0, 136.0], [19.0, 0.8, 34.0]);
    l.module(K::Radiator, [0.0, 44.0, 138.0], [0.8, 18.0, 32.0]);
    l.both_decks(0.0, 16.0, 1.6, 0.0, &[-154.0]);
    l.both_decks(0.0, 16.0, 1.6, 0.0, &[-66.0]);
    l.bow_cells(
        -195.0,
        &[(5.0, 5.0), (5.0, -5.0), (13.0, 5.0), (13.0, -5.0)],
    );
    l.flank(20.0, 0.0, 0.0, &[-164.0]);
    l.launch(
        ShipClass::Eggther,
        "Forte de fronteira",
        410.0,
        arms(Missile::Cascalho, Rail::Malho, Cannon::Lixa),
    )
    .guns(8.0, 220)
    .missiles(9.0, 90)
    .engines(1.34, 0.94)
}

/// A forge press on its side: rails, hammer and five more hammers on the deck.
pub(in super::super) fn geirrod() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -138.0], [24.0, 15.0, 14.0], 330.0);
    for x in [18.0, -18.0] {
        l.hull([x, 0.0, -44.0], [7.0, 11.0, 82.0], 150.0);
        l.module(K::Magazine, [x, 0.0, -84.0], [4.4, 7.0, 13.0]);
        l.module(K::Quarters, [x, 0.0, -32.0], [4.4, 7.4, 15.0]);
    }
    l.hull([0.0, 0.0, 14.0], [12.0, 11.0, 26.0], 120.0);
    l.hull([0.0, 0.0, 84.0], [28.0, 18.0, 46.0], 135.0);
    l.keel([0.0, 0.0, -156.0], 110.0, 4.2);
    l.module(K::Bridge, [0.0, 23.0, 70.0], [7.0, 4.4, 7.0]);
    l.hull([0.0, 23.0, 74.0], [9.4, 6.0, 16.0], 118.0);
    l.rooms(
        0.0,
        &[
            (K::Engineering, 16.0, [8.0, 7.6, 10.0]),
            (K::Quarters, 54.0, [16.0, 11.0, 10.0]),
            (K::Reactor, 88.0, [13.4, 13.0, 15.0]),
        ],
    );
    l.mirrored(K::Drive, [13.4, 0.0, 144.0], [12.0, 12.0, 17.0]);
    for z in [4.0, 28.0] {
        l.mirrored(K::Tank, [35.0, 0.0, z], [10.0, 10.0, 10.0]);
    }
    l.module(K::Sensors, [4.0, 36.0, 78.0], [3.0, 7.4, 3.0]);
    l.jets(2.2, &[[25.2, 0.0, -140.0], [29.4, 7.0, 112.0]]);
    l.module(K::Radiator, [0.0, -38.0, 86.0], [0.7, 19.0, 32.0]);
    l.mirrored(K::Radiator, [46.0, 0.0, 86.0], [16.0, 0.7, 28.0]);
    for z in [-104.0, -58.0, -12.0] {
        l.mirrored_turrets(18.0, 11.0, z, 1.7);
    }
    l.mirrored_turrets(18.0, -11.0, -80.0, 1.7);
    l.bow_cells(-152.8, &[(16.0, 6.0), (16.0, -6.0)]);
    l.flank(25.0, 0.0, 0.0, &[-110.0, -80.0, -50.0, -20.0]);
    l.flank(28.0, 0.0, 0.0, &[62.0]);
    for z in [58.0, 108.0] {
        l.guns([17.0, 18.0, z], [0.3, 1.0, 0.0]);
        l.guns([15.0, -18.0, z], [0.3, -1.0, 0.0]);
    }
    l.launch(
        ShipClass::Geirrod,
        "Prensa de forja",
        336.0,
        arms(Missile::Arpao, Rail::Bigorna, Cannon::Marrao),
    )
    .guns(7.4, 280)
    .missiles(9.0, 40)
    .engines(1.28, 0.92)
}

/// Two mountain guns, one over the other, and a mountain of machinery to feed them.
pub(in super::super) fn thiazzi() -> ShipSpec {
    let mut l = Layout::new();
    for y in [17.0, -17.0] {
        l.hull([0.0, y, -96.0], [9.0, 9.0, 120.0], 190.0);
        l.keel([0.0, y, -224.0], 200.0, 4.6);
    }
    l.hull([0.0, 0.0, -20.0], [31.0, 31.0, 12.0], 260.0);
    l.hull([0.0, 0.0, 62.0], [22.0, 28.0, 70.0], 165.0);
    l.hull([0.0, 0.0, 164.0], [33.0, 30.0, 34.0], 160.0);
    for x in [29.0, -29.0] {
        l.hull([x, 0.0, -96.0], [8.0, 10.0, 42.0], 150.0);
        l.module(K::Quarters, [x, 0.0, -110.0], [5.0, 6.6, 16.0]);
        l.module(K::Magazine, [x, 0.0, -76.0], [5.0, 6.6, 13.0]);
        l.turret(x, 10.0, -112.0, 1.9);
        l.turret(x, -10.0, -86.0, 1.9);
    }
    l.rooms(
        0.0,
        &[
            (K::Bridge, -18.0, [14.0, 10.0, 8.0]),
            (K::Magazine, 14.0, [15.0, 18.0, 15.0]),
            (K::Quarters, 52.0, [15.0, 18.0, 16.0]),
            (K::Engineering, 84.0, [15.0, 18.0, 10.0]),
            (K::Quarters, 112.0, [15.0, 18.0, 11.0]),
            (K::Reactor, 160.0, [18.0, 18.0, 19.0]),
        ],
    );
    for (x, y) in [(17.0, 15.0), (-17.0, 15.0), (-17.0, -15.0), (17.0, -15.0)] {
        l.module(K::Drive, [x, y, 216.0], [13.0, 13.0, 20.0]);
    }
    for z in [48.0, 80.0] {
        l.mirrored(K::Tank, [38.0, 0.0, z], [14.0, 14.0, 14.0]);
    }
    l.module(K::Sensors, [7.0, 40.0, -20.0], [3.6, 8.6, 3.6]);
    l.jets(2.7, &[[38.4, 0.0, -124.0], [34.6, 14.0, 180.0]]);
    l.mirrored(K::Radiator, [57.0, 0.0, 164.0], [22.0, 0.9, 32.0]);
    l.module(K::Radiator, [0.0, 54.0, 162.0], [0.9, 23.0, 32.0]);
    l.both_decks(0.0, 28.0, 1.9, 8.0, &[34.0]);
    l.bow_cells(
        -139.0,
        &[(26.0, 4.0), (26.0, -4.0), (32.0, 4.0), (32.0, -4.0)],
    );
    l.flank(37.0, 0.0, 0.0, &[-124.0, -98.0, -72.0]);
    for z in [-180.0, -140.0, -100.0, -60.0] {
        l.pdc([0.0, 26.0, z], [0.0, 1.0, 0.0]);
        l.pdc([0.0, -26.0, z], [0.0, -1.0, 0.0]);
    }
    l.flank(22.0, 16.0, 0.4, &[8.0, 112.0]);
    l.flank(22.0, -16.0, -0.4, &[8.0, 112.0]);
    l.flank(34.4, 0.0, 0.0, &[-20.0]);
    for z in [146.0, 178.0] {
        l.guns([17.0, -30.0, z], [0.3, -1.0, 0.0]);
    }
    l.launch(
        ShipClass::Thiazzi,
        "Canhões gêmeos da montanha",
        468.0,
        arms(Missile::Arpao, Rail::Bigorna, Cannon::Marrao),
    )
    .guns(6.0, 440)
    .missiles(9.0, 70)
    .engines(1.34, 0.88)
}

/// Antlers of cargo racks, and in every box a dozen reasons to stay away.
pub(in super::super) fn beli() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -112.0], [14.0, 12.0, 26.0], 150.0);
    l.hull([0.0, 0.0, -10.0], [9.0, 9.0, 78.0], 90.0);
    for (x, y, z) in [
        (30.0, 8.0, -62.0),
        (48.0, 20.0, -44.0),
        (30.0, -10.0, -20.0),
        (48.0, -22.0, -2.0),
    ] {
        for side in [1.0, -1.0] {
            let x = x * side;
            l.hull([x, y, z], [8.0, 7.0, 20.0], 104.0);
            l.module(K::Magazine, [x, y, z + 6.0], [5.4, 4.6, 11.0]);
            l.launchers(
                9.0,
                super::AHEAD,
                &[
                    [x + 3.6, y + 3.0, z - 20.8],
                    [x - 3.6, y + 3.0, z - 20.8],
                    [x + 3.6, y - 3.0, z - 20.8],
                    [x - 3.6, y - 3.0, z - 20.8],
                ],
            );
            l.pdc([x, y + 7.0, z], [0.0, 1.0, 0.0]);
            l.pdc([x, y - 7.0, z + 8.0], [0.0, -1.0, 0.0]);
        }
    }
    l.hull([0.0, 0.0, 104.0], [22.0, 20.0, 36.0], 115.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -124.0, [9.0, 7.4, 8.0]),
            (K::Quarters, -98.0, [9.0, 7.4, 10.0]),
            (K::Magazine, -58.0, [6.0, 6.0, 13.0]),
            (K::Quarters, -20.0, [6.0, 6.0, 16.0]),
            (K::Engineering, 30.0, [6.0, 6.0, 12.0]),
            (K::Engineering, 80.0, [13.0, 12.0, 7.0]),
            (K::Reactor, 106.0, [12.6, 12.6, 14.0]),
        ],
    );
    for (x, y) in [(11.0, 8.0), (-11.0, 8.0), (0.0, -10.0)] {
        l.module(K::Drive, [x, y, 152.0], [9.4, 9.4, 15.0]);
    }
    for (x, y) in [(17.0, 9.0), (-17.0, 9.0), (0.0, -19.0)] {
        l.module(K::Tank, [x, y, 50.0], [10.0, 10.0, 10.0]);
    }
    l.module(K::Sensors, [-5.0, 18.6, -110.0], [2.8, 7.2, 2.8]);
    l.jets(2.1, &[[15.2, 0.0, -124.0], [23.2, 8.0, 126.0]]);
    l.mirrored(K::Radiator, [40.0, 0.0, 106.0], [16.0, 0.7, 28.0]);
    l.module(K::Radiator, [0.0, 39.0, 106.0], [0.7, 17.0, 28.0]);
    l.both_decks(0.0, 12.0, 1.5, 0.0, &[-98.0]);
    l.flank(14.0, 0.0, 0.0, &[-108.0]);
    l.flank(22.0, 0.0, 0.0, &[82.0, 124.0]);
    l.launch(
        ShipClass::Beli,
        "Galhada de mísseis",
        326.0,
        arms(Missile::Picareta, Rail::Malho, Cannon::Lixa),
    )
    .guns(6.0, 120)
    .missiles(26.0, 220)
    .engines(1.3, 0.92)
}

/// The revolver: two drums of silos that turn on the axle of a space elevator.
pub(in super::super) fn mundilfari() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -188.0], [17.0, 14.0, 22.0], 170.0);
    l.hull([0.0, 0.0, -30.0], [12.0, 12.0, 138.0], 115.0);
    for z in [-108.0, 2.0] {
        for spot in 0..8 {
            let turn = f64::from(spot) * std::f64::consts::FRAC_PI_4;
            let (y, x) = turn.sin_cos();
            // The after drum is wider, to fire past the one ahead.
            let reach = if z < 0.0 { 27.0 } else { 47.0 };
            l.hull([x * reach, y * reach, z], [7.4, 7.4, 34.0], 118.0);
            l.launchers(
                12.0,
                super::AHEAD,
                &[
                    [x * reach + 3.0, y * reach, z - 34.8],
                    [x * reach - 3.0, y * reach, z - 34.8],
                ],
            );
            if spot % 2 == 0 {
                l.module(
                    K::Magazine,
                    [x * reach, y * reach, z + 8.0],
                    [5.0, 5.0, 18.0],
                );
            }
            let out = reach + 7.4 * (x.abs() + y.abs()).min(1.3);
            l.pdc([x * out, y * out, z + 4.0], [x, y, 0.0]);
        }
    }
    l.hull([0.0, 0.0, 150.0], [30.0, 28.0, 44.0], 125.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -194.0, [11.0, 8.6, 10.0]),
            (K::Quarters, -150.0, [8.0, 8.0, 14.0]),
            (K::Quarters, -106.0, [8.0, 8.0, 18.0]),
            (K::Engineering, -54.0, [8.0, 8.0, 15.0]),
            (K::Quarters, 6.0, [8.0, 8.0, 18.0]),
            (K::Engineering, 60.0, [8.0, 8.0, 14.0]),
            (K::Engineering, 118.0, [17.0, 16.0, 9.0]),
            (K::Reactor, 150.0, [17.0, 17.0, 18.0]),
        ],
    );
    for (x, y) in [(15.0, 13.0), (-15.0, 13.0), (-15.0, -13.0), (15.0, -13.0)] {
        l.module(K::Drive, [x, y, 210.0], [12.0, 12.0, 19.0]);
    }
    for (x, y) in [(19.0, 19.0), (-19.0, 19.0), (-19.0, -19.0), (19.0, -19.0)] {
        l.module(K::Tank, [x, y, 84.0], [13.0, 13.0, 13.0]);
    }
    l.module(K::Sensors, [9.6, 21.4, -184.0], [3.2, 7.8, 3.2]);
    l.jets(2.6, &[[18.4, 0.0, -198.0], [31.6, 13.0, 178.0]]);
    l.mirrored(K::Radiator, [54.0, 0.0, 154.0], [22.0, 0.8, 34.0]);
    l.module(K::Radiator, [0.0, -51.0, 154.0], [0.8, 22.0, 34.0]);
    l.both_decks(0.0, 14.0, 1.6, 0.0, &[-186.0]);
    l.raised_turret(0.0, 28.0, 150.0, 1.6, 0.0);
    l.flank(17.0, 0.0, 0.0, &[-176.0]);
    l.flank(30.0, 0.0, 0.0, &[130.0, 172.0]);
    l.launch(
        ShipClass::Mundilfari,
        "Tambor de silos",
        456.0,
        arms(Missile::Picareta, Rail::Malho, Cannon::Lixa),
    )
    .guns(6.0, 150)
    .missiles(28.0, 300)
    .engines(1.34, 0.88)
}

/// Three liners lashed side by side. The ballrooms still have their floors.
pub(in super::super) fn bebhionn() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 5.0, -56.0], [14.0, 14.0, 116.0], 160.0);
    for x in [1.0, -1.0] {
        l.hull([x * 32.0, -4.0, -30.0], [12.0, 12.0, 98.0], 155.0);
        l.module(K::Magazine, [x * 32.0, -4.0, -92.0], [7.6, 7.6, 14.0]);
        l.module(K::Quarters, [x * 32.0, -4.0, -50.0], [8.0, 8.0, 18.0]);
        l.module(K::Quarters, [x * 32.0, -4.0, 2.0], [8.0, 8.0, 18.0]);
        l.module(K::Engineering, [x * 32.0, -4.0, 44.0], [8.0, 8.0, 12.0]);
        l.launchers(
            9.0,
            super::AHEAD,
            &[[x * 29.0, -4.0, -128.8], [x * 35.0, -4.0, -128.8]],
        );
        l.module(K::Drive, [x * 32.0, -4.0, 86.0], [10.0, 10.0, 17.0]);
        l.turret(x * 32.0, 8.0, -78.0, 1.8);
        l.turret(x * 32.0, 8.0, -14.0, 1.8);
        l.turret(x * 32.0, -16.0, -46.0, 1.8);
    }
    l.hull([0.0, 0.0, 104.0], [21.0, 20.0, 44.0], 155.0);
    l.rooms(
        5.0,
        &[
            (K::Magazine, -146.0, [9.0, 9.0, 13.0]),
            (K::Bridge, -118.0, [9.6, 9.6, 9.0]),
            (K::Quarters, -78.0, [9.6, 9.6, 20.0]),
            (K::Quarters, -26.0, [9.6, 9.6, 20.0]),
            (K::Magazine, 20.0, [9.0, 9.0, 14.0]),
        ],
    );
    l.module(K::Reactor, [0.0, 0.0, 104.0], [14.0, 14.0, 16.0]);
    l.module(K::Drive, [0.0, 0.0, 166.0], [15.0, 15.0, 20.0]);
    for z in [62.0, 86.0] {
        l.module(K::Tank, [0.0, -28.0, z], [11.0, 11.0, 11.0]);
    }
    l.module(K::Sensors, [5.0, 26.0, -108.0], [3.0, 7.6, 3.0]);
    l.jets(2.3, &[[45.2, -4.0, -106.0], [22.4, 8.0, 136.0]]);
    l.module(K::Radiator, [0.0, 41.0, 106.0], [0.8, 20.0, 36.0]);
    l.mirrored(K::Radiator, [44.0, 10.0, 128.0], [20.0, 0.8, 18.0]);
    l.raised_turret(0.0, 19.0, -138.0, 1.8, 0.0);
    l.bow_cells(-172.8, &[(4.0, 5.0), (9.0, 5.0)]);
    l.flank(44.0, -4.0, 0.0, &[-104.0, -70.0, -36.0, -2.0, 32.0]);
    for z in [-62.0, -10.0, 40.0] {
        l.guns([5.0, 19.0, z], [0.3, 1.0, 0.0]);
    }
    l.guns([32.0, -16.0, 10.0], [0.0, -1.0, 0.0]);
    l.guns([32.0, -16.0, -90.0], [0.0, -1.0, 0.0]);
    l.launch(
        ShipClass::Bebhionn,
        "Transatlânticos amarrados",
        356.0,
        arms(Missile::Picareta, Rail::Bigorna, Cannon::Marrao),
    )
    .guns(6.4, 260)
    .missiles(9.0, 90)
    .engines(1.32, 0.9)
}

/// A whole shipyard that broke its moorings, with the ships it was building still inside.
pub(in super::super) fn alvaldi() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -206.0], [26.0, 22.0, 34.0], 300.0);
    l.hull([0.0, 0.0, -30.0], [18.0, 18.0, 142.0], 160.0);
    for (x, y, z, half) in [
        (36.0, 0.0, -108.0, [12.0, 18.0, 46.0]),
        (-36.0, 0.0, -96.0, [12.0, 18.0, 46.0]),
        (38.0, 0.0, 14.0, [14.0, 15.0, 50.0]),
        (-38.0, 0.0, 26.0, [14.0, 15.0, 50.0]),
    ] {
        l.hull([x, y, z], half, 190.0);
        l.module(K::Magazine, [x, y, z - 18.0], [8.0, 10.0, 14.0]);
        l.module(K::Quarters, [x, y, z + 18.0], [8.0, 10.0, 16.0]);
    }
    l.hull([0.0, 30.0, 20.0], [14.0, 12.0, 34.0], 160.0);
    l.hull([0.0, 0.0, 154.0], [36.0, 32.0, 52.0], 170.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -208.0, [15.0, 13.0, 15.0]),
            (K::Quarters, -148.0, [12.0, 12.0, 18.0]),
            (K::Engineering, -108.0, [12.0, 12.0, 12.0]),
            (K::Quarters, -64.0, [12.0, 12.0, 20.0]),
            (K::Magazine, -20.0, [12.0, 12.0, 14.0]),
            (K::Quarters, 24.0, [12.0, 12.0, 20.0]),
            (K::Engineering, 72.0, [12.0, 12.0, 14.0]),
            (K::Reactor, 150.0, [20.0, 20.0, 22.0]),
        ],
    );
    l.module(K::Bridge, [0.0, 32.0, 4.0], [9.0, 7.0, 9.0]);
    for (x, y) in [
        (20.0, 17.0),
        (-20.0, 17.0),
        (-20.0, -17.0),
        (20.0, -17.0),
        (0.0, 0.0),
    ] {
        l.module(K::Drive, [x, y, 226.0], [12.4, 12.4, 22.0]);
    }
    for z in [98.0, 132.0] {
        l.mirrored(K::Tank, [52.0, 0.0, z], [16.0, 16.0, 16.0]);
    }
    l.module(K::Sensors, [6.0, 51.0, 26.0], [4.0, 9.0, 4.0]);
    l.jets(3.0, &[[27.6, 0.0, -222.0], [37.8, 15.0, 184.0]]);
    l.module(K::Radiator, [0.0, 58.0, 156.0], [0.9, 25.0, 46.0]);
    l.module(K::Radiator, [0.0, -58.0, 156.0], [0.9, 25.0, 46.0]);
    l.both_decks(0.0, 22.0, 2.2, 0.0, &[-204.0]);
    l.both_decks(36.0, 18.0, 2.1, 0.0, &[-120.0]);
    l.both_decks(-36.0, 18.0, 2.1, 0.0, &[-108.0]);
    l.turret(38.0, 15.0, 14.0, 2.1);
    l.turret(-38.0, 15.0, 26.0, 2.1);
    l.bow_cells(
        -241.0,
        &[
            (6.0, 6.0),
            (6.0, -6.0),
            (16.0, 6.0),
            (16.0, -6.0),
            (11.0, 14.0),
            (11.0, -14.0),
        ],
    );
    l.flank_one(48.0, &[-140.0, -108.0, -76.0]);
    l.flank_one(-48.0, &[-128.0, -96.0, -64.0]);
    l.flank_one(52.0, &[-22.0, 14.0, 50.0]);
    l.flank_one(-52.0, &[-10.0, 26.0, 62.0]);
    l.flank(26.0, 0.0, 0.0, &[-196.0, -176.0]);
    l.guns([9.0, 18.0, -150.0], [0.3, 1.0, 0.0]);
    for z in [-150.0, -90.0, -30.0, 30.0] {
        l.guns([9.0, -18.0, z], [0.3, -1.0, 0.0]);
    }
    l.flank(14.0, 30.0, 0.4, &[34.0]);
    l.launch(
        ShipClass::Alvaldi,
        "Estaleiro de guerra",
        498.0,
        arms(Missile::Picareta, Rail::Bigorna, Cannon::Marrao),
    )
    .guns(6.4, 440)
    .missiles(8.0, 170)
    .engines(1.4, 0.88)
}

/// A comet breaker behind a wall of its own ice.
pub(in super::super) fn gridr() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -130.0], [32.0, 26.0, 22.0], 440.0);
    l.hull([0.0, 0.0, -30.0], [15.0, 15.0, 80.0], 165.0);
    for x in [31.0, -31.0] {
        l.hull([x, 0.0, -48.0], [9.0, 16.0, 34.0], 300.0);
    }
    l.hull([0.0, 0.0, 92.0], [25.0, 22.0, 42.0], 165.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -96.0, [9.6, 9.6, 12.0]),
            (K::Bridge, -68.0, [10.0, 10.0, 8.0]),
            (K::Quarters, -38.0, [10.0, 10.0, 15.0]),
            (K::Magazine, -4.0, [9.6, 9.6, 12.0]),
            (K::Quarters, 28.0, [10.0, 10.0, 13.0]),
            (K::Engineering, 62.0, [14.0, 13.0, 9.0]),
            (K::Reactor, 94.0, [14.0, 14.0, 15.0]),
        ],
    );
    l.mirrored(K::Drive, [13.6, 0.0, 148.0], [12.6, 12.6, 17.0]);
    for z in [10.0, 34.0] {
        l.mirrored(K::Tank, [29.0, 0.0, z], [11.0, 11.0, 11.0]);
    }
    l.module(K::Sensors, [5.0, 22.4, 24.0], [3.0, 7.4, 3.0]);
    l.jets(2.2, &[[33.4, 0.0, -124.0], [26.4, 9.0, 116.0]]);
    l.module(K::Radiator, [0.0, 43.0, 94.0], [0.7, 20.0, 32.0]);
    l.module(K::Radiator, [0.0, -43.0, 94.0], [0.7, 20.0, 32.0]);
    l.both_decks(0.0, 15.0, 1.7, 10.0, &[-88.0]);
    l.both_decks(0.0, 15.0, 1.7, 10.0, &[-20.0]);
    l.mirrored_turrets(31.0, 16.0, -46.0, 1.8);
    l.bow_cells(-153.0, &[(8.0, 0.0), (18.0, 0.0)]);
    l.flank(40.0, 0.0, 0.0, &[-68.0, -46.0, -24.0]);
    l.guns([31.0, -16.0, -48.0], [0.0, -1.0, 0.0]);
    l.flank(25.0, 0.0, 0.0, &[74.0, 112.0]);
    for z in [68.0, 110.0] {
        l.guns([13.0, 22.0, z], [0.3, 1.0, 0.0]);
        l.guns([13.0, -22.0, z], [0.3, -1.0, 0.0]);
    }
    l.launch(
        ShipClass::Gridr,
        "Quebra-cometas",
        318.0,
        arms(Missile::Broca, Rail::Bigorna, Cannon::Marrao),
    )
    .guns(5.0, 240)
    .missiles(10.0, 40)
    .engines(1.36, 0.9)
}

/// Half a moonlet with a shipyard's worth of engines at its back.
pub(in super::super) fn skrymir() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -120.0], [44.0, 36.0, 84.0], 520.0);
    l.hull([0.0, 0.0, 44.0], [22.0, 22.0, 82.0], 180.0);
    l.hull([0.0, 0.0, 154.0], [34.0, 28.0, 40.0], 175.0);
    l.rooms(
        0.0,
        &[
            (K::Magazine, -156.0, [18.0, 14.0, 16.0]),
            (K::Quarters, -112.0, [22.0, 16.0, 20.0]),
            (K::Bridge, -76.0, [14.0, 11.0, 9.0]),
            (K::Quarters, -46.0, [20.0, 16.0, 14.0]),
            (K::Magazine, 2.0, [14.0, 14.0, 15.0]),
            (K::Quarters, 44.0, [15.0, 15.0, 18.0]),
            (K::Engineering, 92.0, [15.0, 15.0, 14.0]),
            (K::Reactor, 152.0, [18.0, 18.0, 19.0]),
        ],
    );
    for (x, y) in [(17.0, 14.0), (-17.0, 14.0), (-17.0, -14.0), (17.0, -14.0)] {
        l.module(K::Drive, [x, y, 208.0], [12.6, 12.6, 19.0]);
    }
    for z in [22.0, 54.0, 86.0] {
        l.mirrored(K::Tank, [37.0, 0.0, z], [14.0, 14.0, 14.0]);
    }
    l.module(K::Sensors, [8.0, 30.0, 30.0], [3.6, 8.4, 3.6]);
    l.jets(2.7, &[[46.0, 0.0, -96.0], [35.6, 12.0, 180.0]]);
    l.module(K::Radiator, [0.0, 53.0, 152.0], [0.9, 24.0, 42.0]);
    l.module(K::Radiator, [0.0, -53.0, 152.0], [0.9, 24.0, 42.0]);
    for x in [17.0, -17.0] {
        l.both_decks(x, 36.0, 2.2, 0.0, &[-140.0, -80.0]);
    }
    l.bow_cells(-205.6, &[(6.0, 0.0), (14.0, 6.0), (14.0, -6.0)]);
    l.flank(47.0, 0.0, 0.0, &[-150.0]);
    l.flank(48.6, 0.0, 0.0, &[-120.0]);
    l.flank(47.0, 0.0, 0.0, &[-90.0]);
    l.flank(47.4, 12.0, 0.4, &[-134.0, -104.0]);
    l.flank(47.4, -12.0, -0.4, &[-134.0, -104.0]);
    l.flank(34.0, 0.0, 0.0, &[136.0, 176.0]);
    for z in [0.0, 44.0, 88.0] {
        l.guns([10.0, -22.0, z], [0.3, -1.0, 0.0]);
        l.guns([12.0, 22.0, z], [0.3, 1.0, 0.0]);
    }
    l.launch(
        ShipClass::Skrymir,
        "Lua de assalto",
        448.0,
        arms(Missile::Broca, Rail::Bigorna, Cannon::Marrao),
    )
    .guns(5.6, 380)
    .missiles(10.0, 80)
    .engines(1.42, 0.84)
}

/// A dry dock with engines: two floors, eight pillars and the craft in between.
pub(in super::super) fn jarnsaxa() -> ShipSpec {
    let mut l = Layout::new();
    l.hull([0.0, 0.0, -206.0], [18.0, 14.0, 24.0], 150.0);
    for y in [33.0, -33.0] {
        l.hull([0.0, y, -72.0], [36.0, 9.0, 116.0], 120.0);
        l.module(K::Hangar, [0.0, y, -70.0], [30.0, 6.0, 90.0]);
        for z in [-146.0, -92.0, -38.0, 16.0] {
            // They leave towards the middle, between the floors.
            l.door([20.0, y - y.signum() * 9.6, z], [0.0, -y, 0.0]);
        }
        for z in [-160.0, -110.0, -60.0, -10.0, 30.0] {
            l.flank(36.0, y, y / 60.0, &[z]);
        }
        l.pdc([12.0, y + y.signum() * 9.0, -70.0], [0.0, y, 0.0]);
        l.pdc([-12.0, y + y.signum() * 9.0, -30.0], [0.0, y, 0.0]);
        l.turret(0.0, y + y.signum() * 9.0, -150.0, 1.7);
        l.turret(0.0, y + y.signum() * 9.0, 14.0, 1.7);
    }
    l.hull([0.0, 0.0, -46.0], [9.0, 9.0, 136.0], 110.0);
    for z in [-150.0, 24.0] {
        for y in [16.0, -16.0] {
            l.hull([0.0, y, z], [8.0, 9.0, 9.0], 110.0);
        }
    }
    l.hull([0.0, 0.0, 138.0], [34.0, 34.0, 48.0], 130.0);
    l.rooms(
        0.0,
        &[
            (K::Bridge, -212.0, [11.0, 8.6, 10.0]),
            (K::Quarters, -168.0, [6.0, 6.0, 12.0]),
            (K::Magazine, -130.0, [6.0, 6.0, 16.0]),
            (K::Quarters, -84.0, [6.0, 6.0, 20.0]),
            (K::Quarters, -30.0, [6.0, 6.0, 20.0]),
            (K::Magazine, 14.0, [6.0, 6.0, 16.0]),
            (K::Engineering, 60.0, [6.0, 6.0, 16.0]),
            (K::Quarters, 104.0, [20.0, 20.0, 10.0]),
            (K::Reactor, 140.0, [18.0, 18.0, 19.0]),
        ],
    );
    for (x, y) in [(17.0, 17.0), (-17.0, 17.0), (-17.0, -17.0), (17.0, -17.0)] {
        l.module(K::Drive, [x, y, 208.0], [13.4, 13.4, 20.0]);
    }
    l.mirrored(K::Tank, [27.0, 0.0, 62.0], [15.0, 15.0, 15.0]);
    l.module(K::Sensors, [6.0, 21.6, -200.0], [3.4, 8.0, 3.4]);
    l.jets(2.8, &[[37.6, 33.0, -176.0], [35.8, 14.0, 168.0]]);
    l.mirrored(K::Radiator, [58.0, 0.0, 140.0], [23.0, 0.9, 38.0]);
    l.module(K::Radiator, [0.0, 59.0, 142.0], [0.9, 24.0, 38.0]);
    l.bow_cells(-231.0, &[(4.0, 0.0), (11.0, 0.0)]);
    l.flank(18.0, 0.0, 0.0, &[-196.0]);
    l.flank(34.0, 0.0, 0.0, &[112.0, 166.0]);
    l.launch(
        ShipClass::Jarnsaxa,
        "Doca seca armada",
        486.0,
        arms(Missile::Cascalho, Rail::Malho, Cannon::Lixa),
    )
    .guns(6.4, 160)
    .missiles(9.0, 70)
    .engines(1.34, 0.82)
    .carrying(16)
}
