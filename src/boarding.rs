//! Boarding parties, after the battle is won. What is adrift can be taken apart, emptied or
//! brought home, and whoever is still aboard has something to say about it.

use crate::sim::math::Rng;
use crate::sim::ship::{Health, Ship};
use crate::sim::spec::{ShipClass, spec};
use serde::{Deserialize, Serialize};

/// Most wrecks worth looking into after one battle.
const MOST_HULKS: usize = 3;
/// People a party is made of, at most.
pub const PARTY: usize = 8;

/// A ship out of action that did not explode.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hulk {
    pub class: ShipClass,
    pub name: String,
    pub modules: Vec<f64>,
    /// People aboard who can still fight.
    pub defenders: u32,
}

/// What the party goes in for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Haul {
    Munitions,
    Parts,
    Ship,
}

impl Haul {
    pub const ALL: [Self; 3] = [Self::Munitions, Self::Parts, Self::Ship];

    pub fn name(self) -> &'static str {
        match self {
            Self::Munitions => "Munição",
            Self::Parts => "Peças",
            Self::Ship => "A nave",
        }
    }

    /// Chance before anybody aboard is counted: the longer it takes, the more goes wrong.
    fn ease(self) -> f64 {
        match self {
            Self::Munitions => 0.72,
            Self::Parts => 0.60,
            Self::Ship => 0.34,
        }
    }
}

/// How it went, and what became of the party.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub taken: bool,
    /// People of ours who come back hurt, and who do not come back.
    pub hurt: usize,
    pub lost: usize,
}

impl Hulk {
    /// What a battle left adrift, the largest first.
    pub fn salvage<'a>(ships: impl Iterator<Item = &'a Ship>) -> Vec<Self> {
        let mut hulks: Vec<Self> = ships
            .filter(|ship| ship.team != 0 && !ship.destroyed && !ship.withdrawn)
            .filter(|ship| !ship.spec.class.is_craft() && !ship.spec.class.is_fixed())
            .map(|ship| Self {
                class: ship.spec.class,
                name: ship.name.clone(),
                modules: ship.modules.iter().map(|module| module.integrity).collect(),
                defenders: ship
                    .crew
                    .iter()
                    .filter(|member| member.health == Health::Fit)
                    .count() as u32,
            })
            .collect();
        hulks.sort_by_key(|hulk| std::cmp::Reverse((hulk.class.rank(), hulk.name.clone())));
        hulks.truncate(MOST_HULKS);
        hulks
    }

    /// Whether it could still be flown home under tow.
    pub fn can_be_kept(&self) -> bool {
        let sound = self.modules.iter().filter(|integrity| **integrity > 0.0);
        !self.class.is_civilian() && sound.count() * 2 > self.modules.len()
    }

    /// Chance of coming back with it, for a party of `party` people with some practice.
    pub fn chance(&self, haul: Haul, party: usize, drill: f64) -> f64 {
        let edge = party as f64 - f64::from(self.defenders);
        (haul.ease() + edge * 0.04 + (drill - 1.0) * 0.6).clamp(0.08, 0.92)
    }

    pub fn attempt(&self, haul: Haul, party: usize, drill: f64, rng: &mut Rng) -> Outcome {
        let taken = rng.chance(self.chance(haul, party, drill));
        // Somebody aboard always fires the first shot, if there is anybody.
        let danger = (f64::from(self.defenders) / party.max(1) as f64).min(1.5);
        let risk = if taken {
            0.16 * danger
        } else {
            0.22 + 0.30 * danger
        };
        let (mut hurt, mut lost) = (0, 0);
        for _ in 0..party {
            if rng.chance(risk) {
                if rng.chance(0.3) {
                    lost += 1;
                } else {
                    hurt += 1;
                }
            }
        }
        Outcome { taken, hurt, lost }
    }

    /// What the party risks, in a word.
    pub fn danger(&self, party: usize) -> &'static str {
        match f64::from(self.defenders) / party.max(1) as f64 {
            share if share < 0.3 => "risco baixo",
            share if share < 0.8 => "risco médio",
            _ => "risco alto",
        }
    }

    /// Whether a save describes a hulk that could exist.
    pub fn is_sound(&self) -> bool {
        self.modules.len() == spec(self.class).modules.len()
            && self.modules.iter().all(|m| (0.0..=1.0).contains(m))
            && self.defenders <= 100
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hulk(defenders: u32) -> Hulk {
        let class = ShipClass::Danu;
        Hulk {
            class,
            name: "x".into(),
            modules: vec![0.6; spec(class).modules.len()],
            defenders,
        }
    }

    #[test]
    fn more_defenders_and_greedier_parties_do_worse() {
        let (empty, manned) = (hulk(0), hulk(9));
        for haul in Haul::ALL {
            assert!(empty.chance(haul, 6, 1.0) > manned.chance(haul, 6, 1.0));
            assert!(manned.chance(haul, 8, 1.0) > manned.chance(haul, 4, 1.0));
            assert!(manned.chance(haul, 4, 1.25) > manned.chance(haul, 4, 1.0));
        }
        let ease = Haul::ALL.map(|haul| empty.chance(haul, 1, 1.0));
        assert!(ease[0] > ease[1] && ease[1] > ease[2]);
        assert!(hulk(100).chance(Haul::Ship, 1, 1.0) > 0.0);
    }

    #[test]
    fn nobody_is_lost_in_an_empty_ship_and_never_more_than_were_sent() {
        let mut rng = Rng::new(4);
        for _ in 0..300 {
            let quiet = hulk(0).attempt(Haul::Munitions, 6, 1.0, &mut rng);
            assert!(!quiet.taken || quiet.lost + quiet.hurt == 0);
            let hot = hulk(20).attempt(Haul::Ship, 6, 1.0, &mut rng);
            assert!(hot.lost + hot.hurt <= 6);
        }
    }

    #[test]
    fn a_ship_in_pieces_is_not_worth_towing() {
        let mut wreck = hulk(1);
        assert!(wreck.can_be_kept() && wreck.is_sound());
        let half = wreck.modules.len() / 2 + 1;
        wreck.modules[..half].fill(0.0);
        assert!(!wreck.can_be_kept());
        wreck.modules.push(1.0);
        assert!(!wreck.is_sound());
    }
}
