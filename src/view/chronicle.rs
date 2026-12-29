//! What hit us and what we hit, kept for the report: when it happened, the state it left the
//! ship in, and which one settled the matter.

use super::game::{Game, Screen, step_battle};
use super::glyphs::Glyph;
use super::hud::describe_module;
use super::plan::{self, Layout, Looks, Trace};
use super::ui::{BAD, Clickable, FOE, FRIEND, Style, TRACK, Tone, WARN, clickable, set_text};
use crate::sim::crew::Toll;
use crate::sim::damage::{Impact, Outcome, Weapon};
use crate::sim::mission::Fate;
use crate::sim::ship::{ModuleState, Ship};
use crate::sim::spec::{ModuleKind, Role};
use crate::sim::{Event, Loss, ShipId};
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};

/// Hits kept; past this the lightest ones go.
const KEPT: usize = 48;
/// A shot weighs at least this much to be worth telling.
const GRAVE: f32 = 3.0;

/// Hits on the timeline of the report.
const LISTED: usize = 12;

pub struct Hit {
    pub time: f64,
    /// We were the ones hit.
    pub ours: bool,
    pub weight: f32,
    /// How the ship left the fight, when this is the hit that put it out.
    pub end: Option<Fate>,
    pub impact: Impact,
    /// The ship as the hit left it.
    pub ship: Box<Ship>,
}

#[derive(Resource, Default)]
pub struct Chronicle {
    hits: Vec<Hit>,
    /// The one being replayed on the report.
    shown: Option<usize>,
    /// Ships already out: what strikes a wreck explains nothing.
    out: Vec<ShipId>,
}

impl Chronicle {
    pub fn on_display(&self) -> Option<&Hit> {
        self.hits.get(self.shown?)
    }

    pub fn is_blank(&self) -> bool {
        self.hits.is_empty()
    }

    fn note(&mut self, hit: Hit) {
        self.hits.push(hit);
        if self.hits.len() > KEPT {
            let light = |hit: &Hit| (hit.end.is_some(), hit.weight);
            let least = (0..self.hits.len()).min_by(|a, b| {
                let (a, b) = (light(&self.hits[*a]), light(&self.hits[*b]));
                a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
            });
            if let Some(least) = least {
                self.hits.remove(least);
            }
        }
    }

    /// The shot that explains the outcome: what ended us, or the best one we fired.
    fn decisive(&self, lost: bool) -> Option<usize> {
        let best = |ours: bool| {
            (0..self.hits.len())
                .filter(|&index| self.hits[index].ours == ours)
                .max_by(|a, b| {
                    let (a, b) = (&self.hits[*a], &self.hits[*b]);
                    (a.end.is_some().cmp(&b.end.is_some())).then(a.weight.total_cmp(&b.weight))
                })
        };
        best(lost).or_else(|| best(!lost))
    }

    /// The hits worth a line, in the order they happened.
    fn listed(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.hits.len()).collect();
        order.sort_by(|a, b| {
            let (a, b) = (&self.hits[*a], &self.hits[*b]);
            (b.end.is_some().cmp(&a.end.is_some())).then(b.weight.total_cmp(&a.weight))
        });
        order.truncate(LISTED);
        order.sort_unstable();
        order
    }

    /// What our wounds have in common, if they do: something to do better next time.
    fn lesson(&self) -> Option<String> {
        let wounds: Vec<&Hit> = self
            .hits
            .iter()
            .filter(|hit| hit.ours && hit.impact.outcome.pierced())
            .collect();
        let all = wounds.len();
        if all < 3 {
            return None;
        }
        let mut sides: Vec<(&str, usize)> = Vec::new();
        for hit in &wounds {
            let side = side_of(hit.impact.dir);
            match sides.iter_mut().find(|(name, _)| *name == side) {
                Some((_, count)) => *count += 1,
                None => sides.push((side, 1)),
            }
        }
        let (side, count) = sides.into_iter().max_by_key(|(_, count)| *count)?;
        if count * 2 > all {
            return Some(format!("{count} de {all} acertos graves entraram {side}."));
        }
        let missiles = wounds
            .iter()
            .filter(|hit| hit.impact.weapon == Weapon::Torpedo)
            .count();
        (missiles * 2 > all)
            .then(|| format!("{missiles} de {all} acertos graves foram de mísseis."))
    }
}

