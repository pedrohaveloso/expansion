//! What each battle is about: objectives, reinforcements and the record of who did what.

use super::ai::{Command, Order, Pilot, Word};
use super::damage::Weapon;
use super::ship::NEUTRAL;
use super::spec::{ShipClass, spec};
use super::{Battle, DT, ShipId, Verdict};
use bevy::math::DVec3;
use serde::{Deserialize, Serialize};

/// Goal of team 0. Every other team simply wants team 0 gone.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Objective {
    /// Last side standing.
    #[default]
    Annihilate,
    /// Take one ship out of action before it gets away.
    Destroy(ShipId),
    /// Keep at least one of these alive until the clock runs out.
    Protect { wards: Vec<ShipId>, until: f64 },
    /// The flagship has to leave the area.
    Escape,
    /// Still be fighting when the clock runs out.
    Survive { until: f64 },
    /// Waves without end; only the score matters.
    Endless,
    /// Beat everybody without a single shot of ours on a ship that has nothing to do with it.
    Spare(ShipId),
    /// Training: nothing to win, but the ship can still be lost.
    Practice,
}

/// How a ship left the fight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fate {
    ReactorExploded,
    MagazineExploded,
    Collision,
    /// What it was carrying went off.
    CargoExploded,
    CrewLost,
    /// Adrift: no drive, guns or torpedoes left.
    Disabled,
    Withdrew,
}

/// Deeds of one ship, for the report.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tally {
    pub slugs_fired: u32,
    pub slugs_hit: u32,
    pub torpedoes_fired: u32,
    pub torpedoes_hit: u32,
    /// Hostile torpedoes shot down.
    pub torpedoes_stopped: u32,
    pub kills: Vec<ShipId>,
    /// How it ended, by whose hand and with what.
    pub fate: Option<(Fate, Option<(ShipId, Weapon)>)>,
}

impl Tally {
    /// Whether it only mentions the `ships` present, each of them lost at most once.
    pub fn fits(&self, ships: usize) -> bool {
        let killer = self.fate.and_then(|(_, by)| by);
        self.kills.len() <= ships
            && self.kills.iter().all(|kill| kill.0 < ships)
            && killer.is_none_or(|(killer, _)| killer.0 < ships)
    }
}

/// Ships that arrive while the battle is on.
#[derive(Debug, Clone, PartialEq)]
pub struct Reinforcement {
    pub at: f64,
    pub team: u8,
    pub classes: Vec<ShipClass>,
}

/// Seconds of calm between endless waves.
pub const WAVE_PAUSE: f64 = 14.0;

#[derive(Debug, Clone, Default)]
pub struct Director {
    pub reinforcements: Vec<Reinforcement>,
    pub skill: f64,
    /// Endless mode: waves sent so far.
    pub wave: u32,
    /// People playing besides the first; the waves grow with them.
    pub guests: u32,
    calm: f64,
}

/// Farthest from the middle of the field that a ship may be sent, metres.
pub(super) const FARTHEST: f64 = 1e6;

impl Battle {
    /// Outcome so far, from the point of view of the objective.
    pub fn verdict(&self) -> Verdict {
        let wards: &[ShipId] = match &self.objective {
            Objective::Protect { wards, .. } => wards,
            Objective::Annihilate
            | Objective::Destroy(_)
            | Objective::Escape
            | Objective::Survive { .. }
            | Objective::Spare(_)
            | Objective::Practice
            | Objective::Endless => &[],
        };
        let holds = |team: u8| {
            self.ships
                .iter()
                .any(|s| s.team == team && s.holds_field() && !wards.contains(&s.id))
        };
        let opposed = self.ships.iter().any(|s| s.is_foe_of(0) && s.holds_field())
            || self.director.reinforcements.iter().any(|r| r.team != 0);
        match &self.objective {
            Objective::Annihilate => self.last_side_standing(),
            Objective::Spare(bystander) => {
                let ours = |by: ShipId| self.ship(by).team == 0;
                if self
                    .ship(*bystander)
                    .last_hit
                    .is_some_and(|(by, _)| ours(by))
                {
                    Verdict::Won(1)
                } else {
                    self.last_side_standing()
                }
            }
            Objective::Destroy(target) => {
                let prey = self.ship(*target);
                if prey.withdrawn {
                    Verdict::Won(prey.team)
                } else if !prey.is_effective() {
                    Verdict::Won(0)
                } else if holds(0) {
                    Verdict::Ongoing
                } else {
                    Verdict::Won(prey.team)
                }
            }
            Objective::Protect { wards, until } => {
                let safe = wards.iter().any(|ward| {
                    let ship = self.ship(*ward);
                    ship.withdrawn || ship.is_effective()
                });
                if !safe {
                    Verdict::Won(1)
                } else if self.time >= *until || !opposed {
                    Verdict::Won(0)
                } else {
                    Verdict::Ongoing
                }
            }
            Objective::Escape => {
                let flagship = &self.ships[0];
                if flagship.withdrawn || !opposed && flagship.is_effective() {
                    Verdict::Won(0)
                } else if flagship.is_effective() {
                    Verdict::Ongoing
                } else {
                    Verdict::Won(1)
                }
            }
            Objective::Survive { until } => {
                if !holds(0) {
                    Verdict::Won(1)
                } else if self.time >= *until || !opposed {
                    Verdict::Won(0)
                } else {
                    Verdict::Ongoing
                }
            }
            Objective::Endless | Objective::Practice => {
                if holds(0) {
                    Verdict::Ongoing
                } else {
                    Verdict::Won(1)
                }
            }
        }
    }

