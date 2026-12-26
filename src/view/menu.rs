//! Main menu: pick a side, a ship and an opponent, with the ship on display behind.

use super::camera::MainCamera;
use super::campaign::Journey;
use super::game::{MAX_SHIPS, Mode, Plan, Screen, Setup, launch};
use super::lessons::LESSONS;
use super::online::Online;
use super::records::Records;
use super::settings::spawn_form;
use super::ships::{Shipyard, spawn_display};
use super::textures::Planet;
use super::ui::{BAD, DIM, Fonts, GOOD, LINE, PANEL, TEXT, Tone, WARN, clickable, ink, set_text};
use super::world::{GlowMaterial, Palette, PlanetRoot, faction_index, spawn_planet};
use crate::campaign::{Phase, SECTORS};
use crate::sim::scenario::OPERATIONS;
use crate::sim::spec::{Faction, ShipClass, spec};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};

#[derive(Component)]
struct Display;

#[derive(Component, Clone, Copy, PartialEq)]
enum Choice {
    Player(ShipClass),
    /// Puts a faction on a side.
    Side(usize, u8),
    /// Changes how many ships of a class a faction brings.
    Count(usize, usize, i8),
    Skill(u8),
    Planet(Planet),
    Distance(u8),
    Preset(Preset),
    Rocks(u8),
    Operation(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Preset {
    Duel,
    Fleets,
    ThreeWay,
}

#[derive(Component)]
enum Caption {
    Description,
    Ship,
    Statistics,
    Count(usize, usize),
    Total,
}

const SKILLS: [(&str, f64); 3] = [("Recruta", 0.2), ("Regular", 0.5), ("Veterano", 0.9)];
const DISTANCES: [(&str, f64); 3] = [("Curta", 7_000.0), ("Média", 16_000.0), ("Longa", 28_000.0)];

const ROCKS: [(&str, usize); 3] = [("Nenhum", 0), ("Alguns", 14), ("Muitos", 34)];

/// Menu page on screen.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Home,
    Training,
    Campaign,
    /// With the operation being looked at.
    Operations(usize),
    Survival,
    Custom,
    Settings,
    /// Playing with other people.
    Online,
}

impl Page {
    pub fn numbered(number: usize) -> Self {
        match number {
            1 => Self::Training,
            2 => Self::Campaign,
            3 => Self::Operations(0),
            4 => Self::Survival,
            5 => Self::Custom,
            6 => Self::Settings,
            7 => Self::Online,
            _ => Self::Home,
        }
    }
}

#[derive(Component)]
struct MenuRoot;

/// Skips the menu, for `--demo` runs.
#[derive(Resource, Default)]
pub struct AutoStart(pub Option<Mode>);

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Setup>()
            .init_resource::<AutoStart>()
            .init_resource::<Page>()
            .add_systems(
                Update,
                (
                    show_page,
                    show_ship,
                    clear_stage,
                    show_planet,
                    paint_choices,
                    write_captions,
                    orbit,
                    start_keys,
                )
                    .run_if(in_state(Screen::Menu)),
            );
    }
}

fn is_chosen(setup: &Setup, choice: Choice) -> bool {
    let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
    match choice {
        Choice::Player(class) => setup.player == class,
        Choice::Side(faction, side) => setup.fleets[faction].side == side,
        Choice::Skill(level) => near(setup.skill, SKILLS[usize::from(level)].1),
        Choice::Planet(planet) => setup.planet == planet,
        Choice::Distance(step) => near(setup.distance, DISTANCES[usize::from(step)].1),
        Choice::Rocks(step) => setup.rocks == ROCKS[usize::from(step)].1,
        // Painted by the page itself, which knows what is selected.
        Choice::Operation(_) | Choice::Count(..) | Choice::Preset(_) => false,
    }
}

fn apply(setup: &mut Setup, choice: Choice) {
    match choice {
        Choice::Player(class) => setup.player = class,
        Choice::Side(faction, side) => setup.fleets[faction].side = side,
        Choice::Count(faction, class, change) => {
            if change < 0 || setup.total() < MAX_SHIPS {
                let count = &mut setup.fleets[faction].counts[class];
                *count = count.saturating_add_signed(change);
            }
        }
        Choice::Skill(level) => setup.skill = SKILLS[usize::from(level)].1,
        Choice::Planet(planet) => setup.planet = planet,
        Choice::Distance(step) => setup.distance = DISTANCES[usize::from(step)].1,
        Choice::Rocks(step) => setup.rocks = ROCKS[usize::from(step)].1,
        Choice::Operation(_) => {}
        Choice::Preset(Preset::Duel) => setup.apply_duel(),
        Choice::Preset(Preset::Fleets) => setup.apply_fleet_battle(),
        Choice::Preset(Preset::ThreeWay) => setup.apply_three_way(),
    }
}

