//! The arsenals: every missile, railgun and defence cannon, and what sets each one apart.
//! Earth builds for weight of fire, Venus for speed and precision, Saturn for numbers and
//! whatever a shipyard has at hand.

use super::damage::{Penetrator, Weapon};
use super::math::G;
use super::spec::Faction;
use bevy::math::DVec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Missile {
    Brisa,
    Minuano,
    Mistral,
    Siroco,
    Zonda,
    Harmata,
    Naja,
    Urutu,
    Aspide,
    Serpe,
    Basilisco,
    Surucucu,
    Rebite,
    Arpao,
    Broca,
    Marreta,
    Cascalho,
    Picareta,
    // Made for one ship each.
    Tufao,
    Calmaria,
    Quimera,
    Jararaca,
    Avalanche,
    BateEstaca,
    // Mines: left behind to wait, not fired from tubes.
    Ourico,
    Caravela,
    Abrolho,
    // Interceptors: they leave by themselves and go for other missiles.
    Terral,
    Caninana,
    Tacha,
    /// A nuclear charge that throws nearly everything it has in one direction.
    Aurora,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MissileSpec {
    pub name: &'static str,
    pub faction: Faction,
    /// What it is for, in a few words.
    pub role: &'static str,
    /// m/s²
    pub acceleration: f64,
    /// Fastest it closes on a target, m/s.
    pub closing: f64,
    /// Total speed change it can make, m/s.
    pub delta_v: f64,
    /// Seconds of battery. What is not reached by then is not reached at all.
    pub life: f64,
    /// Defence cannon damage it takes before breaking up; a 40 mm round deals 1.
    pub hardness: f64,
    /// Armour cut by a contact hit, millimetres.
    pub penetration: f64,
    pub damage: f64,
    /// Splinters thrown at the target.
    pub fragments: usize,
    /// Distance from the hull at which it goes off on a near miss, metres.
    pub fuse: f64,
    /// Chance of ignoring a decoy that would have fooled a plain seeker.
    pub wits: f64,
    /// Share of the usual warning defenders get; 1 is as easy to see as any other.
    pub signature: f64,
    /// Sideways acceleration of the terminal weave, m/s².
    pub weave: f64,
    /// What it breaks into on the way in, and how many.
    pub splits: Option<(Missile, usize)>,
    /// Room it takes in a magazine; the smallest of all takes 0.8.
    pub bulk: f64,
    /// Distance at which it wakes up, for the ones that lie in wait, metres.
    pub ambush: f64,
    /// Distance at which it goes off without touching anything, metres; 0 for the ones that
    /// have to arrive.
    pub standoff: f64,
}

const fn missile(name: &'static str, faction: Faction, role: &'static str) -> MissileSpec {
    MissileSpec {
        name,
        faction,
        role,
        acceleration: 26.0 * G,
        closing: 1900.0,
        delta_v: 9000.0,
        life: 18.0,
        hardness: 4.0,
        penetration: 520.0,
        damage: 34.0,
        fragments: 26,
        fuse: 20.0,
        wits: 0.0,
        signature: 1.0,
        weave: 60.0,
        splits: None,
        bulk: 1.5,
        ambush: 0.0,
        standoff: 0.0,
    }
}

const fn interceptor(name: &'static str, faction: Faction, role: &'static str) -> MissileSpec {
    MissileSpec {
        acceleration: 48.0 * G,
        closing: 2_600.0,
        delta_v: 7_000.0,
        life: 11.0,
        hardness: 1.0,
        penetration: 0.0,
        damage: 0.0,
        fragments: 0,
        fuse: 45.0,
        weave: 0.0,
        bulk: 0.5,
        ..missile(name, faction, role)
    }
}

const fn mine(name: &'static str, faction: Faction, role: &'static str) -> MissileSpec {
    MissileSpec {
        acceleration: 30.0 * G,
        closing: 1400.0,
        delta_v: 5000.0,
        life: 8.0,
        hardness: 3.0,
        penetration: 620.0,
        damage: 40.0,
        fragments: 34,
        fuse: 30.0,
        wits: 0.5,
        signature: 0.6,
        weave: 80.0,
        ambush: 3_600.0,
        bulk: 2.0,
        ..missile(name, faction, role)
    }
}

static MISSILES: [MissileSpec; 31] = [
    MissileSpec {
        acceleration: 24.0 * G,
        closing: 1700.0,
        delta_v: 6000.0,
        life: 13.0,
        hardness: 3.0,
        penetration: 420.0,
        damage: 28.0,
        fragments: 20,
        bulk: 1.0,
        ..missile("Brisa", Faction::Earth, "Serve de perto e pesa pouco")
    },
    missile("Minuano", Faction::Earth, "Uso geral"),
    MissileSpec {
        acceleration: 21.0 * G,
        closing: 2300.0,
        delta_v: 14_000.0,
        life: 34.0,
        hardness: 4.0,
        penetration: 500.0,
        bulk: 1.8,
        ..missile(
            "Mistral",
            Faction::Earth,
            "Vai mais longe que os outros da Coalizão",
        )
    },
    MissileSpec {
        acceleration: 18.0 * G,
        closing: 1600.0,
        life: 27.0,
        hardness: 9.0,
        penetration: 950.0,
        damage: 52.0,
        fragments: 40,
        fuse: 34.0,
        weave: 35.0,
        bulk: 2.6,
        ..missile("Siroco", Faction::Earth, "Quebra naves grandes")
    },
    MissileSpec {
        acceleration: 28.0 * G,
        closing: 2100.0,
        delta_v: 11_000.0,
        life: 23.0,
        hardness: 5.0,
        penetration: 560.0,
        wits: 0.75,
        bulk: 1.7,
        ..missile("Zonda", Faction::Earth, "Raramente cai em iscas")
    },
    MissileSpec {
        acceleration: 22.0 * G,
        closing: 2200.0,
        delta_v: 13_000.0,
        life: 32.0,
        hardness: 7.0,
        penetration: 620.0,
        damage: 40.0,
        wits: 0.4,
        splits: Some((Missile::Brisa, 4)),
        bulk: 3.0,
        ..missile("Harmatã", Faction::Earth, "Vai longe e abre em 4 ogivas")
    },
    MissileSpec {
        acceleration: 34.0 * G,
        closing: 2000.0,
        delta_v: 6500.0,
        life: 9.0,
        hardness: 2.0,
        penetration: 380.0,
        damage: 26.0,
        fragments: 18,
        weave: 110.0,
        bulk: 0.9,
        ..missile(
            "Naja",
            Faction::Venus,
            "Faz curvas fechadas a curta distância",
        )
    },
    MissileSpec {
        acceleration: 36.0 * G,
        closing: 2300.0,
        delta_v: 8500.0,
        life: 13.0,
        hardness: 3.0,
        penetration: 470.0,
        damage: 31.0,
        fragments: 22,
        weave: 100.0,
        bulk: 1.2,
        ..missile("Urutu", Faction::Venus, "Serve para tudo e voa rápido")
    },
    MissileSpec {
        acceleration: 46.0 * G,
        closing: 3000.0,
        delta_v: 10_000.0,
        life: 11.0,
        hardness: 2.0,
        penetration: 540.0,
        damage: 30.0,
        fragments: 14,
        weave: 130.0,
        bulk: 1.4,
        ..missile("Áspide", Faction::Venus, "Chega antes que a defesa reaja")
    },
    MissileSpec {
        acceleration: 25.0 * G,
        closing: 1800.0,
        life: 20.0,
        hardness: 2.0,
        penetration: 500.0,
        signature: 0.5,
        wits: 0.3,
        bulk: 1.4,
        ..missile("Serpe", Faction::Venus, "O radar só o vê de perto")
    },
    MissileSpec {
        acceleration: 30.0 * G,
        closing: 2700.0,
        delta_v: 15_000.0,
        life: 26.0,
        hardness: 4.0,
        penetration: 680.0,
        damage: 40.0,
        wits: 0.35,
        weave: 90.0,
        bulk: 2.0,
        ..missile("Basilisco", Faction::Venus, "Vai longe e voa rápido")
    },
    MissileSpec {
        acceleration: 32.0 * G,
        closing: 2500.0,
        delta_v: 13_000.0,
        life: 22.0,
        hardness: 6.0,
        penetration: 1100.0,
        damage: 50.0,
        fragments: 20,
        signature: 0.7,
        wits: 0.5,
        weave: 100.0,
        bulk: 2.4,
        ..missile("Surucucu", Faction::Venus, "Fura couraçados")
    },
    MissileSpec {
        acceleration: 21.0 * G,
        closing: 1500.0,
        delta_v: 5000.0,
        life: 12.0,
        hardness: 3.0,
        penetration: 340.0,
        damage: 24.0,
        fragments: 22,
        bulk: 0.8,
        ..missile("Rebite", Faction::Saturn, "Pequeno e numeroso")
    },
    MissileSpec {
        acceleration: 23.0 * G,
        closing: 1750.0,
        life: 21.0,
        hardness: 5.0,
        penetration: 500.0,
        fragments: 28,
        bulk: 1.4,
        ..missile("Arpão", Faction::Saturn, "Aguenta mais tiros antes de cair")
    },
    MissileSpec {
        acceleration: 22.0 * G,
        closing: 1850.0,
        life: 19.0,
        hardness: 5.0,
        penetration: 1250.0,
        damage: 38.0,
        fragments: 8,
        bulk: 1.6,
        ..missile("Broca", Faction::Saturn, "Fura qualquer blindagem")
    },
    MissileSpec {
        acceleration: 15.0 * G,
        closing: 1350.0,
        life: 32.0,
        hardness: 14.0,
        penetration: 700.0,
        damage: 60.0,
        fragments: 56,
        fuse: 55.0,
        weave: 20.0,
        bulk: 3.2,
        ..missile(
            "Marreta",
            Faction::Saturn,
            "Voa devagar, mas é difícil de abater",
        )
    },
    MissileSpec {
        acceleration: 20.0 * G,
        closing: 1700.0,
        life: 26.0,
        hardness: 6.0,
        splits: Some((Missile::Rebite, 6)),
        bulk: 2.6,
        ..missile(
            "Cascalho",
            Faction::Saturn,
            "Abre em 6 para saturar a defesa",
        )
    },
    MissileSpec {
        acceleration: 19.0 * G,
        closing: 2100.0,
        delta_v: 15_000.0,
        life: 40.0,
        hardness: 6.0,
        penetration: 560.0,
        damage: 38.0,
        fragments: 30,
        wits: 0.25,
        bulk: 2.0,
        ..missile(
            "Picareta",
            Faction::Saturn,
            "Vai mais longe que todos os outros",
        )
    },
    MissileSpec {
        acceleration: 20.0 * G,
        closing: 2100.0,
        delta_v: 13_000.0,
        life: 33.0,
        hardness: 8.0,
        penetration: 520.0,
        damage: 34.0,
        wits: 0.3,
        splits: Some((Missile::Brisa, 7)),
        bulk: 4.8,
        ..missile("Tufão", Faction::Earth, "Abre em 7 ogivas perto do alvo")
    },
    MissileSpec {
        acceleration: 14.0 * G,
        closing: 1500.0,
        delta_v: 12_000.0,
        life: 44.0,
        hardness: 5.0,
        penetration: 720.0,
        damage: 46.0,
        fragments: 24,
        signature: 0.3,
        wits: 0.6,
        weave: 25.0,
        bulk: 2.4,
        ..missile(
            "Calmaria",
            Faction::Earth,
            "Demora, mas o radar só o vê no fim",
        )
    },
    MissileSpec {
        acceleration: 33.0 * G,
        closing: 2600.0,
        delta_v: 13_500.0,
        life: 23.0,
        hardness: 5.0,
        penetration: 700.0,
        damage: 40.0,
        wits: 0.4,
        weave: 120.0,
        splits: Some((Missile::Aspide, 3)),
        bulk: 3.6,
        ..missile(
            "Quimera",
            Faction::Venus,
            "Abre em 3 Áspides já em alta velocidade",
        )
    },
    MissileSpec {
        acceleration: 38.0 * G,
        closing: 2200.0,
        delta_v: 11_000.0,
        life: 20.0,
        hardness: 3.0,
        penetration: 600.0,
        damage: 36.0,
        fragments: 18,
        wits: 0.5,
        weave: 230.0,
        bulk: 2.0,
        ..missile(
            "Jararaca",
            Faction::Venus,
            "Ziguezagueia para escapar dos canhões",
        )
    },
    MissileSpec {
        acceleration: 17.0 * G,
        closing: 1600.0,
        delta_v: 11_000.0,
        life: 34.0,
        hardness: 9.0,
        splits: Some((Missile::Rebite, 10)),
        bulk: 4.4,
        ..missile(
            "Avalanche",
            Faction::Saturn,
            "Abre em 10 para passar pela defesa",
        )
    },
    MissileSpec {
        acceleration: 13.0 * G,
        closing: 1300.0,
        life: 36.0,
        hardness: 24.0,
        penetration: 1700.0,
        damage: 84.0,
        fragments: 20,
        fuse: 24.0,
        weave: 12.0,
        bulk: 4.6,
        ..missile(
            "Bate-estaca",
            Faction::Saturn,
            "Aguenta os canhões e fura qualquer chapa",
        )
    },
    mine(
        "Ouriço",
        Faction::Earth,
        "Espera parada e salta sobre quem passa",
    ),
    MissileSpec {
        acceleration: 34.0 * G,
        hardness: 1.5,
        damage: 34.0,
        fragments: 24,
        signature: 0.2,
        ambush: 4_600.0,
        ..mine(
            "Caravela",
            Faction::Venus,
            "Quase invisível e de olho comprido",
        )
    },
    MissileSpec {
        hardness: 6.0,
        penetration: 480.0,
        fragments: 60,
        fuse: 48.0,
        ambush: 2_900.0,
        ..mine("Abrolho", Faction::Saturn, "Casco grosso e muito estilhaço")
    },
    interceptor("Terral", Faction::Earth, "Sai sozinho contra mísseis"),
    MissileSpec {
        acceleration: 60.0 * G,
        closing: 3_000.0,
        life: 9.5,
        ..interceptor("Caninana", Faction::Venus, "Sai sozinha, a mais veloz")
    },
    MissileSpec {
        acceleration: 40.0 * G,
        closing: 2_200.0,
        fuse: 70.0,
        ..interceptor("Tacha", Faction::Saturn, "Sai sozinha e estoura largo")
    },
    MissileSpec {
        acceleration: 18.0 * G,
        closing: 2_000.0,
        delta_v: 16_000.0,
        life: 60.0,
        hardness: 30.0,
        penetration: 420.0,
        fragments: 0,
        fuse: 0.0,
        wits: 1.0,
        standoff: 4_000.0,
        bulk: 6.0,
        ..missile(
            "Aurora",
            Faction::Earth,
            "Queima tudo em um cone, a 4 km do alvo",
        )
    },
];

/// Seconds between leaving the tube and lighting the motor.
pub const IGNITION: f64 = 0.9;
/// Speed at which a tube pushes a missile out, m/s.
pub const EJECTION: f64 = 45.0;

impl Missile {
    /// Everything a tube can fire.
    pub const ALL: [Self; 24] = [
        Self::Brisa,
        Self::Minuano,
        Self::Mistral,
        Self::Siroco,
        Self::Zonda,
        Self::Harmata,
        Self::Naja,
        Self::Urutu,
        Self::Aspide,
        Self::Serpe,
        Self::Basilisco,
        Self::Surucucu,
        Self::Rebite,
        Self::Arpao,
        Self::Broca,
        Self::Marreta,
        Self::Cascalho,
        Self::Picareta,
        Self::Tufao,
        Self::Calmaria,
        Self::Quimera,
        Self::Jararaca,
        Self::Avalanche,
        Self::BateEstaca,
    ];

    /// Whether only one class of ship carries it.
    pub fn is_own(self) -> bool {
        (Self::Tufao as usize..=Self::BateEstaca as usize).contains(&(self as usize))
    }

    /// The one a nation defends itself with.
    pub fn interceptor(faction: Faction) -> Self {
        match faction {
            Faction::Earth => Self::Terral,
            Faction::Venus => Self::Caninana,
            Faction::Saturn => Self::Tacha,
        }
    }

    pub fn is_interceptor(self) -> bool {
        matches!(self, Self::Terral | Self::Caninana | Self::Tacha)
    }

    pub fn spec(self) -> &'static MissileSpec {
        &MISSILES[self as usize]
    }
}

