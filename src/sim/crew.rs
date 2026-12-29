//! People aboard. Hundreds of them cannot be followed one by one, so they are counted by
//! squad: those of one trade at one station. Officers have a name, and engineers walk to what
//! is broken in parties.

use super::math::{Box3, Rng, closest_approach};
use super::ship::Ship;
use super::spec::{Branch, ModuleKind, Role, ShipClass, ShipSpec};
use super::{Event, ShipId};
use bevy::math::DVec3;
use serde::{Deserialize, Serialize};

/// People on warships of a given length, in metres. Small hulls are mostly machinery; from
/// about 150 m up there are watches, workshops and troops to house.
const COMPLEMENT: [(f64, f64); 12] = [
    (20.0, 3.0),
    (27.0, 4.0),
    (33.5, 12.0),
    (46.0, 16.0),
    (102.0, 32.0),
    (115.0, 48.0),
    (132.0, 64.0),
    (152.0, 70.0),
    (200.0, 430.0),
    (282.0, 1_080.0),
    (376.0, 1_400.0),
    (500.0, 2_250.0),
];

/// Room a standing person takes, metres.
const BODY_RADIUS: f64 = 0.4;
/// How far from the middle of a party its people work, metres.
const PARTY_RADIUS: f64 = 1.6;
/// Share of the people a shot meets head on, however small their compartment is.
const MOST_AT_ONCE: f64 = 0.8;

/// People of one trade at one station, as a class is built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Berths {
    pub role: Role,
    /// Module they work in.
    pub station: usize,
    pub people: u16,
}

/// The same people during a battle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Squad {
    pub role: Role,
    pub station: u16,
    pub fit: u16,
    pub wounded: u16,
    pub dead: u16,
}

impl Squad {
    pub fn aboard(&self) -> u32 {
        self.living() + u32::from(self.dead)
    }

    pub fn living(&self) -> u32 {
        u32::from(self.fit) + u32::from(self.wounded)
    }

    /// Pairs of hands: the wounded are worth half.
    pub fn hands(&self) -> f64 {
        f64::from(self.fit) + f64::from(self.wounded) * 0.5
    }
}

/// People a blow took out of a squad.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Toll {
    pub dead: u16,
    pub wounded: u16,
}

impl Toll {
    pub fn is_empty(self) -> bool {
        self == Self::default()
    }

    #[must_use]
    pub fn plus(self, other: Self) -> Self {
        Self {
            dead: self.dead.saturating_add(other.dead),
            wounded: self.wounded.saturating_add(other.wounded),
        }
    }
}

/// How somebody with a name is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Health {
    Fit,
    Wounded,
    Dead,
}

/// What an officer answers for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Post {
    Command,
    Second,
    Helm,
    Gunnery,
    Engineering,
    Sensors,
}

impl Post {
    const SMALL: [Self; 4] = [
        Self::Command,
        Self::Gunnery,
        Self::Engineering,
        Self::Sensors,
    ];
    const FULL: [Self; 6] = [
        Self::Command,
        Self::Second,
        Self::Helm,
        Self::Gunnery,
        Self::Engineering,
        Self::Sensors,
    ];
    /// People from which a ship has a second in command and a chief at the helm.
    const LARGE: u32 = 40;