fn option(choice: Choice, content: impl Bundle, node: Node) -> impl Bundle {
    (
        choice,
        Button,
        Hovered::default(),
        Node {
            border: UiRect::all(px(1)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..node
        },
        BorderColor::all(LINE),
        BackgroundColor(PANEL),
        children![content],
        observe(
            move |_: On<Activate>, mut setup: ResMut<Setup>, mut page: ResMut<Page>| {
                apply(&mut setup, choice);
                if let Choice::Operation(index) = choice {
                    *page = Page::Operations(index);
                }
            },
        ),
    )
}

fn pill() -> Node {
    Node {
        padding: UiRect::axes(px(11), px(6)),
        ..default()
    }
}

fn row(gap: f32) -> Node {
    Node {
        column_gap: px(gap),
        align_items: AlignItems::Center,
        ..default()
    }
}

fn group(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    title: &str,
    options: &[(&str, Choice)],
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            ..default()
        })
        .with_children(|column| {
            column.spawn(fonts.text(title, 13.0, DIM));
            column.spawn(row(6.0)).with_children(|line| {
                for (label, choice) in options {
                    line.spawn(option(*choice, fonts.text(label, 14.0, TEXT), pill()));
                }
            });
        });
}

fn flag(palette: &Palette, faction: Faction, width: f32) -> impl Bundle + use<> {
    (
        ImageNode::new(palette.flags[faction_index(faction)].clone()),
        Node {
            width: px(width),
            height: px(width / 1.5),
            ..default()
        },
    )
}

/// One line per faction with its classes: the player's own ship.
pub fn spawn_hangar(page: &mut ChildSpawnerCommands, f: &Fonts, palette: &Palette) {
    page.spawn(f.text("Sua nave", 13.0, DIM));
    for faction in Faction::ALL {
        page.spawn(row(6.0)).with_children(|line| {
            line.spawn(flag(palette, faction, 54.0));
            line.spawn((
                Node {
                    width: px(190),
                    padding: UiRect::left(px(6)),
                    ..default()
                },
                children![f.bold(faction.name(), 14.0, TEXT)],
            ));
            for class in ShipClass::of(faction) {
                let node = Node {
                    width: px(92),
                    padding: UiRect::vertical(px(8)),
                    ..default()
                };
                line.spawn(option(
                    Choice::Player(class),
                    f.text(spec(class).name, 14.0, TEXT),
                    node,
                ));
            }
        });
    }
}

/// Side and ship counts of every faction.
fn spawn_fleets(page: &mut ChildSpawnerCommands, f: &Fonts, palette: &Palette) {
    page.spawn(f.text(
        "Frotas: escolha o lado de cada nação e quantas naves ela traz, além da sua",
        13.0,
        DIM,
    ));
    for (index, faction) in Faction::ALL.into_iter().enumerate() {
        page.spawn(row(5.0)).with_children(|line| {
            line.spawn(flag(palette, faction, 40.0));
            line.spawn((
                Node {
                    padding: UiRect::left(px(6)),
                    ..default()
                },
                children![f.text("Lado", 13.0, DIM)],
            ));
            for side in 0..3u8 {
                let label = ["A", "B", "C"][usize::from(side)];
                let node = Node {
                    width: px(28),
                    height: px(28),
                    ..default()
                };
                line.spawn(option(
                    Choice::Side(index, side),
                    f.bold(label, 13.0, TEXT),
                    node,
                ));
            }
            for (slot, class) in ShipClass::of(faction).into_iter().enumerate() {
                line.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(2),
                    width: px(86),
                    ..default()
                })
                .with_children(|cell| {
                    cell.spawn(f.text(spec(class).name, 12.0, DIM));
                    cell.spawn(row(5.0)).with_children(|counter| {
                        let step = || Node {
                            width: px(24),
                            height: px(24),
                            ..default()
                        };
                        let less = Choice::Count(index, slot, -1);
                        let more = Choice::Count(index, slot, 1);
                        counter.spawn(option(less, f.bold("\u{2212}", 14.0, TEXT), step()));
                        counter.spawn((
                            Node {
                                width: px(18),
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            children![(f.bold("0", 15.0, TEXT), Caption::Count(index, slot))],
                        ));
                        counter.spawn(option(more, f.bold("+", 14.0, TEXT), step()));
                    });
                });
            }
        });
    }
}

