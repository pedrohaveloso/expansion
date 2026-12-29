//! Factions, ship classes and the layout of everything that can break inside a hull.
//!
//! Ship space: nose at -Z, stern at +Z, +Y dorsal, metres. Decks are stacked along Z, so
//! thrust gravity points to the stern.

use super::arms::Arsenal;
use super::crew::Berths;
use super::fit::Fit;
use super::math::Box3;
use super::passages::Passages;
use super::yards;
use bevy::math::DVec3;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Faction {
    Earth,
    Venus,
    Saturn,
}

impl Faction {
    pub const ALL: [Self; 3] = [Self::Earth, Self::Venus, Self::Saturn];

    pub fn name(self) -> &'static str {
        match self {
            Self::Earth => "Coalizão Terrestre",
            Self::Venus => "Diretório de Vênus",
            Self::Saturn => "Frente Livre de Saturno",
        }
    }

    pub fn ship_names(self) -> &'static [&'static str] {
        match self {
            Self::Earth => &[
                "NCT Resoluta",
                "NCT Intrépida",
                "NCT Vigilante",
                "NCT Soberana",
                "NCT Constância",
                "NCT Inabalável",
                "NCT Defensora",
                "NCT Perseverança",
                "NCT Temerária",
                "NCT Audaz",
            ],
            Self::Venus => &[
                "NDV Veredito",
                "NDV Mandato",
                "NDV Supremacia",
                "NDV Disciplina",
                "NDV Ultimato",
                "NDV Vanguarda",
                "NDV Hegemonia",
                "NDV Retidão",
                "NDV Sentença",
                "NDV Primazia",
            ],
            Self::Saturn => &[
                "NFS Povo Livre",
                "NFS Resistência",
                "NFS Autonomia",
                "NFS Solidariedade",
                "NFS Levante",
                "NFS Insurgente",
                "NFS Barricada",
                "NFS Independência",
                "NFS Punho de Gelo",
                "NFS Dignidade",
            ],
        }
    }
}

/// What a line of development is after. Every nation has all of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Branch {
    Escort,
    Gunnery,
    Missiles,
    Line,
    Assault,
    Carrier,
    /// Electronic warfare: hides its own side and uncovers the other.
    Watch,
    /// Tenders, which rearm and mend the ships around them.
    Support,
}

impl Branch {
    pub const ALL: [Self; 8] = [
        Self::Escort,
        Self::Gunnery,
        Self::Missiles,
        Self::Line,
        Self::Assault,
        Self::Carrier,
        Self::Watch,
        Self::Support,
    ];

    /// The ones with a ship at every rank. Carriers only come at the end, and of the others
    /// each nation has one.
    pub const LINES: [Self; 5] = [
        Self::Escort,
        Self::Gunnery,
        Self::Missiles,
        Self::Line,
        Self::Assault,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Escort => "Escolta",
            Self::Gunnery => "Artilharia",
            Self::Missiles => "Mísseis",
            Self::Line => "Linha",
            Self::Assault => "Assalto",
            Self::Carrier => "Porta-naves",
            Self::Watch => "Guerra eletrônica",
            Self::Support => "Apoio",
        }
    }
}

/// Classes along each line of development.
pub const RANKS: usize = 10;
/// Last rank that waves, voyages and operations send against anybody. The ones above belong
/// to whoever chooses them.
pub const COMMON_RANKS: usize = 8;
const CLASSES: usize = 3 * 5 * RANKS;
/// Carriers of each nation and their ranks.
const DECKS: usize = 3;
const DECK_RANKS: [usize; DECKS] = [7, 8, 10];
/// Ships of each nation that belong to no line: electronic warfare and support.
const AIDES: usize = 2;
/// Classes on the trees of the three nations.
const ON_TREES: usize = CLASSES + 3 * (DECKS + AIDES);