impl Penetrator {
    /// Splinter of a warhead.
    pub fn fragment(origin: DVec3, dir: DVec3) -> Self {
        Self {
            weapon: Weapon::Fragment,
            origin,
            dir,
            penetration: 70.0,
            damage: 3.6,
            radius: 0.15,
            spall: 1.0,
            fire: 0.0,
        }
    }
}

impl MissileSpec {
    /// What a contact hit sends into the hull.
    pub fn jet(&self, origin: DVec3, dir: DVec3) -> Penetrator {
        Penetrator {
            weapon: Weapon::Torpedo,
            origin,
            dir,
            penetration: self.penetration,
            damage: self.damage,
            radius: 1.3,
            spall: 1.0,
            fire: 0.0,
        }
    }

    /// Distance covered relative to the target before the battery ends, metres, starting at
    /// `closing` m/s towards it while it runs away at `flight` m/s².
    pub fn reach(&self, closing: f64, flight: f64) -> f64 {
        let coast = (closing + EJECTION) * IGNITION - 0.5 * flight * IGNITION * IGNITION;
        let start = closing + EJECTION - flight * IGNITION;
        let gain = self.acceleration * 0.93 - flight;
        // Nothing lasts forever: the fuel pays for speeding up and for keeping pace.
        let burn = (self.life - IGNITION).max(0.0);
        if gain <= 0.0 {
            return 0.0;
        }
        let top = self.closing.max(start);
        let rush = ((top - start) / gain).clamp(0.0, burn);
        let sped = start * rush + 0.5 * gain * rush * rush;
        let fuel = self.delta_v - self.acceleration * rush;
        let cruise = if flight > 0.0 {
            (burn - rush).min(fuel.max(0.0) / flight)
        } else {
            burn - rush
        };
        (coast + sped + (start + gain * rush) * cruise).max(0.0)
    }
}