    fn last_side_standing(&self) -> Verdict {
        let mut standing = None;
        let coming = self.director.reinforcements.iter().map(|r| r.team);
        let present = self
            .ships
            .iter()
            .filter(|s| s.holds_field() && s.team != NEUTRAL)
            .map(|s| s.team);
        for team in present.chain(coming) {
            match standing {
                None => standing = Some(team),
                Some(other) if other == team => {}
                Some(_) => return Verdict::Ongoing,
            }
        }
        standing.map_or(Verdict::Draw, Verdict::Won)
    }

    /// Brings ships in from beyond the fight, on the far side from team 0.
    pub fn reinforce(&mut self, team: u8, classes: &[ShipClass], skill: f64) {
        let center = self.ships.first().map_or(DVec3::ZERO, |ship| ship.pos);
        let drift = self.ships.first().map_or(DVec3::ZERO, |ship| ship.vel);
        let away = if team == 0 {
            let foe = self.ships.iter().find(|s| s.team != 0 && s.is_effective());
            foe.map_or(DVec3::Z, |foe| (center - foe.pos).normalize_or(DVec3::Z))
        } else {
            (self.rng.direction() * DVec3::new(1.0, 0.3, 1.0)).normalize_or(DVec3::NEG_Z)
        };
        let beam = away.cross(DVec3::Y).normalize_or(DVec3::X);
        for (index, &class) in classes.iter().enumerate() {
            let slot = index as f64 - (classes.len() - 1) as f64 / 2.0;
            let mut pos = center + away * 15_000.0 + beam * slot * 800.0;
            // Nobody jumps into a rock.
            while self
                .rocks
                .iter()
                .any(|rock| rock.center.distance(pos) < rock.radius + 600.0)
            {
                pos += away * 1500.0;
            }
            let names = spec(class).names();
            let name = names[self.rng.index(names.len())].to_string();
            let pilot = Pilot::new(skill, self.rng.next_u64());
            let id = self.add_ship(class, name, team, pos, Some(pilot));
            let ship = &mut self.ships[id.0];
            ship.face(-away);
            ship.vel = drift - away * 260.0;
            ship.safety = 6.0;
        }
        self.man_hangars();
    }

    pub(super) fn step_director(&mut self) {
        let skill = self.director.skill;
        let time = self.time;
        let mut due = Vec::new();
        self.director.reinforcements.retain(|group| {
            let arrives = group.at <= time;
            if arrives {
                due.push(group.clone());
            }
            !arrives
        });
        for group in due {
            self.reinforce(group.team, &group.classes, skill);
            self.events
                .push(super::Event::Reinforcements { team: group.team });
        }
        if self.objective != Objective::Endless {
            return;
        }
        if self.ships.iter().any(|s| s.is_foe_of(0) && s.holds_field()) {
            self.director.calm = 0.0;
            return;
        }
        self.director.calm += DT;
        if self.director.calm < WAVE_PAUSE {
            return;
        }
        self.director.calm = 0.0;
        self.director.wave += 1;
        let wave = self.director.wave;
        if wave > 1 {
            for ship in self.ships.iter_mut().filter(|s| s.team == 0) {
                ship.resupply(0.5);
            }
        }
        let classes = self.endless_wave(wave);
        // Crews get sharper as the night goes on.
        let skill = (skill + f64::from(wave) * 0.05).min(0.95);
        self.reinforce(1, &classes, skill);
        self.events.push(super::Event::Wave { number: wave });
    }

