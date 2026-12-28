//! Hand-made battles: the operations and the endless mode.

use super::ai::{Order, Pilot};
use super::arms::Missile;
use super::field::Place;
use super::mission::{Objective, Reinforcement};
use super::ship::{NEUTRAL, PdcMode};
use super::spec::{Faction, ShipClass, spec};
use super::{Battle, ShipId, WEAPONS_LOCK};
use ShipClass as C;
use bevy::math::DVec3;

pub struct Operation {
    pub title: &'static str,
    pub briefing: &'static str,
    /// One line of advice, shown again after a defeat.
    pub advice: &'static str,
    build: fn(&mut Setting),
}

/// Everything an operation needs to put its pieces on the table.
struct Setting {
    battle: Battle,
    player: ShipClass,
    skill: f64,
}

pub const OPERATIONS: [Operation; 12] = [
    Operation {
        title: "Carga proibida",
        briefing: "Um cargueiro leva peças de reator sem registro. Tire-o de ação antes que ele escape com a escolta.",
        advice: "O cargueiro é lento. Mire no motor dele e cuide da escolta depois.",
        build: contraband,
    },
    Operation {
        title: "Comboio de gelo",
        briefing: "Três cargueiros precisam de dois minutos e meio para sair da área. Basta que um chegue.",
        advice: "Fique entre o comboio e os mísseis: seus canhões também protegem quem está perto.",
        build: convoy,
    },
    Operation {
        title: "Porto fechado",
        briefing: "O entreposto inimigo controla a rota. Ele não se move, mas tem quatro railguns e muita munição.",
        advice: "Aproxime-se por trás das rochas. Salvas combinadas com os aliados vencem a defesa dele.",
        build: siege,
    },
    Operation {
        title: "Rota de fuga",
        briefing: "Você caiu numa emboscada. Não precisa vencer: abra 22 km de distância de todos eles.",
        advice: "Aperte J para recuar. Destruir o motor de quem persegue vale mais que destruir a nave.",
        build: breakout,
    },
    Operation {
        title: "Quatro minutos",
        briefing: "O resgate chega em quatro minutos. Até lá, os inimigos vêm em grupos.",
        advice: "Guarde iscas e mísseis para o fim, e use as calmarias para reparar.",
        build: last_stand,
    },
    Operation {
        title: "Pedra sobre pedra",
        briefing: "Lanchas de mísseis se escondem num campo denso de asteroides. Limpe a área.",
        advice: "De perto, os canhões em fogo livre valem mais que a railgun.",
        build: ambush,
    },
    Operation {
        title: "Três bandeiras",
        briefing: "As três nações chegaram ao mesmo ponto ao mesmo tempo. Vence a última que restar.",
        advice: "Deixe os outros dois gastarem munição antes de entrar.",
        build: three_flags,
    },
    Operation {
        title: "Peso morto",
        briefing: "Um encouraçado com tripulação veterana e duas escoltas. Você tem uma esquadra leve.",
        advice: "Espalhe a esquadra, desarme as torres e termine com mísseis.",
        build: giant,
    },
    Operation {
        title: "Barril de pólvora",
        briefing: "Quatro naves escoltam um petroleiro cheio e não saem de perto dele. O tanque explode com um tiro.",
        advice: "Acerte o petroleiro enquanto a escolta está ao lado, e fique a mais de 2 km quando ele explodir.",
        build: powder_keg,
    },
    Operation {
        title: "Rota de cruzeiro",
        briefing: "Três naves inimigas se escondem atrás de uma nave de passageiros. Um tiro nosso nela encerra a operação.",
        advice: "Dê a volta até ter o alvo contra o espaço vazio, e deixe os canhões em cessar-fogo.",
        build: bystanders,
    },
    Operation {
        title: "Quatro braços",
        briefing: "A estação Angrboda tem uma bateria e um paiol na ponta de cada braço. Tire-a de ação.",
        advice: "Desarme um braço de cada vez e use a massa da própria estação como escudo contra os outros.",
        build: stronghold,
    },
    Operation {
        title: "Uma só ogiva",
        briefing: "Um encouraçado avança com escolta pesada. Você leva uma única ogiva nuclear dirigida, a Aurora.",
        advice: "Ela queima um cone inteiro a 4 km do alvo. Espere as naves se alinharem antes de lançar.",
        build: single_shot,
    },
];