/// Whether a missile fired now would get there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Envelope {
    /// Even if the target runs.
    Sure,
    /// Only if it does not.
    Marginal,
    Beyond,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Rail {
    Aldeia,
    Forte,
    Bastiao,
    Cidadela,
    Agulha,
    Florete,
    Estoque,
    Rapieira,
    Pua,
    Malho,
    Britadeira,
    Bigorna,
    // Made for one ship each.
    Meridiano,
    Moncao,
    Tridente,
    Alabarda,
    Leque,
    Sabre,
    Mo,
    Saraiva,
    Arrastao,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RailSpec {
    pub name: &'static str,
    pub faction: Faction,
    pub role: &'static str,
    /// m/s
    pub speed: f64,
    /// Millimetres of armour at the nominal speed.
    pub penetration: f64,
    pub damage: f64,
    /// Radius around the path that kills people, metres.
    pub bore: f64,
    /// Radians.
    pub spread: f64,
    /// Added to the ship's heat by each shot.
    pub heat: f64,
    /// Projectiles in one shot.
    pub pellets: usize,
}

impl RailSpec {
    /// A cloud instead of a point: worth nothing from afar.
    pub fn is_buckshot(&self) -> bool {
        self.pellets > 1 && self.spread > 0.001
    }
}

const fn rail(name: &'static str, faction: Faction, role: &'static str) -> RailSpec {
    RailSpec {
        name,
        faction,
        role,
        speed: 14_000.0,
        penetration: 950.0,
        damage: 27.0,
        bore: 0.7,
        spread: 0.000_14,
        heat: 0.045,
        pellets: 1,
    }
}

static RAILS: [RailSpec; 21] = [
    RailSpec {
        speed: 13_000.0,
        penetration: 780.0,
        damage: 23.0,
        bore: 0.55,
        heat: 0.032,
        ..rail("Aldeia 90 mm", Faction::Earth, "Leve")
    },
    rail("Forte 120 mm", Faction::Earth, "Uso geral"),
    RailSpec {
        speed: 13_000.0,
        penetration: 1350.0,
        damage: 40.0,
        bore: 0.95,
        heat: 0.06,
        ..rail("Bastião 155 mm", Faction::Earth, "Pesada")
    },
    RailSpec {
        speed: 11_500.0,
        penetration: 2000.0,
        damage: 62.0,
        bore: 1.4,
        heat: 0.09,
        ..rail(
            "Cidadela 240 mm",
            Faction::Earth,
            "Recarrega devagar e atravessa tudo",
        )
    },
    RailSpec {
        speed: 17_500.0,
        penetration: 760.0,
        damage: 20.0,
        bore: 0.45,
        spread: 0.000_1,
        heat: 0.034,
        ..rail("Agulha 60 mm", Faction::Venus, "Leve e veloz")
    },
    RailSpec {
        speed: 19_000.0,
        penetration: 960.0,
        damage: 25.0,
        bore: 0.55,
        spread: 0.000_09,
        ..rail("Florete 75 mm", Faction::Venus, "Precisa")
    },
    RailSpec {
        speed: 21_000.0,
        penetration: 1250.0,
        damage: 32.0,
        bore: 0.7,
        spread: 0.000_08,
        heat: 0.062,
        ..rail("Estoque 95 mm", Faction::Venus, "Acerta de longe")
    },
    RailSpec {
        speed: 26_000.0,
        penetration: 1600.0,
        damage: 40.0,
        bore: 0.8,
        spread: 0.000_05,
        heat: 0.085,
        ..rail("Rapieira 110 mm", Faction::Venus, "O tiro quase não desvia")
    },
    RailSpec {
        speed: 10_500.0,
        penetration: 720.0,
        damage: 30.0,
        bore: 0.8,
        spread: 0.000_2,
        heat: 0.03,
        ..rail("Pua 130 mm", Faction::Saturn, "Lenta e barata")
    },
    RailSpec {
        speed: 11_000.0,
        penetration: 900.0,
        damage: 40.0,
        bore: 1.0,
        spread: 0.000_2,
        heat: 0.045,
        ..rail("Malho 170 mm", Faction::Saturn, "Muito dano por dentro")
    },
    RailSpec {
        speed: 9_500.0,
        penetration: 480.0,
        damage: 13.0,
        bore: 0.4,
        spread: 0.0026,
        heat: 0.05,
        pellets: 9,
        ..rail(
            "Britadeira",
            Faction::Saturn,
            "Dispara 9 projéteis de uma vez",
        )
    },
    RailSpec {
        speed: 12_000.0,
        penetration: 1500.0,
        damage: 74.0,
        bore: 1.7,
        spread: 0.000_2,
        heat: 0.09,
        ..rail("Bigorna 280 mm", Faction::Saturn, "O maior calibre comum")
    },
    RailSpec {
        speed: 10_000.0,
        penetration: 2700.0,
        damage: 88.0,
        bore: 1.7,
        heat: 0.13,
        ..rail(
            "Meridiano 330 mm",
            Faction::Earth,
            "Um tiro atravessa a nave de ponta a ponta",
        )
    },
    RailSpec {
        speed: 15_000.0,
        penetration: 840.0,
        damage: 17.0,
        bore: 0.55,
        spread: 0.000_18,
        heat: 0.022,
        ..rail("Monção 90 mm", Faction::Earth, "Dispara sem parar")
    },
    RailSpec {
        speed: 13_500.0,
        penetration: 1000.0,
        damage: 17.0,
        bore: 0.6,
        spread: 0.000_7,
        heat: 0.066,
        pellets: 3,
        ..rail(
            "Tridente 95 mm",
            Faction::Earth,
            "Dispara 3 projéteis juntos",
        )
    },
    RailSpec {
        speed: 34_000.0,
        penetration: 1900.0,
        damage: 42.0,
        bore: 0.8,
        spread: 0.000_03,
        heat: 0.12,
        ..rail(
            "Alabarda 130 mm",
            Faction::Venus,
            "O projétil mais veloz de todos",
        )
    },
    RailSpec {
        speed: 20_000.0,
        penetration: 760.0,
        damage: 9.5,
        bore: 0.4,
        spread: 0.000_35,
        heat: 0.06,
        pellets: 5,
        ..rail(
            "Leque 45 mm",
            Faction::Venus,
            "Cinco agulhas quase no mesmo ponto",
        )
    },
    RailSpec {
        speed: 24_000.0,
        penetration: 1250.0,
        damage: 25.0,
        bore: 0.65,
        spread: 0.000_12,
        heat: 0.08,
        pellets: 2,
        ..rail(
            "Sabre 90 mm",
            Faction::Venus,
            "Dispara 2 projéteis lado a lado",
        )
    },
    RailSpec {
        speed: 9_500.0,
        penetration: 1650.0,
        damage: 115.0,
        bore: 2.4,
        spread: 0.000_2,
        heat: 0.13,
        ..rail("Mó 400 mm", Faction::Saturn, "O maior estrago por dentro")
    },
    RailSpec {
        speed: 13_000.0,
        penetration: 880.0,
        damage: 11.5,
        bore: 0.35,
        spread: 0.0012,
        heat: 0.06,
        pellets: 16,
        ..rail(
            "Saraiva",
            Faction::Saturn,
            "Dispara 16 projéteis de uma vez",
        )
    },
    RailSpec {
        speed: 10_500.0,
        penetration: 1100.0,
        damage: 30.0,
        bore: 0.95,
        spread: 0.0006,
        heat: 0.09,
        pellets: 4,
        ..rail(
            "Arrastão 160 mm",
            Faction::Saturn,
            "Dispara 4 projéteis pesados",
        )
    },
];

impl Rail {
    pub const ALL: [Self; 21] = [
        Self::Aldeia,
        Self::Forte,
        Self::Bastiao,
        Self::Cidadela,
        Self::Agulha,
        Self::Florete,
        Self::Estoque,
        Self::Rapieira,
        Self::Pua,
        Self::Malho,
        Self::Britadeira,
        Self::Bigorna,
        Self::Meridiano,
        Self::Moncao,
        Self::Tridente,
        Self::Alabarda,
        Self::Leque,
        Self::Sabre,
        Self::Mo,
        Self::Saraiva,
        Self::Arrastao,
    ];

    /// Whether only one class of ship carries it.
    pub fn is_own(self) -> bool {
        self as usize >= Self::Meridiano as usize
    }

    pub fn spec(self) -> &'static RailSpec {
        &RAILS[self as usize]
    }
}

