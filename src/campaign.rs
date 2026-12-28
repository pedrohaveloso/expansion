//! Campaign rules: a squadron crossing hostile space with whatever it has left. No engine
//! types here; `view::campaign` draws this and `store` keeps it on disk.

use crate::boarding::{Haul, Hulk, PARTY};
use crate::sim::ai::{Order, Pilot};
use crate::sim::field::Place;
use crate::sim::math::Rng;
use crate::sim::mission::Objective;
use crate::sim::ship::{Health, Ship};
use crate::sim::spec::{Faction, ModuleKind, ShipClass, ShipSpec, spec};
use crate::sim::stores::Loadout;
use crate::sim::{Battle, ShipId, WEAPONS_LOCK};
use bevy::math::DVec3;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub const FILE: &str = "campaign.json";
/// Bumped whenever an old save could no longer be read correctly.
const VERSION: u32 = 3;
pub const SECTORS: u32 = 4;
const COLUMNS: usize = 5;
pub const MAX_SQUADRON: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refit {
    Armor,
    Loader,
    Thrusters,
    Magazine,
    Drive,
    Workshop,
}

impl Refit {
    pub const ALL: [Self; 6] = [
        Self::Armor,
        Self::Loader,
        Self::Thrusters,
        Self::Magazine,
        Self::Drive,
        Self::Workshop,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Armor => "Placas extras",
            Self::Loader => "Carregador rápido",
            Self::Thrusters => "Propulsores maiores",
            Self::Magazine => "Paiol ampliado",
            Self::Drive => "Motor ajustado",
            Self::Workshop => "Oficina a bordo",
        }
    }

    pub fn effect(self) -> &'static str {
        match self {
            Self::Armor => "blindagem 35% mais grossa, aceleração 8% menor",
            Self::Loader => "railgun e tubos recarregam 20% mais rápido",
            Self::Thrusters => "vira e desliza 30% melhor",
            Self::Magazine => "40% mais mísseis, iscas e munição",
            Self::Drive => "aceleração 15% maior",
            Self::Workshop => "engenheiros rendem 50% mais",
        }
    }

    fn apply(self, ship: &mut ShipSpec) {
        let more = |count: u32| (f64::from(count) * 1.4).round() as u32;
        match self {
            Self::Armor => {
                for volume in &mut ship.hull {
                    volume.armor_mm *= 1.35;
                }
                ship.cruise_g *= 0.92;
                ship.max_g *= 0.92;
            }
            Self::Loader => {
                ship.rail_reload *= 0.8;
                ship.tube_reload *= 0.8;
            }
            Self::Thrusters => {
                ship.turn_acceleration *= 1.3;
                ship.turn_rate *= 1.3;
                ship.strafe_g *= 1.3;
            }
            Self::Magazine => {
                ship.torpedoes = more(ship.torpedoes);
                ship.decoys = more(ship.decoys);
                ship.rail_slugs = more(ship.rail_slugs);
                ship.pdc_rounds = more(ship.pdc_rounds);
            }
            Self::Drive => {
                ship.cruise_g *= 1.15;
                ship.max_g *= 1.15;
            }
            // Read by `field`, since it changes people's work and not the hull.
            Self::Workshop => {}
        }
    }
}

/// Everything about a ship that outlives a battle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShipRecord {
    pub class: ShipClass,
    pub name: String,
    pub modules: Vec<f64>,
    pub crew: Vec<CrewRecord>,
    pub slugs: u32,
    pub torpedoes: u32,
    pub decoys: u32,
    pub rounds: Vec<u32>,
    pub refits: Vec<Refit>,
    /// Munitions it asks for in port; the standard ones when nobody chose.
    #[serde(default)]
    pub loadout: Option<Loadout>,
    /// Ships it took out of action, painted under the bridge.
    #[serde(default)]
    pub kills: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CrewRecord {
    pub name: String,
    pub health: Health,
    /// Battles survived.
    pub battles: u32,
}

impl ShipRecord {
    pub fn new(class: ShipClass, name: String, seed: usize) -> Self {
        let ship = Ship::new(
            ShipId(seed),
            Arc::new(spec(class).clone()),
            name,
            0,
            DVec3::ZERO,
        );
        let crew = ship
            .crew
            .iter()
            .map(|member| CrewRecord {
                name: member.name.clone(),
                health: Health::Fit,
                battles: 0,
            })
            .collect();
        let mut record = Self {
            class,
            name: ship.name.clone(),
            modules: Vec::new(),
            crew,
            slugs: 0,
            torpedoes: 0,
            decoys: 0,
            rounds: Vec::new(),
            refits: Vec::new(),
            loadout: None,
            kills: 0,
        };
        record.read(&ship);
        // Reading counts a battle; leaving the yard is not one.
        for member in &mut record.crew {
            member.battles = 0;
        }
        record
    }

    pub fn spec(&self) -> ShipSpec {
        let mut ship = self.loadout().fit.build(self.class);
        for refit in &self.refits {
            refit.apply(&mut ship);
        }
        ship
    }

    pub fn loadout(&self) -> Loadout {
        self.loadout.clone().map_or_else(
            || Loadout::standard(self.class),
            |loadout| loadout.or_standard(self.class),
        )
    }

    /// Slugs and missiles when every magazine is full.
    pub fn capacity(&self) -> (u32, u32) {
        let (loadout, ship, plain) = (self.loadout(), self.spec(), spec(self.class));
        let grown = f64::from(ship.torpedoes) / f64::from(plain.torpedoes.max(1));
        let more = |count: u32| (f64::from(count) * grown).round() as u32;
        (more(loadout.slugs.total()), more(loadout.missiles.total()))
    }

    /// Changes what goes into the magazines. What was aboard is traded, not multiplied.
    pub fn stow(&mut self, loadout: Loadout) {
        let (slugs, missiles) = self.capacity();
        let share = |have: u32, full: u32| f64::from(have) / f64::from(full.max(1));
        let (some_slugs, some_missiles) =
            (share(self.slugs, slugs), share(self.torpedoes, missiles));
        self.loadout = Some(loadout.or_standard(self.class));
        let (slugs, missiles) = self.capacity();
        let part = |full: u32, share: f64| (f64::from(full) * share).floor().max(0.0) as u32;
        self.slugs = part(slugs, some_slugs).min(slugs);
        self.torpedoes = part(missiles, some_missiles).min(missiles);
    }

    /// Copies what a battle changed.
    fn read(&mut self, ship: &Ship) {
        self.modules = ship.modules.iter().map(|module| module.integrity).collect();
        self.slugs = ship.slugs.total();
        self.torpedoes = ship.torpedoes.total();
        self.decoys = ship.decoys;
        self.rounds = ship.pdcs.iter().map(|pdc| pdc.ammo).collect();
        for (record, member) in self.crew.iter_mut().zip(&ship.crew) {
            record.health = member.health;
            if member.health != Health::Dead {
                record.battles += 1;
            }
        }
    }