impl Operation {
    pub fn battle(&self, player: ShipClass, skill: f64, place: Place, seed: u64) -> Battle {
        let mut battle = Battle::new(seed);
        battle.place = place;
        let mut setting = Setting {
            battle,
            player,
            skill,
        };
        (self.build)(&mut setting);
        let mut battle = setting.battle;
        battle.director.skill = skill;
        battle.lay_bare_for(skill);
        battle.man_hangars();
        battle.lock_weapons(WEAPONS_LOCK);
        battle
    }
}

/// A firing range: three ships of another nation, ever farther and larger, that never shoot.
pub fn range(player: ShipClass, place: Place, seed: u64) -> Battle {
    let mut battle = Battle::new(seed);
    battle.place = place;
    battle.objective = Objective::Practice;
    battle.lay_bare();
    let mut setting = Setting {
        battle,
        player,
        skill: 0.0,
    };
    setting.flagship(DVec3::ZERO, DVec3::NEG_Z);
    let rivals = ShipClass::core(setting.rival());
    let mut battle = setting.battle;
    for (class, x, z) in [
        (rivals[0], -400.0, -3_000.0),
        (rivals[1], 700.0, -6_000.0),
        (rivals[2], -300.0, -10_000.0),
    ] {
        let name = spec(class).names()[0].into();
        let target = battle.add_ship(class, name, 1, DVec3::new(x, 150.0, z), None);
        let ship = &mut battle.ships[target.0];
        ship.face(DVec3::X);
        ship.controls.pdc_mode = PdcMode::Hold;
    }
    battle.man_hangars();
    battle
}

/// Waves without end, alone among the rocks.
pub fn endless(player: ShipClass, skill: f64, place: Place, seed: u64) -> Battle {
    let mut battle = Battle::new(seed);
    battle.place = place;
    battle.objective = Objective::Endless;
    battle.director.skill = skill;
    battle.lay_bare_for(skill);
    let mut setting = Setting {
        battle,
        player,
        skill,
    };
    setting.flagship(DVec3::ZERO, DVec3::NEG_Z);
    setting.battle.scatter_rocks(20, 11_000.0);
    setting.battle.man_hangars();
    setting.battle
}

impl Battle {
    /// Puts one more ship beside the flagship, flown by a guest.
    pub fn escort(&mut self, class: ShipClass, index: usize) -> ShipId {
        let flagship = &self.ships[0];
        let (home, team, vel, safety) =
            (flagship.pos, flagship.team, flagship.vel, flagship.safety);
        let forward = flagship.forward();
        let beam = forward.cross(DVec3::Y).normalize_or(DVec3::X);
        let side = if index.is_multiple_of(2) { -1.0 } else { 1.0 };
        let mut pos = home + beam * side * (700.0 + 350.0 * (index / 2) as f64) - forward * 250.0;
        let radius = spec(class).radius;
        // Someone or something may already be there.
        while self
            .ships
            .iter()
            .any(|ship| ship.pos.distance(pos) < ship.spec.radius + radius + 150.0)
            || self
                .rocks
                .iter()
                .any(|rock| rock.center.distance(pos) < rock.radius + radius + 150.0)
        {
            pos += DVec3::Y * 220.0;
        }
        let names = spec(class).names();
        let name = (0..names.len())
            .map(|shift| names[(index * 3 + shift) % names.len()])
            .find(|name| self.ships.iter().all(|ship| ship.name != *name))
            .unwrap_or(names[0]);
        let id = self.add_ship(class, name.to_string(), team, pos, None);
        let ship = &mut self.ships[id.0];
        ship.face(forward);
        ship.vel = vel;
        ship.safety = safety;
        id
    }

    /// Balances a mission made for one person: every guest brings another enemy.
    pub fn raise_the_stakes(&mut self, guests: usize) {
        self.director.guests = guests as u32;
        if self.objective == Objective::Endless {
            return;
        }
        let foes: Vec<(u8, ShipClass)> = self
            .ships
            .iter()
            .filter(|ship| ship.team != self.ships[0].team && !ship.spec.is_civilian())
            .filter(|ship| ship.berth.is_none())
            .filter(|ship| ship.spec.class.tier() < 2)
            .map(|ship| (ship.team, ship.spec.class))
            .collect();
        for index in 0..guests {
            let Some(&(team, class)) = foes.get(index % foes.len().max(1)) else {
                return;
            };
            self.director.reinforcements.push(Reinforcement {
                at: 25.0 + 20.0 * index as f64,
                team,
                classes: vec![class],
            });
        }
    }
}