impl RailSpec {
    /// One projectile at muzzle speed.
    pub fn penetrator(&self, slug: Slug, origin: DVec3, dir: DVec3) -> Penetrator {
        let slug = slug.spec();
        Penetrator {
            weapon: Weapon::Slug,
            origin,
            dir,
            penetration: self.penetration * slug.penetration,
            damage: self.damage * slug.damage,
            radius: self.bore * slug.bore,
            spall: slug.spall,
            fire: slug.fire,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Cannon {
    Guarda,
    Sentinela,
    Baluarte,
    Vespa,
    Libelula,
    Vespao,
    Prego,
    Lixa,
    Marrao,
    // Made for a few ships each: `fit::signature` says which.
    Vigia,
    Muralha,
    Mariposa,
    Ferrao,
    Ralador,
    Martelete,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CannonSpec {
    pub name: &'static str,
    pub faction: Faction,
    pub role: &'static str,
    /// m/s
    pub speed: f64,
    /// Seconds between rounds.
    pub interval: f64,
    /// Radians.
    pub spread: f64,
    /// Turret speed, rad/s.
    pub slew: f64,
    pub penetration: f64,
    pub damage: f64,
    /// Farthest ship it opens fire on, metres.
    pub range: f64,
    /// Radius around the shell that hurts a missile, metres.
    pub burst: f64,
}

const fn cannon(name: &'static str, faction: Faction, role: &'static str) -> CannonSpec {
    CannonSpec {
        name,
        faction,
        role,
        speed: 2400.0,
        interval: 1.0 / 24.0,
        spread: 0.0062,
        slew: 2.6,
        penetration: 62.0,
        damage: 1.3,
        range: 4200.0,
        burst: 0.0,
    }
}

static CANNONS: [CannonSpec; 15] = [
    cannon("Guarda 40 mm", Faction::Earth, "Uso geral"),
    CannonSpec {
        speed: 2600.0,
        interval: 1.0 / 40.0,
        spread: 0.0046,
        slew: 3.0,
        penetration: 48.0,
        damage: 1.0,
        ..cannon(
            "Sentinela 30 mm",
            Faction::Earth,
            "Cadência alta contra mísseis",
        )
    },
    CannonSpec {
        speed: 2300.0,
        interval: 1.0 / 9.0,
        spread: 0.0042,
        slew: 1.0,
        penetration: 125.0,
        damage: 3.2,
        range: 6200.0,
        burst: 1.2,
        ..cannon("Baluarte 76 mm", Faction::Earth, "Acerta naves de longe")
    },
    CannonSpec {
        speed: 2900.0,
        interval: 1.0 / 26.0,
        spread: 0.0048,
        slew: 3.4,
        penetration: 50.0,
        damage: 1.0,
        range: 4400.0,
        ..cannon("Vespa 25 mm", Faction::Venus, "Precisa e ágil")
    },
    CannonSpec {
        speed: 3500.0,
        interval: 1.0 / 36.0,
        spread: 0.0036,
        slew: 3.8,
        penetration: 58.0,
        damage: 1.1,
        range: 5000.0,
        ..cannon(
            "Libélula 27 mm",
            Faction::Venus,
            "Alcança o míssil mais longe",
        )
    },
    CannonSpec {
        speed: 3300.0,
        interval: 1.0 / 11.0,
        spread: 0.0030,
        slew: 1.4,
        penetration: 110.0,
        damage: 2.2,
        range: 6000.0,
        ..cannon("Vespão 50 mm", Faction::Venus, "Acerta naves com precisão")
    },
    CannonSpec {
        speed: 2200.0,
        interval: 1.0 / 22.0,
        spread: 0.0078,
        slew: 2.4,
        penetration: 66.0,
        damage: 1.5,
        range: 3900.0,
        ..cannon("Prego 45 mm", Faction::Saturn, "Simples e robusto")
    },
    CannonSpec {
        speed: 2100.0,
        interval: 1.0 / 15.0,
        spread: 0.0075,
        slew: 2.4,
        penetration: 40.0,
        damage: 1.7,
        range: 3600.0,
        burst: 8.0,
        ..cannon(
            "Lixa 60 mm",
            Faction::Saturn,
            "Granadas que explodem perto do míssil",
        )
    },
    CannonSpec {
        speed: 1900.0,
        interval: 1.0 / 6.0,
        spread: 0.0052,
        slew: 0.9,
        penetration: 190.0,
        damage: 6.0,
        range: 5200.0,
        burst: 2.0,
        ..cannon(
            "Marrão 105 mm",
            Faction::Saturn,
            "Demole o que estiver perto",
        )
    },
    CannonSpec {
        speed: 2900.0,
        interval: 1.0 / 30.0,
        spread: 0.0040,
        slew: 2.8,
        penetration: 44.0,
        damage: 1.15,
        range: 4000.0,
        burst: 3.0,
        ..cannon(
            "Vigia 35 mm",
            Faction::Earth,
            "Espoleta de perto, só defende",
        )
    },
    CannonSpec {
        speed: 2500.0,
        interval: 1.0 / 13.0,
        spread: 0.0052,
        slew: 1.3,
        penetration: 100.0,
        damage: 2.3,
        range: 5600.0,
        ..cannon(
            "Muralha 57 mm",
            Faction::Earth,
            "Quatro canos, um muro de aço",
        )
    },
    CannonSpec {
        speed: 3700.0,
        interval: 1.0 / 46.0,
        spread: 0.0042,
        slew: 4.2,
        penetration: 40.0,
        damage: 0.85,
        range: 4600.0,
        ..cannon("Mariposa 22 mm", Faction::Venus, "Vira muito rápido")
    },
    CannonSpec {
        speed: 3600.0,
        interval: 1.0 / 7.0,
        spread: 0.0024,
        slew: 1.2,
        penetration: 145.0,
        damage: 2.6,
        range: 6800.0,
        ..cannon(
            "Ferrão 65 mm",
            Faction::Venus,
            "O cano mais longo da classe",
        )
    },
    CannonSpec {
        speed: 2000.0,
        interval: 1.0 / 10.0,
        spread: 0.0082,
        slew: 2.0,
        penetration: 46.0,
        damage: 2.2,
        range: 3500.0,
        burst: 12.0,
        ..cannon(
            "Ralador 80 mm",
            Faction::Saturn,
            "Nuvem de pregos contra salvas",
        )
    },
    CannonSpec {
        speed: 1800.0,
        interval: 1.0 / 4.2,
        spread: 0.0050,
        slew: 0.8,
        penetration: 230.0,
        damage: 8.2,
        range: 5000.0,
        burst: 2.0,
        ..cannon(
            "Martelete 130 mm",
            Faction::Saturn,
            "Dois canos que batem em sequência",
        )
    },
];

impl Cannon {
    pub const ALL: [Self; 15] = [
        Self::Guarda,
        Self::Sentinela,
        Self::Baluarte,
        Self::Vespa,
        Self::Libelula,
        Self::Vespao,
        Self::Prego,
        Self::Lixa,
        Self::Marrao,
        Self::Vigia,
        Self::Muralha,
        Self::Mariposa,
        Self::Ferrao,
        Self::Ralador,
        Self::Martelete,
    ];

    /// Only fits the few ships it was made for.
    pub fn is_signature(self) -> bool {
        self as usize >= 9
    }

    pub fn spec(self) -> &'static CannonSpec {
        &CANNONS[self as usize]
    }
}

impl CannonSpec {
    pub fn penetrator(&self, belt: Belt, origin: DVec3, dir: DVec3) -> Penetrator {
        let belt = belt.spec();
        Penetrator {
            weapon: Weapon::Pdc,
            origin,
            dir,
            penetration: self.penetration * belt.penetration,
            damage: self.damage * belt.damage,
            radius: 0.1,
            spall: 1.0,
            fire: 0.0,
        }
    }

    /// Damage one round does to a missile, in the scale of `MissileSpec::hardness`.
    pub fn stopping_power(&self) -> f64 {
        self.damage / 1.3
    }
}

/// What a class carries. The missile is the one it was designed around; the magazines may
/// hold others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Arsenal {
    pub missile: Missile,
    pub rail: Rail,
    pub cannon: Cannon,
    pub special: Option<Special>,
}

/// What a railgun throws.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Slug {
    #[default]
    Dart,
    /// A longer, thinner rod.
    Lance,
    /// Comes apart once it is inside.
    Frangible,
    /// Burns whatever holds air or propellant.
    Incendiary,
}

/// Changes a munition makes to what the gun does by itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlugSpec {
    pub name: &'static str,
    pub role: &'static str,
    pub penetration: f64,
    pub damage: f64,
    /// Radius around the path that kills people.
    pub bore: f64,
    /// Splinters behind the armour, relative to a plain dart.
    pub spall: f64,
    /// Chance of leaving a fire in each part it crosses.
    pub fire: f64,
}

