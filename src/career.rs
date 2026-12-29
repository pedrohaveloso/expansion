//! The career: battles earn research, and research opens the next ship of a line. Rules
//! only; the pages that show it are in `view::tree`.

use crate::lineage::parents;
use crate::sim::math::Rng;
use crate::sim::mission::{Objective, Reinforcement};
use crate::sim::spec::{Branch, Faction, RANKS, ShipClass};
use crate::sim::stores::Loadout;
use crate::sim::{Battle, ShipId, Verdict};
use bevy::math::DVec3;
use serde::{Deserialize, Serialize};

pub const FILE: &str = "career.json";

/// Research asked for the first ship of a line, the second, and so on.
const PRICES: [u32; RANKS] = [80, 200, 420, 750, 1_200, 1_800, 2_600, 3_600, 5_000, 7_000];
/// Most a battle decided by another computer can earn: that computer counts the hits.
const SHARED_REWARD: u32 = 10_000;
/// Ships on each side of a career battle.
const SIDE: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Career {
    /// Research to spend, in `Faction::ALL` order. Nations do not share their secrets.
    research: [u32; 3],
    owned: Vec<ShipClass>,
    pub battles: u32,
    /// Ship used last, picked again when the game opens.
    pub ship: ShipClass,
    /// Nation last picked to fight against in a free battle.
    pub foe: Faction,
    /// Munitions chosen for each class; the others go with the standard ones.
    loadouts: Vec<(ShipClass, Loadout)>,
    /// What the last battle earned, for the report.
    #[serde(skip)]
    pub last: Option<(Faction, u32)>,
}

impl Default for Career {
    fn default() -> Self {
        Self {
            research: [0; 3],
            owned: Faction::ALL.map(first_ship).into(),
            battles: 0,
            ship: first_ship(Faction::Earth),
            foe: Faction::Venus,
            loadouts: Vec::new(),
            last: None,
        }
    }
}

/// The ship every captain of a nation starts with.
pub fn first_ship(faction: Faction) -> ShipClass {
    ShipClass::tree(faction)[Branch::Line as usize][0]
}

/// What stands between the player and a ship.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    Owned,
    /// Can be researched now, for this much.
    Open(u32),
    /// The price, and how much is missing.
    Short(u32, u32),
    /// None of the ships that lead to it is ours yet.
    Behind,
}

impl Career {
    pub fn price(class: ShipClass) -> u32 {
        PRICES[class.rank() - 1]
    }

    pub fn research(&self, faction: Faction) -> u32 {
        self.research[faction as usize]
    }

    pub fn owns(&self, class: ShipClass) -> bool {
        self.owned.contains(&class) || class == first_ship(class.faction())
    }

    pub fn owned_of(&self, faction: Faction) -> usize {
        ShipClass::of(faction)
            .filter(|class| self.owns(*class))
            .count()
    }

    pub fn gate(&self, class: ShipClass) -> Gate {
        if self.owns(class) {
            return Gate::Owned;
        }
        let parents = parents(class);
        if !parents.is_empty() && !parents.iter().any(|parent| self.owns(*parent)) {
            return Gate::Behind;
        }
        let price = Self::price(class);
        match price.checked_sub(self.research(class.faction())) {
            None | Some(0) => Gate::Open(price),
            Some(missing) => Gate::Short(price, missing),
        }
    }

    /// What a class takes into battle.
    pub fn loadout(&self, class: ShipClass) -> Loadout {
        self.loadouts
            .iter()
            .find(|(other, _)| *other == class)
            .map_or_else(
                || Loadout::standard(class),
                |(_, loadout)| loadout.clone().or_standard(class),
            )
    }

    /// Remembers the choice for a class, or forgets it when it is the standard one.
    pub fn set_loadout(&mut self, class: ShipClass, loadout: Loadout) {
        self.loadouts.retain(|(other, _)| *other != class);
        if loadout != Loadout::standard(class) && loadout.fits(class) {
            self.loadouts.push((class, loadout));
        }
    }

    /// Spends the research. `false` when the ship is not within reach.
    pub fn develop(&mut self, class: ShipClass) -> bool {
        let Gate::Open(price) = self.gate(class) else {
            return false;
        };
        self.research[class.faction() as usize] -= price;
        self.owned.push(class);
        true
    }

