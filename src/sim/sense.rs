//! What each side knows about the ships of the others. A ship is always at least a contact:
//! where it is can be seen from anywhere, but not what it is or how to hit it. Burning,
//! heat and size give it away; rocks, distance and jammers hide it.

use super::arms::{Method, Special};
use super::ordnance::Decoy;
use super::share::among_cores;
use super::ship::Ship;
use super::spec::{Branch, ModuleKind, Role};
use super::{Battle, DT, ShipId};
use bevy::math::DVec3;

/// Sides a battle may have.
pub(super) const SIDES: usize = 4;
/// Steps between two looks at the same ship.
const EVERY: u64 = 12;
/// Distance at which a ship of average signature is only just made out, metres.
const KEEN: f64 = 8_000.0;
/// Half the opening of the cone of a jammer, radians.
pub const JAMMING_CONE: f64 = 0.30;
/// Skill of the enemy below which nothing is hidden: whoever is learning has enough to see.
const PLAIN_SIGHT: f64 = 0.35;

/// How much is known about a ship. It is never forgotten.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Known {
    #[default]
    Contact,
    /// Its class can be told from the drive and the outline.
    Class,
    Name,
}

/// One ship as seen by one side.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Track {
    /// How well it can be aimed at right now, from 0 to 1.
    pub quality: f64,
    pub known: Known,
}

impl Track {
    const CLEAR: Self = Self {
        quality: 1.0,
        known: Known::Name,
    };

    /// How much wider than usual a shot at it goes.
    pub fn haze(self) -> f64 {
        1.0 + 1.6 * (1.0 - self.quality)
    }
}

impl Ship {
    /// How easily it is seen from afar; a cruiser at full burn is about 2.
    pub fn signature(&self) -> f64 {
        let hot = 0.5 * self.heat.min(1.0) * self.radiators;
        let shouting = if self.is_jamming() { 2.0 } else { 0.0 };
        0.35 + self.spec.length / 150.0 + 0.9 * self.burn + hot + shouting
    }

    /// Whether its jammer is on.
    pub fn is_jamming(&self) -> bool {
        let jams = |method| method == Method::Jammer;
        self.spec
            .arms
            .special
            .is_some_and(|s| jams(s.spec().method))
            && self.gadgets.iter().any(|gadget| gadget.active)
    }

    /// Reach of its sensors: 1 is a sound ship with its operators at their posts.
    fn eyes(&self) -> f64 {
        if self.power() <= 0.0 || !self.is_effective() {
            return 0.0;
        }
        let watch = match self.spec.class.branch() {
            _ if self.berth.is_some() => 0.5,
            Branch::Escort => 1.15,
            _ => 1.0,
        };
        let crew = 0.6 + 0.4 * self.role_strength(Role::Sensors);
        watch * crew * (0.15 + 0.85 * self.output(ModuleKind::Sensors))
    }
}

impl Battle {
    /// Hides nothing from anybody: lessons, the range and the easiest crews.
    pub fn lay_bare(&mut self) {
        self.bare = true;
    }

    /// The same when the crews against us are green.
    pub fn lay_bare_for(&mut self, skill: f64) {
        self.bare |= skill < PLAIN_SIGHT;
    }

    /// What a side knows about a ship.
    pub fn track(&self, side: u8, ship: ShipId) -> Track {
        if self.bare
            || self
                .ships
                .get(ship.0)
                .is_none_or(|ship| !ship.is_foe_of(side))
        {
            return Track::CLEAR;
        }
        let tracks = self.tracks.get(ship.0);
        tracks.map_or(Track::default(), |sides| {
            sides[usize::from(side).min(SIDES - 1)]
        })
    }

    /// How much wider the shots of a ship go for not seeing its target well.
    pub(super) fn haze(&self, shooter: usize) -> f64 {
        let ship = &self.ships[shooter];
        match ship.controls.target {
            Some(target) => self.track(ship.team, target).haze(),
            None if self.bare => 1.0,
            // By eye alone.
            None => 1.8,
        }
    }