impl Slug {
    pub const ALL: [Self; 4] = [Self::Dart, Self::Lance, Self::Frangible, Self::Incendiary];

    pub fn spec(self) -> SlugSpec {
        let dart = SlugSpec {
            name: "Dardo",
            role: "Serve para tudo",
            penetration: 1.0,
            damage: 1.0,
            bore: 1.0,
            spall: 1.0,
            fire: 0.0,
        };
        match self {
            Self::Dart => dart,
            Self::Lance => SlugSpec {
                name: "Lança",
                role: "Fura mais e estraga menos",
                penetration: 1.4,
                damage: 0.72,
                bore: 0.7,
                spall: 0.7,
                ..dart
            },
            Self::Frangible => SlugSpec {
                name: "Estilhaçante",
                role: "Despedaça por dentro, mas para em blindagem grossa",
                penetration: 0.6,
                damage: 1.35,
                bore: 1.5,
                spall: 2.2,
                ..dart
            },
            Self::Incendiary => SlugSpec {
                name: "Incendiário",
                role: "Põe fogo em compartimentos e tanques",
                penetration: 0.82,
                damage: 0.85,
                spall: 0.9,
                fire: 0.55,
                ..dart
            },
        }
    }
}

/// What the defence cannons are fed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Belt {
    #[default]
    Mixed,
    /// Bursts near missiles.
    Proximity,
    /// Solid tungsten for ships.
    Tungsten,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BeltSpec {
    pub name: &'static str,
    pub role: &'static str,
    pub penetration: f64,
    pub damage: f64,
    /// Added to the burst radius against missiles, metres.
    pub burst: f64,
}