    pub fn earn(&mut self, faction: Faction, amount: u32) {
        self.battles += 1;
        self.last = Some((faction, amount));
        let purse = &mut self.research[faction as usize];
        *purse = purse.saturating_add(amount);
    }
}

/// Research earned by one ship in a battle: being there, hitting, defending and winning.
pub fn reward(battle: &Battle, ship: ShipId, verdict: Verdict) -> u32 {
    let tally = &battle.tallies[ship.0];
    let me = battle.ship(ship);
    let kills: usize = tally
        .kills
        .iter()
        .map(|id| {
            let class = battle.ship(*id).spec.class;
            if class.is_craft() {
                15
            } else {
                class.rank() * 10 + 40
            }
        })
        .sum();
    let service = 12.0 + 10.0 * (battle.time / 60.0).min(6.0);
    let deeds = kills as f64
        + f64::from(tally.slugs_hit) * 6.0
        + f64::from(tally.torpedoes_hit) * 10.0
        + f64::from(tally.torpedoes_stopped) * 5.0
        + f64::from(battle.director.wave) * 15.0;
    // Newer ships cost more to replace, and more is expected of them.
    let grade = 0.8 + 0.2 * me.spec.class.rank() as f64;
    let outcome = if verdict == Verdict::Won(me.team) {
        1.5
    } else {
        1.0
    };
    let earned = ((service + deeds) * grade * outcome).round() as u32;
    if battle.is_replica() {
        earned.min(SHARED_REWARD)
    } else {
        earned
    }
}

/// Even teams around the player's rank: people first, then automatic captains.
pub fn lineup(player: ShipClass, guests: &[ShipClass], seed: u64) -> [Vec<ShipClass>; 2] {
    let mut rng = Rng::new(seed ^ 0x9E37_79B9);
    let rank = player.rank();
    let size = SIDE.max(guests.len() + 2);
    // A round of every line before any repeats, so no team is all of one kind.
    let team = |nation: Faction, count: usize, rng: &mut Rng| -> Vec<ShipClass> {
        let mut lines = Branch::LINES;
        for index in (1..lines.len()).rev() {
            lines.swap(index, rng.index(index + 1));
        }
        (0..count)
            .map(|slot| {
                // One ship a little newer, one a little older, the rest alike.
                let shift = [0, 1, -1, 0][slot % 4];
                let rank = (rank as i32 + shift).clamp(1, RANKS as i32) as usize;
                ShipClass::tree(nation)[lines[slot % lines.len()] as usize][rank - 1]
            })
            .collect()
    };
    let home = player.faction();
    let rival = Faction::ALL[(home as usize + 1 + rng.index(2)) % 3];
    let mut ours = vec![player];
    ours.extend(guests);
    let missing = size - ours.len();
    ours.extend(team(home, missing, &mut rng));
    let mut theirs = team(rival, size, &mut rng);
    // Now and then both sides bring what goes with a fleet, always the same kind.
    let fits = |kind: &usize| ShipClass::aides(home)[*kind].rank().abs_diff(rank) <= 1;
    let kinds: Vec<usize> = (0..2).filter(fits).collect();
    if missing > 0 && !kinds.is_empty() && rng.chance(0.35) {
        let kind = kinds[rng.index(kinds.len())];
        for (side, nation) in [(&mut ours, home), (&mut theirs, rival)] {
            if let Some(last) = side.last_mut() {
                *last = ShipClass::aides(nation)[kind];
            }
        }
    }
    [ours, theirs]
}

