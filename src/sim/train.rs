//! What tenders do for the ships beside them, and what tankers do to whoever is near when they
//! go up. Also the one warhead that does not have to arrive.

use super::damage::{Impact, Penetrator, Weapon, strike};
use super::ordnance::Torpedo;
use super::spec::{Branch, ShipClass};
use super::{Battle, DT, Event, ShipId};
use bevy::math::DVec3;

/// Distance within which a tender can work on another ship, metres.
pub const ALONGSIDE: f64 = 2_500.0;
/// Fastest the two may be moving apart for it to work, m/s.
const TOGETHER: f64 = 160.0;
/// Seconds between two loads.
const HANDOVER: f64 = 12.0;
/// Steps between two looks around.
const EVERY: u64 = 20;
/// Reach of a tanker going up, metres.
pub const FIREBALL: f64 = 1_800.0;
/// Half the opening of the cone of a directed warhead, radians, and how far it reaches from
/// where it goes off, metres.
const LANCE_CONE: f64 = 0.20;
const LANCE_REACH: f64 = 9_000.0;

impl Battle {
    /// Tenders mend and rearm what flies beside them. A copy only works out who is being
    /// helped; what was handed over comes with the reports.
    pub(super) fn step_tenders(&mut self) {
        if !self.ticks.is_multiple_of(EVERY) {
            return;
        }
        let time = DT * EVERY as f64;
        let tenders: Vec<usize> = (0..self.ships.len())
            .filter(|&index| {
                let ship = &self.ships[index];
                ship.spec.class.branch() == Branch::Support
                    && ship.is_effective()
                    && ship.power() > 0.0
            })
            .collect();
        for index in 0..self.ships.len() {
            let ship = &self.ships[index];
            let helped = tenders.iter().any(|&tender| {
                let tender = &self.ships[tender];
                tender.id != ship.id
                    && tender.team == ship.team
                    && tender.pos.distance(ship.pos) < ALONGSIDE + ship.spec.radius
                    && (tender.vel - ship.vel).length() < TOGETHER
            });
            let copy = self.replica.is_some();
            let ship = &mut self.ships[index];
            ship.tended = if helped { 1.0 } else { ship.tended - time }.max(0.0);
            if !helped || ship.destroyed || ship.spec.class.is_craft() {
                continue;
            }
            ship.handover += time;
            if ship.handover >= HANDOVER {
                ship.handover = 0.0;
                if !copy {
                    ship.take_load();
                }
            }
        }
    }

    /// Everything a tanker carried, at once. The closer, the worse.
    pub(super) fn fireball(&mut self, tanker: usize) {
        let (at, vel) = (self.ships[tanker].pos, self.ships[tanker].vel);
        let by = self.ships[tanker]
            .last_hit
            .map_or(ShipId(tanker), |(by, _)| by);
        for index in 0..self.ships.len() {
            let ship = &self.ships[index];
            let gap = ship.pos.distance(at) - ship.spec.radius;
            if index == tanker || !ship.is_present() || ship.destroyed || gap > FIREBALL {
                continue;
            }
            let share = 1.0 - (gap / FIREBALL).max(0.0);
            let toward = (ship.pos - at).normalize_or(DVec3::Y);
            let edge = ship.pos - toward * (ship.spec.radius + 20.0);
            self.burst(
                index,
                by,
                edge,
                vel,
                None,
                (12.0 + 110.0 * share) as usize,
                Weapon::Shell,
            );
        }
        for torpedo in &mut self.torpedoes {
            if torpedo.pos.distance(at) < FIREBALL {
                torpedo.integrity = 0.0;
            }
        }
    }

    /// Sets a directed warhead off once it is as close as it has to get. Everything in the
    /// cone ahead of it is hit at the speed of light, friend or not.
    pub(super) fn lances(&mut self, torpedo: &Torpedo, target: ShipId) -> bool {
        let standoff = torpedo.model.spec().standoff;
        let gap = self.ships[target.0].pos - torpedo.pos;
        if standoff <= 0.0 || gap.length() > standoff {
            return false;
        }
        let dir = gap.normalize_or(torpedo.nose);
        self.events.push(Event::Lance {
            pos: torpedo.pos,
            vel: torpedo.vel,
            dir,
        });
        if self.replica.is_some() {
            return true;
        }
        for index in 0..self.ships.len() {
            let ship = &self.ships[index];
            let way = ship.pos - torpedo.pos;
            let distance = way.length();
            let width = (ship.spec.radius / distance.max(1.0)).atan();
            if ship.destroyed
                || !ship.is_present()
                || distance > LANCE_REACH
                || dir.angle_between(way) > LANCE_CONE + width
                || !self.clear_line(torpedo.pos, ship.pos)
            {
                continue;
            }
            // Twice as far, a quarter as strong.
            let strength = (standoff / distance.max(standoff * 0.5)).powi(2).min(1.6);
            self.sear(index, torpedo, way / distance, strength);
        }
        true
    }

