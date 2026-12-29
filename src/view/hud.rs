//! What a battle writes over the world: marks on ships and shots, the goal and the warnings on
//! top, the log above the console, and the list of keys. The console itself is `console.rs`.

use super::camera::{Assist, Helm, MainCamera, TelescopeImage, Trigger, concerns};
use super::chart::{Chart, trip};
use super::chronicle::toll_words;
use super::console::{self, HOT, Names, clock};
use super::damage::{self, state_color};
use super::game::{Game, Mode, Screen, step_battle};
use super::glyphs::{Glyph, of_module};
use super::keys::say;
use super::online::Online;
use super::ui::{
    BAD, CONSOLE, DIM, FOE, FRIEND, GOOD, INK, PLATE, RIM, Style, TEXT, WARN, column, distance,
    row, set_text, side_color,
};
use crate::sim::crew::{Health, Toll};
use crate::sim::fuel::Fuel;
use crate::sim::hangar::{FLIGHTS, Sortie};
use crate::sim::math::lead_direction;
use crate::sim::mission::{Fate, Objective};
use crate::sim::navigation::{AT_REST, stopping_distance};
use crate::sim::ordnance::{Decoy, rail_solution};
use crate::sim::ship::{Core, ModuleState, Ship};
use crate::sim::spec::{ModuleKind, Role};
use crate::sim::{Battle, ESCAPE_RANGE, Event, Loss, ShipId, Verdict};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

const TORPEDO_MARKERS: usize = 32;
const SHIP_MARKERS: usize = 100;
const PHANTOM_MARKERS: usize = 4;
const LOG_LINES: usize = 5;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Marker {
    Ship(usize),
    /// A drone that passes for a ship.
    Phantom(usize),
    Torpedo(usize),
    Nose,
    Lead,
    PdcLead,
    SpecialLead,
    Prograde,
    /// Our own ship, on the chart only.
    Own,
}

#[derive(Component)]
struct MarkerLabel;

/// Tracking below which a ship is a guess: a broken frame, and about how far it is.
pub const VAGUE: f64 = 0.35;
/// Tracking above which it is as plain as it gets.
const PLAIN: f64 = 0.70;

/// Side of the frame around a ship, around the target and around a craft.
const FRAME: f32 = 28.0;
const AIMED: f32 = 42.0;
const CRAFT: f32 = 15.0;

/// How strong the frame of a ship is drawn, from how well it is tracked.
pub fn firmness(quality: f64) -> f32 {
    let share = ((quality - VAGUE) / (PLAIN - VAGUE)).clamp(0.0, 1.0) as f32;
    0.55 + 0.45 * share
}

/// Distance of a ship, to the kilometre while it is only a guess.
fn range_of(metres: f64, quality: f64) -> String {
    if quality < VAGUE {
        format!("~{:.0} km", (metres / 1000.0).max(1.0))
    } else {
        distance(metres)
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Readout {
    Alert,
    Assist,
    Paused,
    Objective,
    Rate,
    Verdict,
}

/// Plate that shows only while its reading has something to say.
#[derive(Component)]
struct Framed(Readout);

/// One line of the log.
#[derive(Component)]
struct LogLine(usize);

#[derive(Component)]
struct LogMark(usize);

#[derive(Component)]
struct LogText(usize);

#[derive(Component)]
struct HudRoot;

/// Cross in the middle of the view.
#[derive(Component)]
struct Reticle;

/// What the flight computer says, under the ship.
#[derive(Component)]
struct Bay;

/// The list of keys, or the way to it.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum HelpPanel {
    Every,
    Hint,
}

struct Note {
    glyph: Glyph,
    text: String,
    color: Color,
    age: f32,
    /// How many times it happened in a row.
    times: u32,
    /// People this line counts, all of one trade.
    lost: Option<(Role, Toll)>,
}

#[derive(Resource, Default)]
struct Log(Vec<Note>);

impl Log {
    /// The same thing happening again renews its line instead of filling the screen.
    fn add(&mut self, glyph: Glyph, text: String, color: Color) {
        if let Some(at) = self.0.iter().position(|note| note.text == text) {
            let mut note = self.0.remove(at);
            note.age = 0.0;
            note.times += 1;
            self.0.push(note);
        } else {
            self.0.push(Note {
                glyph,
                text,
                color,
                age: 0.0,
                times: 1,
                lost: None,
            });
        }
        self.trim();
    }

    /// People lost one after the other add up on the line of their trade.
    fn count(&mut self, role: Role, toll: Toll) {
        let same = |note: &Note| note.lost.is_some_and(|(trade, _)| trade == role);
        let before = self.0.iter().position(same).map(|at| self.0.remove(at));
        let before = before.and_then(|note| note.lost);
        let toll = before.map_or(toll, |(_, before)| before.plus(toll));
        let (glyph, color) = if toll.dead > 0 {
            (Glyph::Skull, BAD)
        } else {
            (Glyph::Crew, WARN)
        };
        self.0.push(Note {
            glyph,
            text: format!("{}: {}", role.department(), toll_words(toll)),
            color,
            age: 0.0,
            times: 1,
            lost: Some((role, toll)),
        });
        self.trim();
    }

    fn trim(&mut self) {
        let excess = self.0.len().saturating_sub(LOG_LINES);
        self.0.drain(..excess);
    }
}

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Log>()
            .add_systems(OnEnter(Screen::Battle), spawn_hud)
            .add_systems(
                Update,
                (write_log, update_readouts, update_panels)
                    .after(step_battle)
                    .run_if(in_state(Screen::Battle)),
            )
            .add_systems(
                PostUpdate,
                place_markers
                    .after(TransformSystems::Propagate)
                    .run_if(in_state(Screen::Battle)),
            );
    }
}

/// Row across the whole screen that centres what it holds.
fn middle(node: Node) -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(8),
        ..node
    }
}

/// Reading on its own plate, hidden while empty.
fn framed(f: &Style, readout: Readout, size: f32, color: Color) -> impl Bundle + use<> {
    (
        Framed(readout),
        Node {
            padding: UiRect::axes(px(16), px(5)),
            display: Display::None,
            ..default()
        },
        BackgroundColor(PLATE),
        children![(f.bold("", size, color), readout)],
    )
}

