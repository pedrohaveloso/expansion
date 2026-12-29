//! Where ships are drawn: compartments, armour, weapons and stores of every class.

mod decks;
mod earth;
mod giants;
mod saturn;
mod train;
mod venus;

use super::arms::{Arsenal, Cannon, Method, Missile, Rail, Special};
use super::fit::Fit;
use super::math::Box3;
use super::passages::Passages;
use super::signature;
use super::spec::{Faction, HullVolume, ModuleKind, ModuleSpec, Mount, ShipClass, ShipSpec};
use bevy::math::DVec3;
use std::sync::LazyLock;

/// Missile crews do little else: they load faster than the others.
const DRILL: f64 = 0.82;
/// Engines, thrusters and tanks of the current generation, relative to what the drawings say.
const THRUST: f64 = 1.35;
const THRUSTERS: f64 = 2.4;
const PROPELLANT: f64 = 1.25;

pub(super) fn draw(class: ShipClass) -> ShipSpec {
    let common = special(class).map(|(weapon, _)| weapon);
    draw_with(class, signature::special(class).or(common))
}

/// Weapons a class would have if none had been made for it.
pub(super) fn common(class: ShipClass) -> Arsenal {
    static DRAWN: LazyLock<Vec<Arsenal>> = LazyLock::new(|| {
        let arms = ShipClass::EVERY.map(|class| Arsenal {
            special: special(class).map(|(weapon, _)| weapon),
            ..drawing(class).arms
        });
        arms.into()
    });
    DRAWN[class as usize]
}

/// The drawing with another weapon where its special one goes, or with the cannons that stood
/// there. Ships without such a place ignore it.
pub(super) fn draw_with(class: ShipClass, wanted: Option<Special>) -> ShipSpec {
    let mut ship = drawing(class);
    super::crew::man(&mut ship);
    // A station only turns.
    if !class.is_fixed() {
        ship.cruise_g *= THRUST;
        ship.max_g *= THRUST;
        ship.strafe_g *= THRUSTERS;
        ship.delta_v *= PROPELLANT;
    }
    if class.branch() == super::spec::Branch::Missiles {
        ship.tube_reload *= DRILL;
    }
    seat_guns(&mut ship);
    match (special(class), wanted) {
        (Some((_, places)), Some(weapon)) => ship.refit(weapon, places),
        (Some(_), None) => {}
        (None, _) => decks::pods(&mut ship),
    }
    // Big hulls are easier to see and need more to hide behind.
    ship.passages = Passages::of(&ship.hull);
    if !class.is_craft() {
        let share = match class.branch() {
            super::spec::Branch::Escort | super::spec::Branch::Carrier => 1.25,
            _ => 1.0,
        };
        ship.decoys = ((5.0 + ship.length / 8.0) * share).round() as u32;
    }
    ship.mass = super::fit::laden(&ship);
    arm(&mut ship);
    ship
}

/// Puts in place what was made for this class. The mount stays the same, so a gun that asks
/// more of it fires less often.
fn arm(ship: &mut ShipSpec) {
    if let Some(rail) = signature::rail(ship.class) {
        Fit::mount_rail(ship, rail);
    }
    if let Some(cannon) = signature::cannon(ship.class) {
        Fit::mount_cannon(ship, cannon);
    }
    if let Some(missile) = signature::missile(ship.class) {
        let room = f64::from(ship.torpedoes) * ship.arms.missile.spec().bulk;
        ship.torpedoes = (room / missile.spec().bulk).round() as u32;
        ship.arms.missile = missile;
    }
}

/// Mounts that the drawings left too deep in the plating: class, defence cannon and metres to
/// lift it by. `hulls::tests` measures them against the finished models.
const BURIED: &[(ShipClass, &[usize], f64)] = &[
    (ShipClass::Adriatic, &[8, 9], 0.8),
    (ShipClass::Atlantic, &[12, 13], 1.1),
    (ShipClass::Freyja, &[0], 0.8),
    (ShipClass::Aphrodite, &[8, 9], 1.1),
    (ShipClass::Hecate, &[4, 5], 0.8),
    (ShipClass::Lavinia, &[5, 6], 0.8),
    (ShipClass::Eistla, &[0, 1, 2, 3], 0.7),
    (ShipClass::Ovda, &[10, 11], 1.2),
    (ShipClass::Epimetheus, &[15, 16], 1.1),
    (ShipClass::Skathi, &[4, 5], 0.7),
    (ShipClass::Fornjot, &[2, 3, 4, 5, 7, 8], 0.9),
    (ShipClass::Iapetus, &[0, 1], 0.8),
    (ShipClass::Albiorix, &[0, 1, 2, 3], 0.9),
    (ShipClass::Titan, &[0, 1, 6, 7, 8, 9], 0.8),
    (ShipClass::Hati, &[0, 1], 0.9),
    (ShipClass::Depot, &[7, 11], 0.9),
    (ShipClass::Vesta, &[0, 1, 2, 3, 4, 5, 6, 7], 0.9),
    (ShipClass::Farbauti, &[8, 9], 1.0),
];