/// Side of the ship a shot flying along `dir`, in ship space, came in by.
fn side_of(dir: DVec3) -> &'static str {
    let from = -dir;
    let size = from.abs();
    if size.z >= size.x && size.z >= size.y {
        if from.z < 0.0 {
            "pela proa"
        } else {
            "pela popa"
        }
    } else if size.x >= size.y {
        if from.x > 0.0 {
            "por boreste"
        } else {
            "por bombordo"
        }
    } else if from.y > 0.0 {
        "por cima"
    } else {
        "por baixo"
    }
}

pub struct ChroniclePlugin;

impl Plugin for ChroniclePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Chronicle>()
            .add_systems(OnEnter(Screen::Battle), |mut log: ResMut<Chronicle>| {
                *log = Chronicle::default();
            })
            .add_systems(
                Update,
                (record, show_hit)
                    .chain()
                    .after(step_battle)
                    .run_if(in_state(Screen::Battle)),
            );
    }
}

fn record(game: Res<Game>, mut log: ResMut<Chronicle>) {
    if game.events.is_empty() || game.reported {
        return;
    }
    for event in &game.events {
        match event {
            Event::Impact { ship, by, impact } => {
                log.hear(
                    game.player,
                    game.battle.time,
                    *by,
                    impact,
                    game.battle.ship(*ship),
                );
            }
            Event::Defeated { ship, fate, .. } => log.close(*ship, *fate, game.battle.time),
            _ => {}
        }
    }
}

impl Chronicle {
    /// Keeps a hit on `ship`, if it matters to whoever flies `me`.
    fn hear(&mut self, me: ShipId, time: f64, by: ShipId, impact: &Impact, ship: &Ship) {
        if self.out.contains(&ship.id) {
            return;
        }
        let end = impact.fatal.map(fate_of);
        if end.is_some() {
            self.out.push(ship.id);
        }
        let value = weight(me, ship.id, by, ship.spec.complement(), impact);
        if value < GRAVE {
            return;
        }
        self.note(Hit {
            time,
            ours: ship.id == me,
            weight: value,
            end,
            impact: impact.clone(),
            ship: Box::new(ship.clone()),
        });
    }

    /// A ship is out and no hit of its own blew it up: finds the one that led to it.
    fn close(&mut self, ship: ShipId, fate: Fate, now: f64) {
        /// A ship may succumb to its fires long after the last hit.
        const LATER: f64 = 25.0;
        if self.out.contains(&ship) {
            return;
        }
        self.out.push(ship);
        let part = match fate {
            Fate::ReactorExploded => Some(ModuleKind::Reactor),
            Fate::MagazineExploded => Some(ModuleKind::Magazine),
            Fate::CargoExploded => Some(ModuleKind::Tank),
            Fate::CrewLost | Fate::Disabled => None,
            // Nobody's shot did it.
            Fate::Collision | Fate::Withdrew => return,
        };
        let recent = |hit: &&mut Hit| hit.ship.id == ship && now - hit.time < LATER;
        let touched = |hit: &Hit| {
            let mut parts = hit.impact.modules.iter();
            parts.any(|(module, state)| {
                Some(hit.ship.spec.modules[*module].kind) == part && *state != ModuleState::Working
            })
        };
        let mut hits: Vec<&mut Hit> = self.hits.iter_mut().rev().filter(recent).collect();
        let guilty = hits.iter().position(|hit| touched(hit)).unwrap_or(0);
        if let Some(hit) = hits.get_mut(guilty) {
            hit.end = Some(fate);
        }
    }
}

fn fate_of(loss: Loss) -> Fate {
    match loss {
        Loss::Reactor => Fate::ReactorExploded,
        Loss::Magazine => Fate::MagazineExploded,
        Loss::Collision => Fate::Collision,
        Loss::Cargo => Fate::CargoExploded,
    }
}