/// Declares the classes in the order of the trees: nation, line and rank all follow from it.
/// The identifier is what saves keep and must not change; the name shown beside it may.
macro_rules! fleet {
    (
        $([$([$($class:ident $name:literal,)+])+])+;
        $([$($deck:ident $title:literal,)+])+;
        $([$($aide:ident $post:literal,)+])+;
        $($extra:ident $label:literal,)+
    ) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        pub enum ShipClass {
            $($($($class,)+)+)+
            $($($deck,)+)+
            $($($aide,)+)+
            $($extra,)+
        }

        impl ShipClass {
            /// Everything on the trees.
            pub const ALL: [Self; ON_TREES] =
                [$($($(Self::$class,)+)+)+ $($(Self::$deck,)+)+ $($(Self::$aide,)+)+];

            /// The trees plus the craft carriers launch and the ships only missions use.
            pub const EVERY: [Self; ON_TREES + 14] = [
                $($($(Self::$class,)+)+)+ $($(Self::$deck,)+)+ $($(Self::$aide,)+)+
                $(Self::$extra,)+
            ];

            const TREES: [[[Self; RANKS]; 5]; 3] = [$([$([$(Self::$class,)+],)+],)+];
            const CARRIERS: [[Self; DECKS]; 3] = [$([$(Self::$deck,)+],)+];
            const AIDES: [[Self; AIDES]; 3] = [$([$(Self::$aide,)+],)+];

            pub fn name(self) -> &'static str {
                match self {
                    $($($(Self::$class => $name,)+)+)+
                    $($(Self::$deck => $title,)+)+
                    $($(Self::$aide => $post,)+)+
                    $(Self::$extra => $label,)+
                }
            }
        }
    };
}

// One row per line, in the order of `Branch::LINES`, from the first rank to the last.
fleet! {
    [
        [Bering "Bering", Dover "Dover", Skagerrak "Escagerraque", Cook "Cook", Hormuz "Ormuz", Malacca "Málaca", Sunda "Sunda", Tasman "Tasmânia", Celebes "Célebes", Okhotsk "Okhotsk",]
        [Bass "Bass", Torres "Torres", Bosporus "Bósforo", Drake "Drake", Marmara "Mármara", Caspian "Cáspio", Indian "Índico", Austral "Austral", Beaufort "Beaufort", Laptev "Laptev",]
        [Palk "Palk", Corinth "Corinto", Magellan "Magalhães", Bahama "Bahama", Andaman "Andamão", Coral "Coral", Sargasso "Sargaço", Pacific "Pacífico", Arafura "Arafura", Mirovia "Miróvia",]
        [Gibraltar "Gibraltar", Baltic "Báltico", Aegean "Egeu", Ionian "Jônico", Adriatic "Adriático", Caribbean "Caribe", Arctic "Ártico", Atlantic "Atlântico", Levantine "Levantino", Panthalassa "Pantalassa",]
        [Kiel "Kiel", Dardanelles "Dardanelos", Suez "Suez", Panama "Panamá", Bengal "Bengala", Weddell "Weddell", Ross "Ross", Barents "Barents", Amundsen "Amundsen", Rheic "Reico",]
    ]
    [
        [Sif "Sif", Akna "Akna", Dali "Dali", Leda "Leda", Ushas "Ushas", Aino "Aino", Niobe "Níobe", Atalanta "Atalanta", Asteria "Astéria", Penthesilea "Pentesileia",]
        [Rusalka "Rusalka", Nokomis "Nokomis", Freyja "Freyja", Themis "Têmis", Diana "Diana", Latona "Latona", Sekhmet "Sekhmet", Aphrodite "Afrodite", Devana "Devana", Parvati "Parvati",]
        [Kali "Kali", Innini "Innini", Hecate "Hécate", Lavinia "Lavínia", Sedna "Sedna", Fortuna "Fortuna", Tellus "Tellus", Lada "Lada", Louhi "Louhi", Tahmina "Tahmina",]
        [Artemis "Ártemis", Eistla "Eistla", Thetis "Tétis", Guinevere "Guinevere", Danu "Danu", Lakshmi "Lakshmi", Ishtar "Ishtar", Ovda "Ovda", Lachesis "Láquesis", Atropos "Átropos",]
        [Gula "Gula", Maat "Maat", Anat "Anat", Hathor "Hathor", Ozza "Ozza", Theia "Teia", Nike "Nike", Atla "Atla", Ulfrun "Ulfrun", Nemesis "Nêmesis",]
    ]
    [
        [Pan "Pan", Atlas "Atlas", Telesto "Telesto", Helene "Helena", Polydeuces "Pólux", Calypso "Calipso", Janus "Jano", Epimetheus "Epimeteu", Aegaeon "Egeon", Eggther "Eggther",]
        [Methone "Metone", Anthe "Ante", Pallene "Palene", Narvi "Narvi", Kiviuq "Kiviuq", Enceladus "Encélado", Skathi "Skathi", Fornjot "Fornjot", Geirrod "Geirrod", Thiazzi "Thiazzi",]
        [Daphnis "Dafne", Prometheus "Prometeu", Paaliaq "Paaliaq", Hyperion "Hipérion", Tarvos "Tarvos", Iapetus "Jápeto", Ymir "Ymir", Fenrir "Fenrir", Beli "Beli", Mundilfari "Mundilfari",]
        [Pandora "Pandora", Albiorix "Albiorix", Siarnaq "Siarnaq", Erriapus "Erríapo", Dione "Dione", Ijiraq "Ijiraq", Titan "Titã", Surtur "Surtur", Bebhionn "Bebhionn", Alvaldi "Alvaldi",]
        [Loge "Loge", Hati "Hati", Mimas "Mimas", Skoll "Skoll", Bestla "Bestla", Bergelmir "Bergelmir", Thrymr "Thrymr", Aegir "Aegir", Gridr "Gridr", Skrymir "Skrymir",]
    ]
    ;
    [Labrador "Labrador", Mediterranean "Mediterrâneo", Biscay "Biscaia",]
    [Juno "Juno", Vesta "Vesta", Moira "Moira",]
    [Farbauti "Farbauti", Hyrrokkin "Hyrrokkin", Jarnsaxa "Jarnsaxa",]
    ;
    // One of electronic warfare and one of support.
    [Tyrrhenian "Tirreno", Hudson "Hudson",]
    [Metis "Métis", Hestia "Héstia",]
    [Tarqeq "Tarqeq", Suttung "Suttung",]
    ;
    // What flies from their decks.
    Petrel "Petrel",
    Harpy "Harpia",
    Tick "Carrapato",
    Swallow "Andorinha",
    Sylph "Sílfide",
    Hornet "Marimbondo",
    Albatross "Albatroz",
    Erinys "Erínia",
    Beetle "Besouro",
    // An unarmed ore carrier, and an armed depot that turns but does not travel.
    Hauler "Reia",
    Depot "Febe",
    // A propellant tanker, a passenger ship and a station made of modules.
    Tanker "Kari",
    Liner "Gunnlod",
    Station "Angrboda",
}