/// The same for railgun turrets.
const SUNKEN: &[(ShipClass, f64)] = &[
    (ShipClass::Ross, 1.6),
    (ShipClass::Ymir, 1.3),
    (ShipClass::Bergelmir, 1.1),
];

fn seat_guns(ship: &mut ShipSpec) {
    for (class, guns, lift) in BURIED {
        if *class == ship.class {
            for &gun in *guns {
                let mount = &mut ship.pdcs[gun];
                let shift = mount.axis * *lift;
                mount.position += shift;
                ship.modules[mount.module].shape.center += shift;
            }
        }
    }
    for (class, lift) in SUNKEN {
        if *class == ship.class {
            for mount in ship.railguns.iter_mut().filter(|mount| mount.is_turret()) {
                let shift = DVec3::Y * mount.position.y.signum() * *lift;
                mount.position += shift;
                ship.modules[mount.module].shape.center += shift;
            }
        }
    }
}

/// Special weapon of a class and the defence cannons it takes the place of. Light escorts and
/// most missile boats go without: they have neither the reactor nor the deck for one.
#[expect(
    clippy::match_same_arms,
    reason = "a table read ship by ship, where two of them may agree"
)]
fn special(class: ShipClass) -> Option<(Special, &'static [usize])> {
    use ShipClass as C;
    use Special::{
        Abrolho, Caravela, Chiado, Chuvisco, Clava, Enxame, Estatica, Farol, Granizo, Macarico,
        Ourico, Pilao, Prisma, Trovao, Veu,
    };
    let found: (Special, &'static [usize]) = match class {
        // Nobody passes a strait the Coalition has mined.
        C::Hormuz => (Ourico, &[11, 13]),
        C::Baltic => (Ourico, &[6]),
        C::Coral => (Ourico, &[4, 9]),
        C::Malacca => (Farol, &[10, 11]),
        C::Sunda => (Farol, &[5, 13]),
        C::Tasman => (Farol, &[4, 5, 11, 12]),
        C::Sargasso => (Farol, &[8, 9]),
        C::Pacific => (Farol, &[13, 14]),
        C::Arctic => (Farol, &[8, 9]),
        C::Labrador => (Farol, &[10, 11]),
        C::Mediterranean => (Farol, &[14, 15]),
        C::Marmara => (Trovao, &[5, 6]),
        C::Austral => (Trovao, &[9, 10]),
        C::Adriatic => (Trovao, &[8, 9]),
        C::Caribbean => (Trovao, &[6, 7]),
        C::Atlantic => (Trovao, &[12, 13]),
        C::Panama => (Trovao, &[1, 3]),
        C::Bengal => (Trovao, &[6, 7]),
        C::Weddell => (Trovao, &[8, 9]),
        C::Barents => (Trovao, &[10, 11]),
        C::Kiel => (Granizo, &[4]),
        C::Dardanelles => (Granizo, &[6, 7]),
        C::Suez => (Granizo, &[6, 7]),
        C::Ross => (Granizo, &[8, 9]),
        // The Directorate sees first, and burns what it sees.
        C::Aino => (Prisma, &[2, 3]),
        C::Atalanta => (Prisma, &[8, 9]),
        C::Sekhmet => (Prisma, &[8, 9]),
        C::Aphrodite => (Prisma, &[10, 11]),
        C::Fortuna => (Prisma, &[6, 7]),
        C::Lada => (Prisma, &[10, 11]),
        C::Guinevere => (Prisma, &[4, 5]),
        C::Danu => (Prisma, &[2, 3]),
        C::Ishtar => (Prisma, &[6, 7]),
        C::Juno => (Prisma, &[6, 7]),
        C::Vesta => (Prisma, &[8, 9]),
        C::Leda => (Caravela, &[6, 7]),
        C::Sedna => (Caravela, &[6, 7]),
        C::Lakshmi => (Clava, &[1, 3]),
        C::Ovda => (Clava, &[12, 13]),
        C::Hathor => (Clava, &[0, 1]),
        C::Ozza => (Clava, &[8, 9]),
        C::Nike => (Clava, &[4, 5]),
        C::Atla => (Clava, &[8, 9]),
        C::Gula => (Enxame, &[4]),
        C::Maat => (Enxame, &[6]),
        C::Anat => (Enxame, &[6, 7]),
        C::Niobe => (Enxame, &[8, 9]),
        C::Theia => (Enxame, &[8, 9]),
        // The Front points its tools at people.
        C::Siarnaq => (Macarico, &[6, 7]),
        C::Ijiraq => (Macarico, &[4, 7]),
        C::Hati => (Macarico, &[2, 3]),
        C::Skoll => (Macarico, &[0]),
        C::Bergelmir => (Macarico, &[0, 3]),
        C::Polydeuces => (Macarico, &[3, 7]),
        C::Janus => (Macarico, &[12, 13]),
        C::Epimetheus => (Macarico, &[14]),
        C::Hyrrokkin => (Macarico, &[4, 7]),
        C::Telesto => (Abrolho, &[7]),
        C::Calypso => (Abrolho, &[6, 9]),
        C::Paaliaq => (Abrolho, &[4, 5]),
        C::Iapetus => (Abrolho, &[6, 7]),
        C::Ymir => (Abrolho, &[10, 11]),
        C::Narvi => (Pilao, &[3, 4]),
        C::Fornjot => (Macarico, &[9, 10]),
        C::Titan => (Pilao, &[2, 3]),
        C::Surtur => (Pilao, &[12, 13]),
        C::Mimas => (Pilao, &[3, 7]),
        C::Bestla => (Pilao, &[4, 5]),
        C::Thrymr => (Pilao, &[11, 12]),
        C::Aegir => (Pilao, &[12, 13]),
        C::Depot => (Pilao, &[0, 1]),
        C::Tyrrhenian => (Estatica, &[0, 1]),
        C::Metis => (Veu, &[0, 1]),
        C::Tarqeq => (Chiado, &[0, 1]),
        C::Farbauti => (Macarico, &[10]),
        C::Hyperion => (Abrolho, &[5]),
        C::Erriapus => (Macarico, &[4, 5]),
        C::Fenrir => (Macarico, &[11, 12]),
        C::Loge => (Chuvisco, &[2]),
        // Giants carry more of the same: there is room.
        C::Arafura => (Farol, &[0, 6]),
        C::Celebes | C::Mirovia | C::Biscay => (Farol, &[0, 1]),
        C::Okhotsk => (Farol, &[0, 1, 14, 15]),
        C::Beaufort => (Trovao, &[4, 5, 6, 7]),
        C::Levantine | C::Panthalassa => (Trovao, &[0, 1, 2, 3]),
        C::Laptev => (Trovao, &[0, 1]),
        C::Amundsen | C::Rheic => (Granizo, &[0, 1, 2, 3]),
        C::Penthesilea => (Prisma, &[0, 9]),
        C::Asteria | C::Parvati | C::Louhi | C::Tahmina | C::Moira => (Prisma, &[0, 1]),
        C::Devana => (Clava, &[0, 4]),
        C::Lachesis => (Clava, &[0, 1]),
        C::Atropos | C::Nemesis => (Clava, &[0, 1, 2, 3]),
        C::Ulfrun => (Enxame, &[2, 3]),
        C::Aegaeon | C::Eggther | C::Jarnsaxa => (Macarico, &[0, 1]),
        C::Geirrod | C::Thiazzi | C::Bebhionn => (Pilao, &[0, 1]),
        C::Alvaldi => (Pilao, &[0, 3]),
        C::Gridr | C::Skrymir => (Pilao, &[2, 3]),
        C::Beli | C::Mundilfari => (Abrolho, &[0, 1]),
        _ => return None,
    };
    Some(found)
}