impl Belt {
    pub const ALL: [Self; 3] = [Self::Mixed, Self::Proximity, Self::Tungsten];

    pub fn spec(self) -> BeltSpec {
        match self {
            Self::Mixed => BeltSpec {
                name: "Mista",
                role: "Um pouco de cada",
                penetration: 1.0,
                damage: 1.0,
                burst: 0.0,
            },
            Self::Proximity => BeltSpec {
                name: "Proximidade",
                role: "Explode perto do míssil e mal arranha naves",
                penetration: 0.45,
                damage: 0.9,
                burst: 1.1,
            },
            Self::Tungsten => BeltSpec {
                name: "Tungstênio",
                role: "Fura naves, mas só derruba míssil em acerto cheio",
                penetration: 1.5,
                damage: 0.95,
                burst: -0.3,
            },
        }
    }
}

/// Weapons only some ships carry, one kind each, fired with their own key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Special {
    Farol,
    Prisma,
    Macarico,
    Trovao,
    Clava,
    Pilao,
    Granizo,
    Enxame,
    Chuvisco,
    Ourico,
    Caravela,
    Abrolho,
    Estatica,
    Veu,
    Chiado,
    Balestra,
    Virote,
    Ariete,
    // Made for one ship each.
    Alvorada,
    Geleira,
    Catapulta,
    Revoada,
    Vesper,
    Falange,
    Pregueiro,
    Forja,
    Vulcao,
}

/// How a special weapon works.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// Light, at once and without ammunition, paid for in heat.
    Laser,
    /// Heavy shells that burst beside the target.
    Howitzer,
    /// Unguided rockets, a whole pod at a time.
    Rockets,
    /// Missiles that wait.
    Mines(Missile),
    /// A slow, heavy slug that corrects its course while its gas lasts.
    Coilgun,
    /// Noise that blinds whoever is in front of it, and tells everybody where it comes from.
    Jammer,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpecialSpec {
    pub name: &'static str,
    pub faction: Faction,
    pub role: &'static str,
    pub method: Method,
    /// Per mount; nothing for lasers.
    pub rounds: u32,
    /// Seconds between shots, or between pods for rockets.
    pub reload: f64,
    /// Rounds in one go.
    pub volley: u32,
    /// m/s
    pub speed: f64,
    /// Farthest useful shot, metres.
    pub range: f64,
    pub spread: f64,
    pub penetration: f64,
    pub damage: f64,
    /// Splinters of a shell or rocket.
    pub fragments: usize,
    /// Distance from the hull, or from a missile, at which a shell bursts, metres.
    pub fuse: f64,
    /// Speed a guided slug can spend correcting its course, m/s.
    pub steer: f64,
    /// Added to the heat of the ship by a shot, or by a second of light.
    pub heat: f64,
}