    /// Share of its sight a ship keeps under the jammers of the others.
    pub fn clarity(&self, ship: &Ship) -> f64 {
        let mut noise = 0.0;
        for other in &self.ships {
            if other.team == ship.team || other.destroyed || !other.is_jamming() {
                continue;
            }
            let Some(jammer) = other.spec.arms.special.map(Special::spec) else {
                continue;
            };
            let way = ship.pos - other.pos;
            let near = (6_000.0 / way.length().max(1_500.0)).powi(2);
            for (mount, gadget) in other.spec.specials.iter().zip(&other.gadgets) {
                let aim = other.rot * gadget.aim;
                if gadget.active && aim.angle_between(way) < JAMMING_CONE {
                    let output = other.modules[mount.module].output();
                    noise += jammer.damage * output * other.controls.power.defence() * near;
                }
            }
        }
        (1.0 / (1.0 + noise)).max(0.12)
    }

    /// Every side looks at some of the ships, a few at each step.
    pub(super) fn step_sight(&mut self) {
        self.tracks.resize(self.ships.len(), Default::default());
        if self.bare {
            return;
        }
        let turn = self.ticks % EVERY;
        let mut watched: Vec<usize> = (0..self.ships.len())
            .filter(|index| *index as u64 % EVERY == turn)
            .filter(|index| !self.ships[*index].destroyed && self.ships[*index].is_present())
            .collect();
        if watched.is_empty() {
            return;
        }
        let eyes: Vec<f64> = (self.ships.iter())
            .map(|ship| match ship.eyes() {
                sight if sight > 0.0 => sight * self.clarity(ship),
                _ => 0.0,
            })
            .collect();
        let seen = among_cores(&mut watched, 4, |_, index| {
            (*index, self.sighting(*index, &eyes))
        });
        let time = DT * EVERY as f64;
        for (index, sides) in seen {
            for (track, goal) in self.tracks[index].iter_mut().zip(sides) {
                let change = (goal - track.quality).clamp(-0.15 * time, 0.35 * time);
                track.quality = (track.quality + change).clamp(0.0, 1.0);
                let known = match track.quality {
                    q if q >= 0.7 => Known::Name,
                    q if q >= 0.35 => Known::Class,
                    _ => Known::Contact,
                };
                track.known = track.known.max(known);
            }
        }
    }

    /// How well each side could see a ship from where its own ships are.
    fn sighting(&self, index: usize, eyes: &[f64]) -> [f64; SIDES] {
        let mut best = [0.0; SIDES];
        let mark = &self.ships[index];
        let signature = mark.signature();
        for (watcher, sight) in self.ships.iter().zip(eyes) {
            let side = usize::from(watcher.team).min(SIDES - 1);
            if watcher.team == mark.team || *sight <= 0.0 {
                continue;
            }
            let reach = KEEN * signature * sight;
            let quality = (1.5 - watcher.pos.distance(mark.pos) / reach).clamp(0.0, 1.0);
            if quality > best[side] && self.clear_line(watcher.pos, mark.pos) {
                best[side] = quality;
            }
        }
        // Which of the two is the ship?
        if self.phantom_of(mark.id).is_some() {
            best = best.map(|quality| quality.min(0.45));
        }
        best
    }

    /// A drone that passes for a ship and is still close enough to it to be believed.
    pub fn phantom_of(&self, ship: ShipId) -> Option<&Decoy> {
        let at = self.ships.get(ship.0)?.pos;
        let near = |decoy: &&Decoy| decoy.of == Some(ship) && decoy.pos.distance(at) < 9_000.0;
        self.decoys.iter().find(near)
    }
}

/// Direction that belongs to a number, the same on every computer.
pub(super) fn way_of(id: u64) -> DVec3 {
    let turn = (id % 100_003) as f64 * 2.399_963;
    let lift = ((id / 7) % 1_009) as f64 / 1_009.0 * 1.4 - 0.7;
    DVec3::new(turn.cos(), lift, turn.sin()).normalize()
}

#[cfg(test)]
mod tests {
    use super::super::field::{Rock, Terrain};
    use super::super::fit::Fit;
    use super::super::spec::ShipClass;
    use super::super::stores::Loadout;
    use super::*;

    /// One ship of each side, `gap` metres apart and holding fire.
    fn meet(gap: f64) -> Battle {
        let mut battle = Battle::new(3);
        for (team, z) in [(0, 0.0), (1, -gap)] {
            let class = ShipClass::Adriatic;
            battle.add_ship(class, "x".into(), team, DVec3::new(0.0, 0.0, z), None);
        }
        battle.lock_weapons(900.0);
        battle
    }