/// Gives an even battle something to fight for besides the other team. The same seed always
/// gives the same one, and half of the battles stay as they are.
pub fn assign(battle: &mut Battle, player: ShipClass, seed: u64) {
    let mut rng = Rng::new(seed ^ 0x51ED_270B);
    let rival = (battle.ships.iter())
        .find(|ship| ship.team == 1)
        .map_or(player.faction(), |ship| ship.spec.faction);
    let skill = skill(player);
    match rng.index(6) {
        // Two freighters cross behind our line.
        3 => {
            let mut wards = Vec::new();
            for slot in 0..2 {
                let pos = DVec3::new(-2_400.0 - 700.0 * f64::from(slot), -500.0, 8_600.0);
                wards.push(battle.ship_out(ShipClass::Hauler, 0, pos, DVec3::X));
            }
            battle.objective = Objective::Protect {
                wards,
                until: 170.0,
            };
        }
        // One of theirs runs for it while the others hold us.
        4 => {
            let way = DVec3::new(0.35, 0.05, -1.0).normalize();
            let pos = DVec3::new(-600.0, 200.0, -4_200.0);
            let prey = battle.ship_out(ShipClass::Hauler, 1, pos, way);
            battle.objective = Objective::Destroy(prey);
        }
        // More of them come, and so does the end of the watch.
        5 => {
            battle.objective = Objective::Survive { until: 210.0 };
            battle.director.skill = skill;
            let rank = player.rank().saturating_sub(1).max(1);
            let line = ShipClass::tree(rival)[rng.index(5)][rank - 1];
            for at in [70.0, 130.0] {
                battle.director.reinforcements.push(Reinforcement {
                    at,
                    team: 1,
                    classes: vec![line],
                });
            }
        }
        _ => {}
    }
}

