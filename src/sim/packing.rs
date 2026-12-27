//! Numbers as they travel between computers: as short as they can be without anybody noticing
//! the difference. Integers take fewer bytes the closer they are to zero.

use bevy::math::{DQuat, DVec3};
use serde::{Deserialize, Serialize};

/// A direction, exact to a hundredth of a second of arc.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Way([u8; 6]);

/// Largest value of three bytes.
const FINE: f64 = 16_777_215.0;

impl Way {
    /// `None` for what points nowhere.
    pub fn new(way: DVec3) -> Option<Self> {
        let [a, b] = flat(way)?.map(|side| ((side * 0.5 + 0.5) * FINE).round() as u32);
        let ([_, a1, a2, a3], [_, b1, b2, b3]) = (a.to_be_bytes(), b.to_be_bytes());
        Some(Self([a1, a2, a3, b1, b2, b3]))
    }

    pub fn open(self) -> DVec3 {
        let [a1, a2, a3, b1, b2, b3] = self.0;
        let sides = [[0, a1, a2, a3], [0, b1, b2, b3]];
        round(sides.map(|side| f64::from(u32::from_be_bytes(side)) / FINE * 2.0 - 1.0))
    }
}

/// A direction only for looks, exact to a twentieth of a degree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoughWay([u8; 3]);

impl RoughWay {
    pub fn new(way: DVec3) -> Self {
        let sides = flat(way).unwrap_or_default();
        let [a, b] = sides.map(|side| ((side * 0.5 + 0.5) * 4_095.0).round() as u32);
        let [_, x, y, z] = (a << 12 | b).to_be_bytes();
        Self([x, y, z])
    }

    pub fn open(self) -> DVec3 {
        let [x, y, z] = self.0;
        let both = u32::from_be_bytes([0, x, y, z]);
        round([both >> 12, both & 0xFFF].map(|side| f64::from(side) / 4_095.0 * 2.0 - 1.0))
    }
}

/// Folds the sphere over an octahedron and lays it flat on a square from -1 to 1.
fn flat(way: DVec3) -> Option<[f64; 2]> {
    let way = way.try_normalize()?;
    let way = way / (way.x.abs() + way.y.abs() + way.z.abs());
    Some(if way.z >= 0.0 {
        [way.x, way.y]
    } else {
        fold(way.x, way.y)
    })
}

fn round([x, y]: [f64; 2]) -> DVec3 {
    let z = 1.0 - x.abs() - y.abs();
    let [x, y] = if z >= 0.0 { [x, y] } else { fold(x, y) };
    DVec3::new(x, y, z).normalize_or(DVec3::Z)
}

fn fold(x: f64, y: f64) -> [f64; 2] {
    [
        (1.0 - y.abs()) * 1.0f64.copysign(x),
        (1.0 - x.abs()) * 1.0f64.copysign(y),
    ]
}

/// An attitude: the three smaller parts of a quaternion, which give the fourth.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pose([u8; 6]);

impl Pose {
    /// The smaller parts never go past this.
    const MOST: f64 = std::f64::consts::FRAC_1_SQRT_2;
    const STEPS: f64 = 32_767.0;

    pub fn new(rot: DQuat) -> Self {
        let parts = rot.to_array();
        let largest = (0..4)
            .max_by(|a, b| parts[*a].abs().total_cmp(&parts[*b].abs()))
            .unwrap_or(3);
        // Both signs are the same attitude, so the missing part is always positive.
        let sign = 1.0f64.copysign(parts[largest]);
        let mut packed = largest as u64;
        for (index, part) in parts.iter().enumerate() {
            if index != largest {
                let share = (part * sign / Self::MOST).clamp(-1.0, 1.0) * 0.5 + 0.5;
                packed = packed << 15 | (share * Self::STEPS).round() as u64;
            }
        }
        let [_, _, bytes @ ..] = packed.to_be_bytes();
        Self(bytes)
    }

    pub fn open(self) -> DQuat {
        let mut bytes = [0; 8];
        bytes[2..].copy_from_slice(&self.0);
        let packed = u64::from_be_bytes(bytes);
        let largest = (packed >> 45 & 3) as usize;
        let mut parts = [0.0; 4];
        let (mut shift, mut rest) = (45, 1.0);
        for (index, part) in parts.iter_mut().enumerate() {
            if index != largest {
                shift -= 15;
                let share = (packed >> shift & 0x7FFF) as f64 / Self::STEPS;
                *part = (share * 2.0 - 1.0) * Self::MOST;
                rest -= *part * *part;
            }
        }
        parts[largest] = rest.max(0.0).sqrt();
        DQuat::from_array(parts).normalize()
    }
}