    /// Officers of a crew. Whoever flies a small craft is nobody's officer.
    pub fn of(spec: &ShipSpec) -> &'static [Self] {
        match spec.complement() {
            0..=3 => &[],
            4..Self::LARGE => &Self::SMALL,
            _ => &Self::FULL,
        }
    }

    /// Department, which reads the same for anyone.
    pub fn name(self) -> &'static str {
        match self {
            Self::Command => "comando",
            Self::Second => "subcomando",
            Self::Helm => "pilotagem",
            Self::Gunnery => "artilharia",
            Self::Engineering => "engenharia",
            Self::Sensors => "sensores",
        }
    }

    fn role(self) -> Role {
        match self {
            Self::Command | Self::Helm => Role::Pilot,
            Self::Gunnery => Role::Gunner,
            Self::Engineering => Role::Engineer,
            Self::Second | Self::Sensors => Role::Sensors,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Officer {
    pub name: String,
    pub post: Post,
    /// Squad they are counted in.
    pub squad: usize,
    pub health: Health,
}

/// Engineers who go together to what is broken.
#[derive(Debug, Clone, PartialEq)]
pub struct Party {
    pub position: DVec3,
    /// Part they were sent to.
    pub job: Option<usize>,
}

/// People a class sails with.
fn complement(ship: &ShipSpec) -> u16 {
    let class = ship.class;
    if class.is_craft() {
        return 2;
    }
    let length = ship.length.clamp(COMPLEMENT[0].0, 500.0);
    let after = COMPLEMENT
        .iter()
        .position(|(reach, _)| *reach >= length)
        .map_or(COMPLEMENT.len() - 1, |index| index.max(1));
    let ((from, few), (to, many)) = (COMPLEMENT[after - 1], COMPLEMENT[after]);
    let along = (length / from).ln() / (to / from).ln();
    let crew = few * (many / few).powf(along);
    let share = match class {
        ShipClass::Liner => 0.5,
        _ if class.is_civilian() => 0.25,
        _ if class.is_fixed() => 2.0,
        _ => match class.branch() {
            Branch::Carrier => 1.2,
            Branch::Assault => 1.1,
            Branch::Missiles => 0.9,
            Branch::Escort | Branch::Gunnery | Branch::Line | Branch::Watch | Branch::Support => {
                1.0
            }
        },
    };
    (crew * share).round().max(4.0) as u16
}

/// Fewest pairs of hands that can still run a ship: a quarter of a small crew, less than a
/// sixth of a large one.
fn skeleton(people: u32) -> u32 {
    let people = f64::from(people);
    let share = 0.25 - 0.10 * ((people / 100.0).ln() / 20f64.ln()).clamp(0.0, 1.0);
    (people * share).ceil() as u32
}

/// Trades and the share of the crew in each.
const TRADES: [(Role, f64); 4] = [
    (Role::Pilot, 0.10),
    (Role::Gunner, 0.40),
    (Role::Engineer, 0.36),
    (Role::Sensors, 0.14),
];

/// How many of a trade work in a kind of compartment, relative to the others.
fn draw(role: Role, kind: ModuleKind) -> f64 {
    use ModuleKind as K;
    match (role, kind) {
        (Role::Engineer, K::Engineering) => 4.0,
        (Role::Pilot, K::Bridge) | (Role::Gunner, K::Magazine) | (Role::Engineer, K::Hangar) => 3.0,
        (Role::Gunner, K::Quarters) | (Role::Engineer, K::Reactor) | (Role::Sensors, K::Bridge) => {
            2.0
        }
        (Role::Gunner, K::Bridge) => 1.5,
        (Role::Pilot, K::Engineering) | (Role::Engineer | Role::Sensors, K::Quarters) => 1.0,
        _ => 0.0,
    }
}

/// Splits `count` in proportion to `weights`, giving the first ones what does not divide.
fn split(count: u16, weights: &[f64]) -> Vec<u16> {
    let all: f64 = weights.iter().sum();
    if all <= 0.0 {
        return vec![0; weights.len()];
    }
    let exact: Vec<f64> = weights
        .iter()
        .map(|weight| f64::from(count) * weight / all)
        .collect();
    let mut shares: Vec<u16> = exact.iter().map(|share| share.floor() as u16).collect();
    let mut left = count - shares.iter().sum::<u16>();
    let mut order: Vec<usize> = (0..weights.len()).collect();
    order.sort_by(|a, b| exact[*b].fract().total_cmp(&exact[*a].fract()));
    for index in order.into_iter().cycle() {
        if left == 0 {
            break;
        }
        shares[index] += 1;
        left -= 1;
    }
    shares
}

/// Sends everybody to their stations.
pub(super) fn man(ship: &mut ShipSpec) {
    let people = complement(ship);
    let trades: Vec<u16> = if ship.class.is_craft() {
        vec![1, 1, 0, 0]
    } else {
        // Everybody has somebody at every trade, however few they are.
        let shares = TRADES.map(|(_, share)| share);
        let rest = split(people - 4, &shares);
        rest.into_iter().map(|share| share + 1).collect()
    };
    ship.crew.clear();
    for ((role, _), count) in TRADES.into_iter().zip(trades) {
        // Parts of a kind share what one of them would get.
        let weight = |module: &super::spec::ModuleSpec| {
            let alike = ship.modules.iter().filter(|m| m.kind == module.kind);
            draw(role, module.kind) / alike.count().max(1) as f64
        };
        let mut weights: Vec<f64> = ship.modules.iter().map(weight).collect();
        if weights.iter().all(|weight| *weight <= 0.0) {
            weights = (ship.modules.iter())
                .map(|module| f64::from(u8::from(module.kind == ModuleKind::Bridge)))
                .collect();
        }
        let mut squads: Vec<Berths> = split(count, &weights)
            .into_iter()
            .enumerate()
            .filter(|(_, people)| *people > 0)
            .map(|(station, people)| Berths {
                role,
                station,
                people,
            })
            .collect();
        // The first squad of a trade is the one with its officer.
        squads.sort_by_key(|squad| (std::cmp::Reverse(squad.people), squad.station));
        ship.crew.append(&mut squads);
    }
    ship.skeleton = skeleton(ship.complement());
    let engineers: u32 = ship
        .crew
        .iter()
        .filter(|squad| squad.role == Role::Engineer)
        .map(|squad| u32::from(squad.people))
        .sum();
    let size = (ship.length / 13.0).powf(0.75);
    ship.parties = (size.round() as usize).clamp(1, 16).min(engineers as usize);
}

impl ShipSpec {
    /// People aboard when nobody is missing.
    pub fn complement(&self) -> u32 {
        self.crew.iter().map(|squad| u32::from(squad.people)).sum()
    }

    /// Place of each repair party when it has nothing to do: shared among the stations of the
    /// engineers, the main one first.
    pub fn muster(&self, party: usize) -> DVec3 {
        let trade = |squad: &&Berths| squad.role == Role::Engineer;
        let stations: Vec<usize> = (self.crew.iter().filter(trade))
            .map(|squad| squad.station)
            .collect();
        let Some(&station) = stations.get(party % stations.len().max(1)) else {
            return DVec3::ZERO;
        };
        let shape = self.modules[station].shape;
        // Several at one station do not stand on each other.
        let row = (party / stations.len()) as f64;
        shape.center + DVec3::X * shape.half.x * (row * 0.6 - 0.3).min(0.8)
    }
}

const SURNAMES: [&str; 53] = [
    "Rocha",
    "Okafor",
    "Lindqvist",
    "Amaral",
    "Tanaka",
    "Moreau",
    "Siqueira",
    "Haddad",
    "Novak",
    "Prates",
    "Iyer",
    "Castelo",
    "Bjarne",
    "Quispe",
    "Duarte",
    "Zhou",
    "Farias",
    "Mbeki",
    "Ivanova",
    "Teixeira",
    "Kowal",
    "Braga",
    "Nakano",
    "Salgado",
    "Petrov",
    "Lacerda",
    "Adeyemi",
    "Fontes",
    "Rasmus",
    "Vilela",
    "Osei",
    "Marchetti",
    "Pimentel",
    "Sato",
    "Guerra",
    "Halloran",
    "Bastos",
    "Yilmaz",
    "Campos",
    "Dvorak",
    "Nogueira",
    "Achebe",
    "Serrano",
    "Lund",
    "Paiva",
    "Rahman",
    "Torquato",
    "Weiss",
    "Jardim",
    "Maliki",
    "Estrela",
    "Costa",
    "Brandt",
];

/// Everybody at their stations, unhurt.
pub(super) fn muster(
    spec: &ShipSpec,
    id: ShipId,
    team: u8,
) -> (Vec<Squad>, Vec<Officer>, Vec<Party>) {
    let squads: Vec<Squad> = spec
        .crew
        .iter()
        .map(|squad| Squad {
            role: squad.role,
            station: squad.station as u16,
            fit: squad.people,
            wounded: 0,
            dead: 0,
        })
        .collect();
    let officers = Post::of(spec)
        .iter()
        .enumerate()
        .map(|(seat, &post)| Officer {
            // Strides of a prime keep one crew from repeating a name.
            name: SURNAMES[(id.0 * 17 + seat * 7 + usize::from(team) * 29) % SURNAMES.len()].into(),
            post,
            squad: squads
                .iter()
                .position(|squad| squad.role == post.role())
                .unwrap_or(0),
            health: Health::Fit,
        })
        .collect();
    let parties = (0..spec.parties)
        .map(|party| Party {
            position: spec.muster(party),
            job: None,
        })
        .collect();
    (squads, officers, parties)
}

/// Length of the part of a segment that lies inside a box.
fn within(shape: &Box3, from: DVec3, to: DVec3) -> f64 {
    let way = to - from;
    let length = way.length();
    if length < 1e-9 {
        return 0.0;
    }
    shape.intersect(from, way / length).map_or(0.0, |span| {
        (span.exit.min(length) - span.enter.max(0.0)).max(0.0)
    })
}

impl Ship {
    pub fn living(&self) -> u32 {
        self.crew.iter().map(Squad::living).sum()
    }

    pub fn wounded(&self) -> u32 {
        self.crew.iter().map(|squad| u32::from(squad.wounded)).sum()
    }

    pub fn dead(&self) -> u32 {
        self.crew.iter().map(|squad| u32::from(squad.dead)).sum()
    }

    /// Pairs of hands left, the wounded counting half.
    pub fn hands(&self) -> f64 {
        self.crew.iter().map(Squad::hands).sum()
    }

    /// Whether there are enough people to run the ship.
    pub fn is_manned(&self) -> bool {
        self.hands() >= f64::from(self.spec.skeleton)
    }

    /// Hands left in a trade, relative to a whole crew.
    pub fn role_share(&self, role: Role) -> f64 {
        let squads = self.crew.iter().filter(|squad| squad.role == role);
        let (hands, all) = squads.fold((0.0, 0.0), |(hands, all), squad| {
            (hands + squad.hands(), all + f64::from(squad.aboard()))
        });
        if all > 0.0 { hands / all } else { 0.0 }
    }

    /// How well a trade still works. The first losses are covered by whoever is left; what
    /// counts is losing many.
    pub fn role_strength(&self, role: Role) -> f64 {
        1.0 - (1.0 - self.role_share(role)).powf(1.4)
    }

    /// Hurts `hit` people of a squad. Each of them dies with the chance `kills`, and so does
    /// whoever was already wounded.
    pub fn harm(
        &mut self,
        index: usize,
        hit: u32,
        kills: f64,
        rng: &mut Rng,
        events: &mut Vec<Event>,
    ) -> Toll {
        let squad = &mut self.crew[index];
        let living = squad.living();
        let hit = hit.min(living);
        if hit == 0 {
            return Toll::default();
        }
        let share = f64::from(squad.wounded) / f64::from(living);
        let weak = rng
            .binomial(hit, share)
            .clamp(hit.saturating_sub(squad.fit.into()), squad.wounded.into());
        let sound = hit - weak;
        let killed = rng.binomial(sound, kills);
        let toll = Toll {
            dead: (weak + killed) as u16,
            wounded: (sound - killed) as u16,
        };
        squad.fit -= sound as u16;
        squad.wounded = squad.wounded - weak as u16 + toll.wounded;
        squad.dead += toll.dead;
        let nobody = squad.living() == 0;
        let ship = self.id;
        events.push(Event::CrewHurt {
            ship,
            squad: index,
            toll,
        });
        let struck = f64::from(hit) / f64::from(living);
        let deadly = f64::from(toll.dead) / f64::from(hit);
        for (place, officer) in self.officers.iter_mut().enumerate() {
            if officer.squad != index || officer.health == Health::Dead {
                continue;
            }
            if !nobody && !rng.chance(struck) {
                continue;
            }
            let dies = nobody || officer.health == Health::Wounded || rng.chance(deadly);
            // An officer is one of the people counted above.
            officer.health = match dies {
                true if toll.dead > 0 => Health::Dead,
                false if toll.wounded > 0 => Health::Wounded,
                _ => continue,
            };
            events.push(Event::OfficerHurt {
                ship,
                officer: place,
                health: officer.health,
            });
        }
        toll
    }

    /// Hurts each person of a squad with the same chance.
    pub(super) fn harm_each(
        &mut self,
        index: usize,
        chance: f64,
        rng: &mut Rng,
        events: &mut Vec<Event>,
    ) {
        let hit = rng.binomial(self.crew[index].living(), chance);
        self.harm(index, hit, 0.0, rng, events);
    }

    /// People in each repair party.
    fn party_size(&self) -> u32 {
        let engineers = self.crew.iter().filter(|s| s.role == Role::Engineer);
        let living: u32 = engineers.map(Squad::living).sum();
        // Most of them stay with the machines they look after.
        living.div_ceil(self.parties.len().max(1) as u32 * 3)
    }

    fn engineers(&self) -> Option<usize> {
        let squads = self.crew.iter().enumerate();
        squads
            .filter(|(_, squad)| squad.role == Role::Engineer && squad.living() > 0)
            .max_by_key(|(index, squad)| (squad.living(), std::cmp::Reverse(*index)))
            .map(|(index, _)| index)
    }

    /// Harms whoever a shot or a splinter meets on its way through the hull, and tells how
    /// many of each squad.
    pub(super) fn sweep(
        &mut self,
        (from, to): (DVec3, DVec3),
        radius: f64,
        kills: f64,
        rng: &mut Rng,
        events: &mut Vec<Event>,
    ) -> Vec<(usize, Toll)> {
        let reach = radius + BODY_RADIUS;
        let mut tolls = Vec::new();
        for index in 0..self.crew.len() {
            let squad = self.crew[index];
            if squad.living() == 0 {
                continue;
            }
            let shape = self.spec.modules[usize::from(squad.station)].shape;
            let path = within(&shape, from, to);
            if path <= 0.0 {
                continue;
            }
            // The room the shot sweeps, out of the room there is.
            let swept = std::f64::consts::PI * reach * reach * path;
            let room = 8.0 * shape.half.x * shape.half.y * shape.half.z;
            let hit = rng.binomial(squad.living(), (swept / room).min(MOST_AT_ONCE));
            let toll = self.harm(index, hit, kills, rng, events);
            if !toll.is_empty() {
                tolls.push((index, toll));
            }
        }
        for party in 0..self.parties.len() {
            let place = self.parties[party].position;
            let away = self.parties[party].job.is_some();
            let (_, distance) = closest_approach(from - place, to - place);
            if !away || distance > reach + PARTY_RADIUS {
                continue;
            }
            let Some(index) = self.engineers() else { break };
            let share = (reach / (reach + PARTY_RADIUS)).powi(2);
            let hit = rng.binomial(self.party_size(), share);
            let toll = self.harm(index, hit, kills, rng, events);
            if !toll.is_empty() {
                tolls.push((index, toll));
            }
        }
        tolls
    }

    /// Harms whoever works in a part when a share of it is ruined.
    pub(super) fn crush(
        &mut self,
        module: usize,
        ruined: f64,
        rng: &mut Rng,
        events: &mut Vec<Event>,
    ) {
        /// People caught when a whole compartment goes, and how many of them die.
        const CAUGHT: f64 = 0.3;
        const KILLED: f64 = 0.5;
        for index in 0..self.crew.len() {
            if usize::from(self.crew[index].station) == module {
                let hit = rng.binomial(self.crew[index].living(), ruined * CAUGHT);
                self.harm(index, hit, KILLED, rng, events);
            }
        }
    }

    /// Harms people in a compartment on fire.
    pub(super) fn scorch(
        &mut self,
        module: usize,
        chance: f64,
        rng: &mut Rng,
        events: &mut Vec<Event>,
    ) {
        for index in 0..self.crew.len() {
            if usize::from(self.crew[index].station) == module {
                self.harm_each(index, chance, rng, events);
            }
        }
        let there = self
            .parties
            .iter()
            .filter(|party| party.job == Some(module) && self.is_at(party.position, module));
        let exposed = there.count() as u32 * self.party_size();
        if let Some(index) = self.engineers()
            && exposed > 0
        {
            let hit = rng.binomial(exposed, chance);
            self.harm(index, hit, 0.0, rng, events);
        }
    }

    /// Puts others at a helm nobody is left to take. False when there is nobody to send.
    pub(super) fn relieve_helm(&mut self) -> bool {
        let pilots = |squad: &Squad| squad.role == Role::Pilot;
        let Some(helm) = self.crew.iter().position(pilots) else {
            return false;
        };
        if self
            .crew
            .iter()
            .any(|squad| pilots(squad) && squad.living() > 0)
        {
            return true;
        }
        let watch = self.crew[helm].dead.div_ceil(4).max(1);
        let others = |pick: fn(&Squad) -> u16| {
            let squads = self.crew.iter().enumerate();
            squads
                .filter(|(_, squad)| !pilots(squad) && pick(squad) > 0)
                .max_by_key(|(index, squad)| (pick(squad), std::cmp::Reverse(*index)))
                .map(|(index, _)| index)
        };
        if let Some(from) = others(|squad| squad.fit) {
            let sent = watch.min(self.crew[from].fit);
            self.crew[from].fit -= sent;
            self.crew[helm].fit += sent;
        } else if let Some(from) = others(|squad| squad.wounded) {
            let sent = watch.min(self.crew[from].wounded);
            self.crew[from].wounded -= sent;
            self.crew[helm].wounded += sent;
        } else {
            return false;
        }
        true
    }

    /// Leaves nobody of a trade alive.
    #[cfg(test)]
    pub fn lose(&mut self, role: Role) {
        for squad in self.crew.iter_mut().filter(|squad| squad.role == role) {
            squad.dead = squad.aboard() as u16;
            (squad.fit, squad.wounded) = (0, 0);
        }
    }

    /// Leaves nobody aboard alive.
    #[cfg(test)]
    pub fn abandon(&mut self) {
        for (role, _) in TRADES {
            self.lose(role);
        }
    }

    /// Everybody well again, as a hangar leaves them.
    pub(super) fn heal(&mut self) {
        for squad in &mut self.crew {
            squad.fit = squad.aboard() as u16;
            (squad.wounded, squad.dead) = (0, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::spec::spec;
    use super::*;
    use std::sync::Arc;

    fn ship(class: ShipClass) -> Ship {
        let spec = Arc::new(spec(class).clone());
        Ship::new(ShipId(0), spec, "Teste".into(), 0, DVec3::ZERO)
    }

    /// Kills a share of every squad.
    fn thin(ship: &mut Ship, share: f64) {
        for squad in &mut ship.crew {
            let lost = (f64::from(squad.fit) * share).round() as u16;
            squad.fit -= lost;
            squad.dead += lost;
        }
    }

    #[test]
    fn larger_ships_carry_many_more_people() {
        let people = |class| spec(class).complement();
        assert_eq!(people(ShipClass::Petrel), 2);
        assert_eq!(people(ShipClass::Bering), 16);
        assert!((20..30).contains(&people(ShipClass::Gibraltar)));
        assert!((450..650).contains(&people(ShipClass::Atlantic)));
        for class in ShipClass::EVERY {
            let ship = spec(class);
            let least = f64::from(ship.skeleton) / f64::from(ship.complement());
            assert!((0.14..=0.5).contains(&least), "{class:?} needs {least}");
            assert!(
                ship.parties > 0 || class.is_craft(),
                "{class:?} mends nothing"
            );
        }
    }

    #[test]
    fn nobody_is_lost_or_made_up_when_people_are_counted() {
        let mut rng = Rng::new(5);
        for class in [ShipClass::Sif, ShipClass::Gibraltar, ShipClass::Atlantic] {
            let mut ship = ship(class);
            let all = ship.spec.complement();
            for round in 0..400u32 {
                let squad = rng.index(ship.crew.len());
                let (hit, kills) = (rng.index(9) as u32, f64::from(round % 3) * 0.5);
                let before = ship.crew[squad];
                let toll = ship.harm(squad, hit, kills, &mut rng, &mut Vec::new());
                let after = ship.crew[squad];
                assert_eq!(after.aboard(), before.aboard());
                assert_eq!(after.dead - before.dead, toll.dead);
                assert!(u32::from(toll.dead + toll.wounded) <= hit.min(before.living()));
                assert_eq!(ship.living() + ship.dead(), all);
            }
            let fallen = ship.officers.iter().filter(|o| o.health == Health::Dead);
            assert!(fallen.count() as u32 <= ship.dead());
        }
    }

    #[test]
    fn a_few_losses_barely_show_and_many_do() {
        let mut ship = ship(ShipClass::Atlantic);
        let whole = ship.fire_control();
        thin(&mut ship, 0.05);
        assert!(ship.fire_control() > whole * 0.97);
        thin(&mut ship, 0.45);
        assert!(ship.fire_control() < whole * 0.85);
        assert!(ship.is_effective());
        thin(&mut ship, 0.75);
        assert!(ship.living() > 0 && !ship.is_manned() && !ship.is_effective());
        assert_eq!(ship.fate(), super::super::mission::Fate::CrewLost);
    }

    #[test]
    fn a_shot_only_meets_the_people_on_its_way() {
        let mut ship = ship(ShipClass::Atlantic);
        let bridge = ship
            .spec
            .modules_of(ModuleKind::Bridge)
            .next()
            .expect("bridge");
        let at = ship.spec.modules[bridge].shape.center;
        let mut events = Vec::new();
        let line = (at + DVec3::Y * 60.0, at - DVec3::Y * 60.0);
        let tolls = ship.sweep(line, 1.0, 1.0, &mut Rng::new(2), &mut events);
        assert!(!tolls.is_empty() && !events.is_empty());
        for (squad, toll) in tolls {
            assert_eq!(usize::from(ship.crew[squad].station), bridge);
            assert!(toll.dead > 0 && toll.wounded == 0);
        }
        // A bridge holds many more than one shot can reach.
        assert!(ship.dead() * 10 < ship.spec.complement());
        let wide = (at + DVec3::X * 90.0, at + DVec3::new(90.0, 0.0, 90.0));
        let missed = ship.sweep(wide, 1.0, 1.0, &mut Rng::new(2), &mut events);
        assert_eq!(missed, []);
    }

    #[test]
    fn a_ruined_compartment_takes_many_of_its_people() {
        let mut ship = ship(ShipClass::Panthalassa);
        let quarters = ship.spec.modules_of(ModuleKind::Quarters).next();
        let quarters = quarters.expect("quarters");
        let inside = |ship: &Ship| -> u32 {
            let squads = ship.crew.iter();
            let here = squads.filter(|squad| usize::from(squad.station) == quarters);
            here.map(|squad| u32::from(squad.fit)).sum()
        };
        let before = inside(&ship);
        ship.damage_module(quarters, 1e6, &mut Rng::new(3), &mut Vec::new());
        let left = f64::from(inside(&ship)) / f64::from(before);
        assert!((0.6..0.8).contains(&left), "{left} unhurt");
        assert_eq!(before - inside(&ship), ship.dead() + ship.wounded());
    }

    #[test]
    fn whoever_goes_out_to_mend_can_be_hit_there() {
        let mut ship = ship(ShipClass::Atlantic);
        let sensors = ship
            .spec
            .modules_of(ModuleKind::Sensors)
            .next()
            .expect("sensors");
        let place = ship.spec.modules[sensors].shape.center;
        let line = (place - DVec3::X * 20.0, place + DVec3::X * 20.0);
        let hurt = |ship: &mut Ship| {
            (0..40).any(|seed| {
                let tolls = ship.sweep(line, 1.0, 1.0, &mut Rng::new(seed), &mut Vec::new());
                tolls
                    .iter()
                    .any(|(squad, _)| ship.crew[*squad].role == Role::Engineer)
            })
        };
        assert!(!hurt(&mut ship));
        ship.parties[0] = Party {
            position: place,
            job: Some(sensors),
        };
        assert!(hurt(&mut ship));
    }

    #[test]
    fn the_last_people_of_a_squad_take_their_officer_with_them() {
        let mut ship = ship(ShipClass::Gibraltar);
        let mut events = Vec::new();
        let chief = ship.officers.iter().position(|o| o.post == Post::Gunnery);
        let chief = chief.expect("chief");
        let squad = ship.officers[chief].squad;
        ship.harm(squad, 1_000, 1.0, &mut Rng::new(1), &mut events);
        assert_eq!(ship.officers[chief].health, Health::Dead);
        assert!(
            events.iter().any(
                |event| matches!(event, Event::OfficerHurt { officer, .. } if *officer == chief)
            )
        );
    }
}
