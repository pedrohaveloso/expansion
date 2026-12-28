//! Terrain: drifting rocks that stop fire, hide ships and punish careless navigation.

use super::ship::Ship;
use super::{Battle, Event, Loss, ShipId};
use bevy::math::DVec3;
use serde::{Deserialize, Serialize};

/// Where a battle happens. Each place has its own sky and its own things to hide behind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Place {
    #[default]
    Saturn,
    Rings,
    Venus,
    Moon,
    Earth,
    Mars,
    Jupiter,
    Belt,
    Graveyard,
    Comet,
}

/// What drifts through a battlefield.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Terrain {
    Stone,
    Ice,
    /// Wreckage of old battles, pulled together by its own weight.
    Scrap,
    /// Propellant spheres of an orbital depot.
    Tanks,
}

impl Place {
    pub const ALL: [Self; 10] = [
        Self::Saturn,
        Self::Rings,
        Self::Venus,
        Self::Moon,
        Self::Earth,
        Self::Mars,
        Self::Jupiter,
        Self::Belt,
        Self::Graveyard,
        Self::Comet,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Saturn => "Saturno",
            Self::Rings => "Anéis",
            Self::Venus => "Vênus",
            Self::Moon => "Lua",
            Self::Earth => "Terra",
            Self::Mars => "Marte",
            Self::Jupiter => "Júpiter",
            Self::Belt => "Cinturão",
            Self::Graveyard => "Cemitério",
            Self::Comet => "Cometa",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Saturn => "Asteroides soltos diante do planeta e dos anéis.",
            Self::Rings => {
                "Dentro dos anéis de Saturno: um disco denso de blocos de gelo. Suba ou desça para sair dele."
            }
            Self::Venus => "As rochas escuras se destacam contra as nuvens.",
            Self::Moon => "A luz é dura, e há poucos esconderijos.",
            Self::Earth => "Os tanques deste parque em órbita ficam muito próximos uns dos outros.",
            Self::Mars => "As luas deixaram detritos pequenos e espalhados.",
            Self::Jupiter => "As rochas ficam espalhadas sob a Grande Mancha Vermelha.",
            Self::Belt => "Tem o dobro de rochas e nenhum planeta por perto.",
            Self::Graveyard => {
                "Destroços de uma batalha antiga flutuam com pouca luz perto de Netuno."
            }
            Self::Comet => "Um núcleo de gelo de cinco quilômetros ocupa o meio do campo.",
        }
    }

    pub fn terrain(self) -> Terrain {
        match self {
            Self::Rings | Self::Comet => Terrain::Ice,
            Self::Earth => Terrain::Tanks,
            Self::Graveyard => Terrain::Scrap,
            Self::Saturn | Self::Venus | Self::Moon | Self::Mars | Self::Jupiter | Self::Belt => {
                Terrain::Stone
            }
        }
    }

    /// Obstacles relative to an ordinary field, their size, and how flat the field is.
    fn spread(self) -> (f64, f64, f64) {
        match self {
            Self::Rings => (2.4, 0.55, 0.10),
            Self::Belt => (2.0, 1.0, 0.6),
            Self::Mars => (1.2, 0.6, 0.45),
            Self::Moon => (0.6, 1.2, 0.45),
            Self::Jupiter => (1.0, 1.25, 0.7),
            Self::Earth => (1.1, 0.8, 0.3),
            Self::Graveyard => (1.4, 0.8, 0.5),
            Self::Comet => (1.2, 0.5, 0.6),
            Self::Saturn | Self::Venus => (1.0, 1.0, 0.45),
        }
    }
}

/// Radius of the nucleus of the comet, metres.
const NUCLEUS: f64 = 2_500.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rock {
    pub center: DVec3,
    pub radius: f64,
    /// Shape and texture variation.
    pub seed: u32,
    pub terrain: Terrain,
}

/// Closing speed at which a hull simply comes apart, m/s.
const FATAL_SPEED: f64 = 260.0;
/// Contacts slower than this only scrape paint, m/s.
const HARMLESS_SPEED: f64 = 6.0;

impl Rock {
    pub fn is_sound(&self) -> bool {
        self.center.is_finite() && self.radius.is_finite()
    }

    /// Fraction of the way from `from` to `to` at which the segment enters the rock.
    pub fn crossing(&self, from: DVec3, to: DVec3) -> Option<f64> {
        self.crossing_with(from, to, 0.0)
    }