fn spawn_markers(root: &mut ChildSpawnerCommands, f: &Style) {
    let mut marker = |kind: Marker, size: f32, border: f32, color: Color, radius: BorderRadius| {
        root.spawn((
            kind,
            Node {
                position_type: PositionType::Absolute,
                width: px(size),
                height: px(size),
                border: UiRect::all(px(border)),
                border_radius: radius,
                ..default()
            },
            BorderColor::all(color),
            ImageNode::new(f.glyph_image(Glyph::Bracket)).with_color(Color::NONE),
            Visibility::Hidden,
        ))
        .with_children(|parent| {
            parent.spawn((
                f.bold("", 18.0, color),
                shadow(),
                MarkerLabel,
                Node {
                    position_type: PositionType::Absolute,
                    ..default()
                },
            ));
        });
    };
    for slot in 0..SHIP_MARKERS {
        marker(Marker::Ship(slot), FRAME, 0.0, FOE, BorderRadius::ZERO);
    }
    for slot in 0..TORPEDO_MARKERS {
        marker(Marker::Torpedo(slot), 9.0, 2.0, WARN, BorderRadius::ZERO);
    }
    for slot in 0..PHANTOM_MARKERS {
        marker(Marker::Phantom(slot), FRAME, 0.0, FOE, BorderRadius::ZERO);
    }
    marker(Marker::Nose, 18.0, 1.5, TEXT, BorderRadius::MAX);
    marker(Marker::Lead, 26.0, 2.5, TEXT, BorderRadius::MAX);
    marker(Marker::PdcLead, 14.0, 2.0, WARN, BorderRadius::MAX);
    marker(Marker::SpecialLead, 26.0, 2.5, TEXT, BorderRadius::MAX);
    marker(Marker::Prograde, 12.0, 1.5, FRIEND, BorderRadius::MAX);
    marker(Marker::Own, 14.0, 2.0, FRIEND, BorderRadius::MAX);
    // Fixed reticle.
    for (w, h) in [(18.0, 1.5), (1.5, 18.0)] {
        root.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(50),
                top: percent(50),
                width: px(w),
                height: px(h),
                margin: UiRect {
                    left: px(-w / 2.0),
                    top: px(-h / 2.0),
                    ..default()
                },
                ..default()
            },
            Reticle,
            BackgroundColor(TEXT.with_alpha(0.85)),
        ));
    }
}

/// Words over the world, readable on a bright planet too.
fn shadow() -> TextShadow {
    TextShadow {
        offset: Vec2::splat(1.5),
        color: Color::BLACK.with_alpha(0.9),
    }
}

fn spawn_hud(
    mut commands: Commands,
    style: Res<Style>,
    game: Res<Game>,
    telescope: Res<TelescopeImage>,
    mut log: ResMut<Log>,
) {
    log.0.clear();
    let f = &*style;
    let me = game.me();
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
            HudRoot,
            Pickable::IGNORE,
            DespawnOnExit(Screen::Battle),
        ))
        .with_children(|root| {
            spawn_markers(root, f);
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: px(24),
                bottom: px(CONSOLE + 14.0),
                ..column(12.0)
            })
            .with_children(|side| {
                spawn_log(side, f);
            });
            console::spawn(root, f, &telescope, me);
            super::squad::spawn(root, f, me);
            super::flights::spawn_wheel(root, f);
            root.spawn(middle(Node {
                top: px(RIM),
                ..default()
            }))
            .with_children(|top| {
                top.spawn((f.bold("", 24.0, TEXT), shadow(), Readout::Objective));
                top.spawn((f.bold("", 20.0, WARN), shadow(), Readout::Rate));
                // Whatever else is open, this one stays on top.
                top.spawn((GlobalZIndex(7), Node::default()))
                    .with_child(framed(f, Readout::Alert, 26.0, INK));
            });
            root.spawn(middle(Node {
                top: percent(38),
                ..default()
            }))
            .with_child(framed(f, Readout::Paused, 28.0, TEXT));
            // In the bay of the console, under the ship.
            root.spawn((Bay, middle(Node::default()))).with_child((
                f.bold("", 20.0, TEXT),
                shadow(),
                Readout::Assist,
            ));
            spawn_key_hint(root, f);
            spawn_every_key(root, f);
            damage::spawn_board(root, f, me);
            spawn_notice(root, f);
        });
}

fn spawn_log(side: &mut ChildSpawnerCommands, f: &Style) {
    side.spawn(column(4.0)).with_children(|list| {
        for line in 0..LOG_LINES {
            list.spawn((
                LogLine(line),
                Node {
                    display: Display::None,
                    padding: UiRect::new(px(8), px(46), px(1), px(1)),
                    margin: UiRect::left(px(-8)),
                    ..row(9.0)
                },
                // Fades out, so it is a shade and not a box.
                BackgroundGradient::from(LinearGradient::to_right(vec![
                    ColorStop::new(Color::BLACK.with_alpha(0.62), percent(0)),
                    ColorStop::new(Color::BLACK.with_alpha(0.5), percent(70)),
                    ColorStop::new(Color::NONE, percent(100)),
                ])),
                children![
                    (f.glyph(Glyph::Fire, 19.0, TEXT), LogMark(line)),
                    (f.text("", 20.0, TEXT), shadow(), LogText(line))
                ],
            ));
        }
    });
}

const EVERY_KEY: [(&str, &[(&str, &str)]); 4] = [
    (
        "Pilotar",
        &[
            ("W", "virar para onde você olha e acelerar"),
            ("W W", "manter o motor ligado nesse rumo"),
            ("S", "acelerar para trás"),
            ("X", "parar"),
            ("Shift Z", "mais ou menos potência"),
            ("A D Espaço Ctrl", "propulsores laterais"),
            ("C", "olhar sem mudar o rumo; sem nave, câmera livre"),
            ("E", "ir até o que está na mira"),
            ("Y", "igualar velocidade com o alvo"),
            ("J", "recuar da batalha"),
        ],
    ),
    (
        "Atirar",
        &[
            ("1 2 3", "railgun, canhões, mísseis"),
            ("4", "arma especial da nave"),
            ("1 1", "trocar a munição; 3 3 troca o míssil"),
            ("Clique", "atirar"),
            ("G", "lançar mísseis direto"),
            ("8", "voo do míssil: direto, leque ou silencioso"),
            ("F", "manter o nariz na solução de tiro"),
            ("H", "sistema do alvo a atingir"),
            ("R", "modo dos canhões automáticos"),
            ("V", "soltar iscas"),
            ("T", "alvo na mira; de novo, o próximo"),
            ("Botão direito", "mira telescópica"),
        ],
    ),
    (
        "Cuidar da nave",
        &[
            ("N", "avarias: o que consertar primeiro"),
            ("L", "radiadores"),
            ("K", "ar da cabine"),
            ("B", "ejetar o reator em falha"),
            ("I", "energia: igual, motor, armas ou defesa"),
            ("7", "segure para usar a baia de serviço"),
        ],
    ),
    (
        "Comandar",
        &[
            ("Alt", "segure para ver o nome de tudo na tela"),
            ("Tab", "segure para ver o placar"),
            ("M", "mapa"),
            ("F5 a F8", "ordens à esquadra"),
            ("F2 F3", "formação e distância da esquadra"),
            ("F4", "ordem para todas ou para uma nave"),
            ("5", "caças: tocar troca quem ouve, segurar dá ordens"),
            ("6", "um caça de cada vez"),
            ("Clique", "com 5 ou 6: atacar ou proteger quem está na mira"),
            ("U", "recolher a esquadrilha ou o caça"),
            ("O", "ver a batalha pelo caça"),
            ("Q", "pausa tática"),
            (", e .", "velocidade do tempo"),
            ("P", "piloto automático"),
            ("Esc", "fechar o que está aberto, ou menu"),
        ],
    ),
];