/// How good the automatic captains are at this rank.
pub fn skill(player: ShipClass) -> f64 {
    (0.12 + 0.09 * player.rank() as f64).min(0.95)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::published;

    #[test]
    fn a_line_opens_one_ship_at_a_time() {
        let mut career = Career::default();
        let line = ShipClass::tree(Faction::Venus)[Branch::Line as usize];
        assert_eq!(career.gate(line[0]), Gate::Owned);
        assert_eq!(career.gate(line[2]), Gate::Behind);
        assert_eq!(career.gate(line[1]), Gate::Short(200, 200));
        assert!(!career.develop(line[1]));
        career.earn(Faction::Earth, 5_000);
        assert!(!career.develop(line[1]), "paid with another nation's work");
        career.earn(Faction::Venus, 230);
        assert_eq!(career.gate(line[1]), Gate::Open(200));
        assert!(career.develop(line[1]));
        assert_eq!(career.research(Faction::Venus), 30);
        assert_eq!(career.gate(line[2]), Gate::Short(420, 390));
        assert!(!career.develop(line[1]), "bought twice");
    }

    #[test]
    fn half_of_the_battles_ask_for_something_else() {
        let mut plain = 0;
        for seed in 0..60 {
            let build = || {
                let sides = lineup(ShipClass::Adriatic, &[], seed);
                let sides: Vec<&[ShipClass]> = sides.iter().map(Vec::as_slice).collect();
                let mut battle = Battle::skirmish(seed, &sides, 15_000.0, 0.5);
                assign(&mut battle, ShipClass::Adriatic, seed);
                battle
            };
            let battle = build();
            assert_eq!(battle.objective, build().objective, "seed {seed}");
            assert_eq!(battle.verdict(), Verdict::Ongoing);
            assert_eq!(battle.ships[0].spec.class, ShipClass::Adriatic);
            plain += usize::from(battle.objective == Objective::Annihilate);
        }
        assert!((18..=42).contains(&plain), "{plain} of 60");
    }

    #[test]
    fn every_ship_can_be_reached() {
        let mut career = Career::default();
        for faction in Faction::ALL {
            career.earn(faction, 1_000_000);
            // Down the board, row by row.
            let mut places: Vec<_> = crate::lineage::board(faction).iter().collect();
            places.sort_by_key(|place| place.row);
            for class in places.into_iter().map(|place| place.class) {
                assert!(career.owns(class) || career.develop(class), "{class:?}");
            }
            assert_eq!(career.owned_of(faction), ShipClass::of(faction).count());
        }
    }

    #[test]
    fn either_of_two_parents_opens_a_ship() {
        use ShipClass as C;
        let mut career = Career::default();
        career.earn(Faction::Earth, 10_000);
        // The corvette alone opens three kinds of ship.
        for class in [C::Baltic, C::Palk, C::Bass] {
            assert!(matches!(career.gate(class), Gate::Open(_)), "{class:?}");
        }
        let ways = [
            [C::Kiel, C::Dardanelles, C::Suez],
            [C::Bass, C::Torres, C::Bosporus],
        ];
        for way in ways {
            let mut career = career.clone();
            assert_eq!(career.gate(C::Panama), Gate::Behind);
            assert!(way.into_iter().all(|class| career.develop(class)));
            assert!(matches!(career.gate(C::Panama), Gate::Open(_)), "{way:?}");
        }
    }

    #[test]
    fn munitions_are_remembered_for_each_class() {
        let class = ShipClass::Adriatic;
        let mut career = Career::default();
        let standard = career.loadout(class);
        let mut mine = standard.clone();
        mine.change_missile(class, 0, -3);
        career.set_loadout(class, mine.clone());
        assert_eq!(career.loadout(class), mine);
        assert_eq!(
            career.loadout(ShipClass::Akna),
            Loadout::standard(ShipClass::Akna)
        );
        // What the class cannot carry is not kept, and the standard one takes no room.
        career.set_loadout(class, Loadout::standard(ShipClass::Akna));
        assert_eq!(career.loadout(class), standard);
        career.set_loadout(class, standard);
        assert_eq!(career.loadouts.len(), 0);
    }

    #[test]
    fn saves_without_the_newest_fields_still_load() {
        let career: Career = serde_json::from_str("{}").expect("read");
        assert_eq!(career, Career::default());
        let mut career = Career::default();
        career.earn(Faction::Saturn, 77);
        let text = serde_json::to_string(&career).expect("written");
        let back: Career = serde_json::from_str(&text).expect("read");
        assert_eq!(back.research(Faction::Saturn), 77);
    }

    #[test]
    fn teams_are_even_and_follow_the_player() {
        for class in ShipClass::ALL {
            for guests in [
                &[][..],
                &[ShipClass::Sif, ShipClass::Titan, ShipClass::Kali],
            ] {
                for seed in 0..6 {
                    let [ours, theirs] = lineup(class, guests, seed);
                    assert_eq!(ours[0], class);
                    assert_eq!(ours.len(), theirs.len());
                    let far = theirs
                        .iter()
                        .any(|foe| foe.rank().abs_diff(class.rank()) > 1);
                    assert!(!far, "{class:?} against {theirs:?}");
                    assert_ne!(theirs[0].faction(), class.faction());
                }
            }
        }
    }

    #[test]
    fn winning_and_fighting_pay_more_than_watching() {
        let sides: [&[ShipClass]; 2] = [&[ShipClass::Gibraltar], &[ShipClass::Artemis]];
        let mut battle = Battle::skirmish(1, &sides, 9_000.0, 0.5);
        battle.time = 180.0;
        let watched = reward(&battle, ShipId(0), Verdict::Won(1));
        battle.tallies[0].slugs_hit = 4;
        battle.tallies[0].kills.push(ShipId(1));
        let fought = reward(&battle, ShipId(0), Verdict::Won(1));
        let won = reward(&battle, ShipId(0), Verdict::Won(0));
        assert!(watched > 0 && fought > watched * 2 && won > fought);
    }

    #[test]
    fn another_computer_cannot_hand_out_a_fortune() {
        let sides: [&[ShipClass]; 2] = [&[ShipClass::Gibraltar], &[ShipClass::Artemis]];
        let mut battle = Battle::skirmish(1, &sides, 9_000.0, 0.5);
        battle.tallies[0].slugs_hit = 4;
        let alone = reward(&battle, ShipId(0), Verdict::Won(0));
        battle.follow(ShipId(0));
        assert_eq!(reward(&battle, ShipId(0), Verdict::Won(0)), alone);
        battle.tallies[0].slugs_hit = u32::MAX;
        battle.director.wave = u32::MAX;
        assert_eq!(reward(&battle, ShipId(0), Verdict::Won(0)), SHARED_REWARD);
    }

    /// Owns every ship, so none of them can change its saved name.
    fn veteran() -> Career {
        Career {
            research: [900, 50, 7],
            owned: ShipClass::ALL.into(),
            battles: 41,
            foe: Faction::Earth,
            ship: ShipClass::Titan,
            loadouts: vec![(ShipClass::Adriatic, {
                let mut loadout = Loadout::standard(ShipClass::Adriatic);
                loadout.change_missile(ShipClass::Adriatic, 0, -4);
                loadout
            })],
            last: None,
        }
    }

    #[test]
    fn published_saves_still_load() {
        for (version, text) in published::saves(FILE) {
            published::read::<Career>(&version, &text, &[]);
        }
    }

    /// One of the files `scripts/publish.sh` keeps in `tests/saves`.
    #[test]
    #[ignore = "writes a save file"]
    fn sample_save() {
        published::write(FILE, &veteran());
    }
}