const fn laser(name: &'static str, faction: Faction, role: &'static str) -> SpecialSpec {
    SpecialSpec {
        name,
        faction,
        role,
        method: Method::Laser,
        rounds: 0,
        reload: 0.0,
        volley: 1,
        speed: 3.0e8,
        range: 7_000.0,
        spread: 0.0,
        penetration: 6.0,
        // Hardness of a missile burned through in a second, at point-blank range.
        damage: 5.0,
        fragments: 0,
        fuse: 0.0,
        steer: 0.0,
        heat: 0.030,
    }
}

const fn howitzer(name: &'static str, faction: Faction, role: &'static str) -> SpecialSpec {
    SpecialSpec {
        method: Method::Howitzer,
        rounds: 36,
        reload: 3.4,
        speed: 4_200.0,
        range: 11_000.0,
        spread: 0.0016,
        penetration: 260.0,
        damage: 10.0,
        fragments: 16,
        fuse: 16.0,
        heat: 0.012,
        ..laser(name, faction, role)
    }
}

const fn rockets(name: &'static str, faction: Faction, role: &'static str) -> SpecialSpec {
    SpecialSpec {
        method: Method::Rockets,
        rounds: 36,
        reload: 9.0,
        volley: 6,
        speed: 1_900.0,
        range: 4_800.0,
        spread: 0.0085,
        penetration: 330.0,
        damage: 10.5,
        fragments: 8,
        fuse: 0.0,
        heat: 0.004,
        ..laser(name, faction, role)
    }
}

const fn mines(
    name: &'static str,
    faction: Faction,
    kind: Missile,
    role: &'static str,
) -> SpecialSpec {
    SpecialSpec {
        method: Method::Mines(kind),
        rounds: 8,
        reload: 4.0,
        speed: 25.0,
        range: 3_600.0,
        ..laser(name, faction, role)
    }
}

const fn coilgun(name: &'static str, faction: Faction, role: &'static str) -> SpecialSpec {
    SpecialSpec {
        method: Method::Coilgun,
        rounds: 20,
        reload: 9.0,
        speed: 3_000.0,
        range: 13_000.0,
        spread: 0.0010,
        penetration: 700.0,
        damage: 24.0,
        steer: 420.0,
        heat: 0.030,
        ..laser(name, faction, role)
    }
}

/// `damage` is how loud it is.
const fn jammer(name: &'static str, faction: Faction, role: &'static str) -> SpecialSpec {
    SpecialSpec {
        method: Method::Jammer,
        range: 14_000.0,
        penetration: 0.0,
        damage: 2.2,
        heat: 0.016,
        ..laser(name, faction, role)
    }
}

static SPECIALS: [SpecialSpec; 27] = [
    laser(
        "Farol 2 MW",
        Faction::Earth,
        "Queima mísseis sem gastar munição",
    ),
    SpecialSpec {
        range: 9_500.0,
        damage: 5.6,
        heat: 0.036,
        ..laser(
            "Prisma 3 MW",
            Faction::Venus,
            "Alcança mais longe e esquenta mais",
        )
    },
    SpecialSpec {
        range: 4_600.0,
        damage: 8.0,
        penetration: 14.0,
        heat: 0.032,
        ..laser(
            "Maçarico 5 MW",
            Faction::Saturn,
            "Corta com mais força a curta distância",
        )
    },
    howitzer(
        "Trovão 203 mm",
        Faction::Earth,
        "Granadas que explodem ao lado do alvo",
    ),
    SpecialSpec {
        reload: 2.4,
        speed: 5_400.0,
        spread: 0.0011,
        penetration: 220.0,
        damage: 7.5,
        fragments: 11,
        rounds: 44,
        ..howitzer(
            "Clava 155 mm",
            Faction::Venus,
            "Dispara rápido e quase sem desvio",
        )
    },
    SpecialSpec {
        reload: 5.2,
        speed: 3_200.0,
        spread: 0.0022,
        penetration: 340.0,
        damage: 15.0,
        fragments: 28,
        fuse: 26.0,
        rounds: 28,
        range: 9_600.0,
        ..howitzer(
            "Pilão 280 mm",
            Faction::Saturn,
            "Demora, mas espalha muito estilhaço",
        )
    },
    rockets(
        "Granizo 122 mm",
        Faction::Earth,
        "Solta 6 foguetes sem guiagem",
    ),
    SpecialSpec {
        volley: 8,
        rounds: 48,
        speed: 2_500.0,
        spread: 0.0075,
        penetration: 240.0,
        damage: 6.5,
        ..rockets(
            "Enxame 90 mm",
            Faction::Venus,
            "Solta 8 foguetes mais rápidos",
        )
    },
    SpecialSpec {
        volley: 10,
        rounds: 50,
        reload: 12.0,
        spread: 0.0130,
        fragments: 14,
        ..rockets(
            "Chuvisco 140 mm",
            Faction::Saturn,
            "Solta 10 foguetes que cobrem uma área",
        )
    },
    mines(
        "Ouriço",
        Faction::Earth,
        Missile::Ourico,
        "Salta sobre quem passa perto",
    ),
    mines(
        "Caravela",
        Faction::Venus,
        Missile::Caravela,
        "Quase não aparece no radar",
    ),
    mines(
        "Abrolho",
        Faction::Saturn,
        Missile::Abrolho,
        "Resiste a tiros e espalha mais estilhaço",
    ),
    jammer(
        "Estática",
        Faction::Earth,
        "Cega os sensores de quem está na frente",
    ),
    SpecialSpec {
        damage: 1.8,
        heat: 0.010,
        ..jammer(
            "Véu",
            Faction::Venus,
            "Cega os sensores e quase não esquenta",
        )
    },
    SpecialSpec {
        damage: 3.0,
        heat: 0.026,
        ..jammer(
            "Chiado",
            Faction::Saturn,
            "Cega mais os sensores e esquenta mais",
        )
    },
    coilgun(
        "Balestra 240 mm",
        Faction::Earth,
        "Projétil lento que corrige o rumo",
    ),
    SpecialSpec {
        rounds: 26,
        reload: 7.0,
        speed: 3_800.0,
        range: 15_000.0,
        penetration: 560.0,
        damage: 18.0,
        steer: 520.0,
        heat: 0.026,
        ..coilgun(
            "Virote 180 mm",
            Faction::Venus,
            "Projétil guiado mais leve, rápido e ágil",
        )
    },
    SpecialSpec {
        rounds: 14,
        reload: 12.0,
        speed: 2_400.0,
        range: 11_000.0,
        penetration: 980.0,
        damage: 36.0,
        steer: 330.0,
        heat: 0.040,
        ..coilgun(
            "Aríete 320 mm",
            Faction::Saturn,
            "Projétil guiado pesado, que mal faz curva",
        )
    },
    SpecialSpec {
        range: 8_800.0,
        damage: 7.0,
        heat: 0.042,
        ..laser(
            "Alvorada 6 MW",
            Faction::Earth,
            "Queima vários mísseis antes que cheguem",
        )
    },
    SpecialSpec {
        rounds: 16,
        reload: 8.5,
        speed: 3_600.0,
        range: 12_000.0,
        penetration: 420.0,
        damage: 24.0,
        fragments: 44,
        fuse: 30.0,
        heat: 0.026,
        ..howitzer(
            "Geleira 380 mm",
            Faction::Earth,
            "Uma granada arranca tudo que está fora do casco",
        )
    },
    SpecialSpec {
        rounds: 12,
        reload: 24.0,
        speed: 2_700.0,
        range: 14_500.0,
        penetration: 1_400.0,
        damage: 30.0,
        steer: 200.0,
        heat: 0.050,
        ..coilgun(
            "Catapulta 400 mm",
            Faction::Earth,
            "Projétil guiado que fura couraçados",
        )
    },
    SpecialSpec {
        volley: 16,
        rounds: 96,
        reload: 13.0,
        speed: 2_900.0,
        spread: 0.0110,
        penetration: 170.0,
        damage: 4.8,
        fragments: 5,
        ..rockets(
            "Revoada 70 mm",
            Faction::Venus,
            "Solta 16 foguetes de uma vez",
        )
    },
    SpecialSpec {
        range: 12_500.0,
        damage: 6.2,
        heat: 0.046,
        ..laser(
            "Vésper 7 MW",
            Faction::Venus,
            "O laser que alcança mais longe",
        )
    },
    SpecialSpec {
        rounds: 40,
        reload: 6.2,
        speed: 4_600.0,
        range: 16_000.0,
        penetration: 330.0,
        damage: 6.5,
        steer: 700.0,
        heat: 0.020,
        ..coilgun(
            "Falange 120 mm",
            Faction::Venus,
            "Projéteis guiados em sequência rápida",
        )
    },
    SpecialSpec {
        volley: 5,
        rounds: 25,
        reload: 10.0,
        speed: 1_500.0,
        spread: 0.0100,
        penetration: 420.0,
        damage: 17.0,
        fragments: 34,
        ..rockets(
            "Pregueiro 220 mm",
            Faction::Saturn,
            "Foguetes grossos, cheios de pregos",
        )
    },
    SpecialSpec {
        range: 3_600.0,
        damage: 13.0,
        penetration: 26.0,
        heat: 0.052,
        ..laser(
            "Forja 12 MW",
            Faction::Saturn,
            "De perto, corta até o casco",
        )
    },
    SpecialSpec {
        rounds: 14,
        reload: 11.5,
        speed: 2_700.0,
        range: 8_800.0,
        spread: 0.0026,
        penetration: 380.0,
        damage: 30.0,
        fragments: 66,
        fuse: 44.0,
        heat: 0.030,
        ..howitzer(
            "Vulcão 450 mm",
            Faction::Saturn,
            "Explode longe do alvo e cobre a nave de estilhaço",
        )
    },
];