/// How much a hit matters to whoever flies `subject`; zero means not at all. `crew` is how
/// many people the ship that was hit sails with.
pub fn weight(subject: ShipId, ship: ShipId, by: ShipId, crew: u32, impact: &Impact) -> f32 {
    if ship != subject && by != subject {
        return 0.0;
    }
    let mut weight = match impact.weapon {
        Weapon::Torpedo => 4.0,
        Weapon::Slug | Weapon::Coil => 3.0,
        Weapon::Shell => 2.0,
        Weapon::Pdc | Weapon::Fragment | Weapon::Rocket | Weapon::Laser => 0.0,
    };
    for (_, state) in &impact.modules {
        weight += match state {
            ModuleState::Working => 0.0,
            ModuleState::Damaged => 0.3,
            ModuleState::Critical => 0.7,
            ModuleState::Destroyed => 1.0,
        };
    }
    if impact.fatal.is_some() {
        weight += 10.0;
    }
    let toll = impact.toll();
    let lost = f32::from(toll.dead) + f32::from(toll.wounded) * 0.5;
    // A tenth of the crew matters as much as a part.
    weight + (lost / crew.max(1) as f32 * 10.0).min(6.0)
}

/// Trades of a crew, in the order the screens show them.
pub const ROLES: [(Role, Glyph); 4] = [
    (Role::Pilot, Glyph::Bridge),
    (Role::Gunner, Glyph::Turret),
    (Role::Engineer, Glyph::Wrench),
    (Role::Sensors, Glyph::Sensors),
];

/// How many died and how many were hurt.
pub fn toll_words(toll: Toll) -> String {
    let many = |count: u16, one: &str, more: &str| match count {
        0 => None,
        1 => Some(format!("1 {one}")),
        _ => Some(format!("{count} {more}")),
    };
    let words = [
        many(toll.dead, "morto", "mortos"),
        many(toll.wounded, "ferido", "feridos"),
    ];
    let words: Vec<String> = words.into_iter().flatten().collect();
    words.join(" e ")
}

pub fn outcome_words(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Ricochet => "ricocheteou na blindagem",
        Outcome::Stopped => "parou na blindagem",
        Outcome::Penetrated => "penetrou o casco",
        Outcome::ThroughAndThrough => "atravessou a nave",
    }
}

/// What a hit did, people first and then the parts, the worst ones on top.
pub fn damage_lines(ship: &Ship, impact: &Impact) -> Vec<(String, Color)> {
    let mut lines: Vec<(String, Color)> = Vec::new();
    for (role, _) in ROLES {
        let squads = impact.crew.iter();
        let toll = squads
            .filter(|(squad, _)| ship.crew[*squad].role == role)
            .fold(Toll::default(), |sum, (_, toll)| sum.plus(*toll));
        if !toll.is_empty() {
            let tint = if toll.dead > 0 { BAD } else { WARN };
            lines.push((format!("{}: {}", role.department(), toll_words(toll)), tint));
        }
    }
    let mut modules: Vec<_> = impact.modules.iter().collect();
    modules.sort_by(|a, b| {
        let left = ship.modules[a.0].integrity;
        left.total_cmp(&ship.modules[b.0].integrity)
    });
    for (module, state) in modules {
        let tint = match state {
            // Touched, but as good as before.
            ModuleState::Working => continue,
            ModuleState::Damaged => WARN,
            ModuleState::Critical | ModuleState::Destroyed => BAD,
        };
        let kind = ship.spec.modules[*module].kind;
        lines.push((describe_module(kind, *state), tint));
    }
    lines
}

/// Size of the plan on the report, and of the parts bolted outside.
const PLAN: Vec2 = Vec2::new(1280.0, 400.0);
const CHIP: f32 = 40.0;
/// Width of the report between its margins.
pub const WIDTH: f32 = 1396.0;

/// Frame the ship of the chosen hit is drawn in, and which hit that is.
#[derive(Component)]
struct HitFrame(Option<usize>);

#[derive(Component)]
struct HitStory;

#[derive(Component)]
struct HitShip;

/// A hit on the timeline, by its place in the chronicle.
#[derive(Component)]
struct HitButton(usize);