impl ShipClass {
    pub fn faction(self) -> Faction {
        match self {
            Self::Hauler
            | Self::Depot
            | Self::Tanker
            | Self::Liner
            | Self::Station
            | Self::Tick
            | Self::Hornet
            | Self::Beetle => Faction::Saturn,
            Self::Petrel | Self::Swallow | Self::Albatross => Faction::Earth,
            Self::Harpy | Self::Sylph | Self::Erinys => Faction::Venus,
            _ if self.is_carrier() => Faction::ALL[(self as usize - CLASSES) / DECKS],
            _ if self.is_aide() => Faction::ALL[self.aide_index() / AIDES],
            _ => Faction::ALL[self as usize / (5 * RANKS)],
        }
    }

    /// Line of development; the ships of no tree count as part of the line.
    pub fn branch(self) -> Branch {
        match self {
            _ if self.is_civilian() || self.is_fixed() => Branch::Line,
            _ if self.is_craft() => Branch::Escort,
            _ if self.is_carrier() => Branch::Carrier,
            _ if self.is_aide() => [Branch::Watch, Branch::Support][self.aide_index() % AIDES],
            _ => Branch::LINES[self as usize / RANKS % 5],
        }
    }

    /// Place along its line, from 1.
    pub fn rank(self) -> usize {
        match self {
            _ if self.is_craft() => 1,
            Self::Hauler | Self::Tanker => 3,
            Self::Liner => 5,
            Self::Depot | Self::Station => COMMON_RANKS,
            _ if self.is_aide() => [5, 4][self.aide_index() % AIDES],
            _ if self.is_carrier() => DECK_RANKS[(self as usize - CLASSES) % DECKS],
            _ => self as usize % RANKS + 1,
        }
    }

