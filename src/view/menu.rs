//! Main menu: pick a side, a ship and an opponent, with the ship on display behind.

use super::camera::MainCamera;
use super::campaign::Journey;
use super::game::{MAX_SHIPS, Mode, Plan, Screen, Setup, launch};
use super::lessons::LESSONS;
use super::online::Online;
use super::portraits::Portraits;
use super::records::Records;
use super::settings::spawn_form;
use super::ships::{Shipyard, spawn_display};
use super::tree::{Browsing, Depth, Errand, OnStage, Progress, Turntable, spawn_own_ship};
use super::ui::{BAD, DIM, Fonts, GOOD, LINE, PANEL, TEXT, Tone, WARN, clickable, ink, set_text};
use super::world::{Palette, faction_index};
use crate::campaign::{Phase, SECTORS};
use crate::sim::field::Place;
use crate::sim::scenario::OPERATIONS;
use crate::sim::spec::{Faction, ShipClass, spec};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};

#[derive(Component)]
struct Display;

#[derive(Component, Clone, Copy, PartialEq)]
enum Choice {
    /// Puts a faction on a side.
    Side(usize, u8),
    /// Changes how many ships of a class a faction brings.
    Count(ShipClass, i8),
    Skill(u8),
    Place(Place),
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
    Total,
    Place,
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
    Career,
    Tree(Errand),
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
            8 => Self::Career,
            9 => Self::Tree(Errand::Browse),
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
        Choice::Side(faction, side) => setup.fleets[faction].side == side,
        Choice::Skill(level) => near(setup.skill, SKILLS[usize::from(level)].1),
        Choice::Place(place) => setup.place == place,
        Choice::Distance(step) => near(setup.distance, DISTANCES[usize::from(step)].1),
        Choice::Rocks(step) => setup.rocks == ROCKS[usize::from(step)].1,
        // Painted by the page itself, which knows what is selected.
        Choice::Operation(_) | Choice::Count(..) | Choice::Preset(_) => false,
    }
}

fn apply(setup: &mut Setup, choice: Choice) {
    match choice {
        Choice::Side(faction, side) => setup.fleets[faction].side = side,
        Choice::Count(class, change) => setup.change_count(class, change),
        Choice::Skill(level) => setup.skill = SKILLS[usize::from(level)].1,
        Choice::Place(place) => setup.place = place,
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
                match choice {
                    Choice::Operation(index) => *page = Page::Operations(index),
                    // The list of ships is part of the page.
                    Choice::Count(..) | Choice::Preset(_) => page.set_changed(),
                    _ => {}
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

pub fn row(gap: f32) -> Node {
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

/// Small heading above a block of the page.
pub fn group_title(page: &mut ChildSpawnerCommands, f: &Fonts, title: &str) {
    page.spawn(f.text(title, 13.0, DIM));
}

/// Side and ships of every nation.
fn spawn_fleets(page: &mut ChildSpawnerCommands, f: &Fonts, palette: &Palette, setup: &Setup) {
    group_title(
        page,
        f,
        "Frotas: o lado de cada nação e as naves que ela traz, além da sua. O − tira uma.",
    );
    for (index, faction) in Faction::ALL.into_iter().enumerate() {
        page.spawn(row(8.0)).with_children(|line| {
            line.spawn(flag(palette, faction, 48.0));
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
                    width: px(30),
                    height: px(30),
                    ..default()
                };
                line.spawn(option(
                    Choice::Side(index, side),
                    f.bold(label, 13.0, TEXT),
                    node,
                ));
            }
            line.spawn((
                clickable(
                    Tone::Plain,
                    Node {
                        height: px(30),
                        padding: UiRect::horizontal(px(12)),
                        margin: UiRect::left(px(8)),
                        ..default()
                    },
                ),
                children![f.bold("Adicionar", 13.0, TEXT)],
                observe(
                    move |_: On<Activate>,
                          mut browsing: ResMut<Browsing>,
                          mut page: ResMut<Page>| {
                        if browsing.0.faction() != faction {
                            browsing.0 = crate::career::first_ship(faction);
                        }
                        *page = Page::Tree(Errand::Fleet);
                    },
                ),
            ));
            line.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                width: px(860),
                column_gap: px(8),
                row_gap: px(6),
                ..default()
            })
            .with_children(|chips| {
                let mut seen: Vec<ShipClass> = Vec::new();
                for &class in &setup.fleets[index].ships {
                    if seen.contains(&class) {
                        continue;
                    }
                    seen.push(class);
                    chips.spawn(row(6.0)).with_children(|chip| {
                        let node = Node {
                            width: px(26),
                            height: px(26),
                            ..default()
                        };
                        let less = Choice::Count(class, -1);
                        chip.spawn(option(less, f.bold("\u{2212}", 14.0, TEXT), node));
                        let text = match setup.count(class) {
                            1 => spec(class).name.to_string(),
                            count => format!("{count} × {}", spec(class).name),
                        };
                        chip.spawn(f.text(&text, 14.0, TEXT));
                    });
                }
                if seen.is_empty() {
                    chips.spawn(f.text("nenhuma nave", 13.0, DIM));
                }
            });
        });
    }
}