fn spawn_home(page: &mut ChildSpawnerCommands, f: &Fonts, journey: &Journey, records: &Records) {
    page.spawn(f.bold("EXPANSION", 58.0, TEXT));
    page.spawn(f.text("Comando de naves de guerra em gravidade nenhuma", 16.0, DIM));
    let trained = records.lessons.len();
    let campaign = match &journey.0 {
        Some(campaign) if matches!(campaign.phase, Phase::Won | Phase::Lost) => {
            "A última viagem terminou".into()
        }
        Some(campaign) => format!("Continuar no setor {} de {SECTORS}", campaign.sector),
        None => "Leve uma esquadra ferida de volta para casa".into(),
    };
    let survival = match records.best_wave {
        0 => "Ondas sem fim entre as rochas".into(),
        wave => format!("Seu recorde é a onda {wave}"),
    };
    let entries: [(Page, &str, String); 7] = [
        (
            Page::Training,
            "Instrução",
            format!("{trained} de {} lições concluídas", LESSONS.len()),
        ),
        (Page::Campaign, "Campanha", campaign),
        (
            Page::Operations(0),
            "Operações",
            format!(
                "{} de {} vencidas",
                records.operations.len(),
                OPERATIONS.len()
            ),
        ),
        (Page::Survival, "Sobrevivência", survival),
        (
            Page::Custom,
            "Batalha personalizada",
            "Monte as frotas que quiser".into(),
        ),
        (
            Page::Online,
            "Jogar com amigos",
            "Até quatro pessoas na mesma batalha, pela internet".into(),
        ),
        (
            Page::Settings,
            "Configurações",
            "Som, imagem e controles".into(),
        ),
    ];
    for (index, (target, title, about)) in entries.into_iter().enumerate() {
        // Newcomers are pointed at the training first.
        let first = usize::from(trained > 0);
        let tone = if index == first {
            Tone::Primary
        } else {
            Tone::Plain
        };
        page.spawn((
            clickable(
                tone,
                Node {
                    width: px(430),
                    padding: UiRect::axes(px(20), px(11)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexStart,
                    row_gap: px(2),
                    ..default()
                },
            ),
            children![
                f.bold(title, 19.0, ink(tone)),
                f.text(
                    &about,
                    13.0,
                    if tone == Tone::Primary {
                        ink(tone)
                    } else {
                        DIM
                    }
                ),
            ],
            // `clickable` centres its content; this list reads better from the left.
            goto(target),
        ));
    }
    page.spawn((
        clickable(Tone::Danger, small(150.0)),
        children![f.bold("Sair", 15.0, ink(Tone::Danger))],
        observe(|_: On<Activate>, mut exit: MessageWriter<AppExit>| {
            exit.write(AppExit::Success);
        }),
    ));
    let version = crate::update::current_version();
    page.spawn(f.text(&format!("Versão {version}"), 12.0, DIM));
}

fn goto(target: Page) -> impl Bundle {
    observe(move |_: On<Activate>, mut page: ResMut<Page>| *page = target)
}

pub fn small(width: f32) -> Node {
    Node {
        width: px(width),
        height: px(40),
        ..default()
    }
}

/// Heading of every inner page, with the way back.
pub fn page_title(page: &mut ChildSpawnerCommands, f: &Fonts, title: &str) {
    page.spawn(row(18.0)).with_children(|line| {
        line.spawn((
            clickable(Tone::Plain, small(110.0)),
            children![f.bold("Voltar", 14.0, TEXT)],
            goto(Page::Home),
        ));
        line.spawn(f.bold(title, 34.0, TEXT));
    });
}

fn start_button(line: &mut ChildSpawnerCommands, f: &Fonts, label: &str, mode: Mode) {
    line.spawn((
        clickable(
            Tone::Primary,
            Node {
                padding: UiRect::axes(px(28), px(12)),
                ..default()
            },
        ),
        children![f.bold(label, 17.0, ink(Tone::Primary))],
        observe(
            move |_: On<Activate>,
                  commands: Commands,
                  setup: Res<Setup>,
                  next: ResMut<NextState<Screen>>| {
                if mode != Mode::Custom || setup.problem().is_none() {
                    launch(commands, &Plan::new(mode, &setup), false, next);
                }
            },
        ),
    ));
}

pub fn spawn_ship_notes(page: &mut ChildSpawnerCommands, f: &Fonts) {
    page.spawn((f.text("", 13.0, DIM), Caption::Description));
    page.spawn((f.bold("", 17.0, TEXT), Caption::Ship));
    page.spawn((f.text("", 13.0, TEXT), Caption::Statistics));
}

fn skill_group(line: &mut ChildSpawnerCommands, f: &Fonts) {
    let skills = [0u8, 1, 2].map(|i| (SKILLS[usize::from(i)].0, Choice::Skill(i)));
    group(line, f, "Tripulações inimigas", &skills);
}

fn place_group(line: &mut ChildSpawnerCommands, f: &Fonts) {
    group(
        line,
        f,
        "Local",
        &[
            ("Saturno", Choice::Planet(Planet::Saturn)),
            ("Vênus", Choice::Planet(Planet::Venus)),
            ("Lua", Choice::Planet(Planet::Moon)),
        ],
    );
}

fn spawn_operations(
    page: &mut ChildSpawnerCommands,
    f: &Fonts,
    palette: &Palette,
    records: &Records,
    chosen: usize,
) {
    page_title(page, f, "Operações");
    page.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(8),
        row_gap: px(8),
        width: px(860),
        ..default()
    })
    .with_children(|grid| {
        for (index, operation) in OPERATIONS.iter().enumerate() {
            let best = records.operations.get(operation.title);
            let note = best.map_or("Ainda não vencida".to_string(), |time| {
                format!("Vencida em {time:.0} s")
            });
            grid.spawn((option(
                Choice::Operation(index),
                (
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(3),
                        ..default()
                    },
                    children![
                        f.bold(operation.title, 15.0, TEXT),
                        f.text(&note, 12.0, if best.is_some() { GOOD } else { DIM }),
                    ],
                ),
                Node {
                    width: px(206),
                    padding: UiRect::vertical(px(10)),
                    ..default()
                },
            ),));
        }
    });
    page.spawn(f.paragraph(OPERATIONS[chosen].briefing, 16.0, TEXT));
    spawn_hangar(page, f, palette);
    spawn_ship_notes(page, f);
    page.spawn(row(30.0)).with_children(|line| {
        skill_group(line, f);
        place_group(line, f);
    });
    start_button(page, f, "Iniciar operação (Enter)", Mode::Operation(chosen));
}

