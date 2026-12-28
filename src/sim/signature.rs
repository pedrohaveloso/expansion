//! What a ship carries that no other does. The common weapons of a nation go by size and are
//! shared; these were made for one class, or for one line of them, and leave the yard on it.

use super::arms::{Cannon, Missile, Rail, Special};
use super::spec::ShipClass;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Own {
    Rail(Rail),
    Missile(Missile),
    Special(Special),
}

/// The weapon that only this class has.
pub fn own(class: ShipClass) -> Option<Own> {
    use Own as O;
    use ShipClass as C;
    Some(match class {
        // Coalition: heavy, plain and made to last a long fight.
        C::Austral => O::Rail(Rail::Meridiano),
        C::Indian => O::Rail(Rail::Moncao),
        C::Caribbean => O::Rail(Rail::Tridente),
        C::Pacific => O::Missile(Missile::Tufao),
        C::Sargasso => O::Missile(Missile::Calmaria),
        C::Tasman => O::Special(Special::Alvorada),
        C::Barents => O::Special(Special::Geleira),
        C::Atlantic => O::Special(Special::Catapulta),
        // Directorate: faster, thinner and farther.
        C::Aphrodite => O::Rail(Rail::Alabarda),
        C::Sekhmet => O::Rail(Rail::Leque),
        C::Ovda => O::Rail(Rail::Sabre),
        C::Lada => O::Missile(Missile::Quimera),
        C::Fortuna => O::Missile(Missile::Jararaca),
        C::Atalanta => O::Special(Special::Revoada),
        C::Ishtar => O::Special(Special::Vesper),
        C::Atla => O::Special(Special::Falange),
        // Front: whatever a mine or a refinery had, turned on somebody.
        C::Fornjot => O::Rail(Rail::Mo),
        C::Skathi => O::Rail(Rail::Saraiva),
        C::Aegir => O::Rail(Rail::Arrastao),
        C::Fenrir => O::Missile(Missile::Avalanche),
        C::Ymir => O::Missile(Missile::BateEstaca),
        C::Epimetheus => O::Special(Special::Pregueiro),
        C::Titan => O::Special(Special::Forja),
        C::Surtur => O::Special(Special::Vulcao),
        _ => return None,
    })
}

pub fn rail(class: ShipClass) -> Option<Rail> {
    match own(class) {
        Some(Own::Rail(rail)) => Some(rail),
        Some(Own::Missile(_) | Own::Special(_)) | None => None,
    }
}

pub fn missile(class: ShipClass) -> Option<Missile> {
    match own(class) {
        Some(Own::Missile(missile)) => Some(missile),
        Some(Own::Rail(_) | Own::Special(_)) | None => None,
    }
}

pub fn special(class: ShipClass) -> Option<Special> {
    match own(class) {
        Some(Own::Special(special)) => Some(special),
        Some(Own::Rail(_) | Own::Missile(_)) | None => None,
    }
}

/// The cannon that only this ship and its closest relatives carry.
pub fn cannon(class: ShipClass) -> Option<Cannon> {
    use ShipClass as C;
    Some(match class {
        C::Sunda | C::Tasman | C::Hormuz | C::Sargasso => Cannon::Vigia,
        C::Atlantic | C::Barents | C::Ross | C::Mediterranean => Cannon::Muralha,
        C::Aino | C::Atalanta | C::Fortuna | C::Juno => Cannon::Mariposa,
        C::Ishtar | C::Ovda | C::Atla | C::Nike => Cannon::Ferrao,
        C::Janus | C::Epimetheus | C::Fenrir | C::Hyrrokkin => Cannon::Ralador,
        C::Titan | C::Surtur | C::Thrymr | C::Aegir => Cannon::Martelete,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::spec::{Faction, spec};

    #[test]
    fn every_weapon_of_one_ship_has_that_ship_and_no_other() {
        let mut owners: Vec<(Own, ShipClass)> = Vec::new();
        for class in ShipClass::ALL {
            let Some(own) = own(class) else {
                continue;
            };
            assert!(owners.iter().all(|(other, _)| *other != own), "{own:?}");
            let nation = match own {
                Own::Rail(rail) => rail.spec().faction,
                Own::Missile(missile) => missile.spec().faction,
                Own::Special(special) => special.spec().faction,
            };
            assert_eq!(nation, class.faction(), "{class:?}");
            owners.push((own, class));
        }
        let rails = Rail::ALL.into_iter().filter(|rail| rail.is_own());
        let missiles = Missile::ALL.into_iter().filter(|missile| missile.is_own());
        let specials = Special::ALL.into_iter().filter(|special| special.is_own());
        let made = rails.count() + missiles.count() + specials.count();
        assert_eq!(owners.len(), made, "somebody goes without a ship");
        for nation in Faction::ALL {
            let here = owners.iter().filter(|(_, class)| class.faction() == nation);
            assert_eq!(here.count(), 8, "{nation:?}");
        }
    }

    #[test]
    fn they_leave_the_yard_on_their_ships() {
        for class in ShipClass::ALL {
            let arms = spec(class).arms;
            assert!(
                rail(class).is_none_or(|rail| arms.rail == rail),
                "{class:?}"
            );
            assert!(
                cannon(class).is_none_or(|gun| arms.cannon == gun),
                "{class:?}"
            );
            assert!(
                missile(class).is_none_or(|kind| arms.missile == kind),
                "{class:?}"
            );
            assert!(
                special(class).is_none_or(|arm| arms.special == Some(arm)),
                "{class:?}"
            );
            // Nobody else has them, by mistake or otherwise.
            assert_eq!(arms.rail.is_own(), rail(class).is_some(), "{class:?}");
            assert_eq!(arms.missile.is_own(), missile(class).is_some(), "{class:?}");
            assert_eq!(
                arms.special.is_some_and(Special::is_own),
                special(class).is_some()
            );
        }
    }
}
