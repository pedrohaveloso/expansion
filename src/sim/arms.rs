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
    }
}

static MISSILES: [MissileSpec; 18] = [
    MissileSpec {
        acceleration: 24.0 * G,
        closing: 1700.0,
        delta_v: 6000.0,
        life: 13.0,
        hardness: 3.0,
        penetration: 420.0,
        damage: 28.0,
        fragments: 20,
        ..missile("Brisa", Faction::Earth, "Curto alcance, leve")
    },
    missile("Minuano", Faction::Earth, "Uso geral"),
    MissileSpec {
        acceleration: 21.0 * G,
        closing: 2300.0,
        delta_v: 14_000.0,
        life: 34.0,
        hardness: 4.0,
        penetration: 500.0,
        ..missile("Mistral", Faction::Earth, "Longo alcance")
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
        ..missile("Siroco", Faction::Earth, "Pesado, contra naves grandes")
    },
    MissileSpec {
        acceleration: 28.0 * G,
        closing: 2100.0,
        delta_v: 11_000.0,
        life: 23.0,
        hardness: 5.0,
        penetration: 560.0,
        wits: 0.75,
        ..missile("Zonda", Faction::Earth, "Buscador que ignora iscas")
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
        ..missile("Harmatã", Faction::Earth, "Longo alcance, abre em 4 ogivas")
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
        ..missile("Naja", Faction::Venus, "Curto alcance, muito ágil")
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
        ..missile("Urutu", Faction::Venus, "Uso geral, rápido")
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
        ..missile(
            "Áspide",
            Faction::Venus,
            "O mais rápido, pouco tempo de reação",
        )
    },
    MissileSpec {
        acceleration: 25.0 * G,
        closing: 1800.0,
        life: 20.0,
        hardness: 2.0,
        penetration: 500.0,
        signature: 0.5,
        wits: 0.3,
        ..missile("Serpe", Faction::Venus, "Furtivo, detectado tarde")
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
        ..missile("Basilisco", Faction::Venus, "Longo alcance e veloz")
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
        ..missile("Surucucu", Faction::Venus, "Perfurante, contra couraçados")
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
        ..missile("Rebite", Faction::Saturn, "Pequeno e numeroso")
    },
    MissileSpec {
        acceleration: 23.0 * G,
        closing: 1750.0,
        life: 21.0,
        hardness: 5.0,
        penetration: 500.0,
        fragments: 28,
        ..missile("Arpão", Faction::Saturn, "Uso geral, resistente")
    },
    MissileSpec {
        acceleration: 22.0 * G,
        closing: 1850.0,
        life: 19.0,
        hardness: 5.0,
        penetration: 1250.0,
        damage: 38.0,
        fragments: 8,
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
        ..missile(
            "Marreta",
            Faction::Saturn,
            "Lento, enorme, difícil de abater",
        )
    },
    MissileSpec {
        acceleration: 20.0 * G,
        closing: 1700.0,
        life: 26.0,
        hardness: 6.0,
        splits: Some((Missile::Rebite, 6)),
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
        ..missile("Picareta", Faction::Saturn, "O de maior alcance")
    },
];

/// Seconds between leaving the tube and lighting the motor.
pub const IGNITION: f64 = 0.9;
/// Speed at which a tube pushes a missile out, m/s.
pub const EJECTION: f64 = 45.0;

impl Missile {
    pub const ALL: [Self; 18] = [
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
    ];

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

static RAILS: [RailSpec; 12] = [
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
        ..rail("Cidadela 240 mm", Faction::Earth, "Lenta, atravessa tudo")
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
        ..rail("Estoque 95 mm", Faction::Venus, "Longa distância")
    },
    RailSpec {
        speed: 26_000.0,
        penetration: 1600.0,
        damage: 40.0,
        bore: 0.8,
        spread: 0.000_05,
        heat: 0.085,
        ..rail(
            "Rapieira 110 mm",
            Faction::Venus,
            "A mais veloz, quase sem desvio",
        )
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
            "Cartucho de 9 projéteis, de perto",
        )
    },
    RailSpec {
        speed: 12_000.0,
        penetration: 1500.0,
        damage: 74.0,
        bore: 1.7,
        spread: 0.000_2,
        heat: 0.09,
        ..rail("Bigorna 280 mm", Faction::Saturn, "O maior calibre")
    },
];

impl Rail {
    pub const ALL: [Self; 12] = [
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
    ];

    pub fn spec(self) -> &'static RailSpec {
        &RAILS[self as usize]
    }
}

impl RailSpec {
    /// One projectile at muzzle speed.
    pub fn penetrator(&self, origin: DVec3, dir: DVec3) -> Penetrator {
        Penetrator {
            weapon: Weapon::Slug,
            origin,
            dir,
            penetration: self.penetration,
            damage: self.damage,
            radius: self.bore,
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

static CANNONS: [CannonSpec; 9] = [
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
        ..cannon("Baluarte 76 mm", Faction::Earth, "Contra naves, de longe")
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
        ..cannon("Vespão 50 mm", Faction::Venus, "Contra naves, com precisão")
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
        ..cannon("Marrão 105 mm", Faction::Saturn, "Curto, pesado, demolidor")
    },
];

impl Cannon {
    pub const ALL: [Self; 9] = [
        Self::Guarda,
        Self::Sentinela,
        Self::Baluarte,
        Self::Vespa,
        Self::Libelula,
        Self::Vespao,
        Self::Prego,
        Self::Lixa,
        Self::Marrao,
    ];

    pub fn spec(self) -> &'static CannonSpec {
        &CANNONS[self as usize]
    }
}

impl CannonSpec {
    pub fn penetrator(&self, origin: DVec3, dir: DVec3) -> Penetrator {
        Penetrator {
            weapon: Weapon::Pdc,
            origin,
            dir,
            penetration: self.penetration,
            damage: self.damage,
            radius: 0.1,
        }
    }

    /// Damage one round does to a missile, in the scale of `MissileSpec::hardness`.
    pub fn stopping_power(&self) -> f64 {
        self.damage / 1.3
    }
}

/// What a class carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Arsenal {
    pub missile: Missile,
    pub rail: Rail,
    pub cannon: Cannon,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_and_names_line_up() {
        for (index, missile) in Missile::ALL.into_iter().enumerate() {
            assert_eq!(missile as usize, index);
        }
        for (index, rail) in Rail::ALL.into_iter().enumerate() {
            assert_eq!(rail as usize, index);
        }
        for (index, cannon) in Cannon::ALL.into_iter().enumerate() {
            assert_eq!(cannon as usize, index);
        }
    }

    #[test]
    fn no_two_nations_share_a_weapon_and_no_weapon_is_a_copy() {
        for faction in Faction::ALL {
            let missiles = Missile::ALL.iter().filter(|m| m.spec().faction == faction);
            assert_eq!(missiles.count(), 6);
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