fn spawn_survival(
    page: &mut ChildSpawnerCommands,
    f: &Fonts,
    palette: &Palette,
    records: &Records,
) {
    page_title(page, f, "Sobrevivência");
    page.spawn(f.text(
        "Uma nave, ondas cada vez maiores. Entre elas chega reabastecimento parcial, e o que quebrou continua quebrado.",
        16.0,
        TEXT,
    ));
    if records.best_wave > 0 {
        page.spawn(f.bold(&format!("Recorde: onda {}", records.best_wave), 16.0, WARN));
    }
    spawn_hangar(page, f, palette);
    spawn_ship_notes(page, f);
    page.spawn(row(30.0)).with_children(|line| {
        skill_group(line, f);
        place_group(line, f);
    });
    start_button(page, f, "Começar (Enter)", Mode::Survival);
}

fn spawn_training(page: &mut ChildSpawnerCommands, f: &Fonts, records: &Records) {
    page_title(page, f, "Instrução");
    page.spawn(f.text(
        "Lições curtas, na ordem que preferir. Cada passo espera você fazer.",
        16.0,
        TEXT,
    ));
    let fresh = (0..LESSONS.len()).find(|index| !records.lessons.contains(index));
    for (index, lesson) in LESSONS.iter().enumerate() {
        let done = records.lessons.contains(&index);
        let tone = if fresh == Some(index) {
            Tone::Primary
        } else {
            Tone::Plain
        };
        let title = format!(
            "{}. {}{}",
            index + 1,
            lesson.title,
            if done { " (concluída)" } else { "" }
        );
        page.spawn((
            clickable(
                tone,
                Node {
                    width: px(620),
                    padding: UiRect::axes(px(20), px(12)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(3),
                    ..default()
                },
            ),
            children![
                f.bold(&title, 17.0, ink(tone)),
                f.text(
                    lesson.about,
                    13.0,
                    if tone == Tone::Primary {
                        ink(tone)
                    } else {
                        DIM
                    }
                ),
            ],
            observe(
                move |_: On<Activate>,
                      commands: Commands,
                      setup: Res<Setup>,
                      next: ResMut<NextState<Screen>>| {
                    launch(
                        commands,
                        &Plan::new(Mode::Lesson(index), &setup),
                        false,
                        next,
                    );
                },
            ),
        ));
    }
}

fn spawn_settings(page: &mut ChildSpawnerCommands, f: &Fonts) {
    page_title(page, f, "Configurações");
    spawn_form(page, f);
}

/// Rebuilds the page whenever something about it changes.
fn show_page(
    mut commands: Commands,
    page: Res<Page>,
    f: Res<Fonts>,
    palette: Res<Palette>,
    journey: Res<Journey>,
    records: Res<Records>,
    online: Res<Online>,
    roots: Query<Entity, With<MenuRoot>>,
) {
    if !page.is_changed() && !roots.is_empty() {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    let f = &*f;
    commands
        .spawn((
            MenuRoot,
            DespawnOnExit(Screen::Menu),
            Pickable::IGNORE,
            Node {
                width: percent(100),
                height: percent(100),
                padding: UiRect::axes(px(52), px(30)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: px(10),
                ..default()
            },
        ))
        .with_children(|root| {
            super::online::spawn_banner(root, f);
            match *page {
                Page::Home => spawn_home(root, f, &journey, &records),
                Page::Training => spawn_training(root, f, &records),
                Page::Campaign => super::campaign::spawn_page(root, f, &journey),
                Page::Operations(chosen) => spawn_operations(root, f, &palette, &records, chosen),
                Page::Survival => spawn_survival(root, f, &palette, &records),
                Page::Custom => spawn_custom(root, f, &palette),
                Page::Settings => spawn_settings(root, f),
                Page::Online => super::online::spawn_page(root, f, &palette, &online),
            }
        });
}

fn spawn_custom(page: &mut ChildSpawnerCommands, f: &Fonts, palette: &Palette) {
    page_title(page, f, "Batalha personalizada");
    spawn_hangar(page, f, palette);
    spawn_ship_notes(page, f);
    group(
        page,
        f,
        "Batalha pronta",
        &[
            ("Duelo", Choice::Preset(Preset::Duel)),
            ("Esquadras", Choice::Preset(Preset::Fleets)),
            ("Três nações", Choice::Preset(Preset::ThreeWay)),
        ],
    );
    spawn_fleets(page, f, palette);
    page.spawn(row(26.0)).with_children(|line| {
        skill_group(line, f);
        let steps = [0u8, 1, 2].map(|i| (DISTANCES[usize::from(i)].0, Choice::Distance(i)));
        group(line, f, "Distância inicial", &steps);
        let rocks = [0u8, 1, 2].map(|i| (ROCKS[usize::from(i)].0, Choice::Rocks(i)));
        group(line, f, "Asteroides", &rocks);
        place_group(line, f);
    });
    page.spawn(row(18.0)).with_children(|line| {
        start_button(line, f, "Iniciar batalha (Enter)", Mode::Custom);
        line.spawn((f.text("", 14.0, TEXT), Caption::Total));
    });
}

fn start_keys(
    keys: Res<ButtonInput<KeyCode>>,
    commands: Commands,
    setup: Res<Setup>,
    mut page: ResMut<Page>,
    mut auto: ResMut<AutoStart>,
    online: Res<Online>,
    next: ResMut<NextState<Screen>>,
) {
    if let Some(mode) = auto.0.take() {
        launch(commands, &Plan::new(mode, &setup), true, next);
        return;
    }
    if online.is_typing() {
        return;
    }
    if keys.just_pressed(KeyCode::Escape) && *page != Page::Home {
        *page = Page::Home;
        return;
    }
    if !keys.just_pressed(KeyCode::Enter) {
        return;
    }
    let mode = match *page {
        Page::Custom if setup.problem().is_none() => Mode::Custom,
        Page::Operations(index) => Mode::Operation(index),
        Page::Survival => Mode::Survival,
        Page::Home
        | Page::Training
        | Page::Campaign
        | Page::Settings
        | Page::Online
        | Page::Custom => return,
    };
    launch(commands, &Plan::new(mode, &setup), false, next);
}

fn show_ship(
    mut commands: Commands,
    setup: Res<Setup>,
    yard: Res<Shipyard>,
    palette: Res<Palette>,
    displays: Query<Entity, With<Display>>,
    mut shown: Local<Option<ShipClass>>,
) {
    let class = setup.player;
    if *shown == Some(class) && !displays.is_empty() {
        return;
    }
    if !yard.classes.contains_key(&class) {
        // Still being modelled; keep the previous ship on display.
        return;
    }
    *shown = Some(class);
    for display in &displays {
        commands.entity(display).despawn();
    }
    let root = spawn_display(&mut commands, &yard, &palette, class);
    commands
        .entity(root)
        .insert((Display, DespawnOnExit(Screen::Menu)));
}

/// The squadron cards need the room the ship normally takes.
fn clear_stage(
    page: Res<Page>,
    journey: Res<Journey>,
    mut displays: Query<&mut Visibility, With<Display>>,
) {
    let crowded = *page == Page::Campaign && journey.0.is_some();
    for mut visibility in &mut displays {
        visibility.set_if_neq(if crowded {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

fn show_planet(
    mut commands: Commands,
    setup: Res<Setup>,
    palette: Res<Palette>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut glows: ResMut<Assets<GlowMaterial>>,
    planets: Query<Entity, With<PlanetRoot>>,
    mut shown: Local<Option<Planet>>,
) {
    if *shown == Some(setup.planet) {
        return;
    }
    *shown = Some(setup.planet);
    for planet in &planets {
        commands.entity(planet).despawn();
    }
    spawn_planet(
        &mut commands,
        &mut meshes,
        &mut glows,
        &palette,
        setup.planet,
    );
}

fn paint_choices(
    setup: Res<Setup>,
    page: Res<Page>,
    mut options: Query<(&Choice, &Hovered, &mut BorderColor, &mut BackgroundColor)>,
) {
    for (choice, hovered, mut border, mut fill) in &mut options {
        let open =
            matches!((*page, choice), (Page::Operations(a), Choice::Operation(b)) if a == *b);
        let (line, back) = if open || is_chosen(&setup, *choice) {
            (WARN, Color::srgba(0.30, 0.21, 0.06, 0.85))
        } else if hovered.get() {
            (TEXT, Color::srgba(0.08, 0.12, 0.17, 0.85))
        } else {
            (LINE, PANEL)
        };
        border.set_if_neq(BorderColor::all(line));
        fill.set_if_neq(BackgroundColor(back));
    }
}

fn write_captions(setup: Res<Setup>, mut captions: Query<(&Caption, &mut Text, &mut TextColor)>) {
    if !setup.is_changed() && captions.iter().all(|(_, text, _)| !text.is_empty()) {
        return;
    }
    let ship = spec(setup.player);
    for (caption, mut text, mut color) in &mut captions {
        let content = match caption {
            Caption::Description => ship.faction.description().to_string(),
            Caption::Ship => format!("Classe {}: {}", ship.name, ship.role.to_lowercase()),
            Caption::Statistics => {
                let guns = ship.railguns.len();
                let plural = if guns == 1 { "railgun" } else { "railguns" };
                let mount = if ship.has_turrets() {
                    "em torre"
                } else {
                    "fixa na proa"
                };
                format!(
                    "{:.0} m, {} tripulantes, até {:.0} g. {guns} {plural} {mount}, \
                     {} canhões de defesa, {} torpedos em {} tubos",
                    ship.length,
                    ship.crew.len(),
                    ship.max_g,
                    ship.pdcs.len(),
                    ship.torpedoes,
                    ship.tubes.len()
                )
            }
            Caption::Count(faction, class) => {
                let count = setup.fleets[*faction].counts[*class];
                color.set_if_neq(TextColor(if count > 0 { WARN } else { DIM }));
                count.to_string()
            }
            Caption::Total => {
                let problem = setup.problem();
                color.set_if_neq(TextColor(if problem.is_some() { BAD } else { DIM }));
                problem.unwrap_or_else(|| format!("{} de {MAX_SHIPS} naves", setup.total()))
            }
        };
        set_text(&mut text, content);
    }
}

fn orbit(
    time: Res<Time>,
    setup: Res<Setup>,
    camera: Single<(&mut Transform, &mut Projection), With<MainCamera>>,
) {
    let (mut transform, mut projection) = camera.into_inner();
    let length = spec(setup.player).length as f32;
    let angle = 2.35 + time.elapsed_secs() * 0.07;
    let eye = Vec3::new(angle.sin(), 0.30, angle.cos()).normalize() * length * 1.28;
    *transform = Transform::from_translation(eye).looking_at(Vec3::ZERO, Vec3::Y);
    // Shift the view so the ship sits right of the form.
    let shift = transform.left() * length * 0.36;
    transform.translation += shift;
    if let Projection::Perspective(lens) = &mut *projection {
        lens.fov = 0.80;
    }
}