/// Places on the timeline, kept far enough apart to be clicked.
fn spots(times: &[f64], end: f64, wide: f32) -> Vec<f32> {
    let step = (BUTTON + 8.0).min(wide / times.len().max(1) as f32);
    let mut spots: Vec<f32> = times
        .iter()
        .map(|time| (time / end.max(1.0)) as f32 * wide)
        .collect();
    for index in 0..spots.len() {
        let least = if index == 0 {
            BUTTON / 2.0
        } else {
            spots[index - 1] + step
        };
        spots[index] = spots[index].max(least);
    }
    for index in (0..spots.len()).rev() {
        let most = spots
            .get(index + 1)
            .map_or(wide - BUTTON / 2.0, |next| next - step);
        spots[index] = spots[index].min(most);
    }
    spots
}

const BUTTON: f32 = 46.0;

/// The hits of the battle: the ship that took one, what the shot did, and all of them in order.
pub fn spawn(
    page: &mut ChildSpawnerCommands,
    f: &Style,
    log: &mut Chronicle,
    lost: bool,
    end: f64,
) {
    log.shown = log.decisive(lost);
    page.spawn((
        Node {
            width: px(WIDTH),
            height: px(470),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(f.livery.deep),
    ))
    .with_children(|well| {
        well.spawn((HitFrame(None), Node::default()));
        well.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(18),
                top: px(12),
                ..default()
            },
            children![(f.bold("", 21.0, FOE), HitShip)],
        ));
    });
    page.spawn((
        Node {
            width: px(WIDTH),
            min_height: px(62),
            align_items: AlignItems::Center,
            ..default()
        },
        children![(f.paragraph("", 24.0, f.livery.pale), HitStory)],
    ));
    let listed = log.listed();
    let times: Vec<f64> = listed.iter().map(|index| log.hits[*index].time).collect();
    page.spawn(Node {
        width: px(WIDTH),
        height: px(76),
        ..default()
    })
    .with_children(|line| {
        line.spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(BUTTON / 2.0 - 1.0),
                width: percent(100),
                height: px(3),
                ..default()
            },
            BackgroundColor(TRACK),
        ));
        for (index, middle) in listed.into_iter().zip(spots(&times, end, WIDTH)) {
            let hit = &log.hits[index];
            let glyph = if hit.end.is_some() {
                Glyph::Skull
            } else {
                weapon_glyph(hit.impact.weapon)
            };
            line.spawn((
                HitButton(index),
                clickable(
                    Tone::Plain,
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(middle - BUTTON / 2.0),
                        width: px(BUTTON),
                        height: px(BUTTON),
                        ..default()
                    },
                ),
                observe(move |_: On<Activate>, mut log: ResMut<Chronicle>| {
                    log.shown = Some(index);
                }),
            ))
            .with_child((
                f.glyph(glyph, 25.0, if hit.ours { FOE } else { FRIEND }),
                Pickable::IGNORE,
            ));
            let seconds = hit.time as u32;
            line.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(middle - 40.0),
                    top: px(BUTTON + 6.0),
                    width: px(80),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                children![f.text(
                    &format!("{}:{:02}", seconds / 60, seconds % 60),
                    18.0,
                    f.livery.soft
                )],
            ));
        }
    });
    if let Some(lesson) = log.lesson() {
        page.spawn(f.text(&lesson, 20.0, f.livery.mark));
    }
}

fn show_hit(
    mut commands: Commands,
    style: Res<Style>,
    log: Res<Chronicle>,
    traces: Query<(Entity, &ChildOf), With<Trace>>,
    mut frame: Query<(Entity, &mut HitFrame)>,
    mut story: Query<&mut Text, (With<HitStory>, Without<HitShip>)>,
    mut name: Query<(&mut Text, &mut TextColor), With<HitShip>>,
    mut buttons: Query<(&HitButton, &mut Clickable)>,
) {
    let (Ok((entity, mut frame)), Some(hit)) = (frame.single_mut(), log.on_display()) else {
        return;
    };
    if frame.0 == log.shown {
        return;
    }
    frame.0 = log.shown;
    let mut layout = Layout::of(&hit.ship.spec, PLAN, CHIP);
    if !hit.ours {
        layout = layout.flip();
    }
    let touched = |module: usize| hit.impact.modules.iter().any(|(index, _)| *index == module);
    let mut looks = Looks::of(&hit.ship, touched);
    // The ship may be gone by now; the plan shows what this shot left of it.
    for (look, module) in looks.0.iter_mut().zip(&hit.ship.modules) {
        (look.state, look.fire) = (module.state(), false);
    }
    let mut drawn = None;
    commands
        .entity(entity)
        .despawn_children()
        .with_children(|well| {
            let plan = plan::spawn(well, &style, &layout, looks, 32.0, |_, _, _| {});
            drawn = Some(plan);
        });
    if let Some(plan) = drawn {
        plan::trace(&mut commands, &traces, plan, &layout, &hit.impact, true);
    }
    for mut text in &mut story {
        set_text(&mut text, tell(hit));
    }
    for (mut text, mut color) in &mut name {
        set_text(&mut text, hit.ship.name.clone());
        color.set_if_neq(TextColor(if hit.ours { FRIEND } else { FOE }));
    }
    for (button, mut tone) in &mut buttons {
        tone.0 = if log.shown == Some(button.0) {
            Tone::Chosen
        } else {
            Tone::Plain
        };
    }
}