impl Special {
    pub const ALL: [Self; 27] = [
        Self::Farol,
        Self::Prisma,
        Self::Macarico,
        Self::Trovao,
        Self::Clava,
        Self::Pilao,
        Self::Granizo,
        Self::Enxame,
        Self::Chuvisco,
        Self::Ourico,
        Self::Caravela,
        Self::Abrolho,
        Self::Estatica,
        Self::Veu,
        Self::Chiado,
        Self::Balestra,
        Self::Virote,
        Self::Ariete,
        Self::Alvorada,
        Self::Geleira,
        Self::Catapulta,
        Self::Revoada,
        Self::Vesper,
        Self::Falange,
        Self::Pregueiro,
        Self::Forja,
        Self::Vulcao,
    ];

    /// Whether only one class of ship carries it.
    pub fn is_own(self) -> bool {
        self as usize >= Self::Alvorada as usize
    }

    pub fn spec(self) -> &'static SpecialSpec {
        &SPECIALS[self as usize]
    }
}

impl SpecialSpec {
    /// Runs on power alone: there is no ammunition to count.
    pub fn needs_no_rounds(&self) -> bool {
        matches!(self.method, Method::Laser | Method::Jammer)
    }

    /// A shell or rocket striking the hull.
    pub fn penetrator(&self, origin: DVec3, dir: DVec3) -> Penetrator {
        Penetrator {
            weapon: match self.method {
                Method::Laser | Method::Jammer => Weapon::Laser,
                Method::Rockets => Weapon::Rocket,
                Method::Coilgun => Weapon::Coil,
                Method::Howitzer | Method::Mines(_) => Weapon::Shell,
            },
            origin,
            dir,
            penetration: self.penetration,
            damage: self.damage,
            radius: 0.5,
            spall: 1.0,
            fire: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_and_names_line_up() {
        for (index, missile) in Missile::ALL.into_iter().enumerate() {
            assert_eq!(missile as usize, index);
        }
        for faction in Faction::ALL {
            let interceptor = Missile::interceptor(faction).spec();
            assert_eq!(interceptor.faction, faction);
            assert!(interceptor.damage <= 0.0, "it is not for ships");
        }
        for (index, rail) in Rail::ALL.into_iter().enumerate() {
            assert_eq!(rail as usize, index);
        }
        for (index, cannon) in Cannon::ALL.into_iter().enumerate() {
            assert_eq!(cannon as usize, index);
        }
        for (index, special) in Special::ALL.into_iter().enumerate() {
            assert_eq!(special as usize, index);
            if let Method::Mines(kind) = special.spec().method {
                assert_eq!(kind.spec().name, special.spec().name);
                assert!(kind.spec().ambush > 0.0);
            }
        }
    }

    #[test]
    fn no_two_nations_share_a_weapon_and_no_weapon_is_a_copy() {
        for faction in Faction::ALL {
            let missiles = Missile::ALL.iter().filter(|m| m.spec().faction == faction);
            assert_eq!(missiles.count(), 8);
        }
        for (index, one) in Missile::ALL.iter().enumerate() {
            for other in &Missile::ALL[index + 1..] {
                let (one, other) = (one.spec(), other.spec());
                assert_ne!(one.name, other.name);
                let same = (one.acceleration - other.acceleration).abs() < 1e-9
                    && (one.life - other.life).abs() < 1e-9;
                assert!(!same, "{} and {}", one.name, other.name);
            }
        }
    }

    #[test]
    fn running_away_shortens_every_reach() {
        for missile in Missile::ALL {
            let spec = missile.spec();
            let (still, running) = (spec.reach(0.0, 0.0), spec.reach(0.0, 5.0 * G));
            assert!(running < still, "{}", spec.name);
            assert!(spec.reach(400.0, 0.0) > still, "{}", spec.name);
            assert!(still > 9_000.0, "{}: {still:.0} m", spec.name);
        }
    }
}