    pub fn is_carrier(self) -> bool {
        (CLASSES..CLASSES + 3 * DECKS).contains(&(self as usize))
    }

    fn aide_index(self) -> usize {
        self as usize - CLASSES - 3 * DECKS
    }

    fn is_aide(self) -> bool {
        (CLASSES + 3 * DECKS..ON_TREES).contains(&(self as usize))
    }

    /// Number that chooses the small details of a hull. Ships designed later come after all the
    /// others, so that the older ones keep every hatch where it was.
    pub fn serial(self) -> u32 {
        /// What there was before the giants: the lines, two carriers for each nation and the
        /// rest.
        const LINES: usize = 15 * COMMON_RANKS;
        const EARLIER: usize = LINES + 6 + 3 * AIDES + 14;
        let place = self as usize;
        let number = if self.is_carrier() {
            let (nation, deck) = ((place - CLASSES) / DECKS, (place - CLASSES) % DECKS);
            if deck < 2 {
                LINES + nation * 2 + deck
            } else {
                EARLIER + 30 + nation
            }
        } else if place >= CLASSES {
            LINES + 6 + self.aide_index()
        } else {
            let (line, rank) = (place / RANKS, place % RANKS);
            match rank.checked_sub(COMMON_RANKS) {
                None => line * COMMON_RANKS + rank,
                Some(later) => EARLIER + line * 2 + later,
            }
        };
        number as u32
    }

    /// The electronic warfare ship and the tender of a nation.
    pub fn aides(faction: Faction) -> [Self; AIDES] {
        Self::AIDES[faction as usize]
    }

    /// Ships that neither fight nor take orders.
    pub fn is_civilian(self) -> bool {
        matches!(self, Self::Hauler | Self::Tanker | Self::Liner)
    }

    /// Armed, but it turns where it is and goes nowhere.
    pub fn is_fixed(self) -> bool {
        matches!(self, Self::Depot | Self::Station)
    }

    /// Small craft that live in the hangar of a carrier.
    pub fn is_craft(self) -> bool {
        Faction::ALL
            .iter()
            .any(|faction| Self::craft(*faction).contains(&self))
    }

    /// What the hangars of a nation launch: strike craft, interceptors and bombers.
    pub fn craft(faction: Faction) -> [Self; 3] {
        match faction {
            Faction::Earth => [Self::Petrel, Self::Swallow, Self::Albatross],
            Faction::Venus => [Self::Harpy, Self::Sylph, Self::Erinys],
            Faction::Saturn => [Self::Tick, Self::Hornet, Self::Beetle],
        }
    }