impl Setting {
    fn mine(&self) -> Faction {
        spec(self.player).faction
    }

    fn rival(&self) -> Faction {
        Faction::ALL[(self.mine() as usize + 1) % 3]
    }

    fn third(&self) -> Faction {
        Faction::ALL[(self.mine() as usize + 2) % 3]
    }

    fn flagship(&mut self, pos: DVec3, facing: DVec3) -> ShipId {
        self.ship(self.player, 0, pos, facing, 120.0)
    }

    fn ship(
        &mut self,
        class: ShipClass,
        team: u8,
        pos: DVec3,
        facing: DVec3,
        speed: f64,
    ) -> ShipId {
        let names = spec(class).names();
        // Skip names already in use on the field.
        let start = self.battle.rng.index(names.len());
        let free = (0..names.len())
            .map(|shift| names[(start + shift) % names.len()])
            .find(|name| self.battle.ships.iter().all(|ship| ship.name != *name));
        let name = free.unwrap_or(names[start]).to_string();
        let pilot = Pilot::new(self.skill, self.battle.rng.next_u64());
        let id = self.battle.add_ship(class, name, team, pos, Some(pilot));
        let facing = facing.normalize_or(DVec3::NEG_Z);
        let ship = &mut self.battle.ships[id.0];
        ship.face(facing);
        ship.vel = facing * speed;
        id
    }

    /// A line of ships centred on `pos`, abreast of `facing`.
    fn line(&mut self, classes: &[ShipClass], team: u8, pos: DVec3, facing: DVec3) -> Vec<ShipId> {
        let beam = facing.cross(DVec3::Y).normalize_or(DVec3::X);
        let mut ids = Vec::new();
        for (index, &class) in classes.iter().enumerate() {
            let slot = index as f64 - (classes.len() - 1) as f64 / 2.0;
            let place = pos + beam * slot * 900.0 + DVec3::Y * slot.abs() * 240.0;
            ids.push(self.ship(class, team, place, facing, 120.0));
        }
        ids
    }

    fn order(&mut self, ship: ShipId, order: Order) {
        self.battle.order_ship(ship, order);
    }

    fn arrive(&mut self, at: f64, team: u8, classes: &[ShipClass]) {
        self.battle.director.reinforcements.push(Reinforcement {
            at,
            team,
            classes: classes.to_vec(),
        });
    }
}

fn contraband(s: &mut Setting) {
    let [light, second, ..] = C::core(s.rival());
    s.flagship(DVec3::Z * 7_000.0, DVec3::NEG_Z);
    let way = DVec3::new(0.3, 0.0, -1.0).normalize();
    let prey = s.ship(C::Hauler, 1, DVec3::NEG_Z * 1_500.0, way, 190.0);
    s.order(prey, Order::Transit(way));
    for escort in s.line(
        &[light, second],
        1,
        DVec3::new(500.0, 200.0, 800.0),
        DVec3::Z,
    ) {
        s.order(escort, Order::Cover(prey));
    }
    s.battle.objective = Objective::Destroy(prey);
    s.battle.scatter_rocks(12, 9_000.0);
}

fn convoy(s: &mut Setting) {
    let [light, second, ..] = C::core(s.rival());
    let way = DVec3::NEG_Z;
    s.flagship(DVec3::new(0.0, 500.0, 600.0), way);
    let ally = C::core(s.mine())[1];
    let guard = s.ship(ally, 0, DVec3::new(-1_300.0, 100.0, -300.0), way, 120.0);
    let mut wards = Vec::new();
    for slot in 0..3 {
        let place = DVec3::new(f64::from(slot - 1) * 700.0, 0.0, f64::from(slot) * 350.0);
        let ward = s.ship(C::Hauler, 0, place, way, 120.0);
        s.order(ward, Order::Transit(way));
        wards.push(ward);
    }
    s.order(guard, Order::Cover(wards[1]));
    s.line(
        &[light, second],
        1,
        DVec3::new(3_000.0, 0.0, -10_000.0),
        DVec3::Z,
    );
    s.arrive(30.0, 1, &[second, light]);
    s.arrive(75.0, 1, &[second, light]);
    s.battle.objective = Objective::Protect {
        wards,
        until: 150.0,
    };
    s.battle.scatter_rocks(10, 12_000.0);
}