    fn crossing_with(&self, from: DVec3, to: DVec3, margin: f64) -> Option<f64> {
        let step = to - from;
        let offset = from - self.center;
        let radius = self.radius + margin;
        let c = offset.length_squared() - radius * radius;
        if c <= 0.0 {
            return Some(0.0);
        }
        let a = step.length_squared();
        let b = offset.dot(step);
        let root = b * b - a * c;
        if a < 1e-9 || b >= 0.0 || root < 0.0 {
            return None;
        }
        let at = (-b - root.sqrt()) / a;
        (at <= 1.0).then_some(at)
    }
}

impl Battle {
    /// Scatters what the place is made of through a ball of radius `reach`, clear of every
    /// ship already there. `count` is for an ordinary place; some have more, some less.
    pub fn scatter_rocks(&mut self, count: usize, reach: f64) {
        let (density, scale, flatness) = self.place.spread();
        let terrain = self.place.terrain();
        let count = (count as f64 * density).round() as usize;
        if self.place == Place::Comet && count > 0 {
            self.place_nucleus(reach);
        }
        let mut attempts = 0;
        while self.rocks.len() < count && attempts < count * 30 {
            attempts += 1;
            // Many small ones, a few that can hide a cruiser.
            let radius = (90.0 + 620.0 * self.rng.unit().powi(3)) * scale;
            let center = self.rng.direction() * reach * self.rng.unit().cbrt();
            let center = center * DVec3::new(1.0, flatness, 1.0);
            let crowded = self
                .ships
                .iter()
                .any(|ship| ship.pos.distance(center) < radius + 900.0)
                || self
                    .rocks
                    .iter()
                    .any(|rock| rock.center.distance(center) < rock.radius + radius + 260.0);
            if !crowded {
                let seed = self.rng.next_u64() as u32;
                self.rocks.push(Rock {
                    center,
                    radius,
                    seed,
                    terrain,
                });
            }
        }
    }

    /// The one thing on the field bigger than any ship, wherever it leaves everybody room.
    fn place_nucleus(&mut self, reach: f64) {
        for _ in 0..60 {
            let center = self.rng.direction() * DVec3::new(1.0, 0.4, 1.0) * reach * 0.45;
            let clear = self
                .ships
                .iter()
                .all(|ship| ship.pos.distance(center) > NUCLEUS + 1_600.0);
            if clear {
                let seed = self.rng.next_u64() as u32;
                self.rocks.push(Rock {
                    center,
                    radius: NUCLEUS,
                    seed,
                    terrain: Terrain::Ice,
                });
                return;
            }
        }
    }