fn spawn_home(
    page: &mut ChildSpawnerCommands,
    f: &Fonts,
    journey: &Journey,
    records: &Records,
    progress: &Progress,
) {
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
    let owned: usize = Faction::ALL
        .iter()
        .map(|faction| progress.0.owned_of(*faction))
        .sum();
    let entries: [(Page, &str, String); 9] = [
        (
            Page::Training,
            "Instrução",
            format!("{trained} de {} lições concluídas", LESSONS.len()),
        ),
        (
            Page::Career,
            "Carreira",
            "Batalhas que rendem pesquisa para abrir naves novas".into(),
        ),
        (
            Page::Tree(Errand::Browse),
            "Árvore de tecnologia",
            format!("{owned} de {} naves pesquisadas", ShipClass::ALL.len()),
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
                    padding: UiRect::axes(px(20), px(9)),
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
    page_title_to(page, f, title, Page::Home);
}

pub fn page_title_to(page: &mut ChildSpawnerCommands, f: &Fonts, title: &str, back: Page) {
    page.spawn(row(18.0)).with_children(|line| {
        line.spawn((
            clickable(Tone::Plain, small(110.0)),
            children![f.bold("Voltar", 14.0, TEXT)],
            goto(back),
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
                  progress: Res<Progress>,
                  next: ResMut<NextState<Screen>>| {
                if may_start(mode, &setup, &progress) {
                    launch(commands, &Plan::new(mode, &setup), false, next);
                }
            },
        ),
    ));
}

/// Custom battles take any ship; the others only what was researched.
fn may_start(mode: Mode, setup: &Setup, progress: &Progress) -> bool {
    match mode {
        Mode::Custom => setup.problem().is_none(),
        Mode::Career | Mode::Operation(_) | Mode::Survival => progress.0.owns(setup.player),
        Mode::Campaign | Mode::Lesson(_) => true,
    }
}

/// The ship in use on a page that only takes researched ones.
fn spawn_researched(
    page: &mut ChildSpawnerCommands,
    f: &Fonts,
    palette: &Palette,
    setup: &Setup,
    progress: &Progress,
    errand: Errand,
) {
    group_title(page, f, "Sua nave");
    spawn_own_ship(page, f, palette, setup.player, errand);
    if !progress.0.owns(setup.player) {
        page.spawn(f.bold(
            "Esta nave ainda não foi pesquisada. Troque por uma sua, ou use-a na batalha personalizada.",
            14.0,
            WARN,
        ));
    }
}

fn skill_group(line: &mut ChildSpawnerCommands, f: &Fonts) {
    let skills = [0u8, 1, 2].map(|i| (SKILLS[usize::from(i)].0, Choice::Skill(i)));
    group(line, f, "Tripulações inimigas", &skills);
}

/// Every place, and a line about the chosen one.
fn place_group(page: &mut ChildSpawnerCommands, f: &Fonts) {
    let places = Place::ALL.map(|place| (place.name(), Choice::Place(place)));
    group(page, f, "Local", &places);
    page.spawn((f.text("", 13.0, DIM), Caption::Place));
}

fn spawn_operations(
    page: &mut ChildSpawnerCommands,
    f: &Fonts,
    palette: &Palette,
    records: &Records,
    setup: &Setup,
    progress: &Progress,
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
    spawn_researched(
        page,
        f,
        palette,
        setup,
        progress,
        Errand::Operations(chosen),
    );
    page.spawn(row(30.0)).with_children(|line| {
        skill_group(line, f);
    });
    place_group(page, f);
    start_button(page, f, "Iniciar operação (Enter)", Mode::Operation(chosen));
}

fn spawn_survival(
    page: &mut ChildSpawnerCommands,
    f: &Fonts,
    palette: &Palette,
    records: &Records,
    setup: &Setup,
    progress: &Progress,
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
    spawn_researched(page, f, palette, setup, progress, Errand::Survival);
    page.spawn(row(30.0)).with_children(|line| {
        skill_group(line, f);
    });
    place_group(page, f);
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
    setup: Res<Setup>,
    progress: Res<Progress>,
    browsing: Res<Browsing>,
    portraits: Res<Portraits>,
    depth: Res<Depth>,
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
                Page::Home => spawn_home(root, f, &journey, &records, &progress),
                Page::Training => spawn_training(root, f, &records),
                Page::Campaign => super::campaign::spawn_page(root, f, &journey),
                Page::Operations(chosen) => {
                    spawn_operations(root, f, &palette, &records, &setup, &progress, chosen);
                }
                Page::Survival => {
                    spawn_survival(root, f, &palette, &records, &setup, &progress);
                }
                Page::Custom => spawn_custom(root, f, &palette, &setup),
                Page::Settings => spawn_settings(root, f),
                Page::Online => {
                    super::online::spawn_page(root, f, &palette, &online, &setup, &progress);
                }
                Page::Career => {
                    super::tree::spawn_career(root, f, &palette, &progress.0, &setup);
                    root.spawn(row(30.0))
                        .with_children(|line| place_group(line, f));
                    start_button(root, f, "Lutar (Enter)", Mode::Career);
                }
                Page::Tree(errand) => super::tree::spawn_page(
                    root,
                    f,
                    &palette,
                    &progress.0,
                    &setup,
                    browsing.0,
                    errand,
                    online.is_open_choice(),
                    &portraits,
                    depth.0,
                ),
            }
        });
}