/// Degrees a special weapon turns away from the way its ring faces.
const SWEEP: f64 = 105.0;

impl ShipSpec {
    /// Puts a special weapon where some of the defence cannons stood.
    fn refit(&mut self, weapon: Special, places: &[usize]) {
        self.arms.special = Some(weapon);
        let laid = matches!(weapon.spec().method, Method::Mines(_));
        let scale = (self.length / 90.0).clamp(0.8, 1.7);
        // What is meant for ships has to turn to the bow, whatever way the ring leaned.
        let hunts = matches!(
            weapon.spec().method,
            Method::Howitzer | Method::Rockets | Method::Coilgun
        );
        for &place in places {
            let mut mount = self.pdcs[place];
            if hunts {
                mount.axis = mount.axis.with_z(0.0).normalize_or(DVec3::Y);
            }
            self.modules[mount.module].kind = ModuleKind::Special;
            let mount = Mount {
                arc: SWEEP.to_radians(),
                reach: 4.4 * scale,
                scale,
                ..mount
            };
            let lift = if laid { 0.0 } else { self.pedestal(&mount) };
            let shift = mount.axis * lift;
            self.modules[mount.module].shape.center += shift;
            self.specials.push(Mount {
                position: mount.position + shift,
                ..mount
            });
        }
        let mut index = 0;
        self.pdcs.retain(|_| {
            index += 1;
            !places.contains(&(index - 1))
        });
    }

