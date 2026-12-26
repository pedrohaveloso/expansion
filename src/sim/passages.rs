//! Ways inside a hull. The volumes of a ship are its rooms, a gangway joins the ones that do
//! not touch, and whoever goes from one part to another stays inside all along.

use super::math::Box3;
use super::spec::HullVolume;
use bevy::math::DVec3;

/// Gap that plating bridges by itself, metres.
const SEAM: f64 = 0.3;
/// Widest space that two parts side by side are joined across, metres.
const ASIDE: f64 = 8.0;
/// Half the width of a gangway.
const HALF: f64 = 1.1;

#[derive(Debug, Clone, Default)]
pub struct Passages {
    /// Volumes of the hull and then the gangways.
    rooms: Vec<Box3>,
    /// How many of them are gangways.
    pub gangways: usize,
    /// Room to enter next and how far there still is to go, for each goal and each room.
    next: Vec<Vec<(usize, f64)>>,
}

/// Space between two boxes along each axis, zero where they overlap.
fn gap(a: &Box3, b: &Box3) -> DVec3 {
    ((a.center - b.center).abs() - a.half - b.half).max(DVec3::ZERO)
}

fn touch(a: &Box3, b: &Box3) -> bool {
    gap(a, b).max_element() <= SEAM
}

/// Middle of what two boxes share, or of the space between them.
fn between(a: &Box3, b: &Box3) -> DVec3 {
    let low = (a.center - a.half).max(b.center - b.half);
    let high = (a.center + a.half).min(b.center + b.half);
    low.midpoint(high)
}

/// Tube across the space between two rooms, reaching a little into both.
fn gangway(a: &Box3, b: &Box3) -> Box3 {
    let half = gap(a, b) * 0.5 + SEAM;
    Box3::new(between(a, b), half.max(DVec3::splat(HALF)))
}

/// Rooms that can be reached from the first one.
fn reached(rooms: &[Box3]) -> Vec<bool> {
    let mut seen = vec![false; rooms.len()];
    let mut queue = vec![0];
    while let Some(room) = queue.pop() {
        if std::mem::replace(&mut seen[room], true) {
            continue;
        }
        queue.extend((0..rooms.len()).filter(|&other| touch(&rooms[room], &rooms[other])));
    }
    seen
}

impl Passages {
    pub fn of(hull: &[HullVolume]) -> Self {
        let mut rooms: Vec<Box3> = hull.iter().map(|volume| volume.shape).collect();
        if rooms.is_empty() {
            return Self::default();
        }
        loop {
            let seen = reached(&rooms);
            let pairs = (0..rooms.len()).flat_map(|a| (0..rooms.len()).map(move |b| (a, b)));
            let closest = pairs
                .filter(|&(a, b)| seen[a] && !seen[b])
                .min_by(|&(a, b), &(c, d)| {
                    let length = |a: usize, b: usize| gap(&rooms[a], &rooms[b]).length();
                    length(a, b).total_cmp(&length(c, d))
                });
            let Some((a, b)) = closest else { break };
            rooms.push(gangway(&rooms[a], &rooms[b]));
        }
        // Parts that lie side by side share a door even when there is another way around.
        for (a, one) in hull.iter().enumerate() {
            for other in &hull[a + 1..] {
                let (one, other) = (&one.shape, &other.shape);
                let apart = gap(one, other);
                let beside = apart.length() - apart.max_element() < SEAM;
                let close = (SEAM..=ASIDE).contains(&apart.max_element());
                let joined = |tube: &Box3| touch(tube, one) && touch(tube, other);
                if beside && close && !rooms.iter().any(joined) {
                    rooms.push(gangway(one, other));
                }
            }
        }
        let next = (0..rooms.len()).map(|goal| towards(&rooms, goal)).collect();
        Self {
            gangways: rooms.len() - hull.len(),
            rooms,
            next,
        }
    }

    /// The gangways themselves, to be drawn.
    pub fn tubes(&self) -> &[Box3] {
        &self.rooms[self.rooms.len() - self.gangways..]
    }

    fn away(&self, room: usize, point: DVec3) -> f64 {
        let room = &self.rooms[room];
        let offset = (point - room.center).abs() - room.half;
        offset.max(DVec3::ZERO).length()
    }

    /// Room a point is in, or the closest one.
    fn room(&self, point: DVec3) -> usize {
        let closest = (0..self.rooms.len())
            .min_by(|&a, &b| self.away(a, point).total_cmp(&self.away(b, point)));
        closest.unwrap_or(0)
    }

    /// Where to walk now to get from one point to another without leaving the ship.
    pub fn waypoint(&self, from: DVec3, goal: DVec3) -> DVec3 {
        if self.rooms.is_empty() {
            return goal;
        }
        let there = self.room(goal);
        let left = |room: usize| self.next[there][room].1;
        // Rooms overlap; whoever stands in several is already in the one closest to the goal.
        let here = (0..self.rooms.len())
            .filter(|&room| self.away(room, from) <= SEAM)
            .min_by(|&a, &b| left(a).total_cmp(&left(b)))
            .unwrap_or_else(|| self.room(from));
        if here == there {
            return goal;
        }
        between(&self.rooms[here], &self.rooms[self.next[there][here].0])
    }
}

/// For every room, the one to enter next on the shortest way to `goal`, and how long it is.
fn towards(rooms: &[Box3], goal: usize) -> Vec<(usize, f64)> {
    let mut next = vec![goal; rooms.len()];
    let mut length = vec![f64::INFINITY; rooms.len()];
    length[goal] = 0.0;
    let mut open: Vec<usize> = (0..rooms.len()).collect();
    while !open.is_empty() {
        let mut nearest = 0;
        for slot in 1..open.len() {
            if length[open[slot]] < length[open[nearest]] {
                nearest = slot;
            }
        }
        let room = open.swap_remove(nearest);
        for &other in &open {
            if !touch(&rooms[room], &rooms[other]) {
                continue;
            }
            // The extra metre settles which of two concentric rooms comes first.
            let through = length[room] + rooms[room].center.distance(rooms[other].center) + 1.0;
            if through < length[other] {
                (length[other], next[other]) = (through, room);
            }
        }
    }
    next.into_iter().zip(length).collect()
}

#[cfg(test)]
mod tests {
    use super::super::spec::{ShipClass, spec};
    use super::*;

    #[test]
    fn everybody_can_reach_every_part_without_leaving_the_hull() {
        for class in ShipClass::EVERY {
            let ship = spec(class);
            let ways = &ship.passages;
            let inside = |point: DVec3| {
                ways.rooms.iter().any(|room| {
                    let offset = (point - room.center).abs() - room.half;
                    offset.max_element() <= SEAM * 2.0
                })
            };
            for start in ship.hull.iter().map(|volume| volume.shape.center) {
                for goal in ship.hull.iter().map(|volume| volume.shape.center) {
                    let mut at = start;
                    for step in 0.. {
                        assert!(step < 4_000, "{class:?}: lost between {start} and {goal}");
                        let way = ways.waypoint(at, goal) - at;
                        if way.length() < 0.5 && at.distance(goal) < 0.6 {
                            break;
                        }
                        at += way.clamp_length_max(0.5);
                        assert!(inside(at), "{class:?}: outside at {at}");
                    }
                }
            }
        }
    }

    #[test]
    fn ships_in_one_piece_need_no_gangway() {
        assert_eq!(spec(ShipClass::Gibraltar).passages.gangways, 0);
        assert!(spec(ShipClass::Barents).passages.gangways >= 2);
    }
}