    /// Puts the recorded condition into a fresh hull.
    fn board(&self, ship: &mut Ship) {
        for (module, integrity) in ship.modules.iter_mut().zip(&self.modules) {
            module.integrity = *integrity;
        }
        ship.load(&self.loadout());
        ship.slugs.set_total(self.slugs);
        ship.torpedoes.set_total(self.torpedoes);
        ship.decoys = self.decoys;
        for (pdc, rounds) in ship.pdcs.iter_mut().zip(&self.rounds) {
            pdc.ammo = *rounds;
        }
        for (member, record) in ship.crew.iter_mut().zip(&self.crew) {
            member.name.clone_from(&record.name);
            member.health = record.health;
        }
        ship.drill = self.drill();
        if self.refits.contains(&Refit::Workshop) {
            ship.workshop *= 1.5;
        }
    }

    /// Accuracy bonus from experience: 1 for recruits, up to 1.25.
    pub fn drill(&self) -> f64 {
        let alive: Vec<_> = self
            .crew
            .iter()
            .filter(|c| c.health != Health::Dead)
            .collect();
        if alive.is_empty() {
            return 1.0;
        }
        let battles: u32 = alive.iter().map(|member| member.battles.min(6)).sum();
        1.0 + 0.25 * f64::from(battles) / (6.0 * alive.len() as f64)
    }

    /// Average condition of the systems, 0..=1.
    pub fn condition(&self) -> f64 {
        self.modules.iter().sum::<f64>() / self.modules.len().max(1) as f64
    }

    pub fn count(&self, health: Health) -> usize {
        self.crew
            .iter()
            .filter(|member| member.health == health)
            .count()
    }

    /// Worst systems first, with their condition.
    pub fn worst_modules(&self) -> Vec<(ModuleKind, f64)> {
        let layout = spec(self.class);
        let mut broken: Vec<_> = layout
            .modules
            .iter()
            .zip(&self.modules)
            .filter(|(_, integrity)| **integrity < 0.7)
            .map(|(module, integrity)| (module.kind, *integrity))
            .collect();
        broken.sort_by(|a, b| a.1.total_cmp(&b.1));
        broken
    }

    /// Supplies needed to make every system whole.
    pub fn repair_cost(&self) -> u32 {
        let layout = spec(self.class);
        let work: f64 = layout
            .modules
            .iter()
            .zip(&self.modules)
            .map(|(module, integrity)| (1.0 - integrity) * module.kind.toughness())
            .sum();
        (work * 0.11).ceil() as u32
    }

    /// Supplies needed to fill every magazine.
    pub fn rearm_cost(&self) -> u32 {
        let ship = self.spec();
        let rounds: u32 = self
            .rounds
            .iter()
            .map(|have| ship.pdc_rounds.saturating_sub(*have))
            .sum();
        let (slugs, missiles) = self.capacity();
        let missing = f64::from(missiles.saturating_sub(self.torpedoes)) * 1.4
            // Flares are cheap, and big hulls carry a lot of them.
            + f64::from(ship.decoys.saturating_sub(self.decoys)) * 0.3
            + f64::from(slugs.saturating_sub(self.slugs)) * 0.18
            + f64::from(rounds) * 0.0011;
        missing.ceil() as u32
    }

    pub fn recruit_cost(&self) -> u32 {
        self.count(Health::Dead) as u32 * 4
    }

    fn repair_all(&mut self) {
        self.modules.fill(1.0);
    }

    fn rearm_all(&mut self) {
        let ship = self.spec();
        (self.slugs, self.torpedoes) = self.capacity();
        self.decoys = ship.decoys;
        self.rounds.fill(ship.pdc_rounds);
    }