    /// How far off the hull a weapon has to stand to shoot over its own bow, in metres. The
    /// ones that never could stay low and serve the flank.
    fn pedestal(&self, mount: &Mount) -> f64 {
        const STEP: f64 = 0.4;
        (0..=20)
            .map(|step| f64::from(step) * STEP)
            .find(|lift| {
                let raised = Mount {
                    position: mount.position + mount.axis * *lift,
                    ..*mount
                };
                let level = raised.axis.angle_between(DVec3::NEG_Z) <= raised.arc;
                // Guns apart from the keel converge: closer targets are a little off the bow.
                let near = (DVec3::NEG_Z * 2_200.0 - raised.position).normalize();
                level
                    && [DVec3::NEG_Z, near]
                        .iter()
                        .all(|way| !self.is_in_the_way(&raised, *way))
            })
            .unwrap_or(2.0 * STEP)
    }

    /// Fixed pod of a small craft.
    fn add_special(&mut self, position: DVec3, axis: DVec3, arc: f64) {
        self.modules.push(ModuleSpec {
            kind: ModuleKind::Special,
            shape: Box3::new(position, DVec3::new(0.5, 0.5, 1.6)),
        });
        self.specials.push(Mount {
            module: self.modules.len() - 1,
            position,
            axis,
            arc: arc.to_radians(),
            reach: 2.0,
            scale: 0.45,
        });
    }

    /// Fills the hangars.
    fn carrying(mut self, count: usize) -> Self {
        self.wing = count;
        self
    }
}