fn siege(s: &mut Setting) {
    let own = C::core(s.mine());
    let [light, ..] = C::core(s.rival());
    s.flagship(DVec3::Z * 15_000.0, DVec3::NEG_Z);
    s.line(
        &[own[1], own[2]],
        0,
        DVec3::new(0.0, 700.0, 15_800.0),
        DVec3::NEG_Z,
    );
    let depot = s.ship(C::Depot, 1, DVec3::ZERO, DVec3::Z, 0.0);
    if let Some(pilot) = &mut s.battle.pilots[depot.0] {
        pilot.stands_ground = true;
    }
    for guard in s.line(&[light], 1, DVec3::new(900.0, 500.0, 1_500.0), DVec3::Z) {
        s.order(guard, Order::Cover(depot));
    }
    s.battle.objective = Objective::Destroy(depot);
    s.battle.scatter_rocks(24, 13_000.0);
}

fn breakout(s: &mut Setting) {
    let [light, second, ..] = C::core(s.rival());
    s.flagship(DVec3::ZERO, DVec3::Z);
    // Both groups come from the same half of the sky, so there is a way out.
    s.ship(
        second,
        1,
        DVec3::new(-2_000.0, 0.0, -13_000.0),
        DVec3::Z,
        60.0,
    );
    s.ship(
        light,
        1,
        DVec3::new(9_000.0, 0.0, -9_000.0),
        DVec3::NEG_X,
        60.0,
    );
    s.battle.objective = Objective::Escape;
    s.battle.scatter_rocks(28, 11_000.0);
}

fn last_stand(s: &mut Setting) {
    let [light, second, ..] = C::core(s.rival());
    let own = C::core(s.mine());
    s.flagship(DVec3::ZERO, DVec3::NEG_Z);
    s.ship(
        own[1],
        0,
        DVec3::new(1_000.0, 200.0, 400.0),
        DVec3::NEG_Z,
        120.0,
    );
    s.line(&[light], 1, DVec3::NEG_Z * 13_000.0, DVec3::Z);
    s.arrive(65.0, 1, &[light]);
    s.arrive(125.0, 1, &[second]);
    s.arrive(180.0, 1, &[light, light]);
    s.arrive(225.0, 0, &[own[2], own[1]]);
    s.battle.objective = Objective::Survive { until: 240.0 };
    s.battle.scatter_rocks(22, 10_000.0);
}

fn ambush(s: &mut Setting) {
    let own = C::core(s.mine());
    s.flagship(DVec3::Z * 6_000.0, DVec3::NEG_Z);
    s.line(
        &[own[1], own[1]],
        0,
        DVec3::new(0.0, 300.0, 6_900.0),
        DVec3::NEG_Z,
    );
    for angle in [0.4f64, 2.4, 4.5] {
        let place = DVec3::new(
            angle.sin() * 4_500.0,
            300.0,
            angle.cos() * 4_500.0 - 3_000.0,
        );
        s.ship(C::Daphnis, 1, place, -place, 40.0);
    }
    s.battle.scatter_rocks(38, 9_500.0);
}

fn three_flags(s: &mut Setting) {
    let (mine, rival, third) = (C::core(s.mine()), C::core(s.rival()), C::core(s.third()));
    let corner = |turn: f64| {
        let angle = turn * std::f64::consts::TAU / 3.0;
        DVec3::new(angle.sin(), 0.0, angle.cos()) * 8_500.0
    };
    s.flagship(corner(0.0), -corner(0.0));
    let behind = corner(0.0) * 1.08 + DVec3::Y * 500.0;
    s.line(&[mine[1], mine[2]], 0, behind, -corner(0.0));
    s.line(
        &[rival[0], rival[1], rival[2]],
        1,
        corner(1.0),
        -corner(1.0),
    );
    s.line(
        &[third[0], third[1], third[2]],
        2,
        corner(2.0),
        -corner(2.0),
    );
    s.battle.scatter_rocks(16, 9_000.0);
}