fn spawn_key_lines(
    column: &mut ChildSpawnerCommands,
    f: &Style,
    keys: &[(&str, &str)],
    width: f32,
) {
    for (key, action) in keys {
        column.spawn(row(12.0)).with_children(|line| {
            line.spawn(Node {
                width: px(width),
                justify_content: JustifyContent::FlexEnd,
                ..default()
            })
            .with_child(f.key(key));
            line.spawn(f.text(action, 18.0, TEXT));
        });
    }
}

/// The two keys that explain the others, for as long as it takes to read them.
fn spawn_key_hint(root: &mut ChildSpawnerCommands, f: &Style) {
    root.spawn((
        HelpPanel::Hint,
        Node {
            position_type: PositionType::Absolute,
            left: px(24),
            top: px(RIM),
            ..row(8.0)
        },
    ))
    .with_children(|line| {
        for (key, words) in [("Alt", "nomes"), ("F1", "teclas")] {
            line.spawn(f.key(key));
            line.spawn((f.text(words, 18.0, TEXT), shadow()));
        }
    });
}

fn spawn_every_key(root: &mut ChildSpawnerCommands, f: &Style) {
    root.spawn((
        HelpPanel::Every,
        Visibility::Hidden,
        GlobalZIndex(5),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            top: px(92),
            justify_content: JustifyContent::Center,
            ..default()
        },
    ))
    .with_children(|center| {
        center
            .spawn((
                Node {
                    padding: UiRect::all(px(34)),
                    column_gap: px(44),
                    ..default()
                },
                f.plate(),
            ))
            .with_children(|board| {
                for half in EVERY_KEY.chunks(2) {
                    board.spawn(column(8.0)).with_children(|column| {
                        for (title, keys) in half {
                            column.spawn((
                                Node {
                                    margin: UiRect::top(px(10)),
                                    ..default()
                                },
                                children![f.bold(title, 24.0, TEXT)],
                            ));
                            spawn_key_lines(column, f, keys, 124.0);
                        }
                    });
                }
            });
    });
}

fn spawn_notice(root: &mut ChildSpawnerCommands, f: &Style) {
    root.spawn(Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        top: percent(24),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(8),
        ..default()
    })
    .with_children(|column| {
        column.spawn((f.bold("", 84.0, TEXT), Readout::Verdict));
    });
}

/// Module name with its state, in agreement: "Ponte destruída", "Sensores críticos".
pub fn describe_module(kind: ModuleKind, state: ModuleState) -> String {
    let stem = match state {
        ModuleState::Working => "operante",
        ModuleState::Damaged => agree(kind, "danificado"),
        ModuleState::Critical => agree(kind, "crítico"),
        ModuleState::Destroyed => agree(kind, "destruído"),
    };
    let plural = if kind.is_plural() { "s" } else { "" };
    format!("{} {stem}{plural}", kind.name())
}