    /// First rock in the way, and how far along the segment it starts.
    pub fn blocked_by(&self, from: DVec3, to: DVec3) -> Option<(usize, f64)> {
        self.rocks
            .iter()
            .enumerate()
            .filter_map(|(index, rock)| rock.crossing(from, to).map(|at| (index, at)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    pub fn clear_line(&self, from: DVec3, to: DVec3) -> bool {
        self.blocked_by(from, to).is_none()
    }

    /// Point beside the first rock in the way, passing `margin` metres from its surface.
    /// `None` when the straight path is free.
    pub fn detour(&self, from: DVec3, to: DVec3, margin: f64) -> Option<DVec3> {
        let (rock, _) = self
            .rocks
            .iter()
            .filter_map(|rock| rock.crossing_with(from, to, margin).map(|at| (rock, at)))
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        let along = (to - from).try_normalize()?;
        let toward = rock.center - from;
        let miss = along * toward.dot(along) - toward;
        let side = miss
            .try_normalize()
            .unwrap_or_else(|| along.any_orthonormal_vector());
        Some(rock.center + side * (rock.radius + margin) * 1.15)
    }

    pub(super) fn step_collisions(&mut self) {
        for index in 0..self.ships.len() {
            if self.ships[index].destroyed || !self.ships[index].is_present() {
                continue;
            }
            for rock in 0..self.rocks.len() {
                let Rock { center, radius, .. } = self.rocks[rock];
                let ship = &self.ships[index];
                if ship.pos.distance(center) > radius + ship.spec.radius {
                    continue;
                }
                let Some((point, depth, normal)) = overlap(ship, center, radius) else {
                    continue;
                };
                let ship = &mut self.ships[index];
                ship.pos += normal * depth;
                let speed = -ship.vel.dot(normal);
                if speed > 0.0 {
                    ship.vel += normal * speed * 1.15;
                    self.crash(index, point, speed);
                }
            }
            for other in index + 1..self.ships.len() {
                self.bump(index, other);
            }
        }
    }

    fn bump(&mut self, a: usize, b: usize) {
        let (one, two) = (&self.ships[a], &self.ships[b]);
        let reach = one.spec.radius + two.spec.radius;
        // Craft and their carriers know each other's moves.
        let family = one.team == two.team && (one.berth.is_some() || two.berth.is_some());
        if two.destroyed || !two.is_present() || family || one.pos.distance(two.pos) > reach {
            return;
        }
        let contact = spine(two)
            .into_iter()
            .filter_map(|center| overlap(one, center, beam(two)))
            .max_by(|x, y| x.1.total_cmp(&y.1));
        let Some((point, depth, normal)) = contact else {
            return;
        };
        let speed = -(one.vel - two.vel).dot(normal);
        // Mass goes with volume, close enough for ships built the same way.
        let (mass_a, mass_b) = (one.spec.length.powi(3), two.spec.length.powi(3));
        let share = mass_b / (mass_a + mass_b);
        self.ships[a].pos += normal * depth * share;
        self.ships[b].pos -= normal * depth * (1.0 - share);
        if speed > 0.0 {
            self.ships[a].vel += normal * speed * 1.1 * share;
            self.ships[b].vel -= normal * speed * 1.1 * (1.0 - share);
            self.crash(a, point, speed * share);
            self.crash(b, point, speed * (1.0 - share));
        }
    }

    /// Breaks things near `point` (world space) after a hit at `speed`.
    fn crash(&mut self, index: usize, point: DVec3, speed: f64) {
        if speed < HARMLESS_SPEED || self.replica.is_some() {
            return;
        }
        let ship = &mut self.ships[index];
        self.events.push(Event::Collision {
            ship: ShipId(index),
            speed,
        });
        if speed > FATAL_SPEED {
            ship.blow_up(Loss::Collision, &mut self.events);
            return;
        }
        let local = ship.to_local(point);
        let reach = ship.spec.length * 0.16;
        for module in 0..ship.modules.len() {
            let distance = ship.spec.modules[module].shape.center.distance(local);
            let force = speed * 0.34 * (-distance / reach).exp();
            ship.damage_module(module, force, &mut self.rng, &mut self.events);
        }
        for member in 0..ship.crew.len() {
            if self.rng.chance(speed / 700.0) {
                ship.hurt(member, false, &mut self.events);
            }
        }
    }
}

/// Points along a hull's axis, for a cheap capsule.
fn spine(ship: &Ship) -> [DVec3; 3] {
    let half = ship.forward() * ship.spec.length * 0.38;
    [ship.pos, ship.pos + half, ship.pos - half]
}

fn beam(ship: &Ship) -> f64 {
    ship.spec
        .hull
        .iter()
        .map(|volume| {
            let shape = volume.shape;
            (shape.center.truncate().abs() + shape.half.truncate()).max_element()
        })
        .fold(0.0, f64::max)
}

/// Deepest contact of a ship with a ball: point on the hull axis, depth, way out.
fn overlap(ship: &Ship, center: DVec3, radius: f64) -> Option<(DVec3, f64, DVec3)> {
    let width = beam(ship);
    spine(ship)
        .into_iter()
        .filter_map(|point| {
            let offset = point - center;
            let depth = radius + width - offset.length();
            (depth > 0.0).then(|| (point, depth, offset.normalize_or(DVec3::Y)))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
}

#[cfg(test)]
mod tests {
    use super::super::damage::Weapon;
    use super::super::ordnance::Round;
    use super::super::spec::ShipClass;
    use super::*;

    fn rock(center: DVec3, radius: f64) -> Rock {
        Rock {
            center,
            radius,
            seed: 0,
            terrain: Terrain::Stone,
        }
    }

    #[test]
    fn every_place_leaves_room_for_the_ships() {
        for place in Place::ALL {
            let sides: [&[ShipClass]; 2] = [&[ShipClass::Atlantic; 4], &[ShipClass::Titan; 4]];
            let mut battle = Battle::skirmish(7, &sides, 16_000.0, 0.5);
            battle.place = place;
            battle.scatter_rocks(14, 12_400.0);
            assert!(battle.rocks.len() >= 8, "{place:?}: {}", battle.rocks.len());
            for rock in &battle.rocks {
                assert_eq!(rock.terrain, place.terrain());
                for ship in &battle.ships {
                    let gap = ship.pos.distance(rock.center) - rock.radius;
                    assert!(gap > 800.0, "{place:?}: {gap:.0} m");
                }
            }
        }
    }

    #[test]
    fn segments_cross_rocks_only_when_they_should() {
        let rock = rock(DVec3::X * 1000.0, 200.0);
        let at = rock.crossing(DVec3::ZERO, DVec3::X * 2000.0).expect("hit");
        assert!((at - 0.4).abs() < 1e-9);
        assert!(rock.crossing(DVec3::ZERO, DVec3::X * 700.0).is_none());
        assert!(rock.crossing(DVec3::ZERO, DVec3::NEG_X * 2000.0).is_none());
        assert!(
            rock.crossing(DVec3::Y * 201.0, DVec3::new(2000.0, 201.0, 0.0))
                .is_none()
        );
        assert_eq!(rock.crossing(rock.center, DVec3::ZERO), Some(0.0));
    }

    #[test]
    fn slugs_stop_at_rocks() {
        let mut battle = Battle::new(1);
        let target = battle.add_ship(ShipClass::Gibraltar, "Alvo".into(), 1, DVec3::ZERO, None);
        battle.rocks.push(rock(DVec3::X * 2000.0, 300.0));
        battle.rounds.push(Round {
            slug: crate::sim::arms::Slug::Dart,
            id: 1,
            weapon: Weapon::Slug,
            owner: target,
            team: 0,
            pos: DVec3::X * 6000.0,
            prev_pos: DVec3::X * 6000.0,
            vel: DVec3::NEG_X * 14_000.0,
            age: 0.0,
            life: 5.0,
            seek: None,
            steer: 0.0,
        });
        for _ in 0..60 {
            battle.step();
        }
        assert!(battle.rounds.is_empty());
        assert!(
            !battle
                .events
                .iter()
                .any(|e| matches!(e, Event::Impact { .. }))
        );
        assert!(
            battle
                .events
                .iter()
                .any(|e| matches!(e, Event::RockHit { .. }))
        );
    }

    #[test]
    fn detours_go_around() {
        let mut battle = Battle::new(1);
        battle.rocks.push(rock(DVec3::X * 1000.0, 200.0));
        let to = DVec3::X * 3000.0;
        let way = battle.detour(DVec3::ZERO, to, 100.0).expect("blocked");
        assert!(battle.clear_line(DVec3::ZERO, way));
        assert!(
            battle
                .detour(DVec3::ZERO, DVec3::Y * 3000.0, 100.0)
                .is_none()
        );
    }

    #[test]
    fn slow_contact_scrapes_and_fast_contact_kills() {
        for (speed, dies) in [(3.0, false), (90.0, false), (400.0, true)] {
            let mut battle = Battle::new(2);
            battle.add_ship(ShipClass::Gibraltar, "Nave".into(), 0, DVec3::ZERO, None);
            battle.rocks.push(rock(DVec3::X * 600.0, 300.0));
            battle.ships[0].vel = DVec3::X * speed;
            for _ in 0..(400.0 / speed * 60.0) as usize {
                battle.step();
            }
            assert_eq!(battle.ships[0].destroyed, dies, "at {speed} m/s");
            // A hull that came apart is not damaged module by module.
            let scarred = battle.ships[0].modules.iter().any(|m| m.integrity < 0.95);
            assert_eq!(scarred || dies, speed > 10.0, "at {speed} m/s");
        }
    }

    #[test]
    fn rocks_leave_room_for_ships() {
        let sides: [&[ShipClass]; 2] = [&[ShipClass::Atlantic; 3], &[ShipClass::Titan; 3]];
        let mut battle = Battle::skirmish(5, &sides, 12_000.0, 0.5);
        battle.scatter_rocks(26, 9_000.0);
        assert!(battle.rocks.len() > 15);
        for rock in &battle.rocks {
            for ship in &battle.ships {
                assert!(ship.pos.distance(rock.center) > rock.radius + 800.0);
            }
        }
    }
}