    /// Spends a growing budget on ships of a single faction.
    fn endless_wave(&mut self, wave: u32) -> Vec<ShipClass> {
        const COST: [u32; 3] = [2, 5, 9];
        let faction = super::spec::Faction::ALL[self.rng.index(3)];
        // Newer hulls show up as the night goes on.
        let newest = 2 + wave as usize;
        let options: Vec<ShipClass> = ShipClass::of(faction)
            .filter(|class| class.rank() <= newest)
            .collect();
        let mut budget = (1 + wave + wave / 3) * (1 + self.director.guests);
        let mut fleet = Vec::new();
        while budget >= COST[0] && fleet.len() < 7 {
            let affordable: Vec<_> = options
                .iter()
                .copied()
                .filter(|class| COST[usize::from(class.tier())] <= budget)
                .collect();
            let class = affordable[self.rng.index(affordable.len())];
            budget -= COST[usize::from(class.tier())];
            fleet.push(class);
        }
        if fleet.is_empty() {
            fleet.push(options[0]);
        }
        fleet
    }

    /// A civilian on its way across the battle.
    pub fn ship_out(&mut self, class: ShipClass, team: u8, pos: DVec3, way: DVec3) -> ShipId {
        let names = spec(class).names();
        let start = self.rng.index(names.len());
        let free = (0..names.len())
            .map(|shift| names[(start + shift) % names.len()])
            .find(|name| self.ships.iter().all(|ship| ship.name != *name));
        let name = free.unwrap_or(names[start]).to_string();
        let mut pilot = Pilot::new(0.5, self.rng.next_u64());
        pilot.order = Order::Transit(way);
        let id = self.add_ship(class, name, team, pos, Some(pilot));
        let ship = &mut self.ships[id.0];
        ship.face(way);
        ship.vel = way * 130.0;
        id
    }

    pub fn order_ship(&mut self, ship: ShipId, order: Order) {
        if let Some(pilot) = &mut self.pilots[ship.0] {
            pilot.order = order;
        }
    }

    /// Whether an instruction only names ships that exist and makes sense for a leader.
    pub fn allows(&self, leader: ShipId, command: Command) -> bool {
        let ships = self.ships.len();
        let team = self.ship(leader).team;
        let to = command.to.is_none_or(|to| {
            let ship = self.ships.get(to.0);
            to != leader && ship.is_some_and(|ship| ship.team == team)
        });
        to && match command.word {
            Word::Go(Order::Focus(ship) | Order::Cover(ship)) => ship.0 < ships,
            Word::Go(Order::Free | Order::Withdraw) | Word::Keep(_) | Word::Form(_) => true,
            Word::Go(Order::Hold(place)) => place.is_finite() && place.length() < FARTHEST,
            // Only cargo ships travel, and only the scenario sends them.
            Word::Go(Order::Transit(_)) => false,
        }
    }

    /// Passes an order to the automatic captains on the leader's side, or to one of them.
    pub fn order_wing(&mut self, leader: ShipId, command: Command) {
        let team = self.ship(leader).team;
        for (ship, pilot) in self.ships.iter().zip(&mut self.pilots) {
            if ship.team == team
                && ship.id != leader
                && command.to.is_none_or(|to| to == ship.id)
                && let Some(pilot) = pilot
                && !pilot.is_civilian()
            {
                match command.word {
                    Word::Go(order) => pilot.order = order,
                    Word::Keep(stance) => pilot.stance = stance,
                    Word::Form(shape) => pilot.formation = (shape, leader),
                }
            }
        }
    }