fn drawing(class: ShipClass) -> ShipSpec {
    match class {
        ShipClass::Gibraltar => earth::gibraltar(),
        ShipClass::Adriatic => earth::adriatic(),
        ShipClass::Bosporus => earth::bosporus(),
        ShipClass::Atlantic => earth::atlantic(),
        ShipClass::Bering => earth::bering(),
        ShipClass::Magellan => earth::magellan(),
        ShipClass::Hormuz => earth::hormuz(),
        ShipClass::Indian => earth::indian(),
        ShipClass::Dover => earth::dover(),
        ShipClass::Skagerrak => earth::skagerrak(),
        ShipClass::Cook => earth::cook(),
        ShipClass::Malacca => earth::malacca(),
        ShipClass::Sunda => earth::sunda(),
        ShipClass::Tasman => earth::tasman(),
        ShipClass::Bass => earth::bass(),
        ShipClass::Torres => earth::torres(),
        ShipClass::Drake => earth::drake(),
        ShipClass::Marmara => earth::marmara(),
        ShipClass::Caspian => earth::caspian(),
        ShipClass::Austral => earth::austral(),
        ShipClass::Palk => earth::palk(),
        ShipClass::Corinth => earth::corinth(),
        ShipClass::Bahama => earth::bahama(),
        ShipClass::Andaman => earth::andaman(),
        ShipClass::Coral => earth::coral(),
        ShipClass::Sargasso => earth::sargasso(),
        ShipClass::Pacific => earth::pacific(),
        ShipClass::Baltic => earth::baltic(),
        ShipClass::Aegean => earth::aegean(),
        ShipClass::Ionian => earth::ionian(),
        ShipClass::Caribbean => earth::caribbean(),
        ShipClass::Arctic => earth::arctic(),
        ShipClass::Kiel => earth::kiel(),
        ShipClass::Dardanelles => earth::dardanelles(),
        ShipClass::Suez => earth::suez(),
        ShipClass::Panama => earth::panama(),
        ShipClass::Bengal => earth::bengal(),
        ShipClass::Weddell => earth::weddell(),
        ShipClass::Ross => earth::ross(),
        ShipClass::Barents => earth::barents(),
        ShipClass::Artemis => venus::artemis(),
        ShipClass::Danu => venus::danu(),
        ShipClass::Akna => venus::akna(),
        ShipClass::Ishtar => venus::ishtar(),
        ShipClass::Sif => venus::sif(),
        ShipClass::Freyja => venus::freyja(),
        ShipClass::Themis => venus::themis(),
        ShipClass::Lakshmi => venus::lakshmi(),
        ShipClass::Dali => venus::dali(),
        ShipClass::Leda => venus::leda(),
        ShipClass::Ushas => venus::ushas(),
        ShipClass::Aino => venus::aino(),
        ShipClass::Niobe => venus::niobe(),
        ShipClass::Atalanta => venus::atalanta(),
        ShipClass::Rusalka => venus::rusalka(),
        ShipClass::Nokomis => venus::nokomis(),
        ShipClass::Diana => venus::diana(),
        ShipClass::Latona => venus::latona(),
        ShipClass::Sekhmet => venus::sekhmet(),
        ShipClass::Aphrodite => venus::aphrodite(),
        ShipClass::Kali => venus::kali(),
        ShipClass::Innini => venus::innini(),
        ShipClass::Hecate => venus::hecate(),
        ShipClass::Lavinia => venus::lavinia(),
        ShipClass::Sedna => venus::sedna(),
        ShipClass::Fortuna => venus::fortuna(),
        ShipClass::Tellus => venus::tellus(),
        ShipClass::Lada => venus::lada(),
        ShipClass::Eistla => venus::eistla(),
        ShipClass::Thetis => venus::thetis(),
        ShipClass::Guinevere => venus::guinevere(),
        ShipClass::Ovda => venus::ovda(),
        ShipClass::Gula => venus::gula(),
        ShipClass::Maat => venus::maat(),
        ShipClass::Anat => venus::anat(),
        ShipClass::Hathor => venus::hathor(),
        ShipClass::Ozza => venus::ozza(),
        ShipClass::Theia => venus::theia(),
        ShipClass::Nike => venus::nike(),
        ShipClass::Atla => venus::atla(),
        ShipClass::Prometheus => saturn::prometheus(),
        ShipClass::Iapetus => saturn::iapetus(),
        ShipClass::Daphnis => saturn::daphnis(),
        ShipClass::Titan => saturn::titan(),
        ShipClass::Hauler => saturn::hauler(),
        ShipClass::Depot => saturn::depot(),
        ShipClass::Pan => saturn::pan(),
        ShipClass::Mimas => saturn::mimas(),
        ShipClass::Hyperion => saturn::hyperion(),
        ShipClass::Enceladus => saturn::enceladus(),
        ShipClass::Atlas => saturn::atlas(),
        ShipClass::Telesto => saturn::telesto(),
        ShipClass::Helene => saturn::helene(),
        ShipClass::Polydeuces => saturn::polydeuces(),
        ShipClass::Calypso => saturn::calypso(),
        ShipClass::Janus => saturn::janus(),
        ShipClass::Epimetheus => saturn::epimetheus(),
        ShipClass::Methone => saturn::methone(),
        ShipClass::Anthe => saturn::anthe(),
        ShipClass::Pallene => saturn::pallene(),
        ShipClass::Narvi => saturn::narvi(),
        ShipClass::Kiviuq => saturn::kiviuq(),
        ShipClass::Skathi => saturn::skathi(),
        ShipClass::Fornjot => saturn::fornjot(),
        ShipClass::Paaliaq => saturn::paaliaq(),
        ShipClass::Tarvos => saturn::tarvos(),
        ShipClass::Ymir => saturn::ymir(),
        ShipClass::Fenrir => saturn::fenrir(),
        ShipClass::Pandora => saturn::pandora(),
        ShipClass::Albiorix => saturn::albiorix(),
        ShipClass::Siarnaq => saturn::siarnaq(),
        ShipClass::Erriapus => saturn::erriapus(),
        ShipClass::Dione => saturn::dione(),
        ShipClass::Ijiraq => saturn::ijiraq(),
        ShipClass::Surtur => saturn::surtur(),
        ShipClass::Loge => saturn::loge(),
        ShipClass::Hati => saturn::hati(),
        ShipClass::Skoll => saturn::skoll(),
        ShipClass::Bestla => saturn::bestla(),
        ShipClass::Bergelmir => saturn::bergelmir(),
        ShipClass::Thrymr => saturn::thrymr(),
        ShipClass::Aegir => saturn::aegir(),
        ShipClass::Labrador => decks::labrador(),
        ShipClass::Mediterranean => decks::mediterranean(),
        ShipClass::Juno => decks::juno(),
        ShipClass::Vesta => decks::vesta(),
        ShipClass::Farbauti => decks::farbauti(),
        ShipClass::Hyrrokkin => decks::hyrrokkin(),
        ShipClass::Tyrrhenian => train::tyrrhenian(),
        ShipClass::Hudson => train::hudson(),
        ShipClass::Metis => train::metis(),
        ShipClass::Hestia => train::hestia(),
        ShipClass::Tarqeq => train::tarqeq(),
        ShipClass::Suttung => train::suttung(),
        ShipClass::Tanker => train::tanker(),
        ShipClass::Liner => train::liner(),
        ShipClass::Station => train::station(),
        ShipClass::Petrel => decks::petrel(),
        ShipClass::Harpy => decks::harpy(),
        ShipClass::Tick => decks::tick(),
        ShipClass::Swallow => decks::swallow(),
        ShipClass::Sylph => decks::sylph(),
        ShipClass::Hornet => decks::hornet(),
        ShipClass::Albatross => decks::albatross(),
        ShipClass::Erinys => decks::erinys(),
        ShipClass::Beetle => decks::beetle(),
        ShipClass::Celebes => giants::earth::celebes(),
        ShipClass::Okhotsk => giants::earth::okhotsk(),
        ShipClass::Beaufort => giants::earth::beaufort(),
        ShipClass::Laptev => giants::earth::laptev(),
        ShipClass::Arafura => giants::earth::arafura(),
        ShipClass::Mirovia => giants::earth::mirovia(),
        ShipClass::Levantine => giants::earth::levantine(),
        ShipClass::Panthalassa => giants::earth::panthalassa(),
        ShipClass::Amundsen => giants::earth::amundsen(),
        ShipClass::Rheic => giants::earth::rheic(),
        ShipClass::Biscay => giants::earth::biscay(),
        ShipClass::Asteria => giants::venus::asteria(),
        ShipClass::Penthesilea => giants::venus::penthesilea(),
        ShipClass::Devana => giants::venus::devana(),
        ShipClass::Parvati => giants::venus::parvati(),
        ShipClass::Louhi => giants::venus::louhi(),
        ShipClass::Tahmina => giants::venus::tahmina(),
        ShipClass::Lachesis => giants::venus::lachesis(),
        ShipClass::Atropos => giants::venus::atropos(),
        ShipClass::Ulfrun => giants::venus::ulfrun(),
        ShipClass::Nemesis => giants::venus::nemesis(),
        ShipClass::Moira => giants::venus::moira(),
        ShipClass::Aegaeon => giants::saturn::aegaeon(),
        ShipClass::Eggther => giants::saturn::eggther(),
        ShipClass::Geirrod => giants::saturn::geirrod(),
        ShipClass::Thiazzi => giants::saturn::thiazzi(),
        ShipClass::Beli => giants::saturn::beli(),
        ShipClass::Mundilfari => giants::saturn::mundilfari(),
        ShipClass::Bebhionn => giants::saturn::bebhionn(),
        ShipClass::Alvaldi => giants::saturn::alvaldi(),
        ShipClass::Gridr => giants::saturn::gridr(),
        ShipClass::Skrymir => giants::saturn::skrymir(),
        ShipClass::Jarnsaxa => giants::saturn::jarnsaxa(),
    }
}