fn agree(kind: ModuleKind, masculine: &'static str) -> &'static str {
    if !kind.is_feminine() {
        return masculine;
    }
    match masculine {
        "danificado" => "danificada",
        "crítico" => "crítica",
        "destruído" => "destruída",
        other => other,
    }
}

fn write_log(
    time: Res<Time>,
    game: Res<Game>,
    style: Res<Style>,
    mut log: ResMut<Log>,
    mut lines: Query<(&LogLine, &mut Node)>,
    mut marks: Query<(&LogMark, &mut ImageNode)>,
    mut texts: Query<(&LogText, &mut Text, &mut TextColor)>,
) {
    /// Seconds a line stays, the last of them fading.
    const STAY: f32 = 12.0;
    for event in &game.events {
        let subject = game.subject();
        let mine = concerns(Some(subject.id), subject.pos, event);
        if !mine && is_noise(&game, event) {
            continue;
        }
        if let Event::CrewHurt { ship, squad, toll } = event
            && mine
        {
            log.count(game.battle.ship(*ship).crew[*squad].role, *toll);
        }
        if let Some((text, color)) = describe(&game, event, mine) {
            log.add(mark(&game, event), text, color);
        }
    }
    for note in &mut log.0 {
        note.age += time.delta_secs();
    }
    log.0.retain(|note| note.age < STAY);
    let fade = |note: &Note| (STAY - note.age).clamp(0.0, 1.0);
    for (line, mut node) in &mut lines {
        let display = if log.0.get(line.0).is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    for (line, mut image) in &mut marks {
        if let Some(note) = log.0.get(line.0) {
            let (glyph, color) = (
                style.glyph_image(note.glyph),
                note.color.with_alpha(fade(note)),
            );
            if image.image != glyph || image.color != color {
                (image.image, image.color) = (glyph, color);
            }
        }
    }
    for (line, mut text, mut color) in &mut texts {
        if let Some(note) = log.0.get(line.0) {
            let content = if note.times > 1 {
                format!("{} ×{}", note.text, note.times)
            } else {
                note.text.clone()
            };
            set_text(&mut text, content);
            color.set_if_neq(TextColor(note.color.with_alpha(fade(note))));
        }
    }
}

/// Pictogram of an event on the log.
fn mark(game: &Game, event: &Event) -> Glyph {
    match event {
        Event::ModuleDamaged { ship, module, .. } | Event::ModuleRepaired { ship, module, .. } => {
            of_module(game.battle.ship(*ship).spec.modules[*module].kind)
        }
        Event::OfficerHurt { health, .. } if *health == Health::Dead => Glyph::Skull,
        Event::CrewHurt { .. } | Event::OfficerHurt { .. } | Event::HelmRelieved { .. } => {
            Glyph::Crew
        }
        Event::CoreBreaching { .. } | Event::CoreEjected { .. } => Glyph::Reactor,
        Event::TorpedoLaunched { .. } | Event::TorpedoKilled { .. } => Glyph::Missiles,
        Event::Collision { .. } | Event::RockHit { .. } => Glyph::Rock,
        Event::Defeated { .. } | Event::ShipDestroyed { .. } => Glyph::Skull,
        Event::Reinforcements { .. } => Glyph::Follow,
        Event::Wave { .. } => Glyph::Survival,
        Event::DecoyDropped { .. } | Event::InterceptorLaunched { .. } => Glyph::Decoy,
        Event::RailFired { .. } => Glyph::Railgun,
        Event::SpecialFired { .. } => Glyph::Special,
        Event::CraftLaunched { .. } | Event::CraftLanded { .. } => Glyph::Craft,
        Event::FireStarted { .. }
        | Event::Detonation { .. }
        | Event::Lance { .. }
        | Event::Impact { .. } => Glyph::Fire,
    }
}

/// Damage to ships nobody is looking at would drown everything else.
fn is_noise(game: &Game, event: &Event) -> bool {
    match event {
        Event::ModuleDamaged { ship, state, .. } => {
            game.target != Some(*ship) || *state != ModuleState::Destroyed
        }
        _ => false,
    }
}

/// Large message in the middle of the screen.
fn notice(game: &Game) -> &'static str {
    let me = game.me();
    if game.replay {
        return "";
    }
    game.verdict.map_or("", |verdict| match verdict {
        _ if game.mode == Mode::Survival => "Fim da linha",
        Verdict::Won(team) if team == me.team => "Vitória",
        Verdict::Won(_) => "Derrota",
        Verdict::Draw | Verdict::Ongoing => "Ninguém restou",
    })
}

/// Current goal and how it stands, in one line.
fn objective(battle: &Battle, me: &Ship) -> String {
    let left = |until: f64| {
        let seconds = (until - battle.time).max(0.0).ceil() as u32;
        format!("{}:{:02}", seconds / 60, seconds % 60)
    };
    match &battle.objective {
        Objective::Annihilate => {
            let foes = battle
                .ships
                .iter()
                .filter(|ship| ship.is_foe_of(me.team) && ship.holds_field())
                .count();
            match foes {
                0 => String::new(),
                1 => "1 nave inimiga".into(),
                _ => format!("{foes} naves inimigas"),
            }
        }
        Objective::Destroy(target) => {
            let prey = battle.ship(*target);
            if prey.spec.is_civilian() {
                let gap = battle.pursuit(*target);
                format!(
                    "{} foge: {} de {}",
                    prey.name,
                    kilometres(gap),
                    distance(ESCAPE_RANGE)
                )
            } else {
                format!("Tire {} de ação", prey.name)
            }
        }
        Objective::Protect { wards, until } => {
            let safe = wards
                .iter()
                .filter(|ward| battle.ship(**ward).is_effective() || battle.ship(**ward).withdrawn)
                .count();
            format!(
                "Proteja o comboio por {}: {safe} de {} cargueiros",
                left(*until),
                wards.len()
            )
        }
        Objective::Practice => String::new(),
        Objective::Spare(bystander) => format!(
            "Não acerte {}, a nave de passageiros",
            battle.ship(*bystander).name
        ),
        Objective::Escape => format!(
            "Fuja: {} de {}",
            kilometres(battle.pursuit(me.id).min(ESCAPE_RANGE)),
            distance(ESCAPE_RANGE)
        ),
        Objective::Survive { until } => format!("Resista por {}", left(*until)),
        Objective::Endless => match battle.director.wave {
            0 => "A primeira onda está chegando".into(),
            wave => format!("Onda {wave}"),
        },
    }
}

/// The first of two distances side by side, whose unit comes with the second.
fn kilometres(metres: f64) -> String {
    format!("{:.1}", metres / 1000.0).replace('.', ",")
}

fn describe(game: &Game, event: &Event, mine: bool) -> Option<(String, Color)> {
    let who = |ship: &ShipId| {
        let ship = game.battle.ship(*ship);
        if mine {
            String::new()
        } else {
            format!("{}: ", game.call(ship.id))
        }
    };
    let part = |ship: &ShipId, module: usize| game.battle.ship(*ship).spec.modules[module].kind;
    let tone = |bad: Color| if mine { bad } else { DIM };
    let entry = match event {
        Event::ModuleDamaged {
            ship,
            module,
            state,
        } => (
            format!(
                "{}{}",
                who(ship),
                describe_module(part(ship, *module), *state)
            ),
            tone(state_color(*state).mix(&TEXT, 0.25)),
        ),
        Event::ModuleRepaired {
            ship,
            module,
            state,
        } if mine => (
            format!(
                "Reparo: {}",
                describe_module(part(ship, *module), *state).to_lowercase()
            ),
            GOOD,
        ),
        Event::OfficerHurt {
            ship,
            officer,
            health,
        } if mine => {
            let officer = &game.battle.ship(*ship).officers[*officer];
            let who = format!("{} ({})", officer.name, officer.post.name());
            if *health == Health::Dead {
                (format!("Perdemos {who}"), BAD)
            } else {
                (format!("{who} com ferimentos"), WARN)
            }
        }
        Event::HelmRelieved { .. } if mine => ("Outra equipe assumiu o leme".into(), WARN),
        Event::FireStarted { ship, module } if mine => {
            (format!("Fogo: {}", part(ship, *module).name()), BAD)
        }
        Event::CoreBreaching { ship } => (
            format!("{}contenção do reator falhando", who(ship)),
            tone(BAD),
        ),
        Event::CoreEjected { ship } => (format!("{}reator desligado", who(ship)), tone(WARN)),
        Event::ShipDestroyed { ship, cause } => {
            let name = game.call(*ship);
            let reason = match cause {
                Loss::Magazine => "paiol detonou",
                Loss::Reactor => "reator explodiu",
                Loss::Collision => "colisão",
                Loss::Cargo => "carga explodiu",
            };
            (format!("{name} destruída: {reason}"), TEXT)
        }
        Event::TorpedoLaunched { ship, target } => {
            if *target == game.player {
                let shooter = game.call(*ship);
                (format!("{shooter} lançou míssil contra nós"), WARN)
            } else {
                return None;
            }
        }
        Event::Collision { speed, .. } if mine => (format!("Colisão a {speed:.0} m/s"), BAD),
        Event::Defeated { ship, fate, .. } => {
            let name = game.call(*ship);
            let text = match fate {
                Fate::CrewLost => format!("{name}: sem gente para operar"),
                Fate::Disabled => format!("{name} à deriva"),
                Fate::Withdrew => format!("{name} escapou"),
                // The explosion already has its own line.
                Fate::ReactorExploded
                | Fate::MagazineExploded
                | Fate::CargoExploded
                | Fate::Collision => return None,
            };
            (text, TEXT)
        }
        Event::Reinforcements { team } => {
            let ours = *team == game.me().team;
            let text = if ours {
                "Reforços chegando para nós"
            } else {
                "Reforços inimigos na área"
            };
            (text.into(), if ours { GOOD } else { WARN })
        }
        Event::Wave { number } => (format!("Onda {number}"), WARN),
        Event::Lance { .. } => ("Ogiva dirigida detonada".into(), WARN),
        Event::ModuleRepaired { .. }
        | Event::CrewHurt { .. }
        | Event::OfficerHurt { .. }
        | Event::HelmRelieved { .. }
        | Event::FireStarted { .. }
        | Event::RailFired { .. }
        | Event::SpecialFired { .. }
        | Event::CraftLaunched { .. }
        | Event::CraftLanded { .. }
        | Event::TorpedoKilled { .. }
        | Event::Detonation { .. }
        | Event::DecoyDropped { .. }
        | Event::InterceptorLaunched { .. }
        | Event::RockHit { .. }
        | Event::Collision { .. }
        | Event::Impact { .. } => return None,
    };
    Some(entry)
}

fn read(
    readout: Readout,
    game: &Game,
    helm: &Helm,
    chart: &Chart,
    online: &Online,
    warning: &str,
) -> String {
    match readout {
        Readout::Alert => warning.to_string(),
        Readout::Assist => assistance(game, helm),
        Readout::Paused if game.hold.others => online.waiting().into(),
        Readout::Paused if game.hold.away && !game.online => {
            "Pausado: clique na janela para voltar".into()
        }
        Readout::Paused if game.hold.loading => "Preparando as naves".into(),
        Readout::Paused if game.hold.tactical && !chart.open && !game.online => {
            say("Pausa tática. {Q} continua")
        }
        Readout::Verdict => notice(game).into(),
        Readout::Objective if game.is_out() && !game.replay => last_words(game),
        Readout::Objective => objective(&game.battle, game.me()),
        // Online, the rate only keeps both computers in step.
        Readout::Rate if !game.online && (game.rate - 1.0).abs() > 0.01 => {
            format!("Tempo {}×", game.rate).replace('.', ",")
        }
        Readout::Paused | Readout::Rate => String::new(),
    }
}

/// Why we have no ship to command any more.
fn last_words(game: &Game) -> String {
    let me = game.me();
    let cause = match game.battle.tallies[me.id.0].fate {
        Some((Fate::ReactorExploded, _)) => "Nave perdida: o reator explodiu",
        Some((Fate::MagazineExploded, _)) => "Nave perdida: o paiol explodiu",
        Some((Fate::CargoExploded, _)) => "Nave perdida: a carga explodiu",
        Some((Fate::Collision, _)) => "Nave perdida em uma colisão",
        Some((Fate::CrewLost, _)) => "Nave perdida: sem gente para operar",
        Some((Fate::Disabled, _)) => "Nave à deriva",
        Some((Fate::Withdrew, _)) => "Você deixou a batalha",
        None => "",
    };
    cause.into()
}

/// What the flight computer is doing on its own.
fn assistance(game: &Game, helm: &Helm) -> String {
    let me = game.me();
    if game.is_out() {
        return String::new();
    }
    if game.demo {
        return "Piloto automático".into();
    }
    if me.controls.retreat {
        let gap = game.battle.pursuit(me.id).min(ESCAPE_RANGE);
        return say(&format!(
            "Recuando: {} de {}. {{J}} cancela",
            kilometres(gap),
            distance(ESCAPE_RANGE)
        ));
    }
    match helm.assist {
        _ if game.is_aside() => say(&format!(
            "Câmera em {}. {{O}} volta para a nave",
            game.watched().name
        )),
        _ if helm.is_free() => say("Câmera solta. Solte {C} para voltar"),
        _ if helm.cruise => say("Motor ligado neste rumo. {X} freia"),
        Assist::None => String::new(),
        Assist::Track => "Nariz na solução de tiro".into(),
        Assist::Match => "Igualando a velocidade do alvo".into(),
        Assist::Stop if me.vel.length() < AT_REST * 2.0 => "Parada".into(),
        Assist::Stop => format!("Freando: para em {}", distance(stopping_distance(me))),
        Assist::Travel(goal) => {
            let (left, time) = trip(me.pos, me.vel, goal);
            let time = time.map_or(String::new(), |t| format!(", {t:.0} s"));
            format!("Indo ao ponto marcado: {}{time}", distance(left))
        }
    }
}

/// The worst thing going on, with the key that deals with it.
fn alert(me: &Ship, threats: &[(usize, f64)], clarity: f64) -> (String, Color) {
    if me.destroyed {
        return (String::new(), BAD);
    }
    match me.core {
        Core::Breaching(left) => {
            let words = format!("Reator em falha: {left:.0} s. Segure {{B}} para ejetar");
            return (say(&words), BAD);
        }
        Core::Offline => {
            return (format!("Sem reator. Bateria: {:.0} s", me.battery), WARN);
        }
        Core::Online => {}
    }
    if me.safety > 0.0 {
        return (format!("Armas livres em {:.0} s", me.safety.ceil()), TEXT);
    }
    if let Some((_, time)) = threats.first() {
        let count = threats.len();
        let plural = if count > 1 { "mísseis" } else { "míssil" };
        let tint = if *time < 6.0 { BAD } else { WARN };
        return (format!("{count} {plural}, {time:.0} s"), tint);
    }
    match me.fuel() {
        Fuel::Dry(None) => {
            return (say("Sem propelente: conserte um tanque {N}"), BAD);
        }
        Fuel::Dry(Some(wait)) => {
            let words = format!("Sem propelente: o motor volta em {}", clock(wait));
            return (words, WARN);
        }
        Fuel::Leaking(left) => {
            return (format!("Tanque vazando: seca em {}", clock(left)), BAD);
        }
        Fuel::Fine => {}
    }
    if clarity < 0.6 {
        return ("Sensores sob interferência".into(), WARN);
    }
    if me.strain > 0.8 {
        let words = "Tripulação no limite: reduza a potência {Z}";
        return (say(words), WARN);
    }
    if me.heat > HOT {
        let closed = !me.controls.radiators_out && me.output(ModuleKind::Radiator) > 0.0;
        let words = if closed {
            "Calor no limite: abra os radiadores {L}"
        } else {
            "Calor no limite: poupe o motor e as armas"
        };
        return (say(words), WARN);
    }
    (String::new(), TEXT)
}

fn update_panels(
    game: Res<Game>,
    helm: Res<Helm>,
    chart: Res<Chart>,
    board: Res<damage::Board>,
    mut help: Query<(&HelpPanel, &mut Visibility), Without<HudRoot>>,
    names: Res<Names>,
    mut root: Single<&mut Visibility, (With<HudRoot>, Without<HelpPanel>)>,
    mut bay: Single<&mut Node, With<Bay>>,
    mut reticle: Query<&mut Visibility, (With<Reticle>, Without<HelpPanel>, Without<HudRoot>)>,
) {
    /// Seconds of battle the hint about the keys stays.
    const HINT: f64 = 25.0;
    let show = |on: bool| {
        if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    // The names of the weapons take the lowest line of the bay.
    let bottom = px(CONSOLE - if names.0 { 98.0 } else { 130.0 });
    if bay.bottom != bottom {
        bay.bottom = bottom;
    }
    // A lesson ends with the panel of the coach on screen, not with a report.
    let covered = game.reported && !matches!(game.mode, Mode::Lesson(_));
    root.set_if_neq(show(!covered));
    for mut line in &mut reticle {
        line.set_if_neq(show(!chart.open));
    }
    let helped = helm.help && !game.is_out() && !chart.open && !board.open;
    for (panel, mut visibility) in &mut help {
        let wanted = match panel {
            HelpPanel::Every => helped,
            HelpPanel::Hint => !helped && !game.replay && (chart.open || game.battle.time < HINT),
        };
        visibility.set_if_neq(show(wanted));
    }
}

fn update_readouts(
    game: Res<Game>,
    helm: Res<Helm>,
    chart: Res<Chart>,
    online: Res<Online>,
    time: Res<Time>,
    mut lost_for: Local<f32>,
    mut texts: Query<(&Readout, &mut Text)>,
    mut frames: Query<(&Framed, &mut Node, &mut BackgroundColor)>,
) {
    let me = game.me();
    let (warning, urgency) = if game.is_out() {
        (String::new(), WARN)
    } else {
        alert(
            me,
            &game.battle.inbound(game.player),
            game.battle.clarity(me),
        )
    };
    // The news of the loss makes room for the battle that goes on.
    *lost_for = if game.is_out() && game.verdict.is_none() {
        *lost_for + time.delta_secs()
    } else {
        0.0
    };
    let mut empty: Vec<Readout> = Vec::new();
    for (readout, mut text) in &mut texts {
        let content = if *readout == Readout::Verdict && *lost_for > 4.0 {
            String::new()
        } else {
            read(*readout, &game, &helm, &chart, &online, &warning)
        };
        if content.is_empty() {
            empty.push(*readout);
        }
        set_text(&mut text, content);
    }
    for (frame, mut node, mut fill) in &mut frames {
        let display = if empty.contains(&frame.0) {
            Display::None
        } else {
            Display::Flex
        };
        if node.display != display {
            node.display = display;
        }
        if frame.0 == Readout::Alert {
            fill.set_if_neq(BackgroundColor(urgency));
        }
    }
}

/// Point near the edge of the screen in the direction of something out of view.
fn rim(view: &GlobalTransform, at: Vec3, size: Vec2) -> Vec2 {
    let local = view.affine().inverse().transform_point3(at);
    let way = Vec2::new(local.x, -local.y).normalize_or(Vec2::Y);
    let room = size * Vec2::new(0.36, 0.30);
    size / 2.0 + way * room
}

fn place_markers(
    game: Res<Game>,
    helm: Res<Helm>,
    chart: Res<Chart>,
    names: Res<Names>,
    style: Res<Style>,
    scale: Res<UiScale>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    mut markers: Query<
        (
            &Marker,
            &mut Node,
            &mut Visibility,
            &mut BorderColor,
            &mut ImageNode,
            &Children,
        ),
        Without<MarkerLabel>,
    >,
    mut labels: Query<(&mut Text, &mut TextColor, &mut Node, &mut Visibility), With<MarkerLabel>>,
    mut corners: Local<HashMap<Entity, usize>>,
) {
    let (camera, view) = *camera;
    let mut tags: Vec<(Entity, String, Tag)> = Vec::new();
    let mut boxes: Vec<Rect> = Vec::new();
    let me = game.me();
    // Without a ship of our own, distances are from whatever the camera is on.
    let drone = helm.drone.filter(|_| game.is_out());
    let eye = drone.map_or(game.subject().pos, |drone| drone.pos);
    let seat = drone.is_none().then(|| game.subject().id);
    let far = |dir: bevy::math::DVec3| Some(view.translation() + dir.as_vec3() * 5.0e4);
    let hostile: Vec<usize> = {
        let mut list: Vec<usize> = (0..game.battle.torpedoes.len())
            .filter(|&index| {
                let torpedo = &game.battle.torpedoes[index];
                torpedo.team != me.team && !torpedo.model.is_interceptor()
            })
            .collect();
        let range = |index: &usize| game.battle.torpedoes[*index].pos.distance_squared(eye);
        list.sort_by(|a, b| range(a).total_cmp(&range(b)));
        list
    };
    let target = game.target.map(|id| game.battle.ship(id));
    // Only a flight with somebody outside is really after anyone.
    let sorties = [0, 1].map(|flight| {
        let out = game.battle.muster(me.id, usize::from(flight)).out > 0;
        out.then(|| game.battle.errand(me.id, flight))
    });
    let drones = game.battle.decoys.iter();
    let phantoms: Vec<&Decoy> = drones.filter(|decoy| decoy.of.is_some()).collect();
    // Hulks stop mattering a while after they die.
    let others: Vec<&Ship> = game
        .battle
        .ships
        .iter()
        .filter(|ship| Some(ship.id) != seat && ship.is_present())
        .filter(|ship| ship.is_effective() || ship.pos.distance(eye) < 9000.0)
        .collect();
    let [whole, dashed] = [Glyph::Bracket, Glyph::Contact].map(|glyph| style.glyph_image(glyph));
    for (marker, mut node, mut visibility, mut border, mut frame, children) in &mut markers {
        let mut label = String::new();
        let mut tint = None;
        let mut quality = 1.0;
        let at = match *marker {
            Marker::Nose
            | Marker::Lead
            | Marker::PdcLead
            | Marker::SpecialLead
            | Marker::Prograde
            | Marker::Own
                if game.is_out() =>
            {
                None
            }
            Marker::Nose
            | Marker::Lead
            | Marker::PdcLead
            | Marker::SpecialLead
            | Marker::Prograde
                if chart.open =>
            {
                None
            }
            Marker::Ship(slot) => others.get(slot).map(|ship| {
                let range = ship.pos.distance(eye);
                quality = game.track(ship.id).quality;
                // Whoever listens to the next order stands out from the others.
                let base = if helm.wing.chosen.contains(&ship.id) {
                    TEXT
                } else {
                    side_color(ship, me.team)
                };
                let selected = game.target == Some(ship.id);
                // A swarm would bury the screen in names.
                let small = ship.berth.is_some();
                let looked = || {
                    let way = game.place(game.position(ship)) - view.translation();
                    view.forward().angle_between(way) < 0.07
                };
                if !small && (names.0 || looked() && !selected) {
                    label = format!("{}\n{}", game.call(ship.id), range_of(range, quality));
                } else if selected {
                    // Its name is on the console.
                    label = range_of(range, quality);
                }
                if me.spec.wing > 0 {
                    for (flight, name) in FLIGHTS.into_iter().enumerate() {
                        if sorties[flight] == Some(Sortie::Strike(ship.id)) {
                            label = format!("{label}  {name}");
                        }
                    }
                }
                let side = px(match (small, selected) {
                    (true, _) => CRAFT,
                    (false, true) => AIMED,
                    (false, false) => FRAME,
                });
                if node.width != side {
                    (node.width, node.height) = (side, side);
                }
                tint = Some(if !ship.is_effective() {
                    DIM.with_alpha(0.5)
                } else if selected || ship.team == me.team {
                    base
                } else {
                    base.with_alpha(0.75 * firmness(quality))
                });
                game.place(game.position(ship))
            }),
            Marker::Phantom(slot) => phantoms.get(slot).map(|drone| {
                let ours = drone.team == me.team;
                if !ours && let Some(ship) = drone.of {
                    // Nothing on the screen may give it away.
                    quality = game.track(ship).quality;
                    if names.0 {
                        let range = range_of(drone.pos.distance(eye), quality);
                        label = format!("{}\n{range}", game.call(ship));
                    }
                }
                let base = if ours { FRIEND } else { FOE };
                tint = Some(base.with_alpha(0.75 * firmness(quality)));
                game.place(game.blend(drone.prev_pos, drone.pos))
            }),
            Marker::Torpedo(slot) => hostile.get(slot).map(|&index| {
                let torpedo = &game.battle.torpedoes[index];
                if slot == 0 {
                    label = distance(torpedo.pos.distance(eye));
                }
                game.place(game.blend(torpedo.prev_pos, torpedo.pos))
            }),
            Marker::Nose => far(me.forward()),
            // A special weapon in hand has a mark of its own.
            Marker::Lead if helm.trigger == Trigger::Special => None,
            Marker::Lead => target.and_then(|target| {
                let mount = me.spec.railguns.first()?;
                let (dir, flight) = rail_solution(
                    me,
                    me.to_world(mount.position),
                    target,
                    me.controls.aim_part,
                )?;
                let bears = me.rail_bears(dir);
                label = if bears {
                    format!("{flight:.1} s").replace('.', ",")
                } else {
                    "sem ângulo".into()
                };
                if names.0 && bears {
                    label = format!("Mire aqui\n{label}");
                }
                tint = Some(if bears { TEXT } else { DIM });
                far(dir)
            }),
            Marker::SpecialLead => game
                .battle
                .special_solution(me.id)
                .filter(|_| helm.trigger == Trigger::Special)
                .and_then(|firing| {
                    let (words, ink) = if !firing.within {
                        (format!("longe: alcança {}", distance(firing.reach)), WARN)
                    } else if !firing.bears {
                        ("sem ângulo".into(), DIM)
                    } else if firing.flight > 0.0 {
                        (format!("{:.1} s", firing.flight).replace('.', ","), TEXT)
                    } else {
                        (String::new(), TEXT)
                    };
                    label = words;
                    tint = Some(ink);
                    far(firing.dir)
                }),
            Marker::PdcLead => {
                let threat = hostile.first().map(|&index| {
                    let torpedo = &game.battle.torpedoes[index];
                    (torpedo.pos, torpedo.vel, torpedo.acc)
                });
                let object = threat.or(target.map(|ship| (ship.pos, ship.vel, ship.acc)));
                object
                    .filter(|_| helm.trigger == Trigger::Pdc)
                    .and_then(|(pos, vel, acc)| {
                        lead_direction(
                            pos - me.pos,
                            vel - me.vel,
                            acc,
                            me.spec.arms.cannon.spec().speed,
                        )
                    })
                    .filter(|(_, flight)| *flight < 2.8)
                    .and_then(|(dir, _)| far(dir))
            }
            Marker::Prograde => me
                .vel
                .try_normalize()
                .filter(|_| me.vel.length() > 8.0)
                .and_then(|way| {
                    if names.0 {
                        label = "Rumo".into();
                    }
                    far(way)
                }),
            Marker::Own => chart.open.then(|| {
                if names.0 {
                    label.clone_from(&me.name);
                }
                game.place(game.position(me))
            }),
        };
        let vital = match *marker {
            Marker::Ship(slot) => others
                .get(slot)
                .is_some_and(|ship| game.target == Some(ship.id)),
            Marker::Torpedo(slot) => slot < 5,
            Marker::Phantom(_)
            | Marker::Nose
            | Marker::Lead
            | Marker::PdcLead
            | Marker::SpecialLead
            | Marker::Prograde
            | Marker::Own => false,
        };
        let spot = at.and_then(|at| {
            // The world is measured in pixels of the window, and the interface in its own.
            let seen = camera.world_to_viewport(view, at).ok();
            let seen = seen.map(|seen| seen / scale.0);
            let size = camera.logical_viewport_size()? / scale.0;
            let inside =
                seen.filter(|s| s.cmpge(Vec2::splat(12.0)).all() && s.cmple(size - 12.0).all());
            // What matters is pinned to the rim when it is out of sight.
            inside.or_else(|| vital.then(|| rim(view, at, size)))
        });
        let Some(spot) = spot else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        if let Some(tint) = tint {
            if matches!(marker, Marker::Ship(_) | Marker::Phantom(_)) {
                let picture = if quality < VAGUE { &dashed } else { &whole };
                if frame.color != tint || frame.image != *picture {
                    (frame.color, frame.image) = (tint, picture.clone());
                }
            } else {
                border.set_if_neq(BorderColor::all(tint));
            }
        }
        let half = match node.width {
            Val::Px(width) => width / 2.0,
            _ => 0.0,
        };
        node.left = px(spot.x - half);
        node.top = px(spot.y - half);
        if matches!(marker, Marker::Ship(_)) {
            boxes.push(Rect::from_center_half_size(spot, Vec2::splat(half)));
        }
        let Some(child) = children.first().copied() else {
            continue;
        };
        if let (Some(tint), Ok((_, mut color, ..))) = (tint, labels.get_mut(child)) {
            color.set_if_neq(TextColor(tint));
        }
        let leads = matches!(marker, Marker::Lead | Marker::SpecialLead);
        let rank = match *marker {
            Marker::Own => 0,
            Marker::Ship(_) if vital => 1,
            Marker::Lead | Marker::SpecialLead => 2,
            Marker::Torpedo(_) => 3,
            Marker::Ship(_) | Marker::Phantom(_) => 4,
            Marker::Nose | Marker::PdcLead | Marker::Prograde => 5,
        };
        let last = corners.get(&child).copied();
        let tag = Tag::new(&label, spot, half, rank, last.unwrap_or(usize::from(leads)));
        tags.push((child, label, tag));
    }
    let sizes: Vec<Tag> = tags.iter().map(|(.., tag)| *tag).collect();
    let spread = spread_out(&sizes, &boxes);
    for ((child, mut label, tag), place) in tags.into_iter().zip(spread) {
        let Ok((mut text, _, mut node, mut visibility)) = labels.get_mut(child) else {
            continue;
        };
        let Some(Spread { corner, others }) = place else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        corners.insert(child, corner);
        if others > 0 {
            // Neighbours without room for their own names are counted beside this one.
            let end = label.find('\n').unwrap_or(label.len());
            label.insert_str(end, &format!(" +{others}"));
        }
        set_text(&mut text, label);
        // Children are placed from the corner of the box they belong to.
        let at = tag.corner(corner) - tag.at + tag.half;
        let wanted = (px(at.x.round()), px(at.y.round()));
        if (node.left, node.top) != wanted {
            (node.left, node.top) = wanted;
        }
    }
}

/// What is written beside a marker, and the room it takes.
#[derive(Debug, Clone, Copy)]
struct Tag {
    /// Middle of the marker on screen, and half its width.
    at: Vec2,
    half: f32,
    size: Vec2,
    /// The lower ones choose their place first.
    rank: u8,
    /// Corner it was in, tried before the others so names do not jump around.
    liked: usize,
}

/// Where a tag went, and how many neighbours it speaks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Spread {
    corner: usize,
    others: usize,
}

impl Tag {
    const CORNERS: usize = 6;

    fn new(label: &str, at: Vec2, half: f32, rank: u8, liked: usize) -> Self {
        // Close enough for letters of one size.
        let longest = label.lines().map(|line| line.chars().count()).max();
        let size = Vec2::new(
            longest.unwrap_or(0) as f32 * 10.4,
            label.lines().count() as f32 * 23.0,
        );
        Self {
            at,
            half,
            size,
            rank,
            liked,
        }
    }

    /// Top left of the words in one of the places around the marker.
    fn corner(&self, corner: usize) -> Vec2 {
        let (gap, size) = (self.half + 5.0, self.size);
        self.at
            + match corner {
                0 => Vec2::new(gap, -size.y * 0.75),
                1 => Vec2::new(-gap - size.x, -size.y * 0.75),
                2 => Vec2::new(gap, 0.0),
                3 => Vec2::new(-gap - size.x, 0.0),
                4 => Vec2::new(-size.x / 2.0, -gap - size.y),
                _ => Vec2::new(-size.x / 2.0, gap),
            }
    }
}

/// Finds each tag a place where it covers neither another one nor a ship. The ones without
/// room are counted on the neighbour that was in the way.
fn spread_out(tags: &[Tag], boxes: &[Rect]) -> Vec<Option<Spread>> {
    let mut places: Vec<Option<Spread>> = vec![None; tags.len()];
    let mut taken: Vec<(Rect, usize)> = Vec::new();
    let mut order: Vec<usize> = (0..tags.len()).collect();
    order.sort_by_key(|&index| tags[index].rank);
    let clash = |a: &Rect, b: &Rect| !a.intersect(*b).is_empty();
    for index in order {
        let tag = &tags[index];
        if tag.size.x <= 0.0 {
            places[index] = Some(Spread {
                corner: tag.liked,
                others: 0,
            });
            continue;
        }
        let area = |corner: usize| {
            let from = tag.corner(corner);
            Rect::from_corners(from, from + tag.size)
        };
        let choices = std::iter::once(tag.liked).chain(0..Tag::CORNERS);
        let free = choices.clone().find(|&corner| {
            let area = area(corner);
            let own = |ship: &&Rect| ship.center().distance(tag.at) > 1.0;
            !taken.iter().any(|(other, _)| clash(&area, other))
                && !boxes.iter().filter(own).any(|ship| clash(&area, ship))
        });
        // Covering part of a ship is better than leaving the target without a name.
        let free = free.or_else(|| {
            (tag.rank < 4).then(|| {
                choices.clone().find(|&corner| {
                    let area = area(corner);
                    !taken.iter().any(|(other, _)| clash(&area, other))
                })
            })?
        });
        if let Some(corner) = free {
            taken.push((area(corner), index));
            places[index] = Some(Spread { corner, others: 0 });
        } else if tag.rank == 4 {
            let host = taken
                .iter()
                .filter(|(_, other)| matches!(tags[*other].rank, 1 | 4))
                .min_by(|a, b| {
                    let gap = |other: usize| tags[other].at.distance_squared(tag.at);
                    gap(a.1).total_cmp(&gap(b.1))
                });
            if let Some(host) = host.and_then(|(_, other)| places[*other].as_mut()) {
                host.others += 1;
            }
        }
    }
    places
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ship_barely_seen_is_drawn_as_a_guess() {
        assert_eq!(range_of(14_320.0, 0.2), "~14 km");
        assert_eq!(range_of(300.0, 0.0), "~1 km");
        assert_eq!(range_of(14_320.0, VAGUE), "14,3 km");
        assert!(firmness(0.0) < firmness(0.5) && firmness(0.5) < firmness(PLAIN));
        assert!((firmness(1.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn names_never_cover_each_other() {
        let spots = [
            (500.0, 300.0),
            (512.0, 306.0),
            (560.0, 296.0),
            (498.0, 330.0),
        ];
        let tags: Vec<Tag> = spots
            .iter()
            .map(|&(x, y)| Tag::new("NDV Supremacia\n7,1 km", Vec2::new(x, y), 15.0, 4, 0))
            .collect();
        let places = spread_out(&tags, &[]);
        let areas: Vec<Rect> = tags
            .iter()
            .zip(&places)
            .filter_map(|(tag, place)| {
                let from = tag.corner((*place)?.corner);
                Some(Rect::from_corners(from, from + tag.size))
            })
            .collect();
        for (index, one) in areas.iter().enumerate() {
            for other in &areas[index + 1..] {
                assert!(one.intersect(*other).is_empty(), "{one:?} and {other:?}");
            }
        }
        assert!(areas.len() >= 2);
    }

    #[test]
    fn whoever_has_no_room_is_counted_beside_a_neighbour() {
        // A dozen ships on the same spot: only so many names fit around it.
        let tag = Tag::new(
            "NDV Disciplina\n7,5 km",
            Vec2::new(500.0, 300.0),
            15.0,
            4,
            0,
        );
        let places = spread_out(&[tag; 12], &[]);
        let shown = places.iter().flatten().count();
        let counted: usize = places.iter().flatten().map(|place| place.others).sum();
        assert!((2..12).contains(&shown));
        assert_eq!(shown + counted, 12);
    }

    #[test]
    fn the_target_keeps_its_name_in_a_crowd() {
        let at = Vec2::new(500.0, 300.0);
        let mut tags = vec![Tag::new("NDV Mandato\n7,5 km", at, 15.0, 4, 0); 12];
        tags[11].rank = 1;
        let crowd = vec![Rect::from_center_half_size(at + 20.0, Vec2::splat(200.0)); 2];
        assert!(spread_out(&tags, &crowd)[11].is_some());
    }

    #[test]
    fn the_log_counts_what_repeats_instead_of_listing_it() {
        let mut log = Log::default();
        for _ in 0..3 {
            log.add(Glyph::Fire, "Sensores danificados".into(), WARN);
        }
        assert_eq!(log.0.len(), 1);
        assert_eq!(log.0[0].times, 3);
        for line in 0..9 {
            log.add(Glyph::Fire, format!("{line}"), WARN);
        }
        assert_eq!(log.0.len(), LOG_LINES);
        assert_eq!(log.0[LOG_LINES - 1].text, "8");
    }

    #[test]
    fn module_messages_agree_in_gender_and_number() {
        let say = |kind, state| describe_module(kind, state);
        assert_eq!(
            say(ModuleKind::Bridge, ModuleState::Damaged),
            "Ponte danificada"
        );
        assert_eq!(
            say(ModuleKind::Reactor, ModuleState::Critical),
            "Reator crítico"
        );
        assert_eq!(
            say(ModuleKind::Sensors, ModuleState::Destroyed),
            "Sensores destruídos"
        );
        assert_eq!(
            say(ModuleKind::Railgun, ModuleState::Working),
            "Railgun operante"
        );
    }
}
