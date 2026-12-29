//! Geometry, interception and random helpers shared by the simulation.

use bevy::math::{DQuat, DVec3};

/// Standard gravity in m/s².
pub const G: f64 = 9.806_65;

/// Small deterministic generator (splitmix64), so battles replay identically from a seed.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in `[0, 1)`.
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn range(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }

    pub fn chance(&mut self, probability: f64) -> bool {
        self.unit() < probability
    }

    /// How many of `count` tries succeed, each with the same chance.
    pub fn binomial(&mut self, count: u32, chance: f64) -> u32 {
        let chance = chance.clamp(0.0, 1.0);
        if count == 0 || chance <= 0.0 {
            return 0;
        }
        if chance > 0.5 {
            return count - self.binomial(count, 1.0 - chance);
        }
        let (tries, miss) = (f64::from(count), 1.0 - chance);
        let mean = tries * chance;
        if mean > 30.0 {
            let drawn = mean + self.normal() * (mean * miss).sqrt();
            return drawn.round().clamp(0.0, tries) as u32;
        }
        // One number tells which slice of the distribution was drawn.
        let mut left = self.unit();
        let mut slice = miss.powf(tries);
        for hits in 0..count {
            if left < slice {
                return hits;
            }
            left -= slice;
            slice *= chance / miss * f64::from(count - hits) / f64::from(hits + 1);
        }
        count
    }

    /// Index in `0..len`. `len` must not be zero.
    pub fn index(&mut self, len: usize) -> usize {
        (self.next_u64() % len as u64) as usize
    }

    /// Standard normal sample (Box-Muller).
    pub fn normal(&mut self) -> f64 {
        let radius = (-2.0 * (1.0 - self.unit()).ln()).sqrt();
        radius * (std::f64::consts::TAU * self.unit()).cos()
    }

    pub fn direction(&mut self) -> DVec3 {
        let z = self.range(-1.0, 1.0);
        let angle = self.range(0.0, std::f64::consts::TAU);
        let ring = (1.0 - z * z).sqrt();
        DVec3::new(ring * angle.cos(), ring * angle.sin(), z)
    }

    /// Direction scattered around `axis` with the given standard deviation in radians.
    pub fn scatter(&mut self, axis: DVec3, sigma: f64) -> DVec3 {
        let side = axis.any_orthonormal_vector();
        let up = axis.cross(side);
        (axis + side * (self.normal() * sigma) + up * (self.normal() * sigma)).normalize()
    }

    /// Direction uniformly inside a cone of the given half angle.
    pub fn cone(&mut self, axis: DVec3, half_angle: f64) -> DVec3 {
        let side = axis.any_orthonormal_vector();
        let up = axis.cross(side);
        let tilt = half_angle * self.unit().sqrt();
        let spin = self.range(0.0, std::f64::consts::TAU);
        axis * tilt.cos() + (side * spin.cos() + up * spin.sin()) * tilt.sin()
    }
}

/// Axis-aligned box in ship space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Box3 {
    pub center: DVec3,
    pub half: DVec3,
}

/// Where a ray enters and leaves a box, in units of the ray parameter.
#[derive(Debug, Clone, Copy)]
pub struct Span {
    pub enter: f64,
    pub exit: f64,
    pub enter_normal: DVec3,
    pub exit_normal: DVec3,
}

impl Box3 {
    pub fn new(center: DVec3, half: DVec3) -> Self {
        Self { center, half }
    }

    /// Slab test. The span may start at a negative parameter when the origin is inside the box.
    pub fn intersect(&self, origin: DVec3, dir: DVec3) -> Option<Span> {
        let mut enter = f64::NEG_INFINITY;
        let mut exit = f64::INFINITY;
        let mut enter_normal = DVec3::ZERO;
        let mut exit_normal = DVec3::ZERO;
        for axis in 0..3 {
            let offset = self.center[axis] - origin[axis];
            if dir[axis].abs() < 1e-12 {
                if offset.abs() > self.half[axis] {
                    return None;
                }
                continue;
            }
            let near = (offset - self.half[axis] * dir[axis].signum()) / dir[axis];
            let far = (offset + self.half[axis] * dir[axis].signum()) / dir[axis];
            let mut normal = DVec3::ZERO;
            normal[axis] = dir[axis].signum();
            if near > enter {
                enter = near;
                enter_normal = -normal;
            }
            if far < exit {
                exit = far;
                exit_normal = normal;
            }
        }
        (enter < exit && exit > 0.0).then_some(Span {
            enter,
            exit,
            enter_normal,
            exit_normal,
        })
    }
}

/// Closest approach of a point moving from `from` to `to` to the origin: (fraction, distance).
pub fn closest_approach(from: DVec3, to: DVec3) -> (f64, f64) {
    let step = to - from;
    let length_squared = step.length_squared();
    let fraction = if length_squared < 1e-12 {
        0.0
    } else {
        (-from.dot(step) / length_squared).clamp(0.0, 1.0)
    };
    (fraction, (from + step * fraction).length())
}

/// Time for a projectile of `speed` to meet a target at relative position, velocity and
/// acceleration. Solves the unaccelerated case exactly, then refines for the acceleration.
pub fn intercept_time(pos: DVec3, vel: DVec3, acc: DVec3, speed: f64) -> Option<f64> {
    let mut time = straight_intercept(pos, vel, speed)?;
    for _ in 0..8 {
        // Treat the acceleration as an average velocity over the current estimate.
        let next = straight_intercept(pos, vel + acc * (0.5 * time), speed)?;
        let settled = (next - time).abs() < 1e-6;
        time = next;
        if settled {
            break;
        }
    }
    Some(time)
}