/// Collects modules while a class is being described.
pub(super) struct Layout {
    hull: Vec<HullVolume>,
    modules: Vec<ModuleSpec>,
    pdcs: Vec<Mount>,
    railguns: Vec<Mount>,
    tubes: Vec<Mount>,
    bays: Vec<Mount>,
}

impl Layout {
    pub(super) fn new() -> Self {
        Self {
            hull: Vec::new(),
            modules: Vec::new(),
            pdcs: Vec::new(),
            railguns: Vec::new(),
            tubes: Vec::new(),
            bays: Vec::new(),
        }
    }

    /// Hangar door opening along `axis`.
    pub(super) fn door(&mut self, position: [f64; 3], axis: [f64; 3]) {
        let position = DVec3::from(position);
        // It works for as long as the hangar behind it does.
        let hangar = self
            .modules
            .iter()
            .enumerate()
            .filter(|(_, module)| module.kind == ModuleKind::Hangar)
            .min_by(|(_, a), (_, b)| {
                let gap = |module: &ModuleSpec| {
                    let offset = (position - module.shape.center).abs() - module.shape.half;
                    offset.max(DVec3::ZERO).length_squared()
                };
                gap(a).total_cmp(&gap(b))
            })
            .map_or(0, |(index, _)| index);
        self.bays.push(Mount {
            module: hangar,
            position,
            axis: DVec3::from(axis).normalize(),
            arc: 0.0,
            reach: 0.0,
            scale: 1.0,
        });
    }

    /// The same on both sides of the ship.
    pub(super) fn doors(&mut self, position: [f64; 3], axis: [f64; 3]) {
        let flip = |v: [f64; 3]| [-v[0], v[1], v[2]];
        self.door(position, axis);
        self.door(flip(position), flip(axis));
    }