fn giant(s: &mut Setting) {
    let own = C::core(s.mine());
    let [light, _, _, capital] = C::core(s.rival());
    s.flagship(DVec3::Z * 9_000.0, DVec3::NEG_Z);
    s.line(
        &[own[0], own[1]],
        0,
        DVec3::new(0.0, 600.0, 9_600.0),
        DVec3::NEG_Z,
    );
    let skill = s.skill;
    s.skill = (skill + 0.35).min(0.95);
    let giant = s.ship(capital, 1, DVec3::NEG_Z * 6_000.0, DVec3::Z, 80.0);
    s.skill = skill;
    let front = DVec3::new(0.0, 500.0, -4_800.0);
    for escort in s.line(&[light, light], 1, front, DVec3::Z) {
        s.order(escort, Order::Cover(giant));
    }
    s.battle.scatter_rocks(18, 9_000.0);
}

fn powder_keg(s: &mut Setting) {
    let [light, second, heavy, _] = C::core(s.rival());
    s.flagship(DVec3::Z * 10_000.0, DVec3::NEG_Z);
    s.line(
        &[C::core(s.mine())[0]],
        0,
        DVec3::new(-900.0, 300.0, 10_400.0),
        DVec3::NEG_Z,
    );
    let way = DVec3::X;
    let keg = s.ship(C::Tanker, 1, DVec3::ZERO, way, 90.0);
    s.order(keg, Order::Transit(way));
    for (class, place) in [
        (light, DVec3::new(500.0, 250.0, 500.0)),
        (light, DVec3::new(-500.0, 250.0, 500.0)),
        (second, DVec3::new(600.0, -350.0, -400.0)),
        (heavy, DVec3::new(-700.0, -350.0, -300.0)),
    ] {
        let escort = s.ship(class, 1, place, way, 90.0);
        s.order(escort, Order::Cover(keg));
    }
    s.battle.scatter_rocks(12, 11_000.0);
}

fn bystanders(s: &mut Setting) {
    let [light, second, ..] = C::core(s.rival());
    s.flagship(DVec3::Z * 9_000.0, DVec3::NEG_Z);
    let ally = C::core(s.mine())[1];
    let friend = s.ship(
        ally,
        0,
        DVec3::new(1_200.0, 300.0, 9_400.0),
        DVec3::NEG_Z,
        120.0,
    );
    let way = DVec3::new(1.0, 0.0, -0.2).normalize();
    let liner = s.ship(C::Liner, NEUTRAL, DVec3::NEG_X * 2_500.0, way, 70.0);
    s.order(liner, Order::Transit(way));
    for (class, z) in [(light, -700.0), (second, -1_300.0), (light, -1_900.0)] {
        let place = DVec3::new(-2_500.0, z * 0.2, z);
        let foe = s.ship(class, 1, place, way, 70.0);
        s.order(foe, Order::Cover(liner));
    }
    // Whoever flies with us was told about the passengers too.
    s.battle.ships[friend.0].controls.pdc_mode = PdcMode::Defend;
    s.battle.objective = Objective::Spare(liner);
    s.battle.scatter_rocks(10, 10_000.0);
}

fn stronghold(s: &mut Setting) {
    let own = C::core(s.mine());
    let [light, ..] = C::core(s.rival());
    s.flagship(DVec3::Z * 15_000.0, DVec3::NEG_Z);
    s.line(
        &[own[2], own[1], C::aides(s.mine())[1]],
        0,
        DVec3::new(0.0, 700.0, 16_200.0),
        DVec3::NEG_Z,
    );
    let station = s.ship(C::Station, 1, DVec3::ZERO, DVec3::Z, 0.0);
    if let Some(pilot) = &mut s.battle.pilots[station.0] {
        pilot.stands_ground = true;
    }
    for guard in s.line(
        &[light, light],
        1,
        DVec3::new(900.0, 700.0, 1_800.0),
        DVec3::Z,
    ) {
        s.order(guard, Order::Cover(station));
    }
    s.battle.objective = Objective::Destroy(station);
    s.battle.scatter_rocks(26, 13_000.0);
}