fn spawn_custom(page: &mut ChildSpawnerCommands, f: &Fonts, palette: &Palette, setup: &Setup) {
    page_title(page, f, "Batalha personalizada");
    group_title(page, f, "Sua nave");
    spawn_own_ship(page, f, palette, setup.player, Errand::Custom);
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
    spawn_fleets(page, f, palette, setup);
    page.spawn(row(26.0)).with_children(|line| {
        skill_group(line, f);
        let steps = [0u8, 1, 2].map(|i| (DISTANCES[usize::from(i)].0, Choice::Distance(i)));
        group(line, f, "Distância inicial", &steps);
        let rocks = [0u8, 1, 2].map(|i| (ROCKS[usize::from(i)].0, Choice::Rocks(i)));
        group(line, f, "Obstáculos", &rocks);
    });
    place_group(page, f);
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
    progress: Res<Progress>,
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
        *page = match *page {
            Page::Tree(errand) => errand.origin(),
            _ => Page::Home,
        };
        return;
    }
    if !keys.just_pressed(KeyCode::Enter) {
        return;
    }
    let mode = match *page {
        Page::Custom if setup.problem().is_none() => Mode::Custom,
        Page::Operations(index) => Mode::Operation(index),
        Page::Survival => Mode::Survival,
        Page::Career => Mode::Career,
        Page::Home
        | Page::Training
        | Page::Campaign
        | Page::Settings
        | Page::Online
        | Page::Tree(_)
        | Page::Custom => return,
    };
    if may_start(mode, &setup, &progress) {
        launch(commands, &Plan::new(mode, &setup), false, next);
    }
}

fn show_ship(
    mut commands: Commands,
    stage: Res<OnStage>,
    yard: Res<Shipyard>,
    palette: Res<Palette>,
    displays: Query<Entity, With<Display>>,
    mut shown: Local<Option<ShipClass>>,
) {
    let class = stage.0;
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
    for (caption, mut text, mut color) in &mut captions {
        if matches!(caption, Caption::Place) {
            set_text(&mut text, setup.place.description().into());
            continue;
        }
        let problem = setup.problem();
        color.set_if_neq(TextColor(if problem.is_some() { BAD } else { DIM }));
        let content = problem.unwrap_or_else(|| format!("{} de {MAX_SHIPS} naves", setup.total()));
        set_text(&mut text, content);
    }
}

fn orbit(
    stage: Res<OnStage>,
    page: Res<Page>,
    table: Res<Turntable>,
    camera: Single<(&mut Transform, &mut Projection), With<MainCamera>>,
) {
    const FOV: f32 = 0.80;
    let (mut transform, mut projection) = camera.into_inner();
    let length = spec(stage.0).length as f32;
    // Where the middle of the ship goes, from -1 to 1 across and up the window. The tree and
    // its notes leave less room than the other pages.
    let (away, across, up) = if matches!(*page, Page::Tree(_)) {
        (2.0 * table.zoom, 0.56, 0.34)
    } else {
        (1.28, 0.52, 0.0)
    };
    let distance = length * away;
    let eye = Quat::from_rotation_y(table.yaw) * Quat::from_rotation_x(-table.pitch) * Vec3::Z;
    *transform = Transform::from_translation(eye * distance).looking_at(Vec3::ZERO, Vec3::Y);
    if let Projection::Perspective(lens) = &mut *projection {
        lens.fov = FOV;
        let half = (FOV / 2.0).tan() * distance;
        let shift =
            transform.left() * half * lens.aspect_ratio * across + transform.down() * half * up;
        transform.translation += shift;
    }
}