    pub(super) fn hull(&mut self, center: [f64; 3], half: [f64; 3], armor_mm: f64) {
        self.hull.push(HullVolume {
            shape: Box3::new(center.into(), half.into()),
            armor_mm,
        });
    }

    pub(super) fn module(&mut self, kind: ModuleKind, center: [f64; 3], half: [f64; 3]) -> usize {
        self.modules.push(ModuleSpec {
            kind,
            shape: Box3::new(center.into(), half.into()),
        });
        self.modules.len() - 1
    }

    pub(super) fn mirrored(&mut self, kind: ModuleKind, center: [f64; 3], half: [f64; 3]) {
        self.module(kind, center, half);
        self.module(kind, [-center[0], center[1], center[2]], half);
    }

    pub(super) fn pdc(&mut self, position: [f64; 3], axis: [f64; 3]) {
        let axis = DVec3::from(axis).normalize();
        let position = DVec3::from(position);
        let module = self.module(
            ModuleKind::Pdc,
            (position + axis * 0.9).into(),
            [1.3, 1.3, 1.3],
        );
        self.pdcs.push(Mount {
            module,
            position,
            axis,
            arc: 100f64.to_radians(),
            reach: 3.6,
            scale: 1.0,
        });
    }

    pub(super) fn railgun(
        &mut self,
        breech: [f64; 3],
        half: [f64; 3],
        muzzle: [f64; 3],
        arc_degrees: f64,
    ) {
        let module = self.module(ModuleKind::Railgun, breech, half);
        self.railguns.push(Mount {
            module,
            position: muzzle.into(),
            axis: DVec3::NEG_Z,
            arc: arc_degrees.to_radians(),
            // Turret barrels are modelled 13.8 m long; keel guns end at `position`.
            reach: if arc_degrees > 60.0 { 13.8 } else { 0.0 },
            scale: 1.0,
        });
    }

    pub(super) fn tube(
        &mut self,
        center: [f64; 3],
        half: [f64; 3],
        muzzle: [f64; 3],
        axis: [f64; 3],
    ) {
        let module = self.module(ModuleKind::Tube, center, half);
        self.tubes.push(Mount {
            module,
            position: muzzle.into(),
            axis: DVec3::from(axis).normalize(),
            arc: 0.0,
            reach: 0.0,
            scale: 1.0,
        });
    }
}

/// Load the bow and stern may feel in a steady turn, m/s². About 6.5 g.
const TIP_LOAD: f64 = 64.0;
/// Load they may feel while the turn starts or stops, m/s². About 5 g.
const TIP_JERK: f64 = 50.0;

/// Fastest turn, rad/s, before the ends of a hull of this length exceed `TIP_LOAD`.
pub(super) fn turn_rate(length: f64, agility: f64) -> f64 {
    (TIP_LOAD / (length / 2.0)).sqrt() * agility
}

/// Angular acceleration, rad/s², that keeps the ends within `TIP_JERK`.
pub(super) fn turn_acceleration(length: f64, agility: f64) -> f64 {
    TIP_JERK / (length / 2.0) * agility
}

/// Missiles, railguns and cannons of a class.
pub(super) fn arms(missile: Missile, rail: Rail, cannon: Cannon) -> Arsenal {
    Arsenal {
        missile,
        rail,
        cannon,
        special: None,
    }
}

impl Layout {
    /// Compartments along the spine at height `y`: kind, centre and half size.
    pub(super) fn rooms(&mut self, y: f64, rooms: &[(ModuleKind, f64, [f64; 3])]) {
        for &(kind, z, half) in rooms {
            self.module(kind, [0.0, y, z], half);
        }
    }

    /// Mirrored thruster pods, one pair per position.
    pub(super) fn jets(&mut self, size: f64, places: &[[f64; 3]]) {
        for &place in places {
            self.mirrored(ModuleKind::Thrusters, place, [size, size, size * 1.4]);
        }
    }

    /// One thruster pod on its own.
    pub(super) fn jets_at(&mut self, place: [f64; 3], size: f64) {
        self.module(ModuleKind::Thrusters, place, [size, size, size * 1.4]);
    }

    /// Mirrored pair of defence cannons on the beam or, with `axis`, anywhere.
    pub(super) fn guns(&mut self, position: [f64; 3], axis: [f64; 3]) {
        self.pdc(position, axis);
        let flip = |v: [f64; 3]| [-v[0], v[1], v[2]];
        self.pdc(flip(position), flip(axis));
    }

    /// Railgun turret standing on a deck at `y`, or hanging from one when `y` is negative.
    pub(super) fn turret(&mut self, x: f64, y: f64, z: f64, scale: f64) {
        self.raised_turret(x, y, z, scale, 0.0);
    }

