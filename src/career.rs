//! The career: battles earn research, and research opens the next ship of a line. Rules
//! only; the pages that show it are in `view::tree`.

use crate::sim::math::Rng;
use crate::sim::spec::{Branch, Faction, RANKS, ShipClass};
use crate::sim::{Battle, ShipId, Verdict};
use serde::{Deserialize, Serialize};

pub const FILE: &str = "career.json";

/// Research asked for the first ship of a line, the second, and so on.
const PRICES: [u32; RANKS] = [80, 200, 420, 750, 1_200, 1_800, 2_600, 3_600];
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
            last: None,
        }
    }
}

/// Columns of the tree, from left to right. The trunk everybody starts on is in the middle,
/// so its offshoots reach both sides.
pub const COLUMNS: [Branch; 5] = [
    Branch::Escort,
    Branch::Missiles,
    Branch::Line,
    Branch::Gunnery,
    Branch::Assault,
];

use ShipClass as C;

/// Offshoots: ships that also lead to another kind, one rank up and one column aside.
const OFFSHOOTS: [(ShipClass, ShipClass); 34] = [
    // Coalition: the corvette is the mother of everything, and the cruiser does it again.
    (C::Gibraltar, C::Corinth),
    (C::Gibraltar, C::Torres),
    (C::Palk, C::Dover),
    (C::Aegean, C::Bahama),
    (C::Bosporus, C::Panama),
    (C::Cook, C::Andaman),
    (C::Ionian, C::Marmara),
    (C::Adriatic, C::Coral),
    (C::Adriatic, C::Caspian),
    (C::Marmara, C::Weddell),
    (C::Malacca, C::Sargasso),
    (C::Arctic, C::Austral),
    // Directorate: scouts lead to stealth, and everything else ends in a long barrel.
    (C::Artemis, C::Nokomis),
    (C::Sif, C::Innini),
    (C::Akna, C::Hecate),
    (C::Eistla, C::Freyja),
    (C::Leda, C::Sedna),
    (C::Themis, C::Ozza),
    (C::Danu, C::Fortuna),
    (C::Danu, C::Latona),
    (C::Latona, C::Nike),
    (C::Ishtar, C::Lada),
    (C::Ishtar, C::Aphrodite),
    // Free Front: any hull can become any other with enough welding.
    (C::Pandora, C::Prometheus),
    (C::Pandora, C::Anthe),
    (C::Daphnis, C::Atlas),
    (C::Siarnaq, C::Hyperion),
    (C::Mimas, C::Narvi),
    (C::Erriapus, C::Kiviuq),
    (C::Tarvos, C::Calypso),
    (C::Dione, C::Iapetus),
    (C::Enceladus, C::Thrymr),
    (C::Titan, C::Fenrir),
    (C::Titan, C::Fornjot),
];

/// Places where a line does not continue straight down: only the offshoot leads there.
const BREAKS: [(ShipClass, ShipClass); 7] = [
    (C::Magellan, C::Bahama),
    (C::Andaman, C::Coral),
    (C::Lavinia, C::Sedna),
    (C::Sekhmet, C::Aphrodite),
    (C::Pallene, C::Narvi),
    (C::Polydeuces, C::Calypso),
    (C::Ymir, C::Fenrir),
];

/// Ships that open the way to this one. Having any of them is enough.
pub fn parents(class: ShipClass) -> Vec<ShipClass> {
    let line = ShipClass::tree(class.faction())[class.branch() as usize];
    let above = class
        .rank()
        .checked_sub(2)
        .map(|step| line[step])
        .filter(|parent| !BREAKS.contains(&(*parent, class)));
    let aside = OFFSHOOTS
        .iter()
        .filter(|(_, child)| *child == class)
        .map(|(parent, _)| *parent);
    above.into_iter().chain(aside).collect()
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
        .map(|id| battle.ship(*id).spec.class.rank() * 10 + 40)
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
        let mut lines = Branch::ALL;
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
    let theirs = team(rival, size, &mut rng);
    [ours, theirs]
}

/// How good the automatic captains are at this rank.
pub fn skill(player: ShipClass) -> f64 {
    0.12 + 0.09 * player.rank() as f64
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
    fn every_ship_can_be_reached() {
        let mut career = Career::default();
        for faction in Faction::ALL {
            career.earn(faction, 1_000_000);
            // Offshoots cross the lines, so walk down rank by rank.
            for rank in 1..=RANKS {
                for class in ShipClass::of(faction).filter(|class| class.rank() == rank) {
                    assert!(career.owns(class) || career.develop(class), "{class:?}");
                }
            }
            assert_eq!(career.owned_of(faction), 40);
        }
    }

    fn column(class: ShipClass) -> usize {
        let found = COLUMNS.iter().position(|branch| *branch == class.branch());
        found.expect("every line has a column")
    }

    #[test]
    fn offshoots_go_one_step_down_and_aside_without_crossing() {
        for &(parent, child) in &OFFSHOOTS {
            assert_eq!(parent.faction(), child.faction(), "{parent:?} {child:?}");
            assert_eq!(parent.rank() + 1, child.rank(), "{parent:?} {child:?}");
            assert_eq!(
                column(parent).abs_diff(column(child)),
                1,
                "{parent:?} {child:?}"
            );
            let crossed = OFFSHOOTS.iter().any(|&(a, b)| {
                a.faction() == parent.faction()
                    && a.rank() == parent.rank()
                    && column(a) == column(child)
                    && column(b) == column(parent)
            });
            assert!(!crossed, "{parent:?} to {child:?} crosses another");
        }
        for (parent, child) in BREAKS {
            assert_eq!(parent.branch(), child.branch());
            assert_eq!(parent.rank() + 1, child.rank());
            assert!(!parents(child).is_empty(), "{child:?} hangs from nothing");
        }
    }

    #[test]
    fn either_of_two_parents_opens_a_ship() {
        let mut career = Career::default();
        career.earn(Faction::Earth, 10_000);
        // The corvette alone opens three kinds of ship.
        for class in [C::Baltic, C::Corinth, C::Torres] {
            assert!(matches!(career.gate(class), Gate::Open(_)), "{class:?}");
        }
        assert_eq!(career.gate(C::Bahama), Gate::Behind);
        assert!(career.develop(C::Corinth) && career.develop(C::Magellan));
        assert_eq!(
            career.gate(C::Bahama),
            Gate::Behind,
            "the line breaks there"
        );
        assert!(career.develop(C::Baltic) && career.develop(C::Aegean));
        assert!(matches!(career.gate(C::Bahama), Gate::Open(_)));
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
            ship: ShipClass::Titan,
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