    /// The five full lines of a nation.
    pub fn tree(faction: Faction) -> &'static [[Self; RANKS]; 5] {
        &Self::TREES[faction as usize]
    }

    /// Every class of a nation on its tree.
    pub fn of(faction: Faction) -> impl Iterator<Item = Self> + Clone {
        let carriers = Self::CARRIERS[faction as usize].iter();
        Self::tree(faction)
            .iter()
            .flatten()
            .chain(carriers)
            .copied()
            .chain(Self::aides(faction))
    }

    /// Backbone of a faction's fleet: light, second light or medium, heavy and capital.
    pub fn core(faction: Faction) -> [Self; 4] {
        match faction {
            Faction::Earth => [
                Self::Gibraltar,
                Self::Bosporus,
                Self::Adriatic,
                Self::Atlantic,
            ],
            Faction::Venus => [Self::Akna, Self::Artemis, Self::Danu, Self::Ishtar],
            Faction::Saturn => [Self::Daphnis, Self::Prometheus, Self::Iapetus, Self::Titan],
        }
    }

    /// Size band, for fair match-ups: 0 light, 1 heavy, 2 capital.
    pub fn tier(self) -> u8 {
        match self.rank() {
            1 | 2 => 0,
            3..=6 => 1,
            _ => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ModuleKind {
    Bridge,
    Engineering,
    Quarters,
    Reactor,
    Drive,
    Tank,
    Magazine,
    Sensors,
    Thrusters,
    Radiator,
    Pdc,
    Railgun,
    Tube,
    /// Mount of a special weapon.
    Special,
    Hangar,
}

impl ModuleKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Bridge => "Ponte",
            Self::Engineering => "Controle de avarias",
            Self::Quarters => "Suporte de vida",
            Self::Reactor => "Reator",
            Self::Drive => "Motor",
            Self::Tank => "Tanque de propelente",
            Self::Magazine => "Paiol de mísseis",
            Self::Sensors => "Sensores",
            Self::Thrusters => "Propulsores de manobra",
            Self::Radiator => "Radiador",
            Self::Pdc => "Canhão de defesa",
            Self::Railgun => "Railgun",
            Self::Tube => "Tubo de míssil",
            Self::Special => "Arma especial",
            Self::Hangar => "Hangar",
        }
    }

    /// Grammatical gender of `name`, for messages that agree with it.
    pub fn is_feminine(self) -> bool {
        match self {
            Self::Bridge | Self::Railgun | Self::Special => true,
            Self::Engineering
            | Self::Quarters
            | Self::Reactor
            | Self::Drive
            | Self::Tank
            | Self::Magazine
            | Self::Sensors
            | Self::Thrusters
            | Self::Radiator
            | Self::Pdc
            | Self::Tube
            | Self::Hangar => false,
        }
    }

    /// `Sensores` and `Propulsores de manobra` take plural agreement.
    pub fn is_plural(self) -> bool {
        match self {
            Self::Sensors | Self::Thrusters => true,
            Self::Bridge
            | Self::Engineering
            | Self::Quarters
            | Self::Reactor
            | Self::Drive
            | Self::Tank
            | Self::Magazine
            | Self::Radiator
            | Self::Pdc
            | Self::Railgun
            | Self::Tube
            | Self::Special
            | Self::Hangar => false,
        }
    }

    /// Damage absorbed from intact to destroyed. A defence cannon round deals about 1.
    pub fn toughness(self) -> f64 {
        match self {
            Self::Bridge | Self::Engineering | Self::Quarters => 34.0,
            Self::Reactor => 60.0,
            Self::Drive => 52.0,
            Self::Tank => 30.0,
            Self::Magazine => 32.0,
            Self::Sensors | Self::Thrusters => 10.0,
            Self::Radiator | Self::Special => 14.0,
            Self::Pdc => 11.0,
            Self::Railgun => 26.0,
            Self::Tube => 16.0,
            Self::Hangar => 48.0,
        }
    }

    /// Equivalent armour in millimetres lost by a projectile per metre travelled inside.
    pub fn density(self) -> f64 {
        match self {
            Self::Reactor | Self::Drive => 40.0,
            Self::Railgun | Self::Magazine | Self::Tube => 25.0,
            Self::Tank => 14.0,
            Self::Pdc | Self::Special | Self::Thrusters | Self::Sensors => 12.0,
            Self::Bridge | Self::Engineering | Self::Quarters | Self::Radiator | Self::Hangar => {
                6.0
            }
        }
    }

    /// Mounted outside the armour: hit directly, and lost for good once destroyed.
    pub fn is_external(self) -> bool {
        match self {
            Self::Radiator
            | Self::Pdc
            | Self::Special
            | Self::Sensors
            | Self::Thrusters
            | Self::Drive => true,
            Self::Bridge
            | Self::Engineering
            | Self::Quarters
            | Self::Reactor
            | Self::Tank
            | Self::Magazine
            | Self::Railgun
            | Self::Tube
            | Self::Hangar => false,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ModuleSpec {
    pub kind: ModuleKind,
    pub shape: Box3,
}

#[derive(Debug, Clone, Copy)]
pub struct HullVolume {
    pub shape: Box3,
    pub armor_mm: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Pilot,
    Gunner,
    Engineer,
    Sensors,
}

impl Role {
    /// Department, which reads the same for anyone.
    pub fn department(self) -> &'static str {
        match self {
            Self::Pilot => "Pilotagem",
            Self::Gunner => "Artilharia",
            Self::Engineer => "Engenharia",
            Self::Sensors => "Sensores",
        }
    }
}

/// A weapon bolted to the module with the given index.
#[derive(Debug, Clone, Copy)]
pub struct Mount {
    pub module: usize,
    pub position: DVec3,
    /// Centre of the firing arc.
    pub axis: DVec3,
    /// Half angle of the firing arc, radians.
    pub arc: f64,
    /// Distance from `position` to the end of the barrel.
    pub reach: f64,
    /// Size of the turret relative to the standard one.
    pub scale: f64,
}

impl Mount {
    /// End of the barrel when the weapon points along `aim`, in ship space.
    pub fn muzzle(&self, aim: DVec3) -> DVec3 {
        self.position + aim * self.reach
    }

    pub fn is_turret(&self) -> bool {
        self.arc > 1.0
    }
}

#[derive(Debug, Clone)]
pub struct ShipSpec {
    pub class: ShipClass,
    pub faction: Faction,
    pub name: &'static str,
    pub role: &'static str,
    pub length: f64,
    /// Radius of the sphere enclosing the ship, for broad collision checks.
    pub radius: f64,
    pub cruise_g: f64,
    pub max_g: f64,
    pub strafe_g: f64,
    /// rad/s²
    pub turn_acceleration: f64,
    /// rad/s
    pub turn_rate: f64,
    /// m/s
    pub delta_v: f64,
    /// Tonnes with full tanks and magazines.
    pub mass: f64,
    /// What its captain swapped, compared with the drawing.
    pub fit: Fit,
    /// Drones that pass for the ship.
    pub phantoms: u32,
    pub pdc_rounds: u32,
    pub rail_reload: f64,
    pub rail_slugs: u32,
    pub torpedoes: u32,
    pub tube_reload: f64,
    pub decoys: u32,
    pub arms: Arsenal,
    pub hull: Vec<HullVolume>,
    pub modules: Vec<ModuleSpec>,
    pub crew: Vec<Berths>,
    /// Fewest pairs of hands that can still run the ship.
    pub skeleton: u32,
    /// Teams of engineers that go where something is broken.
    pub parties: usize,
    pub pdcs: Vec<Mount>,
    pub railguns: Vec<Mount>,
    pub tubes: Vec<Mount>,
    /// Mounts of `arms.special`.
    pub specials: Vec<Mount>,
    /// Hangar doors.
    pub bays: Vec<Mount>,
    /// Craft that fit in the hangars.
    pub wing: usize,
    pub passages: Passages,
}

impl ShipSpec {
    pub fn names(&self) -> &'static [&'static str] {
        match self.class {
            ShipClass::Hauler => &[
                "NM Albatroz",
                "NM Caravela",
                "NM Atacama",
                "NM Jangadeiro",
                "NM Rio Branco",
                "NM Patagônia",
            ],
            ShipClass::Tanker => &["NM Gota Serena", "NM Boa Pressão", "NM Hidra"],
            ShipClass::Liner => &["NP Estrela Dalva", "NP Cruzeiro do Sul", "NP Saudade"],
            ShipClass::Station => &["Baluarte Angrboda"],
            ShipClass::Depot => &[
                "Estação Utgard",
                "Estação Tétis",
                "Base Greip",
                "Posto Gerd",
            ],
            _ => self.faction.ship_names(),
        }
    }

    /// Cargo ships neither fight nor take orders.
    pub fn is_civilian(&self) -> bool {
        self.class.is_civilian()
    }

    /// Acceleration commanded by a throttle setting; see `Controls::throttle`.
    pub fn thrust_g(&self, throttle: f64) -> f64 {
        let cruise = throttle.clamp(0.0, 1.0);
        let push = (throttle - 1.0).clamp(0.0, 1.0);
        self.cruise_g * cruise + (self.max_g - self.cruise_g) * push
    }

    /// Whether some railgun can fire without pointing the whole ship.
    pub fn has_turrets(&self) -> bool {
        self.railguns.iter().any(Mount::is_turret)
    }

    /// Whether a shot along `dir`, in ship space, would first go through this very ship.
    /// Barrels that point into their own hull hold their fire.
    pub fn is_in_the_way(&self, mount: &Mount, dir: DVec3) -> bool {
        // From just outside the mount, or from the pivot of a turret, to the far side.
        let from = if self.modules[mount.module].kind == ModuleKind::Special {
            mount.position + mount.axis * 0.95 * mount.scale
        } else if mount.is_turret() && mount.reach > 4.0 {
            mount.position
        } else {
            mount.position + mount.axis * 1.2 + dir * 1.4
        };
        let blocks = |shape: &Box3| {
            // Pipes and plates stand a little proud of the armour.
            let shape = Box3::new(shape.center, shape.half + 0.7);
            shape
                .intersect(from, dir)
                .is_some_and(|span| span.exit > 0.6 && (span.enter > 0.0 || span.exit > 4.0))
        };
        self.hull.iter().any(|volume| blocks(&volume.shape))
            || self.modules.iter().enumerate().any(|(index, module)| {
                let solid = matches!(
                    module.kind,
                    ModuleKind::Tank | ModuleKind::Drive | ModuleKind::Radiator
                );
                let shape = if module.kind == ModuleKind::Radiator {
                    with_booms(&module.shape)
                } else {
                    module.shape
                };
                solid && index != mount.module && blocks(&shape)
            })
    }

    /// Railgun turrets on top of the hull, less the ones below it.
    pub fn rail_decks(&self) -> f64 {
        let turrets = self.railguns.iter().filter(|mount| mount.is_turret());
        turrets.map(|mount| mount.position.y.signum()).sum()
    }

    /// The same for special weapons; the ones on the sides count for neither.
    pub fn special_decks(&self) -> f64 {
        let mut decks = 0.0;
        for mount in &self.specials {
            if mount.axis.y.abs() > 0.1 {
                decks += mount.axis.y.signum();
            }
        }
        decks
    }

    /// Share of the whole thrust that comes from one drive: a larger bell pushes more.
    pub fn thrust_share(&self, drive: usize) -> f64 {
        let mouth = |index: usize| self.modules[index].shape.half.x.powi(2);
        let all: f64 = self.modules_of(ModuleKind::Drive).map(mouth).sum();
        mouth(drive) / all
    }

    /// Work it takes to break or mend a part. A hole of the same size is a smaller share of a
    /// compartment as large as a house.
    pub fn toughness(&self, module: usize) -> f64 {
        /// Half size up to which every compartment of a kind is alike, metres.
        const COMMON: f64 = 10.0;
        let part = &self.modules[module];
        let size = part.shape.half.to_array().iter().product::<f64>().cbrt();
        part.kind.toughness() * (size / COMMON).max(1.0).powi(2)
    }

    /// Heat a shot leaves in the ship, relative to what it leaves in one of common size: the
    /// giants have far more metal to warm.
    pub fn warming(&self) -> f64 {
        /// Length of the largest ship that warms like the others, metres.
        const COMMON: f64 = 220.0;
        (COMMON / self.length).min(1.0).powf(1.3)
    }

    /// How likely what burns in a magazine is to take the ship with it, up to 1. The giants
    /// keep their warheads in bays, with bulkheads and aisles between them, and one magazine
    /// is only a part of what is aboard.
    pub fn exposure(&self, magazine: usize) -> f64 {
        /// Length from which a hull has room for bays, metres.
        const ROOMY: f64 = 250.0;
        /// Bulk of missiles in each cubic metre from which there is no way past them.
        const CLOSE: f64 = 0.0145;
        if self.length < ROOMY {
            return 1.0;
        }
        let room = |index: usize| {
            let half = self.modules[index].shape.half;
            8.0 * half.x * half.y * half.z
        };
        let all: f64 = self.modules_of(ModuleKind::Magazine).map(room).sum();
        let bulk = f64::from(self.torpedoes) * self.arms.missile.spec().bulk;
        let packed = (bulk / (all * CLOSE)).min(1.0);
        packed * room(magazine) / all
    }

    pub fn modules_of(&self, kind: ModuleKind) -> impl Iterator<Item = usize> + '_ {
        self.modules
            .iter()
            .enumerate()
            .filter(move |(_, module)| module.kind == kind)
            .map(|(index, _)| index)
    }
}