/// "a ponte", "os sensores".
fn with_article(kind: ModuleKind) -> String {
    let article = match (kind.is_feminine(), kind.is_plural()) {
        (true, false) => "a",
        (true, true) => "as",
        (false, false) => "o",
        (false, true) => "os",
    };
    let name = kind.name();
    let mut letters = name.chars();
    let first = letters
        .next()
        .map(|letter| letter.to_lowercase().to_string());
    format!(
        "{article} {}{}",
        first.unwrap_or_default(),
        letters.as_str()
    )
}

/// "a, b e c".
fn list_of(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} e {last}", first.join(", ")),
    }
}

/// One sentence about what a shot did on its way through the ship.
fn tell(hit: &Hit) -> String {
    /// Parts named for each thing a shot did to them.
    const NAMED: usize = 3;
    let impact = &hit.impact;
    let shot = match impact.weapon {
        Weapon::Pdc => "Um tiro de canhão",
        Weapon::Slug => "O tiro de railgun",
        Weapon::Torpedo => "O míssil",
        Weapon::Fragment => "Um estilhaço de míssil",
        Weapon::Shell => "O obus",
        Weapon::Rocket => "Um foguete",
        Weapon::Laser => "O laser",
        Weapon::Coil => "O projétil guiado",
    };
    let side = side_of(impact.dir);
    let entered = match impact.outcome {
        Outcome::Ricochet => return format!("{shot} ricocheteou na blindagem."),
        Outcome::Stopped if impact.modules.is_empty() => {
            return format!("{shot} parou na blindagem.");
        }
        Outcome::Stopped => format!("{shot} parou na blindagem"),
        Outcome::Penetrated => format!("{shot} entrou {side}"),
        Outcome::ThroughAndThrough => format!("{shot} entrou {side} e atravessou a nave"),
    };
    let parts = |wanted: &dyn Fn(ModuleState) -> bool| {
        let mut names: Vec<String> = Vec::new();
        for (module, state) in &impact.modules {
            let name = with_article(hit.ship.spec.modules[*module].kind);
            if wanted(*state) && !names.contains(&name) {
                names.push(name);
            }
        }
        let rest = names.len().saturating_sub(NAMED);
        names.truncate(NAMED);
        if rest > 0 {
            names.push(format!("mais {rest}"));
        }
        names
    };
    let mut gone = parts(&|state| state == ModuleState::Destroyed);
    if let Some(loss) = impact.fatal {
        // Told by itself, as the last thing the shot did.
        gone.retain(|name| *name != with_article(loss.part()));
    }
    let hurt: Vec<String> =
        parts(&|state| matches!(state, ModuleState::Damaged | ModuleState::Critical));
    let mut deeds = Vec::new();
    if !gone.is_empty() {
        deeds.push(format!("destruiu {}", list_of(&gone)));
    }
    if !hurt.is_empty() {
        deeds.push(format!("danificou {}", list_of(&hurt)));
    }
    let toll = impact.toll();
    for (count, verb) in [(toll.dead, "matou"), (toll.wounded, "feriu")] {
        match count {
            0 => {}
            1 => deeds.push(format!("{verb} 1 tripulante")),
            _ => deeds.push(format!("{verb} {count} tripulantes")),
        }
    }
    match impact.fatal {
        Some(Loss::Magazine) => deeds.push("detonou o paiol".into()),
        Some(Loss::Reactor) => deeds.push("atravessou o núcleo do reator".into()),
        Some(Loss::Cargo) => deeds.push("incendiou a carga".into()),
        Some(Loss::Collision) | None => {}
    }
    let end = match hit.end {
        Some(_) if impact.fatal.is_some() => " A nave explodiu.",
        Some(Fate::ReactorExploded) => " O reator falhou e explodiu depois.",
        Some(Fate::MagazineExploded) => " O paiol detonou depois.",
        Some(Fate::CargoExploded) => " A carga explodiu depois.",
        Some(Fate::CrewLost) => " Restou gente de menos para operar a nave.",
        Some(Fate::Disabled) => " A nave ficou à deriva, sem motor nem armas.",
        Some(Fate::Collision | Fate::Withdrew) | None => "",
    };
    if deeds.is_empty() {
        return format!("{entered} sem quebrar nada.{end}");
    }
    let last = deeds.pop().unwrap_or_default();
    let deeds = match deeds.last() {
        // One thing alone follows from how it came in.
        None if !entered.contains(" e ") => return format!("{entered} e {last}.{end}"),
        None => last,
        // "a ponte e o paiol e danificou" would run together.
        Some(before) if before.contains(" e ") => format!("{}, e {last}", deeds.join(", ")),
        Some(_) => format!("{} e {last}", deeds.join(", ")),
    };
    format!("{entered}, {deeds}.{end}")
}