/// Smallest positive root of `|pos + vel t| = speed t`.
fn straight_intercept(pos: DVec3, vel: DVec3, speed: f64) -> Option<f64> {
    let a = speed * speed - vel.length_squared();
    let b = pos.dot(vel);
    let c = pos.length_squared();
    if a.abs() < 1e-6 {
        return (b < 0.0).then(|| -c / (2.0 * b));
    }
    let root = (b * b + a * c).max(0.0).sqrt();
    if a < 0.0 && (b >= 0.0 || b * b + a * c < 0.0) {
        return None;
    }
    let time = (b + root) / a;
    (time.is_finite() && time > 0.0).then_some(time)
}

/// Direction to fire along, plus time of flight.
pub fn lead_direction(pos: DVec3, vel: DVec3, acc: DVec3, speed: f64) -> Option<(DVec3, f64)> {
    let time = intercept_time(pos, vel, acc, speed)?;
    let aim = pos + vel * time + acc * (0.5 * time * time);
    aim.try_normalize().map(|dir| (dir, time))
}

/// Rotation whose -Z axis is `forward`, with +Y as close as possible to `up`.
pub fn look_rotation(forward: DVec3, up: DVec3) -> DQuat {
    let right = forward
        .cross(up)
        .try_normalize()
        .unwrap_or_else(|| forward.any_orthonormal_vector());
    let up = right.cross(forward);
    DQuat::from_mat3(&bevy::math::DMat3::from_cols(right, up, -forward)).normalize()
}

/// Moves `current` toward `goal` (unit vectors) by at most `max_angle` radians.
pub fn rotate_toward(current: DVec3, goal: DVec3, max_angle: f64) -> DVec3 {
    let angle = current.angle_between(goal);
    if angle <= max_angle || angle < 1e-6 {
        return goal;
    }
    let axis = current
        .cross(goal)
        .try_normalize()
        .unwrap_or_else(|| current.any_orthonormal_vector());
    (DQuat::from_axis_angle(axis, max_angle) * current).normalize()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_intersection_reports_faces() {
        let shape = Box3::new(DVec3::new(0.0, 0.0, 10.0), DVec3::splat(2.0));
        let span = shape.intersect(DVec3::ZERO, DVec3::Z).expect("ray hits");
        assert!((span.enter - 8.0).abs() < 1e-9);
        assert!((span.exit - 12.0).abs() < 1e-9);
        assert_eq!(span.enter_normal, DVec3::NEG_Z);
        assert_eq!(span.exit_normal, DVec3::Z);
    }

    #[test]
    fn box_intersection_misses_behind_and_beside() {
        let shape = Box3::new(DVec3::new(0.0, 0.0, 10.0), DVec3::splat(2.0));
        assert!(shape.intersect(DVec3::ZERO, DVec3::NEG_Z).is_none());
        assert!(shape.intersect(DVec3::X * 3.0, DVec3::Z).is_none());
    }

    #[test]
    fn lead_meets_an_accelerating_target() {
        let (pos, vel, acc) = (
            DVec3::new(12_000.0, 3_000.0, -500.0),
            DVec3::new(-200.0, 340.0, 90.0),
            DVec3::new(0.0, 30.0, 10.0),
        );
        let (dir, time) = lead_direction(pos, vel, acc, 12_000.0).expect("solution");
        let target = pos + vel * time + acc * (0.5 * time * time);
        assert!((dir * 12_000.0 * time - target).length() < 1.0);
    }

    #[test]
    fn lead_converges_on_targets_almost_as_fast_as_the_round() {
        let (pos, vel) = (DVec3::X * 4000.0, DVec3::NEG_X * 1500.0);
        let (_, time) = lead_direction(pos, vel, DVec3::ZERO, 2400.0).expect("head-on");
        assert!((time - 4000.0 / 3900.0).abs() < 1e-6);
        let (_, time) = lead_direction(pos, -vel, DVec3::ZERO, 2400.0).expect("tail chase");
        assert!((time - 4000.0 / 900.0).abs() < 1e-6);
    }

    #[test]
    fn no_lead_on_a_target_that_outruns_the_round() {
        let solution = lead_direction(DVec3::X * 1000.0, DVec3::X * 9000.0, DVec3::ZERO, 2000.0);
        assert!(solution.is_none());
    }

    #[test]
    fn look_rotation_points_nose_forward() {
        for (forward, up) in [
            (DVec3::X, DVec3::Y),
            (DVec3::NEG_Z, DVec3::Y),
            (DVec3::Y, DVec3::Y),
        ] {
            let rotation = look_rotation(forward, up);
            assert!((rotation * DVec3::NEG_Z - forward).length() < 1e-9);
        }
    }

    #[test]
    fn rng_is_deterministic_and_bounded() {
        let (mut a, mut b) = (Rng::new(7), Rng::new(7));
        for _ in 0..1000 {
            let sample = a.unit();
            assert!((0.0..1.0).contains(&sample));
            assert!((sample - b.unit()).abs() < f64::EPSILON);
        }
    }
}
