//! Moves the camera of a battle nobody plays the way a hand on the mouse would, for
//! recordings: `--demo --roam`. It looks around, closes in on the target and comes back.

use super::camera::Trigger;
use bevy::prelude::*;

/// What a hand would do next.
#[derive(Debug, Clone, Copy)]
struct Beat {
    /// Seconds since the round began.
    at: f64,
    /// Degrees away from the target, to the right and up.
    aside: [f32; 2],
    /// Ship lengths behind our own ship.
    distance: f32,
    /// Magnification of the gunsight, while the right button would be held.
    zoom: Option<f32>,
    weapon: Trigger,
}

const fn beat(at: f64, aside: [f32; 2], distance: f32, zoom: Option<f32>, weapon: Trigger) -> Beat {
    Beat {
        at,
        aside,
        distance,
        zoom,
        weapon,
    }
}

/// Seconds after which it all starts over.
const ROUND: f64 = 37.0;

/// Nothing at the start: the battle opens on the target.
const BEATS: [Beat; 18] = [
    beat(0.0, [0.0, 0.0], 2.6, None, Trigger::Railgun),
    beat(2.2, [38.0, -8.0], 2.2, None, Trigger::Railgun),
    beat(4.6, [-16.0, 6.0], 2.4, None, Trigger::Torpedo),
    beat(6.6, [0.0, 0.0], 2.6, None, Trigger::Torpedo),
    beat(8.0, [0.0, 0.0], 2.6, Some(5.0), Trigger::Railgun),
    beat(10.4, [0.0, 0.0], 2.6, None, Trigger::Railgun),
    beat(11.2, [-48.0, 10.0], 2.5, None, Trigger::Pdc),
    beat(13.4, [-30.0, 18.0], 2.5, None, Trigger::Pdc),
    beat(14.8, [22.0, -12.0], 2.1, None, Trigger::Torpedo),
    beat(17.0, [0.0, 0.0], 2.4, None, Trigger::Torpedo),
    beat(18.2, [0.0, 0.0], 2.4, Some(9.0), Trigger::Railgun),
    beat(20.6, [0.0, 0.0], 2.4, None, Trigger::Railgun),
    beat(21.4, [118.0, -10.0], 2.3, None, Trigger::Pdc),
    beat(24.6, [62.0, 8.0], 2.8, None, Trigger::Pdc),
    beat(26.4, [0.0, 0.0], 3.0, None, Trigger::Torpedo),
    beat(28.6, [-34.0, -14.0], 2.2, None, Trigger::Torpedo),
    beat(31.0, [0.0, 0.0], 2.6, None, Trigger::Railgun),
    beat(32.4, [0.0, 0.0], 2.6, Some(6.0), Trigger::Railgun),
];

fn beat_at(time: f64) -> Beat {
    let now = time.rem_euclid(ROUND);
    let past = BEATS.iter().rev().find(|beat| beat.at <= now);
    // Past the last one the button is let go, so the next round starts as this one did.
    match past {
        Some(beat) if now < BEATS[BEATS.len() - 1].at + 2.6 => *beat,
        _ => BEATS[0],
    }
}

/// Where the camera should be.
pub struct View {
    pub look: Vec3,
    pub distance: f32,
    pub zoom: Option<f32>,
    pub weapon: Trigger,
}

/// The hand itself: what it follows and how far it has got.
#[derive(Default)]
pub struct Hand {
    /// Direction of the target, eased.
    sight: Option<Vec3>,
    aside: Vec2,
    pace: Vec2,
    distance: Option<f32>,
}

impl Hand {
    pub fn follow(&mut self, sight: Vec3, time: f64, elapsed: f32) -> View {
        /// How briskly it goes where it wants: about half a second for a turn.
        const STIFF: f32 = 6.5;
        // A long frame must not fling the view.
        let step = elapsed.min(0.05);
        let beat = beat_at(time);
        let from = self.sight.unwrap_or(sight);
        let held = if beat.zoom.is_some() { 6.0 } else { 1.6 };
        let sight = from.lerp(sight, (step * held).min(1.0)).normalize_or(sight);
        self.sight = Some(sight);

        // Nobody holds a mouse perfectly still.
        let t = time as f32;
        let steady = if beat.zoom.is_some() { 0.12 } else { 1.0 };
        let sway = Vec2::new(
            (t * 0.83).sin() + (t * 1.9).sin() * 0.4,
            (t * 0.61).cos() * 0.7 + (t * 1.7).sin() * 0.3,
        ) * 1.3
            * steady;
        let wanted = (Vec2::from_array(beat.aside) + sway) * std::f32::consts::PI / 180.0;
        // Critically damped: it sets off gently, arrives and does not overshoot.
        let pull = (wanted - self.aside) * STIFF * STIFF - self.pace * 2.0 * STIFF;
        self.pace += pull * step;
        self.aside += self.pace * step;
        let near = self.distance.unwrap_or(beat.distance);
        let distance = near + (beat.distance - near) * (step * 2.2).min(1.0);
        self.distance = Some(distance);

        let right = sight.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = right.cross(sight);
        let turn =
            Quat::from_axis_angle(up, -self.aside.x) * Quat::from_axis_angle(right, self.aside.y);
        View {
            look: (turn * sight).normalize_or(sight),
            distance,
            zoom: beat.zoom,
            weapon: beat.weapon,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beats_come_in_order_and_only_close_in_on_the_target() {
        assert!(BEATS.windows(2).all(|pair| pair[0].at < pair[1].at));
        for pair in BEATS.windows(2).filter(|pair| pair[1].zoom.is_some()) {
            // The view is already there when the gunsight opens.
            assert_eq!([pair[0].aside, pair[1].aside], [[0.0; 2]; 2]);
            assert!(pair[1].at - pair[0].at > 0.9);
        }
        assert!(beat_at(ROUND - 0.01).zoom.is_none());
        assert!((beat_at(ROUND + 2.5).at - 2.2).abs() < 1e-9);
    }

    #[test]
    fn the_view_moves_without_jumps_and_comes_back_to_the_target() {
        const STEP: f32 = 1.0 / 60.0;
        let sight = Vec3::new(0.3, 0.2, -1.0).normalize();
        let mut hand = Hand::default();
        let mut before = hand.follow(sight, 0.0, STEP).look;
        let mut widest = 0.0f32;
        for frame in 1..(ROUND * 120.0) as u32 {
            let time = f64::from(frame) / 60.0;
            let view = hand.follow(sight, time, STEP);
            let turn = view.look.angle_between(before).to_degrees();
            assert!(turn < 6.0, "{turn} degrees in a frame at {time}");
            before = view.look;
            let off = view.look.angle_between(sight).to_degrees();
            widest = widest.max(off);
            if view.zoom.is_some() {
                assert!(
                    off < 3.0,
                    "{off} degrees off through the gunsight at {time}"
                );
            }
        }
        assert!(widest > 90.0);
    }
}