/// Drawings of every class, made once.
static DRAWINGS: LazyLock<Vec<ShipSpec>> =
    LazyLock::new(|| ShipClass::EVERY.into_iter().map(yards::draw).collect());

/// A radiator together with the booms that hold it, which reach from its inner edge to the
/// hull.
fn with_booms(panel: &Box3) -> Box3 {
    const REACH: f64 = 2.4;
    let mut whole = *panel;
    let across = usize::from(panel.half.x < panel.half.y);
    whole.half[across] += REACH / 2.0;
    whole.center[across] -= REACH / 2.0 * panel.center[across].signum();
    whole
}

pub fn spec(class: ShipClass) -> &'static ShipSpec {
    &DRAWINGS[class as usize]
}

#[cfg(test)]
mod tests {
    use super::*;
    use ModuleKind as K;
    use Role::{Engineer, Gunner, Pilot, Sensors};

    #[test]
    fn every_class_can_fly_fight_and_break() {
        for class in ShipClass::ALL {
            let ship = spec(class);
            for kind in [
                K::Bridge,
                K::Reactor,
                K::Drive,
                K::Magazine,
                K::Radiator,
                K::Tank,
            ] {
                assert!(
                    ship.modules_of(kind).next().is_some(),
                    "{class:?} lacks {kind:?}"
                );
            }
            for role in [Pilot, Gunner, Engineer, Sensors] {
                assert!(
                    ship.crew.iter().any(|c| c.role == role),
                    "{class:?} lacks {role:?}"
                );
            }
            assert!(!ship.pdcs.is_empty() && !ship.railguns.is_empty() && !ship.tubes.is_empty());
            assert!(ship.max_g > ship.cruise_g);
        }
    }