fn single_shot(s: &mut Setting) {
    let own = C::core(s.mine());
    let [light, second, heavy, capital] = C::core(s.rival());
    s.flagship(DVec3::Z * 12_000.0, DVec3::NEG_Z);
    s.line(
        &[own[1]],
        0,
        DVec3::new(900.0, 400.0, 12_400.0),
        DVec3::NEG_Z,
    );
    let flagship = s.ship(capital, 1, DVec3::NEG_Z * 6_000.0, DVec3::Z, 100.0);
    for (class, place) in [
        (heavy, DVec3::new(900.0, 200.0, -5_600.0)),
        (second, DVec3::new(-900.0, 200.0, -5_600.0)),
        (light, DVec3::new(300.0, 700.0, -5_000.0)),
    ] {
        let escort = s.ship(class, 1, place, DVec3::Z, 100.0);
        s.order(escort, Order::Cover(flagship));
    }
    s.battle.gift = Some(Missile::Aurora);
    s.battle.scatter_rocks(12, 11_000.0);
}

#[cfg(test)]
mod tests {
    use super::super::{DT, Verdict};
    use super::*;

    #[test]
    fn targets_on_the_range_never_shoot() {
        for player in [C::Gibraltar, C::Ishtar] {
            let mut battle = range(player, Place::ALL[0], 3);
            assert!(battle.ships.iter().skip(1).all(|ship| ship.team == 1));
            for _ in 0..60 * 30 {
                battle.step();
            }
            for tally in &battle.tallies[1..] {
                assert_eq!((tally.slugs_fired, tally.torpedoes_fired), (0, 0));
            }
        }
    }

    #[test]
    fn every_operation_starts_undecided_with_the_player_in_front() {
        for operation in &OPERATIONS {
            for player in C::ALL {
                let battle = operation.battle(player, 0.5, Place::Saturn, 1);
                assert_eq!(battle.ships[0].spec.class, player, "{}", operation.title);
                assert_eq!(battle.ships[0].team, 0);
                assert_eq!(battle.verdict(), Verdict::Ongoing, "{}", operation.title);
                let out: Vec<_> = battle.ships.iter().filter(|s| s.is_present()).collect();
                for (index, ship) in out.iter().enumerate() {
                    for other in &out[index + 1..] {
                        let gap = ship.pos.distance(other.pos);
                        let room = ship.spec.radius + other.spec.radius;
                        assert!(
                            gap > room,
                            "{}: {} on top of {}",
                            operation.title,
                            ship.name,
                            other.name
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn endless_mode_sends_a_first_wave() {
        let mut battle = endless(C::Gibraltar, 0.5, Place::Saturn, 3);
        for _ in 0..(20.0 / DT) as usize {
            battle.step();
        }
        assert_eq!(battle.director.wave, 1);
        assert!(battle.ships.iter().any(|ship| ship.team == 1));
        assert_eq!(battle.verdict(), Verdict::Ongoing);
    }

    /// How often a decent automatic captain wins each operation:
    /// `cargo test --lib operations_report -- --ignored --nocapture`.
    #[test]
    #[ignore = "balance report, not a check"]
    #[expect(clippy::print_stdout, reason = "the report is the point")]
    fn operations_report() {
        std::thread::scope(|scope| {
            for operation in &OPERATIONS {
                for player in [C::Gibraltar, C::Artemis, C::Prometheus, C::Adriatic] {
                    scope.spawn(move || {
                        let (mut wins, mut time) = (0, 0.0);
                        for seed in 0..10 {
                            let mut battle = operation.battle(player, 0.4, Place::Saturn, seed);
                            battle.set_pilot(ShipId(0), Some(Pilot::new(0.7, seed)));
                            if battle.objective == Objective::Escape {
                                battle.order_ship(ShipId(0), Order::Withdraw);
                            }
                            while battle.verdict() == Verdict::Ongoing && battle.time < 420.0 {
                                battle.step();
                            }
                            wins += u32::from(battle.verdict() == Verdict::Won(0));
                            time += battle.time / 10.0;
                        }
                        println!("{:18} {player:?}: {wins}/10 {time:.0}s", operation.title);
                    });
                }
            }
        });
    }
}