/// Three numbers counted in steps of `1 / PER`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Steps<const PER: u32>([i32; 3]);

impl<const PER: u32> Steps<PER> {
    pub fn new(value: DVec3) -> Self {
        // Whatever is not a number becomes zero, and what does not fit stops at the end.
        Self(
            (value * f64::from(PER))
                .round()
                .to_array()
                .map(|v| v as i32),
        )
    }

    pub fn open(self) -> DVec3 {
        DVec3::from(self.0.map(f64::from)) / f64::from(PER)
    }
}

/// An amount that is never negative, in hundredths.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hundredths(u32);

impl Hundredths {
    pub fn new(value: f64) -> Self {
        Self((value * 100.0).round() as u32)
    }

    pub fn open(self) -> f64 {
        f64::from(self.0) / 100.0
    }
}

/// Numbers in ascending order, each one told by how far it is from the one before.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Roll(Vec<u64>);

impl Roll {
    pub fn new(ids: impl IntoIterator<Item = u64>) -> Self {
        let mut before = 0u64;
        let gaps = ids.into_iter().map(|id| {
            let gap = id.saturating_sub(before);
            before = id;
            gap
        });
        Self(gaps.collect())
    }

    pub fn open(&self) -> Vec<u64> {
        let mut before = 0u64;
        self.0
            .iter()
            .map(|gap| {
                before = before.saturating_add(*gap);
                before
            })
            .collect()
    }
}

/// `DVec3` with half the digits, for `#[serde(with)]`.
pub mod short {
    use bevy::math::{DVec3, Vec3};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(value: &DVec3, serializer: S) -> Result<S::Ok, S::Error> {
        value.as_vec3().serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<DVec3, D::Error> {
        Vec3::deserialize(deserializer).map(Vec3::as_dvec3)
    }
}

#[cfg(test)]
mod tests {
    use super::super::math::Rng;
    use super::*;

    #[test]
    fn directions_survive_the_trip() {
        let mut rng = Rng::new(5);
        let axes = [DVec3::X, DVec3::Y, DVec3::Z];
        let poles = axes.into_iter().chain(axes.map(|axis| -axis));
        let ways: Vec<DVec3> = poles.chain((0..4_000).map(|_| rng.direction())).collect();
        for way in ways {
            let fine = Way::new(way * 7.0).expect("points somewhere").open();
            assert!(fine.distance(way) < 5e-7, "{way} became {fine}");
            let rough = RoughWay::new(way).open();
            assert!(rough.distance(way) < 1.2e-3, "{way} became {rough}");
        }
    }

    #[test]
    fn nowhere_is_not_a_direction() {
        for way in [DVec3::ZERO, DVec3::NAN, DVec3::INFINITY] {
            assert_eq!(Way::new(way), None);
            assert!(RoughWay::new(way).open().is_normalized());
        }
    }

    #[test]
    fn attitudes_survive_the_trip() {
        let mut rng = Rng::new(6);
        for _ in 0..4_000 {
            let rot = DQuat::from_axis_angle(rng.direction(), rng.range(-6.3, 6.3));
            let back = Pose::new(rot).open();
            assert!(rot.angle_between(back) < 2e-4, "{rot} became {back}");
        }
        assert!(
            Pose::new(DQuat::from_array([f64::NAN; 4]))
                .open()
                .is_finite()
        );
        assert!(Pose([255; 6]).open().is_normalized());
    }

    #[test]
    fn amounts_survive_the_trip() {
        let place = DVec3::new(-51_234.567, 0.01, 9_876.5);
        assert!(Steps::<32>::new(place).open().distance(place) < 0.03);
        assert_eq!(Steps::<32>::new(DVec3::NAN).open(), DVec3::ZERO);
        assert!(Steps::<32>::new(DVec3::INFINITY).open().is_finite());
        assert!((Hundredths::new(12.344).open() - 12.34).abs() < 1e-9);
        assert!((Hundredths::new(-3.0).open()).abs() < 1e-9);
    }

    #[test]
    fn a_roll_keeps_every_number() {
        for ids in [vec![], vec![0], vec![3, 4, 9, 500, u64::MAX]] {
            assert_eq!(Roll::new(ids.clone()).open(), ids);
        }
        // Gaps that add up to more than there is stop at the end.
        assert_eq!(Roll(vec![u64::MAX, 5]).open(), [u64::MAX; 2]);
    }
}
