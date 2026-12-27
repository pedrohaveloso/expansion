//! What a captain may swap on a ship: railguns, defence cannons, the special weapon, armour,
//! radiators and what goes in the service bay. Everything comes with the ship, and every
//! choice takes something in return.

use super::arms::{Cannon, Method, Rail, RailSpec, Special};
use super::damage::Weapon;
use super::spec::{Faction, HullVolume, ModuleKind, ShipClass, ShipSpec, spec};
use super::yards;
use serde::{Deserialize, Serialize};

/// What covers the hull.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Plating {
    #[default]
    Plain,
    /// More of the same steel, bolted on top.
    Thick,
    /// Thin sheets with a gap behind them: a fast shot breaks up on the first one.
    Spaced,
    /// Carbon tiles, which take a laser a long time to burn.
    Carbon,
}

/// What throws the heat away.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Cooling {
    #[default]
    Panels,
    /// Panels behind plates of their own.
    Armoured,
    /// A sheet of hot droplets between two booms. Shots pass through it, but not through the
    /// booms.
    Droplets,
}

/// What the service bay holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Bay {
    #[default]
    Empty,
    /// Takes in the heat of the ship once, with the radiators folded.
    Sink,
    /// Drones that pass for the ship.
    Phantoms,
    /// Benches and spare parts.
    Workshop,
    /// More flares.
    Flares,
}

impl Plating {
    pub const ALL: [Self; 4] = [Self::Plain, Self::Thick, Self::Spaced, Self::Carbon];

    pub fn name(self) -> &'static str {
        match self {
            Self::Plain => "Chapa",
            Self::Thick => "Placas extras",
            Self::Spaced => "Camadas com vão",
            Self::Carbon => "Carbono",
        }
    }

    pub fn role(self) -> &'static str {
        match self {
            Self::Plain => "De fábrica",
            Self::Thick => "Mais grossa e pesada",
            Self::Spaced => "Quebra railgun e míssil, cede a rajadas",
            Self::Carbon => "Leve, quase não sente laser",
        }
    }

    /// Thickness relative to the drawing.
    fn thickness(self) -> f64 {
        match self {
            Self::Plain => 1.0,
            Self::Thick => 1.35,
            Self::Spaced => 0.72,
            Self::Carbon => 0.85,
        }
    }

    /// Weight of a square metre relative to plain plate.
    fn weight(self) -> f64 {
        match self {
            Self::Plain => 1.0,
            Self::Thick => 1.35,
            Self::Spaced => 0.80,
            Self::Carbon => 0.62,
        }
    }
}

/// How much better a plating stops one kind of shot than its thickness says.
pub(super) fn resistance(plating: Plating, weapon: Weapon) -> f64 {
    match (plating, weapon) {
        // What arrives as a point leaves the first sheet as a cloud.
        (Plating::Spaced, Weapon::Slug) => 1.9,
        (Plating::Spaced, Weapon::Torpedo) => 1.75,
        (Plating::Spaced, Weapon::Rocket | Weapon::Coil) => 1.4,
        _ => 1.0,
    }
}

impl Cooling {
    pub const ALL: [Self; 3] = [Self::Panels, Self::Armoured, Self::Droplets];

    pub fn name(self) -> &'static str {
        match self {
            Self::Panels => "Painéis",
            Self::Armoured => "Painéis blindados",
            Self::Droplets => "Radiador de gotas",
        }
    }

    pub fn role(self) -> &'static str {
        match self {
            Self::Panels => "De fábrica",
            Self::Armoured => "Aguenta mais, esfria menos",
            Self::Droplets => "Leve e tolera furos, mas o emissor é frágil",
        }
    }

    /// Heat thrown away, relative to plain panels.
    pub fn output(self) -> f64 {
        match self {
            Self::Panels => 1.0,
            Self::Armoured => 0.78,
            Self::Droplets => 1.12,
        }
    }

    /// Share of the damage of a hit that the panel feels.
    pub fn harm(self) -> f64 {
        match self {
            Self::Panels => 1.0,
            Self::Armoured => 0.4,
            Self::Droplets => 0.25,
        }
    }

    /// Chance that a hit finds the emitter and puts an end to it.
    pub fn frailty(self) -> f64 {
        match self {
            Self::Panels | Self::Armoured => 0.0,
            Self::Droplets => 0.12,
        }
    }

    /// Tonnes for each square metre of panel.
    fn weight(self) -> f64 {
        match self {
            Self::Panels => 0.09,
            Self::Armoured => 0.30,
            Self::Droplets => 0.02,
        }
    }
}