    #[test]
    fn older_ships_keep_their_numbers_and_nobody_shares_one() {
        let known = [
            (ShipClass::Bering, 0),
            (ShipClass::Tasman, 7),
            (ShipClass::Aegir, 119),
            (ShipClass::Labrador, 120),
            (ShipClass::Suttung, 131),
            (ShipClass::Petrel, 132),
            (ShipClass::Station, 145),
        ];
        for (class, number) in known {
            assert_eq!(class.serial(), number, "{class:?}");
        }
        let mut all = ShipClass::EVERY.map(ShipClass::serial);
        all.sort_unstable();
        assert!(all.iter().copied().eq(0..ShipClass::EVERY.len() as u32));
    }

    #[test]
    fn only_giants_warm_less_with_each_shot() {
        for class in ShipClass::EVERY {
            let less = spec(class).warming() < 1.0;
            assert_eq!(less, class.rank() > COMMON_RANKS, "{class:?}");
        }
    }

    #[test]
    fn only_giants_keep_their_warheads_in_bays() {
        for class in ShipClass::EVERY {
            let ship = spec(class);
            for magazine in ship.modules_of(K::Magazine) {
                let exposed = ship.exposure(magazine);
                assert!(exposed > 0.0 && exposed <= 1.0, "{class:?}: {exposed}");
                assert!(exposed >= 1.0 || class.rank() > COMMON_RANKS, "{class:?}");
            }
        }
        let largest = spec(ShipClass::Panthalassa);
        let mut magazines = largest.modules_of(K::Magazine);
        assert!(magazines.all(|magazine| largest.exposure(magazine) < 0.3));
    }

    #[test]
    fn turning_never_loads_the_hull_beyond_what_people_survive() {
        for class in ShipClass::EVERY {
            let ship = spec(class);
            let tip = ship.length / 2.0;
            assert!(ship.turn_rate.powi(2) * tip < 9.4 * 9.81, "{class:?}");
            assert!(ship.turn_acceleration * tip < 7.0 * 9.81, "{class:?}");
        }
    }

    #[test]
    fn vital_modules_sit_behind_armor() {
        for class in ShipClass::EVERY {
            let ship = spec(class);
            for module in &ship.modules {
                // Guns and launchers may be bolted on the outside; what keeps the ship alive may not.
                let exposed = module.kind.is_external()
                    || matches!(module.kind, K::Tank | K::Railgun | K::Tube);
                let covered = ship.hull.iter().any(|volume| {
                    let offset = (module.shape.center - volume.shape.center).abs();
                    offset.cmple(volume.shape.half + 1.0).all()
                });
                assert!(
                    exposed || covered,
                    "{class:?} {:?} floats outside",
                    module.kind
                );
            }
        }
    }
}