    /// What a crew can do between stops with tools and spare parts. A tender in the squadron does far more than a crew alone.
    fn patch_up(&mut self, tended: bool) {
        let mended = if tended { 0.35 } else { 0.12 };
        for integrity in &mut self.modules {
            *integrity = (*integrity + if *integrity > 0.0 { mended } else { 0.0 }).min(1.0);
        }
        // Reloaded casings and salvaged warheads, so nobody is ever left without a shot.
        let ship = self.spec();
        let some = |have: u32, full: u32, share: f64| {
            full.min(have + (f64::from(full) * share).ceil() as u32)
        };
        let (slugs, missiles) = self.capacity();
        self.slugs = some(self.slugs, slugs, 0.16);
        self.torpedoes = some(self.torpedoes, missiles, 0.14);
        self.decoys = some(self.decoys, ship.decoys, 0.14);
        for rounds in &mut self.rounds {
            *rounds = some(*rounds, ship.pdc_rounds, 0.18);
        }
        // One of the wounded gets back on their feet.
        if let Some(member) = self.crew.iter_mut().find(|c| c.health == Health::Wounded) {
            member.health = Health::Fit;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stop {
    /// Hostile patrol.
    Patrol,
    /// Loaded freighter with an escort.
    Prize,
    /// Friendly convoy under attack.
    Rescue,
    /// Port that sells repairs, crew and ships.
    Port,
    /// Choice with consequences.
    Signal,
    /// Capital ship guarding the way out of the sector.
    Gate,
}

impl Stop {
    pub fn name(self) -> &'static str {
        match self {
            Self::Patrol => "Patrulha",
            Self::Prize => "Carga valiosa",
            Self::Rescue => "Pedido de socorro",
            Self::Port => "Porto neutro",
            Self::Signal => "Sinal",
            Self::Gate => "Bloqueio",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Self::Patrol => "Naves inimigas no caminho. A vitória rende suprimentos.",
            Self::Prize => "Um cargueiro com escolta. Se ele for detido, a carga é sua.",
            Self::Rescue => "Um comboio está sob ataque e paga pelo socorro.",
            Self::Port => "Vende reparos, munição, reformas e gente nova.",
            Self::Signal => "Os sensores captam uma transmissão fraca.",
            Self::Gate => "Uma nave capital guarda a saída do setor.",
        }
    }

    pub fn is_battle(self) -> bool {
        match self {
            Self::Patrol | Self::Prize | Self::Rescue | Self::Gate => true,
            Self::Port | Self::Signal => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub stop: Stop,
    pub column: usize,
    /// Position within the column, 0..=1.
    pub height: f32,
    /// Nodes of the next column that can be reached from here.
    pub next: Vec<usize>,
}

/// Where the campaign stands between screens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    /// Choosing the next stop.
    Map,
    /// At a node, before leaving it.
    Docked,
    /// Committed to a battle. Closing the game here counts as a retreat.
    Fighting,
    Won,
    Lost,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Campaign {
    version: u32,
    pub faction: Faction,
    hardness: u8,
    pub squadron: Vec<ShipRecord>,
    pub supplies: u32,
    pub sector: u32,
    pub nodes: Vec<Node>,
    /// Node the squadron is at; `None` when entering a sector.
    pub at: Option<usize>,
    pub phase: Phase,
    /// How close the hunters are; they attack when it reaches `HUNTED`.
    pub pursuit: u32,
    /// What happened last, shown on the map.
    pub news: Vec<String>,
    /// Enemies left adrift by the last battle, until somebody boards one or we move on.
    #[serde(default)]
    pub hulks: Vec<Hulk>,
    /// Signal being answered, index into `SIGNALS`.
    pub signal: Option<usize>,
    /// Ships and refits for sale at the current port.
    pub market: Market,
    seed: u64,
    pub battles: u32,
    pub fallen: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Market {
    pub ship: Option<ShipClass>,
    pub refits: Vec<Refit>,
}

/// Pursuit at which the hunters catch up.
pub const HUNTED: u32 = 6;

pub struct Signal {
    pub text: &'static str,
    pub choices: &'static [Choice],
}

pub struct Choice {
    pub label: &'static str,
    outcome: fn(&mut Campaign, &mut Rng) -> String,
}

pub const SIGNALS: [Signal; 6] = [
    Signal {
        text: "Uma cápsula de fuga responde ao nosso farol. Há gente viva dentro, e não sabemos de que lado.",
        choices: &[
            Choice {
                label: "Recolher",
                outcome: |c, rng| {
                    if rng.chance(0.75) {
                        c.fill_seat("Um sobrevivente pediu para ficar a bordo.")
                    } else {
                        c.supplies = c.supplies.saturating_sub(6);
                        "Eram saqueadores. Levaram parte dos suprimentos antes de serem contidos."
                            .into()
                    }
                },
            },
            Choice {
                label: "Seguir viagem",
                outcome: |_, _| "O farol da cápsula some atrás de nós.".into(),
            },
        ],
    },
    Signal {
        text: "Um casco antigo deriva sem energia. O porão parece intacto, mas o reator ainda está quente.",
        choices: &[
            Choice {
                label: "Vasculhar o porão",
                outcome: |c, rng| {
                    if rng.chance(0.65) {
                        c.gain(14);
                        "Encontramos peças e munição: 14 suprimentos.".into()
                    } else {
                        c.scratch(rng, 0.35);
                        "O reator cedeu durante a busca. A nave capitânia levou estilhaços.".into()
                    }
                },
            },
            Choice {
                label: "Recolher só o que está fora",
                outcome: |c, _| {
                    c.gain(5);
                    "Recolhemos 5 suprimentos sem chegar perto do reator.".into()
                },
            },
        ],
    },
    Signal {
        text: "Uma estação de gelo oferece água e reparos em troca de proteção por algumas horas.",
        choices: &[
            Choice {
                label: "Aceitar",
                outcome: |c, _| {
                    for ship in &mut c.squadron {
                        ship.patch_up(false);
                        ship.patch_up(false);
                    }
                    c.pursuit += 1;
                    "A oficina deles consertou parte das avarias, e a patrulha chegou mais perto."
                        .into()
                },
            },
            Choice {
                label: "Vender munição a eles",
                outcome: |c, _| {
                    let flagship = &mut c.squadron[0];
                    let sold = flagship.torpedoes.min(3);
                    flagship.torpedoes -= sold;
                    c.gain(sold * 4);
                    format!("Entregamos {sold} mísseis por {} suprimentos.", sold * 4)
                },
            },
        ],
    },
    Signal {
        text: "Nossos sensores captam a patrulha que nos persegue. Dá para enganá-la com iscas e um rastro falso.",
        choices: &[
            Choice {
                label: "Gastar iscas no rastro falso",
                outcome: |c, _| {
                    let flagship = &mut c.squadron[0];
                    if flagship.decoys >= 2 {
                        flagship.decoys -= 2;
                        c.pursuit = c.pursuit.saturating_sub(3);
                        "Eles seguiram o rastro errado.".into()
                    } else {
                        "Não temos iscas suficientes. Seguimos no escuro.".into()
                    }
                },
            },
            Choice {
                label: "Queimar forte e abrir distância",
                outcome: |c, rng| {
                    c.pursuit = c.pursuit.saturating_sub(2);
                    c.scratch(rng, 0.15);
                    "Abrimos distância, mas o motor se desgastou.".into()
                },
            },
        ],
    },
    Signal {
        text: "Um médico de bordo pede passagem até o próximo porto. Tem equipamento próprio.",
        choices: &[
            Choice {
                label: "Dar carona",
                outcome: |c, _| {
                    for ship in &mut c.squadron {
                        for member in &mut ship.crew {
                            if member.health == Health::Wounded {
                                member.health = Health::Fit;
                            }
                        }
                    }
                    "Todos os feridos voltaram ao serviço.".into()
                },
            },
            Choice {
                label: "Recusar",
                outcome: |_, _| "Ele agradece e volta a transmitir.".into(),
            },
        ],
    },
    Signal {
        text: "Um negociante aborda a esquadra: tem um sistema de reforma sem nota e quer se livrar dele hoje.",
        choices: &[
            Choice {
                label: "Comprar por 12 suprimentos",
                outcome: |c, rng| {
                    let missing: Vec<Refit> = Refit::ALL
                        .into_iter()
                        .filter(|refit| !c.squadron[0].refits.contains(refit))
                        .collect();
                    if c.supplies < 12 || missing.is_empty() {
                        return "O negócio não saiu.".into();
                    }
                    c.supplies -= 12;
                    let refit = missing[rng.index(missing.len())];
                    c.squadron[0].refits.push(refit);
                    format!(
                        "Instalado na nave capitânia: {}.",
                        refit.name().to_lowercase()
                    )
                },
            },
            Choice {
                label: "Mandar embora",
                outcome: |_, _| "O negociante vai embora.".into(),
            },
        ],
    },
];

/// Supplies asked for a ship of each tier.
const PRICES: [u32; 3] = [30, 62, 110];
pub const REFIT_PRICE: u32 = 24;

impl Campaign {
    /// `hardness`: 0 forgiving, 1 as designed, 2 harsh.
    pub fn new(faction: Faction, hardness: u8, seed: u64) -> Self {
        let [light, second, ..] = ShipClass::core(faction);
        // The smaller of the two light hulls escorts; the other leads.
        let (lead, escort) = match faction {
            Faction::Earth => (light, light),
            Faction::Venus | Faction::Saturn => (second, light),
        };
        let names = faction.ship_names();
        let squadron = vec![
            ShipRecord::new(lead, names[0].into(), 0),
            ShipRecord::new(escort, names[1].into(), 1),
        ];
        let mut campaign = Self {
            version: VERSION,
            faction,
            squadron,
            hardness,
            supplies: [60, 36, 22][usize::from(hardness.min(2))],
            sector: 1,
            nodes: Vec::new(),
            at: None,
            phase: Phase::Map,
            pursuit: 0,
            hulks: Vec::new(),
            news: vec![
                "A frota se dispersou. O porto de casa fica quatro setores à frente.".into(),
            ],
            signal: None,
            market: Market::default(),
            seed,
            battles: 0,
            fallen: Vec::new(),
        };
        campaign.chart_sector();
        campaign
    }

    /// Whether a save written earlier still makes sense.
    pub fn is_usable(&self) -> bool {
        let sound = |record: &ShipRecord| {
            let layout = spec(record.class);
            record.modules.len() == layout.modules.len()
                && record.crew.len() == layout.crew.len()
                // Some cannons have given way to other weapons since older saves.
                && record.rounds.len() >= layout.pdcs.len()
        };
        self.version == VERSION
            && (1..=SECTORS).contains(&self.sector)
            && self.squadron.len() <= MAX_SQUADRON
            && self.squadron.iter().all(sound)
            && self.hulks.iter().all(Hulk::is_sound)
            && self.at.is_none_or(|at| at < self.nodes.len())
            && self.signal.is_none_or(|signal| signal < SIGNALS.len())
    }

    /// Dice that give the same result however often a save is reloaded.
    fn dice(&mut self) -> Rng {
        let mut rng = Rng::new(self.seed);
        self.seed = rng.next_u64();
        rng
    }

    fn chart_sector(&mut self) {
        let mut rng = self.dice();
        self.nodes.clear();
        self.at = None;
        let mut columns: Vec<Vec<usize>> = Vec::new();
        for column in 0..COLUMNS {
            let last = column == COLUMNS - 1;
            let count = if last { 1 } else { 2 + rng.index(2) };
            let mut members = Vec::new();
            for slot in 0..count {
                let stop = if last {
                    Stop::Gate
                } else if column == COLUMNS - 2 && slot == 0 {
                    // Always a chance to get ready for the gate.
                    Stop::Port
                } else {
                    match rng.unit() {
                        r if r < 0.40 => Stop::Patrol,
                        r if r < 0.58 => Stop::Prize,
                        r if r < 0.72 => Stop::Rescue,
                        r if r < 0.84 && column > 0 => Stop::Port,
                        _ => Stop::Signal,
                    }
                };
                members.push(self.nodes.len());
                self.nodes.push(Node {
                    stop,
                    column,
                    height: (slot as f32 + 0.5) / count as f32,
                    next: Vec::new(),
                });
            }
            columns.push(members);
        }
        for pair in columns.windows(2) {
            let (from, to) = (&pair[0], &pair[1]);
            for (slot, &node) in from.iter().enumerate() {
                let aligned = slot * to.len() / from.len();
                self.nodes[node].next.push(to[aligned]);
                let other = (aligned + 1).min(to.len() - 1);
                if other != aligned && rng.chance(0.65) {
                    self.nodes[node].next.push(to[other]);
                }
            }
            // Nobody is left unreachable.
            for (slot, &node) in to.iter().enumerate() {
                if !from.iter().any(|&f| self.nodes[f].next.contains(&node)) {
                    let nearest = from[slot * from.len() / to.len()];
                    self.nodes[nearest].next.push(node);
                }
            }
        }
    }

    /// Nodes that can be travelled to now.
    pub fn reachable(&self) -> Vec<usize> {
        if self.phase != Phase::Map {
            return Vec::new();
        }
        match self.at {
            Some(at) => self.nodes[at].next.clone(),
            None => (0..self.nodes.len())
                .filter(|&n| self.nodes[n].column == 0)
                .collect(),
        }
    }

    pub fn stop(&self) -> Option<Stop> {
        self.at.map(|at| self.nodes[at].stop)
    }

    pub fn travel(&mut self, node: usize) {
        if !self.reachable().contains(&node) {
            return;
        }
        self.at = Some(node);
        self.news.clear();
        self.hulks.clear();
        self.pursuit += 1;
        let tended = (self.squadron.iter())
            .any(|ship| ship.class.branch() == crate::sim::spec::Branch::Support);
        for ship in &mut self.squadron {
            ship.patch_up(tended);
        }
        self.phase = Phase::Docked;
        let mut rng = self.dice();
        match self.nodes[node].stop {
            Stop::Signal => self.signal = Some(rng.index(SIGNALS.len())),
            Stop::Port => {
                self.market = self.stock(&mut rng);
                self.pursuit = self.pursuit.saturating_sub(1);
            }
            Stop::Patrol | Stop::Prize | Stop::Rescue | Stop::Gate => {}
        }
    }

    fn stock(&self, rng: &mut Rng) -> Market {
        // Newer hulls show up deeper in.
        let reach = 2 * self.sector as usize;
        let options: Vec<ShipClass> = ShipClass::of(self.faction)
            .filter(|class| (reach.saturating_sub(2)..=reach).contains(&class.rank()))
            .collect();
        let mut refits: Vec<Refit> = Refit::ALL.into();
        while refits.len() > 3 {
            refits.swap_remove(rng.index(refits.len()));
        }
        Market {
            ship: Some(options[rng.index(options.len())]),
            refits,
        }
    }

    pub fn answer(&mut self, choice: usize) {
        let Some(signal) = self.signal.take() else {
            return;
        };
        let mut rng = self.dice();
        let outcome = SIGNALS[signal].choices[choice].outcome;
        let news = outcome(self, &mut rng);
        self.news.push(news);
        self.leave();
    }

    /// Back to the map, unless the hunters are already here.
    pub fn leave(&mut self) {
        self.phase = Phase::Map;
        if self.pursuit >= HUNTED {
            self.news
                .push("Os perseguidores nos alcançaram. A próxima parada será mais dura.".into());
        }
    }

    fn gain(&mut self, supplies: u32) {
        self.supplies += supplies;
    }

    /// Light damage to a few systems of the flagship.
    fn scratch(&mut self, rng: &mut Rng, amount: f64) {
        let modules = &mut self.squadron[0].modules;
        for _ in 0..3 {
            let index = rng.index(modules.len());
            modules[index] = (modules[index] - amount * rng.range(0.6, 1.2)).max(0.15);
        }
    }

    fn fill_seat(&mut self, news: &str) -> String {
        let seat = self
            .squadron
            .iter_mut()
            .flat_map(|ship| &mut ship.crew)
            .find(|member| member.health == Health::Dead);
        if let Some(member) = seat {
            member.health = Health::Fit;
            member.battles = 2;
            news.into()
        } else {
            self.gain(6);
            "Sem posto vago, eles pagaram a passagem: 6 suprimentos.".into()
        }
    }

    // --- Port ---

    /// Pays if possible; the caller applies the purchase only when this returns true.
    fn pay(&mut self, price: u32) -> bool {
        let affordable = self.supplies >= price;
        if affordable {
            self.supplies -= price;
        }
        affordable
    }

    pub fn repair(&mut self, ship: usize) {
        let price = self.squadron[ship].repair_cost();
        if self.pay(price) {
            self.squadron[ship].repair_all();
        }
    }

    pub fn rearm(&mut self, ship: usize) {
        let price = self.squadron[ship].rearm_cost();
        if self.pay(price) {
            self.squadron[ship].rearm_all();
        }
    }

    pub fn recruit(&mut self, ship: usize) {
        let price = self.squadron[ship].recruit_cost();
        if self.pay(price) {
            let mut rng = self.dice();
            // Borrow names from a crew nobody has met.
            let class = self.squadron[ship].class;
            let pool = ShipRecord::new(class, String::new(), 40 + rng.index(500)).crew;
            for (member, fresh) in self.squadron[ship].crew.iter_mut().zip(pool) {
                if member.health == Health::Dead {
                    *member = fresh;
                }
            }
        }
    }

    pub fn ship_price(class: ShipClass) -> u32 {
        PRICES[usize::from(class.tier())]
    }

    pub fn buy_ship(&mut self) {
        let Some(class) = self.market.ship else {
            return;
        };
        if self.squadron.len() < MAX_SQUADRON && self.pay(Self::ship_price(class)) {
            let names = spec(class).names();
            let free = names
                .iter()
                .find(|name| self.squadron.iter().all(|ship| ship.name != **name));
            let name = free.copied().unwrap_or(names[0]).to_string();
            let seed = 60 + self.battles as usize * 7 + self.squadron.len();
            self.squadron.push(ShipRecord::new(class, name, seed));
            self.market.ship = None;
        }
    }

    pub fn buy_refit(&mut self, ship: usize, refit: Refit) {
        let fits =
            !self.squadron[ship].refits.contains(&refit) && self.market.refits.contains(&refit);
        if fits && self.pay(REFIT_PRICE) {
            self.squadron[ship].refits.push(refit);
            self.market.refits.retain(|other| *other != refit);
        }
    }

    /// Makes another ship the one the player flies.
    pub fn promote(&mut self, ship: usize) {
        if ship < self.squadron.len() {
            self.squadron.swap(0, ship);
        }
    }

    // --- Boarding ---

    /// People who can be sent over, the whole squadron together, and how well they work.
    pub fn party(&self) -> (usize, f64) {
        let fit: usize = self
            .squadron
            .iter()
            .map(|ship| ship.count(Health::Fit))
            .sum();
        let drill = self.squadron.iter().map(ShipRecord::drill);
        let drill = drill.sum::<f64>() / self.squadron.len().max(1) as f64;
        // Somebody has to stay with every ship.
        (
            fit.saturating_sub(self.squadron.len() * 2).min(PARTY),
            drill,
        )
    }

    /// Whether a haul makes sense: a ship needs a berth in the squadron and a hull that flies.
    pub fn may_take(&self, hulk: &Hulk, haul: Haul) -> bool {
        haul != Haul::Ship || self.squadron.len() < MAX_SQUADRON && hulk.can_be_kept()
    }

    /// Sends a party to one of the hulks. The others drift away meanwhile.
    pub fn board_hulk(&mut self, index: usize, haul: Haul) {
        let (party, drill) = self.party();
        let Some(hulk) = self.hulks.get(index).cloned() else {
            return;
        };
        if party == 0 || !self.may_take(&hulk, haul) {
            return;
        }
        self.hulks.clear();
        self.news.clear();
        let mut rng = self.dice();
        let outcome = hulk.attempt(haul, party, drill, &mut rng);
        self.wound(outcome.hurt, outcome.lost, &mut rng);
        let name = &hulk.name;
        let news = match (outcome.taken, haul) {
            (false, _) => format!("A equipe não conseguiu tomar {name} e voltou de mãos vazias."),
            (true, Haul::Munitions) => {
                for ship in &mut self.squadron {
                    let (slugs, missiles) = ship.capacity();
                    ship.slugs = slugs.min(ship.slugs + slugs / 2);
                    ship.torpedoes = missiles.min(ship.torpedoes + missiles.div_ceil(2));
                }
                format!("O paiol de {name} encheu metade dos nossos.")
            }
            (true, Haul::Parts) => {
                let found = [14, 26, 44][usize::from(hulk.class.tier())];
                self.gain(found);
                format!("A equipe desmontou {name} e trouxe {found} suprimentos.")
            }
            (true, Haul::Ship) => {
                let seed = 60 + self.battles as usize * 7 + self.squadron.len();
                let mut prize = ShipRecord::new(hulk.class, hulk.name.clone(), seed);
                for (own, left) in prize.modules.iter_mut().zip(&hulk.modules) {
                    *own = left.max(0.15);
                }
                // What its crew did not fire before giving up.
                (prize.slugs, prize.torpedoes) = (prize.slugs / 3, prize.torpedoes / 3);
                self.squadron.push(prize);
                format!("{name} agora voa conosco, avariada e quase sem munição.")
            }
        };
        self.news.push(news);
        if outcome.hurt + outcome.lost > 0 {
            self.news.push(match (outcome.hurt, outcome.lost) {
                (hurt, 0) => format!("Feridos na abordagem: {hurt}."),
                (0, lost) => format!("Mortos na abordagem: {lost}."),
                (hurt, lost) => format!("Na abordagem, {hurt} feridos e {lost} mortos."),
            });
        }
    }

    /// Takes the fit of the squadron, ship after ship, and leaves some of them hurt or worse.
    fn wound(&mut self, hurt: usize, lost: usize, rng: &mut Rng) {
        for fate in (0..lost)
            .map(|_| Health::Dead)
            .chain((0..hurt).map(|_| Health::Wounded))
        {
            let mut fit: Vec<&mut CrewRecord> = (self.squadron.iter_mut())
                .filter(|ship| ship.count(Health::Fit) > 2)
                .flat_map(|ship| &mut ship.crew)
                .filter(|member| member.health == Health::Fit)
                .collect();
            if !fit.is_empty() {
                let unlucky = rng.index(fit.len());
                fit[unlucky].health = fate;
            }
        }
    }

    // --- Battle ---

    /// Strength of the opposition, in the same currency as `COST`.
    fn budget(&self, stop: Stop) -> u32 {
        let base = self.sector * 2 + self.battles / 6 + u32::from(self.hardness);
        let stop = match stop {
            Stop::Patrol => base,
            Stop::Prize | Stop::Rescue => base.saturating_sub(1),
            // On top of the ship that guards it.
            Stop::Gate => self.sector * 2 - 2,
            Stop::Port | Stop::Signal => 0,
        };
        stop + if self.pursuit >= HUNTED { 3 } else { 0 }
    }

    fn raise(&self, rng: &mut Rng, mut budget: u32) -> Vec<ShipClass> {
        const COST: [u32; 3] = [2, 5, 11];
        let rivals: Vec<Faction> = Faction::ALL
            .into_iter()
            .filter(|f| *f != self.faction)
            .collect();
        let newest = 2 * self.sector as usize;
        let options: Vec<ShipClass> = ShipClass::of(rivals[rng.index(rivals.len())])
            .filter(|class| class.rank() <= newest)
            .collect();
        let mut fleet = Vec::new();
        while budget >= COST[0] && fleet.len() < 6 {
            let affordable: Vec<ShipClass> = options
                .iter()
                .copied()
                // Capital ships are kept for the gates.
                .filter(|class| class.tier() < 2 && COST[usize::from(class.tier())] <= budget)
                .collect();
            let class = affordable[rng.index(affordable.len())];
            budget -= COST[usize::from(class.tier())];
            fleet.push(class);
        }
        fleet
    }

    /// A campaign standing at the door of a battle.
    #[cfg(test)]
    pub fn ready_to_fight() -> Self {
        let mut campaign = Self::new(Faction::Venus, 1, 5);
        for _ in 0..40 {
            let next = campaign.reachable()[0];
            campaign.travel(next);
            match campaign.stop() {
                Some(Stop::Signal) => campaign.answer(0),
                Some(stop) if stop.is_battle() => break,
                _ => campaign.leave(),
            }
        }
        campaign
    }

    /// Sets the table for the current stop. The squadron comes in as recorded.
    pub fn battle(&mut self) -> Option<Battle> {
        let stop = self.stop().filter(|stop| stop.is_battle())?;
        self.phase = Phase::Fighting;
        let mut rng = self.dice();
        let mut battle = Battle::new(rng.next_u64());
        let skill = 0.02 + f64::from(self.sector) * 0.16 + (f64::from(self.hardness) - 1.0) * 0.14;
        let skill = skill.clamp(0.0, 0.95);
        battle.director.skill = skill;
        battle.lay_bare_for(skill);
        for (slot, record) in self.squadron.iter().enumerate() {
            let side = if slot % 2 == 0 { 1.0 } else { -1.0 };
            let pos = DVec3::new(
                side * slot.div_ceil(2) as f64 * 850.0,
                slot as f64 * 120.0,
                7_500.0 + slot as f64 * 160.0,
            );
            let pilot = Pilot::new(0.6 + 0.35 * (record.drill() - 1.0) / 0.25, rng.next_u64());
            let id = battle.enlist(record.spec(), record.name.clone(), 0, pos, Some(pilot));
            let ship = &mut battle.ships[id.0];
            record.board(ship);
            ship.face(DVec3::NEG_Z);
            ship.vel = DVec3::NEG_Z * 120.0;
        }
        let mut foes = self.raise(&mut rng, self.budget(stop));
        let mut cargo = Vec::new();
        match stop {
            Stop::Gate => {
                let rivals: Vec<Faction> = Faction::ALL
                    .into_iter()
                    .filter(|f| *f != self.faction)
                    .collect();
                let guard = ShipClass::core(rivals[self.sector as usize % rivals.len()]);
                // The first gates are held by cruisers, the last ones by capital ships.
                let boss = guard[if self.sector <= 2 { 2 } else { 3 }];
                foes.insert(0, boss);
            }
            Stop::Prize => cargo.push((1u8, DVec3::new(600.0, 0.0, -3_000.0))),
            Stop::Rescue => {
                cargo.push((0, DVec3::new(-700.0, -100.0, 4_800.0)));
                cargo.push((0, DVec3::new(700.0, 100.0, 5_200.0)));
            }
            Stop::Patrol | Stop::Port | Stop::Signal => {}
        }
        for (slot, class) in foes.iter().enumerate() {
            let offset = slot as f64 - (foes.len() - 1) as f64 / 2.0;
            let pos = DVec3::new(offset * 950.0, offset.abs() * 240.0, -5_500.0);
            let names = spec(*class).names();
            let name = names[(slot + rng.index(names.len())) % names.len()].to_string();
            let pilot = Pilot::new(skill, rng.next_u64());
            let id = battle.add_ship(*class, name, 1, pos, Some(pilot));
            battle.ships[id.0].face(DVec3::Z);
            battle.ships[id.0].vel = DVec3::Z * 120.0;
        }
        let mut haulers = Vec::new();
        for (team, pos) in cargo {
            let names = spec(ShipClass::Hauler).names();
            let name = names[(haulers.len() + rng.index(names.len())) % names.len()].to_string();
            let id = battle.add_ship(
                ShipClass::Hauler,
                name,
                team,
                pos,
                Some(Pilot::new(skill, rng.next_u64())),
            );
            let way = if team == 0 {
                DVec3::Z
            } else {
                DVec3::new(0.35, 0.0, -1.0).normalize()
            };
            battle.order_ship(id, Order::Transit(way));
            battle.ships[id.0].face(way);
            battle.ships[id.0].vel = way * 130.0;
            haulers.push(id);
        }
        battle.objective = match stop {
            Stop::Prize => Objective::Destroy(haulers[0]),
            Stop::Rescue => Objective::Protect {
                wards: haulers,
                until: 130.0,
            },
            Stop::Patrol | Stop::Gate | Stop::Port | Stop::Signal => Objective::Annihilate,
        };
        let rocks = rng.index(20);
        // The road home crosses the whole system.
        battle.place = Place::ALL[rng.index(Place::ALL.len())];
        battle.scatter_rocks(rocks, 9_500.0);
        battle.man_hangars();
        battle.lock_weapons(WEAPONS_LOCK);
        Some(battle)
    }

    /// Takes the squadron back from a finished battle.
    pub fn absorb(&mut self, battle: &Battle, won: bool) {
        let Some(stop) = self.stop() else {
            return;
        };
        self.battles += 1;
        self.news.clear();
        let mut kept = Vec::new();
        let aboard = std::mem::take(&mut self.squadron);
        for (mut record, ship) in aboard.into_iter().zip(&battle.ships) {
            let before = record.count(Health::Dead);
            record.kills += battle.tallies[ship.id.0].kills.len() as u32;
            record.read(ship);
            // A dead drive on a won field can be towed; on a lost one it is left behind.
            let saved = !ship.destroyed && ship.alive_crew() > 0 && (won || ship.withdrawn);
            if saved {
                let lost = record.count(Health::Dead) - before;
                if lost > 0 {
                    self.news
                        .push(format!("{} perdeu {lost} da tripulação.", record.name));
                }
                kept.push(record);
            } else {
                self.news.push(format!("{} não voltou.", record.name));
                self.fallen.push(record.name);
            }
        }
        self.squadron = kept;
        if self.squadron.is_empty() {
            self.phase = Phase::Lost;
            return;
        }
        if won {
            let spoils: u32 = battle
                .ships
                .iter()
                .filter(|ship| ship.team != 0 && !ship.withdrawn && ship.berth.is_none())
                .map(|ship| [7, 14, 28][usize::from(ship.spec.class.tier())])
                .sum();
            let bonus = match stop {
                Stop::Prize => 12,
                Stop::Rescue => 16,
                Stop::Gate => 14,
                Stop::Patrol | Stop::Port | Stop::Signal => 0,
            };
            self.gain(spoils + bonus);
            self.hulks = Hulk::salvage(battle.ships.iter());
            self.news
                .push(format!("Recolhemos {} suprimentos.", spoils + bonus));
            // Beating the hunters throws the rest off the trail.
            if self.pursuit >= HUNTED {
                self.pursuit = 0;
            }
        } else {
            self.news
                .push("Rompemos contato. Os perseguidores estão mais perto.".into());
            self.pursuit += 1;
        }
        self.phase = Phase::Map;
        if stop == Stop::Gate {
            if !won {
                // The way out is still shut; it can be tried again.
                self.at = self
                    .nodes
                    .iter()
                    .position(|node| self.at.is_some_and(|gate| node.next.contains(&gate)));
            } else if self.sector == SECTORS {
                self.phase = Phase::Won;
            } else {
                self.sector += 1;
                self.news.push(format!("Setor {} à frente.", self.sector));
                self.chart_sector();
            }
        }
    }

    /// The game was closed mid-battle: count it as breaking contact.
    pub fn resume(&mut self) {
        if self.phase == Phase::Fighting {
            for ship in &mut self.squadron {
                for integrity in &mut ship.modules {
                    *integrity = (*integrity - 0.12).max(0.1);
                }
            }
            self.pursuit += 2;
            self.news = vec!["Rompemos contato às pressas e levamos avarias.".into()];
            self.phase = Phase::Docked;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Verdict;
    use crate::store::published;

    #[test]
    fn every_node_leads_to_the_gate() {
        for seed in 0..60 {
            let campaign = Campaign::new(Faction::ALL[seed as usize % 3], 1, seed);
            let gate = campaign.nodes.len() - 1;
            assert_eq!(campaign.nodes[gate].stop, Stop::Gate);
            for (index, node) in campaign.nodes.iter().enumerate() {
                assert!(
                    index == gate || !node.next.is_empty(),
                    "seed {seed}: dead end at {index}"
                );
                for &next in &node.next {
                    assert_eq!(campaign.nodes[next].column, node.column + 1);
                }
                let reached =
                    node.column == 0 || campaign.nodes.iter().any(|n| n.next.contains(&index));
                assert!(reached, "seed {seed}: {index} is unreachable");
            }
        }
    }

    #[test]
    fn damage_ammo_and_people_carry_over() {
        let mut campaign = Campaign::new(Faction::Earth, 1, 3);
        campaign.at = Some(
            campaign
                .nodes
                .iter()
                .position(|n| n.stop == Stop::Gate)
                .expect("gate"),
        );
        let mut battle = campaign.battle().expect("battle");
        battle.ships[0].modules[0].integrity = 0.4;
        battle.ships[0].torpedoes.set_total(1);
        battle.ships[0].crew[2].health = Health::Dead;
        battle.ships[1].destroyed = true;
        let name = battle.ships[0].crew[2].name.clone();
        campaign.absorb(&battle, true);
        assert_eq!(campaign.squadron.len(), 1);
        assert_eq!(campaign.fallen.len(), 1);
        let flagship = &campaign.squadron[0];
        assert!((flagship.modules[0] - 0.4).abs() < 1e-9);
        assert_eq!(flagship.torpedoes, 1);
        assert_eq!(
            (flagship.crew[2].name.as_str(), flagship.crew[2].health),
            (name.as_str(), Health::Dead)
        );
        assert_eq!(flagship.crew[0].battles, 1);
        // And back into the next battle.
        campaign.at = campaign.nodes.iter().position(|n| n.stop.is_battle());
        let next = campaign.battle().expect("battle");
        assert_eq!(next.ships[0].torpedoes.total(), 1);
        assert_eq!(next.ships[0].crew[2].health, Health::Dead);
    }

    #[test]
    fn an_empty_squadron_can_always_fight_again() {
        let mut campaign = Campaign::new(Faction::Earth, 1, 2);
        for ship in &mut campaign.squadron {
            ship.slugs = 0;
            ship.torpedoes = 0;
            ship.rounds.fill(0);
        }
        campaign.supplies = 0;
        let next = campaign.reachable()[0];
        campaign.travel(next);
        for ship in &campaign.squadron {
            assert!(ship.slugs > 0 && ship.torpedoes > 0 && ship.rounds.iter().all(|r| *r > 0));
        }
    }

    #[test]
    fn losing_every_ship_ends_the_campaign() {
        let mut campaign = Campaign::new(Faction::Saturn, 1, 5);
        campaign.at = Some(campaign.nodes.len() - 1);
        let mut battle = campaign.battle().expect("battle");
        battle.ships[0].destroyed = true;
        battle.ships[1].destroyed = true;
        campaign.absorb(&battle, false);
        assert_eq!(campaign.phase, Phase::Lost);
    }

    #[test]
    fn retreating_from_a_gate_allows_another_try() {
        let mut campaign = Campaign::new(Faction::Venus, 1, 7);
        let gate = campaign.nodes.len() - 1;
        campaign.at = Some(gate);
        let mut battle = campaign.battle().expect("battle");
        battle.concede(0);
        campaign.absorb(&battle, false);
        assert_eq!(campaign.squadron.len(), 2);
        assert_eq!(campaign.phase, Phase::Map);
        assert!(campaign.reachable().contains(&gate));
    }

    /// A campaign that has just won a battle and left somebody adrift.
    fn after_a_win(seed: u64) -> Campaign {
        let mut campaign = Campaign::new(Faction::Earth, 1, seed);
        let class = ShipClass::Danu;
        campaign.hulks = vec![Hulk {
            class,
            name: "NDV Prova".into(),
            modules: vec![0.5; spec(class).modules.len()],
            defenders: 1,
        }];
        for ship in &mut campaign.squadron {
            (ship.slugs, ship.torpedoes) = (0, 0);
        }
        campaign
    }

    #[test]
    fn a_party_comes_back_with_what_it_went_for() {
        for haul in Haul::ALL {
            let mut taken = 0;
            for seed in 0..40 {
                let mut campaign = after_a_win(seed);
                let before = campaign.clone();
                campaign.board_hulk(0, haul);
                assert!(campaign.hulks.is_empty() && campaign.is_usable());
                let won = match haul {
                    Haul::Munitions => campaign.squadron[0].slugs > 0,
                    Haul::Parts => campaign.supplies > before.supplies,
                    Haul::Ship => campaign.squadron.len() > before.squadron.len(),
                };
                taken += u32::from(won);
                // The dice do not change when the same save is opened again.
                let mut again = before.clone();
                again.board_hulk(0, haul);
                assert_eq!(again, campaign);
                for ship in &campaign.squadron {
                    assert!(ship.count(Health::Fit) >= 2);
                }
            }
            assert!((15..=40).contains(&taken), "{haul:?}: {taken} of 40");
        }
    }

    #[test]
    fn a_full_squadron_takes_no_more_ships_and_hulks_drift_away() {
        let mut campaign = after_a_win(1);
        while campaign.squadron.len() < MAX_SQUADRON {
            let extra = campaign.squadron[0].clone();
            campaign.squadron.push(extra);
        }
        campaign.board_hulk(0, Haul::Ship);
        assert_eq!(campaign.squadron.len(), MAX_SQUADRON);
        assert_eq!(campaign.hulks.len(), 1, "nobody went");
        campaign.board_hulk(7, Haul::Parts);
        assert_eq!(campaign.hulks.len(), 1);
        let next = campaign.reachable()[0];
        campaign.travel(next);
        assert_eq!(campaign.hulks, []);
    }

    #[test]
    fn the_port_never_sells_on_credit() {
        let mut campaign = Campaign::new(Faction::Earth, 1, 1);
        campaign.squadron[0].modules.fill(0.2);
        campaign.supplies = 1;
        campaign.repair(0);
        assert!(campaign.squadron[0].condition() < 0.5);
        assert_eq!(campaign.supplies, 1);
        campaign.supplies = 500;
        campaign.repair(0);
        campaign.rearm(0);
        assert!((campaign.squadron[0].condition() - 1.0).abs() < 1e-9);
        assert!(campaign.supplies < 500);
    }

    #[test]
    fn refits_change_the_ship_once() {
        let mut record = ShipRecord::new(ShipClass::Gibraltar, "Nave".into(), 0);
        let before = record.spec();
        record.refits = vec![Refit::Loader, Refit::Magazine];
        let after = record.spec();
        assert!(after.rail_reload < before.rail_reload);
        assert!(after.torpedoes > before.torpedoes);
        assert!((after.max_g - before.max_g).abs() < 1e-9);
    }

    #[test]
    fn every_signal_answer_leaves_a_playable_state() {
        for (signal, text) in SIGNALS.iter().enumerate() {
            for choice in 0..text.choices.len() {
                for seed in 0..12 {
                    let mut campaign = Campaign::new(Faction::ALL[seed as usize % 3], 1, seed);
                    campaign.signal = Some(signal);
                    campaign.at = Some(0);
                    campaign.answer(choice);
                    assert_eq!(campaign.phase, Phase::Map);
                    assert!(campaign.is_usable() && !campaign.news.is_empty());
                }
            }
        }
    }

    #[test]
    fn saves_survive_a_round_trip() {
        let mut campaign = Campaign::new(Faction::Saturn, 1, 11);
        let first = campaign.reachable()[0];
        campaign.travel(first);
        let text = serde_json::to_string(&campaign).expect("written");
        let back: Campaign = serde_json::from_str(&text).expect("read");
        assert_eq!(back, campaign);
        assert!(back.is_usable());
    }

    #[test]
    fn impossible_campaigns_are_refused() {
        let sound = Campaign::ready_to_fight();
        assert!(sound.is_usable());
        for sector in [0, SECTORS + 1] {
            let campaign = Campaign {
                sector,
                ..sound.clone()
            };
            assert!(!campaign.is_usable(), "sector {sector}");
        }
        let mut crowd = sound.clone();
        let ship = crowd.squadron[0].clone();
        crowd.squadron.resize(MAX_SQUADRON + 1, ship);
        assert!(!crowd.is_usable());
    }

    /// A save of another `VERSION` is refused on purpose. One of this `VERSION` has to work,
    /// or somebody changed the format without saying so.
    #[test]
    fn published_saves_still_load() {
        for (version, text) in published::saves(FILE) {
            let save: serde_json::Value = serde_json::from_str(&text).expect("json");
            if save["version"] == VERSION {
                let campaign: Campaign = published::read(&version, &text, &[]);
                assert!(campaign.is_usable(), "{version} needs another VERSION");
            } else {
                let campaign = serde_json::from_str::<Campaign>(&text);
                assert!(!campaign.is_ok_and(|campaign| campaign.is_usable()));
            }
        }
    }

    /// Leaves a save with some history, to look at the screens without playing:
    /// `EXPANSION_SAMPLES=/tmp/x/expansion cargo test --lib sample_save -- --ignored`, and
    /// then the game with `XDG_DATA_HOME=/tmp/x`. `scripts/publish.sh` keeps it in `tests/saves`.
    #[test]
    #[ignore = "writes a save file"]
    fn sample_save() {
        let mut campaign = Campaign::new(Faction::Venus, 1, 21);
        campaign.supplies = 71;
        campaign.pursuit = 3;
        campaign
            .squadron
            .push(ShipRecord::new(ShipClass::Danu, "Alto Vento".into(), 9));
        campaign.squadron[0].modules[3] = 0.2;
        campaign.squadron[0].modules[5] = 0.55;
        campaign.squadron[0].crew[1].health = Health::Dead;
        campaign.squadron[1].torpedoes = 1;
        campaign.squadron[1].refits = Refit::ALL.into();
        campaign.fallen.push("Vera Lund".into());
        let port = campaign
            .nodes
            .iter()
            .position(|node| node.stop == Stop::Port)
            .expect("port");
        campaign.at = campaign
            .nodes
            .iter()
            .position(|node| node.next.contains(&port));
        campaign.travel(port);
        published::write(FILE, &campaign);
    }

    /// Plays whole campaigns with an automatic captain:
    /// `cargo test --lib campaign_report -- --ignored --nocapture`.
    #[test]
    #[ignore = "balance report, not a check"]
    #[expect(clippy::print_stdout, reason = "the report is the point")]
    fn campaign_report() {
        std::thread::scope(|scope| {
            for faction in Faction::ALL {
                for seed in 0..10 {
                    scope.spawn(move || println!("{}", play(faction, seed)));
                }
            }
        });
    }

    fn play(faction: Faction, seed: u64) -> String {
        let mut campaign = Campaign::new(faction, 1, seed * 977 + 13);
        let mut won = 0;
        while !matches!(campaign.phase, Phase::Won | Phase::Lost) && campaign.battles < 40 {
            let options = campaign.reachable();
            let worn = campaign
                .squadron
                .iter()
                .any(|s| s.condition() < 0.75 || s.torpedoes < 3);
            let port = options
                .iter()
                .find(|&&n| worn && campaign.nodes[n].stop == Stop::Port);
            campaign.travel(*port.unwrap_or(&options[0]));
            match campaign.stop() {
                Some(Stop::Signal) => campaign.answer(0),
                Some(Stop::Port) => {
                    for ship in 0..campaign.squadron.len() {
                        campaign.repair(ship);
                        campaign.recruit(ship);
                        campaign.rearm(ship);
                    }
                    campaign.buy_ship();
                    campaign.leave();
                }
                Some(_) => {
                    let mut battle = campaign.battle().expect("battle");
                    battle.set_pilot(ShipId(0), Some(Pilot::new(0.8, seed)));
                    while battle.verdict() == Verdict::Ongoing && battle.time < 420.0 {
                        battle.step();
                        let standing = battle
                            .ships
                            .iter()
                            .filter(|s| s.team == 0 && !s.is_broken() && s.is_effective())
                            .count();
                        if standing == 0 {
                            break;
                        }
                    }
                    let victory = battle.verdict() == Verdict::Won(0);
                    won += u32::from(victory);
                    if !victory {
                        battle.concede(0);
                    }
                    campaign.absorb(&battle, victory);
                }
                None => unreachable!("travelled somewhere"),
            }
        }
        format!(
            "{faction:?} {seed}: {:?} sector {} after {} battles, {won} won, {} ships, {} supplies",
            campaign.phase,
            campaign.sector,
            campaign.battles,
            campaign.squadron.len(),
            campaign.supplies
        )
    }
}