impl Bay {
    pub const ALL: [Self; 5] = [
        Self::Empty,
        Self::Sink,
        Self::Phantoms,
        Self::Workshop,
        Self::Flares,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Empty => "Vazia",
            Self::Sink => "Tanque de calor",
            Self::Phantoms => "Iscas ativas",
            Self::Workshop => "Oficina a bordo",
            Self::Flares => "Mais iscas",
        }
    }

    pub fn role(self) -> &'static str {
        match self {
            Self::Empty => "Nenhum peso a mais",
            Self::Sink => "Guarda o calor uma vez, com radiador fechado",
            Self::Phantoms => "Duas, que se passam pela nave",
            Self::Workshop => "Consertos 40% mais rápidos",
            Self::Flares => "60% mais iscas",
        }
    }

    /// Share of the mass of the ship it adds.
    fn weight(self) -> f64 {
        match self {
            Self::Empty => 0.0,
            Self::Sink => 0.05,
            Self::Phantoms => 0.03,
            Self::Workshop => 0.045,
            Self::Flares => 0.02,
        }
    }
}

/// Choices of a captain. Weapons are places in the lists of `choices`, where the first is the
/// one from the yard, so the default is always the ship as it was drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Fit {
    pub rail: u8,
    pub cannon: u8,
    pub special: u8,
    pub plating: Plating,
    pub cooling: Cooling,
    pub bay: Bay,
    /// Which of the coats of paint of the nation it wears.
    pub paint: u8,
}

/// Coats of paint each nation has.
pub const COATS: u8 = 4;

/// Weapons a class can mount.
#[derive(Debug, Clone, PartialEq)]
pub struct Choices {
    pub rails: Vec<Rail>,
    pub cannons: Vec<Cannon>,
    /// `None` is the defence cannons whose place the special weapon takes.
    pub specials: Vec<Option<Special>>,
}

/// What a class can be given. Railguns go one size up or down, the way the mount allows, and
/// only a few ships have the barbettes for the cannons made for them.
pub fn choices(class: ShipClass) -> Choices {
    let arms = spec(class).arms;
    let nation = class.faction();
    let family: Vec<Rail> = Rail::ALL
        .into_iter()
        .filter(|rail| rail.spec().faction == nation)
        .collect();
    let at = family
        .iter()
        .position(|rail| *rail == arms.rail)
        .unwrap_or(0);
    let mut rails = vec![arms.rail];
    for next in [at.checked_sub(1), Some(at + 1)].into_iter().flatten() {
        rails.extend(family.get(next));
    }
    let mut cannons = vec![arms.cannon];
    cannons.extend(Cannon::ALL.into_iter().filter(|cannon| {
        *cannon != arms.cannon
            && cannon.spec().faction == nation
            && (!cannon.is_signature() || signature(class) == Some(*cannon))
    }));
    let mut specials = vec![arms.special];
    if let Some(special) = arms.special {
        // Mines leave through a rack, where nothing can turn.
        if !matches!(special.spec().method, Method::Mines(_) | Method::Jammer) {
            let [coilgun, jammer] = match nation {
                Faction::Earth => [Special::Balestra, Special::Estatica],
                Faction::Venus => [Special::Virote, Special::Veu],
                Faction::Saturn => [Special::Ariete, Special::Chiado],
            };
            specials.extend([Some(jammer), Some(coilgun)]);
        }
        specials.push(None);
    }
    // A craft has no room for second thoughts, and civilians were never asked.
    if class.is_craft() || class.is_civilian() || class.is_fixed() {
        rails.truncate(1);
        cannons.truncate(1);
        specials.truncate(1);
    }
    Choices {
        rails,
        cannons,
        specials,
    }
}