    /// One ship under the beam: it cuts everywhere the hull faces it, all at the same time.
    fn sear(&mut self, index: usize, torpedo: &Torpedo, way: DVec3, strength: f64) {
        let ship = &self.ships[index];
        let dir = ship.rot.inverse() * way;
        let radius = ship.spec.radius;
        let side = dir.any_orthonormal_vector();
        let up = dir.cross(side);
        let mut total: Option<Impact> = None;
        for _ in 0..(60.0 * strength) as usize {
            let spot = side * self.rng.range(-0.6, 0.6) + up * self.rng.range(-0.6, 0.6);
            let ray = Penetrator {
                weapon: Weapon::Torpedo,
                origin: spot * radius - dir * radius * 2.0,
                dir,
                penetration: 800.0 * strength,
                damage: 22.0 * strength,
                radius: 0.8,
                spall: 0.4,
                fire: 0.1,
            };
            let hit = strike(
                &mut self.ships[index],
                &ray,
                &mut self.rng,
                &mut self.events,
            );
            let Some(hit) = hit else { continue };
            if let Some(total) = &mut total {
                total.absorb(hit);
            } else {
                total = Some(hit);
            }
        }
        let Some(impact) = total else { return };
        self.ships[index].heat += 0.4 * strength;
        self.ships[index].last_hit = Some((torpedo.owner, Weapon::Torpedo));
        let leader = self.leader(torpedo.owner);
        self.tallies[leader.0].torpedoes_hit += 1;
        self.events.push(Event::Impact {
            ship: ShipId(index),
            by: torpedo.owner,
            impact: Box::new(impact),
        });
    }

    /// The tender beside a ship, if one is helping it.
    pub fn tender_of(&self, ship: ShipId) -> Option<ShipId> {
        let me = self.ship(ship);
        if me.tended <= 0.0 {
            return None;
        }
        self.ships
            .iter()
            .filter(|other| other.team == me.team && other.id != ship)
            .filter(|other| other.spec.class.branch() == Branch::Support && other.is_effective())
            .min_by(|a, b| {
                let gap = |tender: &super::ship::Ship| tender.pos.distance_squared(me.pos);
                gap(a).total_cmp(&gap(b))
            })
            .map(|tender| tender.id)
    }
}

/// Whether a class goes up like a bomb when one of its tanks is cut.
pub(super) fn is_volatile(class: ShipClass) -> bool {
    class == ShipClass::Tanker
}

#[cfg(test)]
mod tests {
    use super::super::arms::Missile;
    use super::super::ordnance::{Course, Seek};
    use super::super::ship::{NEUTRAL, PdcMode};
    use super::*;

    fn wait(battle: &mut Battle, seconds: f64) {
        for _ in 0..(seconds / DT) as usize {
            battle.step();
        }
    }

    fn place(battle: &mut Battle, class: ShipClass, team: u8, pos: DVec3) -> ShipId {
        battle.add_ship(class, "x".into(), team, pos, None)
    }

    #[test]
    fn a_tender_rearms_and_mends_whoever_stays_beside_it() {
        for (gap, helped) in [(900.0, true), (9_000.0, false)] {
            let mut battle = Battle::new(2);
            let ship = place(&mut battle, ShipClass::Adriatic, 0, DVec3::ZERO);
            place(&mut battle, ShipClass::Hudson, 0, DVec3::X * gap);
            let full = battle.ships[ship.0].torpedoes.total();
            battle.ships[ship.0].torpedoes.set_total(1);
            battle.ships[ship.0].slugs.set_total(2);
            wait(&mut battle, 40.0);
            let me = battle.ship(ship);
            assert_eq!(me.torpedoes.total() > 1, helped, "{gap}");
            assert_eq!(me.slugs.total() > 2, helped, "{gap}");
            assert_eq!(battle.tender_of(ship).is_some(), helped, "{gap}");
            wait(&mut battle, 900.0);
            assert!(battle.ship(ship).torpedoes.total() <= full);
        }
    }