    fn wait(battle: &mut Battle, seconds: f64) {
        for _ in 0..(seconds / DT) as usize {
            battle.step();
        }
    }

    #[test]
    fn a_ship_is_known_from_close_and_only_a_contact_from_afar() {
        let mut near = meet(3_000.0);
        assert_eq!(near.track(0, ShipId(1)).known, Known::Contact);
        wait(&mut near, 5.0);
        assert_eq!(near.track(0, ShipId(1)).known, Known::Name);
        assert!((near.track(0, ShipId(1)).haze() - 1.0).abs() < 1e-9);
        let mut far = meet(24_000.0);
        wait(&mut far, 5.0);
        assert_eq!(far.track(0, ShipId(1)).known, Known::Contact);
        assert!(far.track(0, ShipId(1)).haze() > 2.0);
        // Our own ships are never in doubt.
        assert_eq!(far.track(1, ShipId(1)), Track::CLEAR);
        assert_eq!(far.track(0, ShipId(99)), Track::CLEAR);
    }

    #[test]
    fn burning_gives_a_ship_away_and_a_rock_hides_it() {
        let quality = |change: &dyn Fn(&mut Battle)| {
            let mut battle = meet(15_000.0);
            change(&mut battle);
            wait(&mut battle, 4.0);
            battle.track(0, ShipId(1)).quality
        };
        let drifting = quality(&|_| {});
        let burning = quality(&|battle| battle.ships[1].controls.throttle = 1.0);
        let hidden = quality(&|battle| {
            battle.ships[1].controls.throttle = 1.0;
            battle.rocks.push(Rock {
                center: DVec3::new(0.0, 0.0, -7_500.0),
                radius: 900.0,
                seed: 1,
                terrain: Terrain::Stone,
            });
        });
        assert!(burning > drifting + 0.2, "{burning} against {drifting}");
        assert!(hidden < 1e-9, "{hidden}");
    }

    #[test]
    fn what_was_learned_is_not_forgotten() {
        let mut battle = meet(3_000.0);
        wait(&mut battle, 5.0);
        battle.ships[1].pos.z = -60_000.0;
        wait(&mut battle, 12.0);
        let track = battle.track(0, ShipId(1));
        assert_eq!(track.known, Known::Name);
        assert!(track.quality < 0.1);
    }

    #[test]
    fn nothing_is_hidden_from_beginners() {
        let mut battle = meet(40_000.0);
        battle.lay_bare_for(0.6);
        assert_ne!(battle.track(0, ShipId(1)), Track::CLEAR);
        battle.lay_bare_for(0.2);
        assert_eq!(battle.track(0, ShipId(1)), Track::CLEAR);
        assert!((battle.haze(0) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn a_jammer_blinds_one_side_and_shows_itself() {
        let mut battle = meet(7_000.0);
        let class = ShipClass::Adriatic;
        let choices = super::super::fit::choices(class).specials;
        let place = choices.iter().position(|s| *s == Some(Special::Estatica));
        let mut loadout = Loadout::standard(class);
        let special = place.expect("fits this class") as u8;
        loadout.set_fit(
            class,
            Fit {
                special,
                ..Fit::default()
            },
        );
        battle.equip(ShipId(1), &loadout);
        battle.ships[1].face(DVec3::Z);
        wait(&mut battle, 8.0);
        assert!((battle.clarity(&battle.ships[0]) - 1.0).abs() < 1e-9);
        let (before, quiet) = (battle.track(0, ShipId(1)), battle.ships[1].signature());
        battle.ships[1].controls.target = Some(ShipId(0));
        battle.ships[1].controls.fire_special = true;
        wait(&mut battle, 8.0);
        assert!(battle.ships[1].is_jamming());
        assert!(battle.clarity(&battle.ships[0]) < 0.5);
        assert!(battle.ships[1].signature() > quiet + 1.5);
        assert!(battle.ships[1].heat > 0.05);
        assert!(before.quality > 0.5);
        // Behind the jammer there is nothing to notice.
        battle.ships[0].pos = battle.ships[1].pos - battle.ships[1].pos.normalize() * -9_000.0;
        assert!(battle.clarity(&battle.ships[0]) > 0.99);
    }
}
