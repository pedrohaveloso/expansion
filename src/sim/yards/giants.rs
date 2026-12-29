//! The largest warships of each nation, from 280 to 500 metres. They need room for watches,
//! workshops and magazines, so most of them repeat a compartment in more than one place.

pub(super) mod earth;
pub(super) mod saturn;
pub(super) mod venus;

use super::Layout;

const AHEAD: [f64; 3] = [0.0, 0.0, -1.0];

impl Layout {
    /// Defence cannons on both beams at each `z`, leaning up by `lean`.
    fn flank(&mut self, x: f64, y: f64, lean: f64, zs: &[f64]) {
        for &z in zs {
            self.guns([x, y, z], [1.0, lean, 0.0]);
        }
    }

    /// Round section of `radius`, made of the boxes that shots are resolved with.
    fn round(&mut self, center: [f64; 3], radius: f64, half: f64, armor_mm: f64) {
        for (x, y) in [(1.0, 0.42), (0.42, 1.0), (0.74, 0.74)] {
            self.hull(center, [radius * x, radius * y, half], armor_mm);
        }
    }

    /// Defence cannons on a single beam, the side `x` is on.
    fn flank_one(&mut self, x: f64, zs: &[f64]) {
        for &z in zs {
            self.pdc([x, 0.0, z], [x, 0.0, 0.0]);
        }
    }

    /// Defence cannons in a circle around the axis, none of them on the centre line.
    fn collar(&mut self, radius: f64, z: f64, count: u32) {
        for spot in 0..count {
            let turn = (f64::from(spot) + 0.5) * std::f64::consts::TAU / f64::from(count);
            let (y, x) = turn.sin_cos();
            self.pdc([x * radius, y * radius, z], [x, y, 0.0]);
        }
    }

    /// Launchers in the bow, a pair for each place.
    fn bow_cells(&mut self, z: f64, places: &[(f64, f64)]) {
        for &(x, y) in places {
            self.launchers(9.0, AHEAD, &[[x, y, z], [-x, y, z]]);
        }
    }

    /// A railgun on the deck of each side hull.
    fn mirrored_turrets(&mut self, x: f64, y: f64, z: f64, scale: f64) {
        self.turret(x, y, z, scale);
        self.turret(-x, y, z, scale);
    }

    /// Railguns above and below the hull at each `z`, on barbettes `lift` metres tall.
    fn both_decks(&mut self, x: f64, y: f64, scale: f64, lift: f64, zs: &[f64]) {
        for &z in zs {
            self.raised_turret(x, y, z, scale, lift);
            self.raised_turret(x, -y, z, scale, lift);
        }
    }
}