    /// The same on a barbette `lift` metres tall, to fire over whatever stands ahead of it.
    pub(super) fn raised_turret(&mut self, x: f64, y: f64, z: f64, scale: f64, lift: f64) {
        let up = y.signum();
        let y = y + up * lift;
        let module = self.module(
            ModuleKind::Railgun,
            [x, y - up * 0.6 * scale, z],
            [2.4 * scale, 1.9 * scale, 3.5 * scale],
        );
        self.railguns.push(Mount {
            module,
            position: DVec3::new(x, y + up * 2.1 * scale, z),
            axis: DVec3::NEG_Z,
            arc: 105f64.to_radians(),
            reach: 13.8 * scale,
            scale,
        });
    }

    /// Railgun fixed along the keel, with its muzzle at `muzzle`.
    pub(super) fn keel(&mut self, muzzle: [f64; 3], length: f64, bore: f64) {
        let breech = [muzzle[0], muzzle[1], muzzle[2] + 2.0 + length / 2.0];
        self.railgun(breech, [bore, bore, length / 2.0], muzzle, 8.0);
    }

    /// Launch tubes `depth` deep whose doors sit at `doors` and open towards `axis`.
    pub(super) fn launchers(&mut self, depth: f64, axis: [f64; 3], doors: &[[f64; 3]]) {
        let way = DVec3::from(axis).normalize();
        for &door in doors {
            let center = DVec3::from(door) - way * (depth / 2.0 + 0.6);
            let half = way.abs() * (depth / 2.0) + (DVec3::ONE - way.abs()) * 0.7;
            self.tube(center.into(), half.into(), door, axis);
        }
    }

    /// Works out everything that follows from size and yard.
    pub(super) fn launch(
        self,
        class: ShipClass,
        role: &'static str,
        length: f64,
        arms: Arsenal,
    ) -> ShipSpec {
        let faction = class.faction();
        let (thrust, shrink, agility, delta_v) = match faction {
            Faction::Earth => (5.0 * 46f64.powf(0.65), 0.65, 0.96, 26_000.0),
            Faction::Venus => (8.0 * 28f64.powf(0.62), 0.62, 1.10, 28_000.0),
            Faction::Saturn => (6.0 * 35f64.powf(0.68), 0.68, 1.0, 24_000.0),
        };
        let cruise = thrust / length.powf(shrink);
        let corner = |shape: &Box3| (shape.center.abs() + shape.half).length();
        let radius = self
            .hull
            .iter()
            .map(|volume| corner(&volume.shape))
            .chain(self.modules.iter().map(|module| corner(&module.shape)))
            .fold(0.0, f64::max);
        ShipSpec {
            class,
            faction,
            name: class.name(),
            role,
            length,
            radius: radius + 1.0,
            cruise_g: cruise,
            max_g: cruise * 1.95,
            strafe_g: 0.32 + cruise * 0.15,
            turn_acceleration: turn_acceleration(length, agility),
            turn_rate: turn_rate(length, agility),
            delta_v,
            mass: 0.0,
            fit: Fit::default(),
            phantoms: 0,
            pdc_rounds: (1500.0 + length * 11.0) as u32,
            rail_reload: 5.0,
            rail_slugs: (18.0 + length * 0.5) as u32,
            torpedoes: 6,
            tube_reload: 7.0,
            decoys: (3.0 + length / 26.0) as u32,
            arms,
            hull: self.hull,
            modules: self.modules,
            crew: Vec::new(),
            skeleton: 0,
            parties: 0,
            pdcs: self.pdcs,
            railguns: self.railguns,
            tubes: self.tubes,
            specials: Vec::new(),
            bays: self.bays,
            wing: 0,
            passages: Passages::default(),
        }
    }
}

impl ShipSpec {
    /// Seconds between railgun shots and how many shots there are.
    pub(super) fn guns(mut self, reload: f64, slugs: u32) -> Self {
        (self.rail_reload, self.rail_slugs) = (reload, slugs);
        self
    }

    /// Seconds to reload a tube and how many missiles there are.
    pub(super) fn missiles(mut self, reload: f64, count: u32) -> Self {
        (self.tube_reload, self.torpedoes) = (reload, count);
        self
    }

    /// Engines, thrusters and turning relative to other ships of the same size and yard.
    pub(super) fn engines(mut self, thrust: f64, agility: f64) -> Self {
        self.cruise_g *= thrust;
        self.max_g *= thrust;
        self.strafe_g *= agility;
        self.turn_acceleration *= agility;
        self.turn_rate *= agility.sqrt();
        self
    }
}