/// The cannon that only this ship and its closest relatives carry.
pub fn signature(class: ShipClass) -> Option<Cannon> {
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

/// How hard a railgun works its mount: what a shot costs in time and in room.
fn effort(rail: &RailSpec) -> f64 {
    rail.damage * (rail.pellets as f64).powf(0.8) * rail.penetration.sqrt()
}

/// Outside of the armoured volumes, in square metres.
fn skin(hull: &[HullVolume]) -> impl Iterator<Item = (f64, f64)> {
    hull.iter().map(|volume| {
        let half = volume.shape.half;
        let area = 8.0 * (half.x * half.y + half.y * half.z + half.z * half.x);
        (area, volume.armor_mm)
    })
}

/// Tonnes of plate on a hull. Boxes overlap and only part of each is really outside.
fn armour_weight(hull: &[HullVolume]) -> f64 {
    skin(hull)
        .map(|(area, thick)| area * thick / 1_000.0 * 7.8 * 0.45)
        .sum()
}

/// Tonnes of a ship with everything aboard, from its size and its plates.
pub(super) fn laden(ship: &ShipSpec) -> f64 {
    let room: f64 = ship
        .hull
        .iter()
        .map(|volume| {
            let half = volume.shape.half;
            8.0 * half.x * half.y * half.z
        })
        .sum();
    room * 0.32 + armour_weight(&ship.hull)
}

impl Fit {
    /// Whether every choice is one this class has.
    pub fn suits(self, class: ShipClass) -> bool {
        if self == Self::default() {
            return true;
        }
        let choices = choices(class);
        let plain = class.is_craft() || class.is_civilian() || class.is_fixed();
        usize::from(self.rail) < choices.rails.len()
            && usize::from(self.cannon) < choices.cannons.len()
            && usize::from(self.special) < choices.specials.len()
            && self.paint < COATS
            && (!plain || self == Self::default())
    }

    /// The ship as this captain wants it. A choice the class does not have changes nothing.
    pub fn build(self, class: ShipClass) -> ShipSpec {
        if self == Self::default() || !self.suits(class) {
            return spec(class).clone();
        }
        let choices = choices(class);
        let mut ship = match choices.specials[usize::from(self.special)] {
            wanted if wanted == spec(class).arms.special => spec(class).clone(),
            wanted => yards::draw_with(class, wanted),
        };
        let standard = ship.mass;
        Self::mount_rail(&mut ship, choices.rails[usize::from(self.rail)]);
        Self::mount_cannon(&mut ship, choices.cannons[usize::from(self.cannon)]);
        ship.mass += armour_weight(&ship.hull) * (self.plating.weight() - 1.0);
        for volume in &mut ship.hull {
            volume.armor_mm *= self.plating.thickness();
        }
        let panels: f64 = ship
            .modules_of(ModuleKind::Radiator)
            .map(|index| {
                let half = ship.modules[index].shape.half;
                4.0 * half.x * half.y * half.z / half.min_element()
            })
            .sum();
        ship.mass += panels * (self.cooling.weight() - Cooling::Panels.weight());
        ship.mass += standard * self.bay.weight();
        match self.bay {
            Bay::Flares => ship.decoys = (f64::from(ship.decoys) * 1.6).round() as u32,
            Bay::Phantoms => ship.phantoms = 2,
            Bay::Empty | Bay::Sink | Bay::Workshop => {}
        }
        ship.fit = self;
        // The same engines push whatever the ship weighs now.
        let lighter = standard / ship.mass;
        ship.cruise_g *= lighter;
        ship.max_g *= lighter;
        ship.strafe_g *= lighter;
        ship.delta_v *= lighter;
        ship.turn_acceleration *= lighter;
        ship.turn_rate *= lighter.sqrt();
        ship
    }

    /// A gun that asks more of the mount fires less often and has fewer slugs in the same room.
    fn mount_rail(ship: &mut ShipSpec, rail: Rail) {
        if rail == ship.arms.rail {
            return;
        }
        let strain = effort(rail.spec()) / effort(ship.arms.rail.spec());
        ship.rail_reload *= strain.powf(0.92);
        ship.rail_slugs = (f64::from(ship.rail_slugs) / strain.powf(0.6)).round() as u32;
        let guns = ship.railguns.len() as f64;
        ship.mass += guns * 0.012 * ship.mass * (strain.sqrt() - 1.0) * 2.0;
        ship.arms.rail = rail;
    }

    /// The feed stays the same: a gun that fires faster only has more rounds, not more time.
    fn mount_cannon(ship: &mut ShipSpec, cannon: Cannon) {
        if cannon == ship.arms.cannon {
            return;
        }
        let (new, old) = (cannon.spec(), ship.arms.cannon.spec());
        let rate = old.interval / new.interval;
        ship.pdc_rounds = (f64::from(ship.pdc_rounds) * rate).round() as u32;
        let heft = |damage: f64| damage.powf(0.6);
        let guns = ship.pdcs.len() as f64;
        ship.mass += guns * 0.0015 * ship.mass * (heft(new.damage) / heft(old.damage) - 1.0);
        ship.arms.cannon = cannon;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every_fit(class: ShipClass) -> Vec<Fit> {
        let choices = choices(class);
        let mut fits = vec![Fit::default()];
        let mut add = |fit: Fit| {
            if fit != Fit::default() {
                fits.push(fit);
            }
        };
        for rail in 0..choices.rails.len() as u8 {
            add(Fit {
                rail,
                ..Fit::default()
            });
        }
        for cannon in 0..choices.cannons.len() as u8 {
            add(Fit {
                cannon,
                ..Fit::default()
            });
        }
        for special in 0..choices.specials.len() as u8 {
            add(Fit {
                special,
                ..Fit::default()
            });
        }
        if class.is_craft() || class.is_civilian() || class.is_fixed() {
            return fits;
        }
        for plating in Plating::ALL {
            add(Fit {
                plating,
                ..Fit::default()
            });
        }
        for cooling in Cooling::ALL {
            add(Fit {
                cooling,
                ..Fit::default()
            });
        }
        for bay in Bay::ALL {
            add(Fit {
                bay,
                ..Fit::default()
            });
        }
        fits
    }

    #[test]
    fn the_first_choice_is_the_ship_from_the_yard() {
        for class in ShipClass::EVERY {
            let (choices, ship) = (choices(class), spec(class));
            assert_eq!(choices.rails[0], ship.arms.rail, "{class:?}");
            assert_eq!(choices.cannons[0], ship.arms.cannon, "{class:?}");
            assert_eq!(choices.specials[0], ship.arms.special, "{class:?}");
            let plain = Fit::default().build(class);
            assert!((plain.max_g - ship.max_g).abs() < 1e-12, "{class:?}");
        }
    }

    #[test]
    fn every_ship_of_the_trees_has_something_to_choose() {
        for class in ShipClass::ALL {
            let choices = choices(class);
            assert!((2..=3).contains(&choices.rails.len()), "{class:?}");
            assert!((3..=4).contains(&choices.cannons.len()), "{class:?}");
            for cannon in &choices.cannons {
                assert_eq!(cannon.spec().faction, class.faction(), "{class:?}");
            }
        }
    }

    #[test]
    fn no_choice_is_better_at_everything() {
        for class in ShipClass::ALL {
            for fit in every_fit(class).into_iter().skip(1) {
                let (new, old) = (fit.build(class), spec(class));
                assert!(fit.suits(class) && new.fit == fit, "{class:?} {fit:?}");
                let lighter = new.max_g / old.max_g;
                assert!(
                    (0.7..1.3).contains(&lighter),
                    "{class:?} {fit:?}: {lighter:.2}"
                );
                if fit.plating == Plating::Thick {
                    assert!(lighter < 0.99, "{class:?}: armour for free");
                }
                if fit.bay != Bay::Empty {
                    assert!(lighter < 1.0, "{class:?} {fit:?} weighs nothing");
                }
                assert_eq!(new.modules.len(), old.modules.len(), "{class:?} {fit:?}");
            }
        }
    }

    #[test]
    fn a_choice_the_class_does_not_have_changes_nothing() {
        let odd = Fit {
            rail: 9,
            ..Fit::default()
        };
        assert!(!odd.suits(ShipClass::Gibraltar));
        assert_eq!(odd.build(ShipClass::Gibraltar).fit, Fit::default());
        let craft = Fit {
            plating: Plating::Thick,
            ..Fit::default()
        };
        assert!(!craft.suits(ShipClass::Petrel));
    }

    #[test]
    fn a_heavier_gun_shoots_less_often() {
        let class = ShipClass::Gibraltar;
        let choices = choices(class);
        let at = |rail: Rail| choices.rails.iter().position(|other| *other == rail);
        let heavy = at(Rail::Bastiao).expect("one size up") as u8;
        let ship = Fit {
            rail: heavy,
            ..Fit::default()
        }
        .build(class);
        assert!(ship.rail_reload > spec(class).rail_reload);
        assert!(ship.rail_slugs < spec(class).rail_slugs);
        assert!(ship.max_g < spec(class).max_g);
    }
}