    /// Books ships that left the fight during this step, crediting the last to hit them.
    pub(super) fn settle_accounts(&mut self) {
        for index in 0..self.ships.len() {
            let ship = &self.ships[index];
            if ship.is_effective() || ship.is_docked() || self.tallies[index].fate.is_some() {
                continue;
            }
            let fate = ship.fate();
            let by = ship.last_hit.filter(|_| fate != Fate::Withdrew);
            self.tallies[index].fate = Some((fate, by));
            if fate == Fate::CargoExploded {
                self.fireball(index);
            }
            if let Some((killer, _)) = by
                && self.ships[index].is_foe_of(self.ships[killer.0].team)
            {
                let leader = self.leader(killer);
                self.tallies[leader.0].kills.push(ShipId(index));
            }
            self.events.push(super::Event::Defeated {
                ship: ShipId(index),
                fate,
                by,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::ai::{Formation, Stance};
    use super::*;

    fn battle(sides: [&[ShipClass]; 2]) -> Battle {
        Battle::skirmish(3, &sides, 20_000.0, 0.6)
    }

    fn disable(battle: &mut Battle, index: usize) {
        for member in &mut battle.ships[index].crew {
            member.health = super::super::ship::Health::Dead;
        }
    }

    fn squadron() -> Battle {
        let sides: [&[ShipClass]; 2] = [
            &[
                ShipClass::Adriatic,
                ShipClass::Dover,
                ShipClass::Aegean,
                ShipClass::Corinth,
            ],
            &[ShipClass::Danu],
        ];
        Battle::skirmish(6, &sides, 30_000.0, 0.7)
    }

    #[test]
    fn an_order_reaches_everybody_or_just_one() {
        let mut battle = squadron();
        let lead = ShipId(0);
        let near = Word::Keep(Stance::Near);
        battle.order_wing(
            lead,
            Command {
                to: Some(ShipId(2)),
                word: near,
            },
        );
        let stances = |battle: &Battle| -> Vec<Stance> {
            let pilots = battle.pilots.iter().flatten();
            pilots.map(|pilot| pilot.stance).collect()
        };
        let usual = Stance::Usual;
        assert_eq!(stances(&battle), [usual, usual, Stance::Near, usual, usual]);
        battle.order_wing(
            lead,
            Command {
                to: None,
                word: near,
            },
        );
        let near = Stance::Near;
        assert_eq!(stances(&battle), [usual, near, near, near, usual]);
    }

    #[test]
    fn orders_that_make_no_sense_are_refused() {
        let battle = squadron();
        let lead = ShipId(0);
        let free = Word::Go(Order::Free);
        for (to, word, fine) in [
            (None, free, true),
            (Some(ShipId(3)), free, true),
            (Some(lead), free, false),
            (Some(ShipId(4)), free, false),
            (Some(ShipId(99)), free, false),
            (None, Word::Go(Order::Focus(ShipId(4))), true),
            (None, Word::Go(Order::Focus(ShipId(99))), false),
            (None, Word::Go(Order::Cover(ShipId(99))), false),
            (None, Word::Go(Order::Transit(DVec3::X)), false),
            (None, Word::Go(Order::Hold(DVec3::X * 9_000.0)), true),
            (None, Word::Go(Order::Hold(DVec3::X * f64::NAN)), false),
            (None, Word::Go(Order::Hold(DVec3::X * 1e12)), false),
            (None, Word::Form(Formation::Wall), true),
        ] {
            let command = Command { to, word };
            assert_eq!(battle.allows(lead, command), fine, "{command:?}");
        }
    }

    #[test]
    fn a_ship_sent_to_a_point_goes_there_and_stays() {
        let mut battle = squadron();
        battle.rocks.clear();
        battle.lock_weapons(900.0);
        for ship in [ShipId(0), ShipId(4)] {
            battle.set_pilot(ship, None);
            battle.ships[ship.0].vel = DVec3::ZERO;
        }
        let place = battle.ships[1].pos + DVec3::new(0.0, 6_000.0, 0.0);
        let command = Command {
            to: Some(ShipId(1)),
            word: Word::Go(Order::Hold(place)),
        };
        assert!(battle.allows(ShipId(0), command));
        battle.order_wing(ShipId(0), command);
        for _ in 0..(75.0 / DT) as usize {
            battle.step();
        }
        for _ in 0..4 {
            for _ in 0..(5.0 / DT) as usize {
                battle.step();
            }
            let gap = battle.ships[1].pos.distance(place);
            assert!(gap < 3_500.0, "{gap:.0} m away");
        }
        // The others were not told anything.
        assert!(battle.ships[2].pos.distance(place) > 3_500.0);
    }

    #[test]
    fn a_formation_takes_its_shape_and_keeps_it() {
        for shape in [Formation::Column, Formation::Wall, Formation::Screen] {
            let mut battle = squadron();
            battle.rocks.clear();
            // The leader drifts straight ahead, and nobody shoots.
            battle.set_pilot(ShipId(0), None);
            battle.lock_weapons(900.0);
            battle.ships[0].vel = DVec3::ZERO;
            battle.ships[4].vel = DVec3::ZERO;
            battle.set_pilot(ShipId(4), None);
            let word = Word::Form(shape);
            battle.order_wing(ShipId(0), Command { to: None, word });
            for _ in 0..(50.0 / DT) as usize {
                battle.step();
            }
            let ahead = (battle.ships[4].pos - battle.ships[0].pos).normalize();
            for ship in &battle.ships[1..4] {
                let offset = ship.pos - battle.ships[0].pos;
                let along = offset.dot(ahead);
                let aside = (offset - ahead * along).length();
                let kept = match shape {
                    Formation::Column => along < -300.0 && aside < 500.0,
                    Formation::Wall => along.abs() < 500.0 && aside > 400.0,
                    _ => along > 900.0,
                };
                assert!(kept, "{shape:?}: {along:.0} m along, {aside:.0} m aside");
            }
        }
    }

    #[test]
    fn destroying_the_target_wins_even_with_escorts_left() {
        let mut battle = battle([
            &[ShipClass::Gibraltar],
            &[ShipClass::Hauler, ShipClass::Daphnis],
        ]);
        battle.objective = Objective::Destroy(ShipId(1));
        assert_eq!(battle.verdict(), Verdict::Ongoing);
        disable(&mut battle, 1);
        assert_eq!(battle.verdict(), Verdict::Won(0));
        battle.ships[1].withdrawn = true;
        assert_eq!(battle.verdict(), Verdict::Won(1));
    }

    #[test]
    fn escort_is_lost_with_the_last_ward_and_won_on_time() {
        let mut battle = battle([
            &[ShipClass::Gibraltar, ShipClass::Hauler, ShipClass::Hauler],
            &[ShipClass::Akna],
        ]);
        battle.objective = Objective::Protect {
            wards: vec![ShipId(1), ShipId(2)],
            until: 100.0,
        };
        disable(&mut battle, 1);
        assert_eq!(battle.verdict(), Verdict::Ongoing);
        battle.time = 101.0;
        assert_eq!(battle.verdict(), Verdict::Won(0));
        disable(&mut battle, 2);
        assert_eq!(battle.verdict(), Verdict::Won(1));
    }

    #[test]
    fn reinforcements_keep_the_battle_open_until_they_come() {
        let mut battle = battle([&[ShipClass::Gibraltar], &[ShipClass::Akna]]);
        battle.director.reinforcements.push(Reinforcement {
            at: 0.05,
            team: 1,
            classes: vec![ShipClass::Akna],
        });
        disable(&mut battle, 1);
        assert_eq!(battle.verdict(), Verdict::Ongoing);
        for _ in 0..10 {
            battle.step();
        }
        assert_eq!(battle.ships.len(), 3);
        assert_eq!(battle.verdict(), Verdict::Ongoing);
    }

    #[test]
    fn endless_waves_grow() {
        let mut battle = Battle::new(8);
        let budget = |fleet: &[ShipClass]| {
            fleet
                .iter()
                .map(|c| u32::from(c.tier()) * 3 + 2)
                .sum::<u32>()
        };
        let early: u32 = (0..20).map(|_| budget(&battle.endless_wave(1))).sum();
        let late: u32 = (0..20).map(|_| budget(&battle.endless_wave(9))).sum();
        assert!(late > early * 3, "{early} then {late}");
    }

    #[test]
    fn the_last_ship_to_hit_gets_the_credit() {
        let mut battle = battle([&[ShipClass::Gibraltar], &[ShipClass::Akna]]);
        battle.ships[1].last_hit = Some((ShipId(0), Weapon::Slug));
        disable(&mut battle, 1);
        battle.step();
        assert_eq!(battle.tallies[0].kills, vec![ShipId(1)]);
        let fate = battle.tallies[1].fate;
        assert_eq!(
            fate,
            Some((Fate::CrewLost, Some((ShipId(0), Weapon::Slug))))
        );
    }
}