fn weapon_glyph(weapon: Weapon) -> Glyph {
    match weapon {
        Weapon::Slug => Glyph::Railgun,
        Weapon::Torpedo | Weapon::Fragment => Glyph::Missiles,
        Weapon::Pdc => Glyph::Turret,
        Weapon::Shell | Weapon::Rocket | Weapon::Laser | Weapon::Coil => Glyph::Special,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::spec::{ShipClass, spec};
    use std::sync::Arc;

    fn hit(ours: bool, weight: f32, ended: bool, dir: DVec3) -> Hit {
        let class = Arc::new(spec(ShipClass::Gibraltar).clone());
        let ship = Ship::new(ShipId(0), class, "Alfa".into(), 0, DVec3::ZERO);
        Hit {
            time: f64::from(weight),
            ours,
            weight,
            end: ended.then_some(Fate::Disabled),
            impact: Impact {
                weapon: Weapon::Slug,
                outcome: Outcome::Penetrated,
                entry: DVec3::ZERO,
                normal: DVec3::Y,
                dir,
                exit: None,
                path_end: DVec3::ZERO,
                spall: Vec::new(),
                modules: Vec::new(),
                crew: Vec::new(),
                fatal: None,
            },
            ship: Box::new(ship),
        }
    }

    #[test]
    fn the_hit_that_ended_the_ship_explains_the_loss() {
        let mut log = Chronicle::default();
        for (ours, weight, ended) in [(true, 9.0, false), (true, 4.0, true), (false, 12.0, true)] {
            log.note(hit(ours, weight, ended, DVec3::X));
        }
        assert_eq!(log.decisive(true), Some(1));
        assert_eq!(log.decisive(false), Some(2));
        assert_eq!(Chronicle::default().decisive(true), None);
    }

    /// Two slugs in the same instant: the first sets off the magazine and the second finds a
    /// wreck. The report once blamed the second, which had broken nothing.
    #[test]
    fn what_strikes_a_wreck_does_not_take_the_blame() {
        let me = ShipId(0);
        let mut killer = hit(true, 4.0, false, DVec3::NEG_X);
        let mut magazines = killer.ship.spec.modules.iter();
        let magazine = magazines
            .position(|module| module.kind == ModuleKind::Magazine)
            .expect("aboard");
        killer.impact.modules = vec![(magazine, ModuleState::Destroyed)];
        killer.impact.fatal = Some(Loss::Magazine);
        let after = hit(true, 4.0, false, DVec3::Z);
        let mut log = Chronicle::default();
        for shot in [&killer, &after] {
            log.hear(me, 18.0, ShipId(1), &shot.impact, &shot.ship);
        }
        log.close(me, Fate::MagazineExploded, 18.0);
        assert_eq!(log.hits.len(), 1);
        let told = &log.hits[log.decisive(true).expect("the killer")];
        assert_eq!(
            tell(told),
            "O tiro de railgun entrou por boreste e detonou o paiol. A nave explodiu."
        );
    }

    #[test]
    fn a_reactor_that_fails_later_blames_the_hit_that_broke_it() {
        let me = ShipId(0);
        let mut breach = hit(true, 4.0, false, DVec3::X);
        let mut parts = breach.ship.spec.modules.iter();
        let reactor = parts
            .position(|module| module.kind == ModuleKind::Reactor)
            .expect("aboard");
        breach.impact.modules = vec![(reactor, ModuleState::Destroyed)];
        let scratch = hit(true, 4.0, false, DVec3::Z);
        let build = |fate: Fate| {
            let mut log = Chronicle::default();
            log.hear(me, 40.0, ShipId(1), &breach.impact, &breach.ship);
            log.hear(me, 45.0, ShipId(1), &scratch.impact, &scratch.ship);
            log.close(me, fate, 54.0);
            log.hits.iter().map(|hit| hit.end).collect::<Vec<_>>()
        };
        let exploded = Some(Fate::ReactorExploded);
        assert_eq!(build(Fate::ReactorExploded), [exploded, None]);
        assert_eq!(build(Fate::Disabled), [None, Some(Fate::Disabled)]);
        assert_eq!(build(Fate::Collision), [None, None]);
    }

    #[test]
    fn wounds_on_one_side_become_advice() {
        let mut log = Chronicle::default();
        for dir in [DVec3::NEG_X, DVec3::NEG_X, DVec3::Z, DVec3::NEG_X] {
            log.note(hit(true, 4.0, false, dir));
        }
        let lesson = log.lesson().expect("three of four agree");
        assert_eq!(lesson, "3 de 4 acertos graves entraram por boreste.");
        assert_eq!(side_of(DVec3::Z), "pela proa");
        assert_eq!(side_of(DVec3::NEG_Y), "por cima");
    }

    #[test]
    fn a_hit_is_told_in_one_sentence() {
        let mut shot = hit(true, 4.0, false, DVec3::Z);
        assert_eq!(
            tell(&shot),
            "O tiro de railgun entrou pela proa sem quebrar nada."
        );
        let at = |kind: ModuleKind| {
            let mut modules = shot.ship.spec.modules.iter();
            modules
                .position(|module| module.kind == kind)
                .expect("aboard")
        };
        let (bridge, sensors) = (at(ModuleKind::Bridge), at(ModuleKind::Sensors));
        shot.impact.modules = vec![
            (bridge, ModuleState::Destroyed),
            (sensors, ModuleState::Critical),
        ];
        shot.impact.crew = vec![(
            0,
            Toll {
                dead: 1,
                wounded: 0,
            },
        )];
        assert_eq!(
            tell(&shot),
            "O tiro de railgun entrou pela proa, destruiu a ponte, danificou os sensores \
             e matou 1 tripulante."
        );
        shot.impact.outcome = Outcome::Ricochet;
        assert_eq!(tell(&shot), "O tiro de railgun ricocheteou na blindagem.");
    }

    #[test]
    fn hits_close_in_time_can_still_be_clicked() {
        let spots = spots(&[1.0, 1.2, 1.3, 59.9, 60.0], 60.0, 1396.0);
        assert!(spots.windows(2).all(|pair| pair[1] - pair[0] >= BUTTON));
        assert!(spots[0] >= BUTTON / 2.0 && spots[4] <= 1396.0 - BUTTON / 2.0 + 0.1);
    }

    #[test]
    fn a_long_battle_keeps_the_hits_that_matter() {
        let mut log = Chronicle::default();
        log.note(hit(true, 3.0, true, DVec3::X));
        for index in 0..100 {
            log.note(hit(true, 4.0 + index as f32, false, DVec3::X));
        }
        assert_eq!(log.hits.len(), KEPT);
        assert!(log.hits.iter().any(|hit| hit.end.is_some()));
        assert!(log.listed().is_sorted() && log.listed().len() == LISTED);
    }
}