    #[test]
    fn enemies_get_nothing_from_a_tender() {
        let mut battle = Battle::new(2);
        let ship = place(&mut battle, ShipClass::Adriatic, 1, DVec3::ZERO);
        place(&mut battle, ShipClass::Hudson, 0, DVec3::X * 900.0);
        battle.lock_weapons(900.0);
        wait(&mut battle, 2.0);
        assert!(battle.tender_of(ship).is_none());
        assert!(battle.ship(ship).tended <= 0.0);
    }

    #[test]
    fn a_tanker_takes_its_neighbours_along() {
        let mut battle = Battle::new(2);
        let tanker = place(&mut battle, ShipClass::Tanker, 1, DVec3::ZERO);
        let near = place(&mut battle, ShipClass::Gibraltar, 1, DVec3::X * 300.0);
        let far = place(&mut battle, ShipClass::Gibraltar, 1, DVec3::X * 6_000.0);
        let broken = |battle: &Battle, id: ShipId| {
            let modules = &battle.ship(id).modules;
            modules.iter().filter(|m| m.integrity < 0.99).count()
        };
        let tank = battle
            .ship(tanker)
            .spec
            .modules_of(super::super::spec::ModuleKind::Tank)
            .next()
            .expect("a tank");
        battle.ships[tanker.0].modules[tank].integrity = 0.0;
        wait(&mut battle, 0.2);
        assert!(battle.ship(tanker).destroyed);
        assert!(broken(&battle, near) > 3, "{}", broken(&battle, near));
        assert_eq!(broken(&battle, far), 0);
    }

    #[test]
    fn a_directed_warhead_strikes_from_beyond_the_cannons() {
        let mut battle = Battle::new(2);
        let target = place(&mut battle, ShipClass::Ishtar, 1, DVec3::ZERO);
        let beside = place(
            &mut battle,
            ShipClass::Akna,
            1,
            DVec3::new(0.0, 5_000.0, 0.0),
        );
        // Lasers could still burn it; the cannons would never get the chance.
        for ship in &mut battle.ships {
            ship.controls.pdc_mode = PdcMode::Hold;
        }
        let model = Missile::Aurora;
        battle.torpedoes.push(Torpedo {
            id: 1,
            model,
            owner: beside,
            team: 0,
            course: Course::Direct,
            seek: Seek::Ship(target),
            pos: DVec3::X * 9_000.0,
            prev_pos: DVec3::X * 9_000.0,
            vel: DVec3::NEG_X * 900.0,
            acc: DVec3::ZERO,
            nose: DVec3::NEG_X,
            age: 5.0,
            delta_v: model.spec().delta_v,
            integrity: model.spec().hardness,
        });
        let mut lance = None;
        for _ in 0..(20.0 / DT) as usize {
            battle.step();
            lance = lance.or(battle.events.iter().find_map(|event| match event {
                Event::Lance { pos, .. } => Some(*pos),
                _ => None,
            }));
        }
        let distance = lance.expect("it goes off").length();
        assert!((2_500.0..4_300.0).contains(&distance), "{distance}");
        let hurt = |id: ShipId| {
            let modules = &battle.ship(id).modules;
            modules.iter().map(|m| 1.0 - m.integrity).sum::<f64>()
        };
        let harm = hurt(target);
        assert!(battle.ship(target).destroyed || harm > 4.0, "{harm}");
        assert!(hurt(beside) <= 0.0, "it is outside the cone");
    }

    #[test]
    fn nobody_aims_at_a_neutral_ship_but_shots_still_hit_it() {
        let sides: [&[ShipClass]; 2] = [&[ShipClass::Adriatic], &[ShipClass::Danu]];
        let mut battle = Battle::skirmish(4, &sides, 9_000.0, 0.7);
        let liner = place(&mut battle, ShipClass::Liner, NEUTRAL, DVec3::Y * 900.0);
        wait(&mut battle, 45.0);
        for ship in &battle.ships {
            assert_ne!(ship.controls.target, Some(liner));
        }
        assert!(!battle.ships[liner.0].is_foe_of(0) && !battle.ships[0].is_foe_of(NEUTRAL));
        let mut battle = Battle::new(1);
        let liner = place(&mut battle, ShipClass::Liner, NEUTRAL, DVec3::ZERO);
        place(&mut battle, ShipClass::Gibraltar, 0, DVec3::X * 2_000.0);
        battle.objective = super::super::mission::Objective::Spare(liner);
        battle.ships[liner.0].last_hit = Some((ShipId(1), Weapon::Slug));
        assert_eq!(battle.verdict(), super::super::Verdict::Won(1));
    }
}
