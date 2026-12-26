//! Main menu: a painted plate with the choices, and the ship in use beside it.

use super::camera::MainCamera;
use super::campaign::Journey;
use super::game::{Mode, Plan, Screen, Setup, launch};
use super::glyphs::{self, Glyph};
use super::lessons::LESSONS;
use super::munitions::{self, Bench, spawn_opener};
use super::online::Online;
use super::portraits::close_up;
use super::records::Records;
use super::settings::spawn_form;
use super::sheet;
use super::ships::{Shipyard, spawn_display};
use super::tree::{Browsing, Depth, Errand, OnStage, Progress, Turntable};
use super::ui::{Livery, Style, Tone, WARN, clickable, column, meter, row};
use super::vistas::SIZE as VIEW;
use super::world::Palette;
use crate::campaign::{Phase, SECTORS};
use crate::sim::field::Place;
use crate::sim::scenario::OPERATIONS;
use crate::sim::spec::{Faction, ShipClass, spec};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};
use bevy::window::PrimaryWindow;

#[derive(Component)]
struct Display;

#[derive(Clone, Copy, PartialEq)]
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
    /// Two fleets of this many.
    Armada(usize),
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
    /// What a ship carries into battle.
    Munitions(Bench),
}

/// Every page is painted on the same plate, with the same margins, so nothing moves when
/// one gives way to another. The first page and the campaign map are the exceptions.
pub const PLATE_WIDTH: f32 = 1122.0;
const MARGIN: Vec2 = Vec2::new(48.0, 36.0);
/// Width left for what a page shows.
pub const CONTENT: f32 = PLATE_WIDTH - 2.0 * MARGIN.x;

/// Where the ship of a page is described, over the space beside the plate.
pub fn sheet_node() -> Node {
    Node {
        position_type: PositionType::Absolute,
        right: px(40),
        bottom: px(MARGIN.y),
        width: px(sheet::WIDTH),
        ..column(14.0)
    }
}

/// Width of the painted plate on a page, at the usual size of the interface.
fn plate_width(page: Page) -> f32 {
    if page == Page::Home {
        600.0
    } else {
        PLATE_WIDTH
    }
}

impl Page {
    /// Pages reached by `numbered`.
    pub const COUNT: usize = 11;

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
            10 => Self::Munitions(Bench::Ship(Errand::Browse)),
            _ => Self::Home,
        }
    }
}

#[derive(Component)]
pub struct MenuRoot;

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
                    (await_ship, show_ship, clear_stage).chain(),
                    orbit,
                    start_keys,
                    munitions::fill_magazines,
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
        Choice::Preset(Preset::Armada(each)) => setup.apply_armada(each),
    }
}

/// Button that sets something about the battle and redraws the page.
fn option(choice: Choice, chosen: bool, node: Node) -> impl Bundle {
    let tone = if chosen { Tone::Chosen } else { Tone::Plain };
    (
        clickable(tone, node),
        observe(
            move |_: On<Activate>, mut setup: ResMut<Setup>, mut page: ResMut<Page>| {
                apply(&mut setup, choice);
                match choice {
                    Choice::Operation(index) => *page = Page::Operations(index),
                    _ => page.set_changed(),
                }
            },
        ),
    )
}

fn tone_of(chosen: bool) -> Tone {
    if chosen { Tone::Chosen } else { Tone::Plain }
}

/// Small heading above a block of the page.
pub fn group_title(page: &mut ChildSpawnerCommands, f: &Style, title: &str) {
    page.spawn(f.bold(title, 18.0, f.livery.soft));
}

/// Options side by side, joined like the sections of one switch.
fn group(
    parent: &mut ChildSpawnerCommands,
    f: &Style,
    setup: &Setup,
    title: &str,
    options: &[(&str, Choice)],
) {
    parent.spawn(column(7.0)).with_children(|block| {
        group_title(block, f, title);
        block.spawn(row(2.0)).with_children(|line| {
            for (label, choice) in options {
                let chosen = is_chosen(setup, *choice);
                let ink = f.ink(tone_of(chosen));
                let node = Node {
                    height: px(42),
                    padding: UiRect::horizontal(px(14)),
                    ..default()
                };
                line.spawn(option(*choice, chosen, node))
                    .with_children(|button| {
                        button.spawn(f.bold(label, 19.0, ink));
                    });
            }
        });
    });
}

fn skill_group(line: &mut ChildSpawnerCommands, f: &Style, setup: &Setup) {
    let skills = [0u8, 1, 2].map(|i| (SKILLS[usize::from(i)].0, Choice::Skill(i)));
    group(line, f, setup, "Tripulações inimigas", &skills);
}

/// Every place as a view, and a line about the chosen one. Every page but the busiest has room for tall views.
fn place_group(page: &mut ChildSpawnerCommands, f: &Style, setup: &Setup, tall: bool) {
    const WIDTH: f32 = (CONTENT - 4.0 * 6.0) / 5.0;
    let height = if tall { 124.0 } else { 70.0 };
    // The view is twice as wide as it is tall; what does not fit is left out evenly.
    let shape = height / (WIDTH - 6.0);
    let rect = if shape < 0.5 {
        let spare = (VIEW.y - VIEW.x * shape) / 2.0;
        Rect::new(0.0, spare, VIEW.x, VIEW.y - spare)
    } else {
        let spare = (VIEW.x - VIEW.y / shape) / 2.0;
        Rect::new(spare, 0.0, VIEW.x - spare, VIEW.y)
    };
    page.spawn(column(7.0)).with_children(|block| {
        group_title(block, f, "Local");
        block
            .spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(6),
                row_gap: px(6),
                width: px(CONTENT),
                ..default()
            })
            .with_children(|grid| {
                for place in Place::ALL {
                    let chosen = setup.place == place;
                    let node = Node {
                        width: px(WIDTH),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(px(3)),
                        ..default()
                    };
                    grid.spawn(option(Choice::Place(place), chosen, node))
                        .with_children(|card| {
                            card.spawn((
                                ImageNode {
                                    image: f.place(place),
                                    rect: Some(rect),
                                    ..default()
                                },
                                Node {
                                    width: px(WIDTH - 6.0),
                                    height: px(height),
                                    ..default()
                                },
                            ));
                            card.spawn(f.bold(place.name(), 17.0, f.ink(tone_of(chosen))));
                        });
                }
            });
        block.spawn(f.text(setup.place.description(), 17.0, f.livery.soft));
    });
}

fn goto(target: Page) -> impl Bundle {
    observe(move |_: On<Activate>, mut page: ResMut<Page>| *page = target)
}

/// Heading of every inner page, with the way back.
pub fn page_title(page: &mut ChildSpawnerCommands, f: &Style, title: &str) {
    page_title_to(page, f, title, Page::Home);
}

pub fn page_title_to(page: &mut ChildSpawnerCommands, f: &Style, title: &str, back: Page) {
    page.spawn(Node {
        margin: UiRect::bottom(px(6)),
        ..row(18.0)
    })
    .with_children(|line| {
        line.spawn((
            clickable(
                Tone::Plain,
                Node {
                    width: px(52),
                    height: px(52),
                    ..default()
                },
            ),
            children![f.glyph(Glyph::Back, 26.0, f.livery.pale)],
            goto(back),
        ));
        line.spawn(f.title(title, 52.0, f.livery.pale));
    });
}

fn start_button(
    line: &mut ChildSpawnerCommands,
    f: &Style,
    label: &str,
    mode: Mode,
    ready: Result<(), String>,
) {
    if let Err(problem) = ready {
        line.spawn(Node {
            height: px(52),
            ..row(10.0)
        })
        .with_children(|line| {
            line.spawn(f.glyph(Glyph::Lock, 22.0, WARN));
            line.spawn(f.bold(&problem, 20.0, WARN));
        });
        return;
    }
    line.spawn((
        f.action(Tone::Primary, None, label, Some("Enter")),
        observe(
            move |_: On<Activate>,
                  commands: Commands,
                  setup: Res<Setup>,
                  progress: Res<Progress>,
                  next: ResMut<NextState<Screen>>| {
                if may_start(mode, &setup, &progress).is_ok() {
                    launch(commands, &Plan::new(mode, &setup), false, next);
                }
            },
        ),
    ));
}

/// Custom battles take any ship; the others only what was researched.
fn may_start(mode: Mode, setup: &Setup, progress: &Progress) -> Result<(), String> {
    match mode {
        Mode::Custom => setup.problem().map_or(Ok(()), Err),
        Mode::Career | Mode::Operation(_) | Mode::Survival if !progress.0.owns(setup.player) => {
            Err(format!(
                "{} ainda não foi pesquisada",
                spec(setup.player).name
            ))
        }
        Mode::Career | Mode::Operation(_) | Mode::Survival | Mode::Campaign | Mode::Lesson(_) => {
            Ok(())
        }
    }
}

/// One way to play, as listed on the first page.
struct Entry {
    page: Page,
    glyph: Glyph,
    title: &'static str,
    /// How far the player got; empty when there is nothing to tell.
    standing: String,
}

fn entries(journey: &Journey, records: &Records, progress: &Progress) -> Vec<Entry> {
    let entry = |page, glyph, title, standing: String| Entry {
        page,
        glyph,
        title,
        standing,
    };
    let campaign = match &journey.0 {
        Some(campaign) if matches!(campaign.phase, Phase::Won | Phase::Lost) => String::new(),
        Some(campaign) => format!("Setor {}/{SECTORS}", campaign.sector),
        None => String::new(),
    };
    let survival = match records.best_wave {
        0 => String::new(),
        wave => format!("Onda {wave}"),
    };
    let owned: usize = Faction::ALL
        .iter()
        .map(|faction| progress.0.owned_of(*faction))
        .sum();
    vec![
        entry(
            Page::Training,
            Glyph::Training,
            "Instrução",
            format!("{}/{}", records.lessons.len(), LESSONS.len()),
        ),
        entry(Page::Campaign, Glyph::Campaign, "Campanha", campaign),
        entry(Page::Career, Glyph::Career, "Carreira", String::new()),
        entry(
            Page::Operations(0),
            Glyph::Operations,
            "Operações",
            format!("{}/{}", records.operations.len(), OPERATIONS.len()),
        ),
        entry(Page::Survival, Glyph::Survival, "Sobrevivência", survival),
        entry(
            Page::Custom,
            Glyph::Custom,
            "Batalha personalizada",
            String::new(),
        ),
        entry(
            Page::Online,
            Glyph::Online,
            "Jogar com amigos",
            String::new(),
        ),
        entry(
            Page::Tree(Errand::Browse),
            Glyph::Tree,
            "Árvore de tecnologia",
            format!("{owned}/{}", ShipClass::ALL.len()),
        ),
    ]
}

/// What to play next: the first lesson, then a voyage under way, then the career.
fn next_step(journey: &Journey, records: &Records) -> Page {
    let voyage = journey
        .0
        .as_ref()
        .is_some_and(|campaign| !matches!(campaign.phase, Phase::Won | Phase::Lost));
    if records.lessons.is_empty() {
        Page::Training
    } else if voyage {
        Page::Campaign
    } else {
        Page::Career
    }
}

fn spawn_home(
    page: &mut ChildSpawnerCommands,
    f: &Style,
    journey: &Journey,
    records: &Records,
    progress: &Progress,
) {
    page.spawn((
        Node {
            margin: UiRect::new(px(0), px(0), px(14), px(22)),
            ..default()
        },
        children![f.title("EXPANSION", 104.0, f.livery.pale)],
    ));
    let first = next_step(journey, records);
    let mut list = entries(journey, records, progress);
    list.sort_by_key(|entry| entry.page != first);
    for entry in list {
        let main = entry.page == first;
        let (tone, height, size) = if main {
            (Tone::Primary, 84.0, 36.0)
        } else {
            (Tone::Quiet, 54.0, 25.0)
        };
        let ink = f.ink(tone);
        page.spawn((
            clickable(
                tone,
                Node {
                    width: percent(100),
                    height: px(height),
                    padding: UiRect::horizontal(px(20)),
                    margin: UiRect::bottom(px(if main { 14.0 } else { 0.0 })),
                    column_gap: px(18),
                    justify_content: JustifyContent::FlexStart,
                    ..default()
                },
            ),
            goto(entry.page),
        ))
        .with_children(|line| {
            line.spawn(f.glyph(entry.glyph, size, ink));
            line.spawn((
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
                children![f.bold(entry.title, size, ink)],
            ));
            let soft = if main { ink } else { f.livery.soft };
            line.spawn(f.bold(&entry.standing, size * 0.8, soft));
        });
    }
    page.spawn(Node {
        flex_grow: 1.0,
        ..default()
    });
    page.spawn(Node {
        width: percent(100),
        ..row(8.0)
    })
    .with_children(|line| {
        line.spawn((
            f.action(Tone::Plain, Some(Glyph::Settings), "Configurações", None),
            goto(Page::Settings),
        ));
        line.spawn((
            f.action(Tone::Danger, Some(Glyph::Exit), "Sair", None),
            observe(|_: On<Activate>, mut exit: MessageWriter<AppExit>| {
                exit.write(AppExit::Success);
            }),
        ));
        line.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        line.spawn(f.text(
            &crate::update::current_version().to_string(),
            16.0,
            f.livery.soft,
        ));
    });
}

fn spawn_operations(
    page: &mut ChildSpawnerCommands,
    f: &Style,
    records: &Records,
    setup: &Setup,
    progress: &Progress,
    chosen: usize,
) {
    page_title(page, f, "Operações");
    page.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(6),
        row_gap: px(6),
        width: px(CONTENT),
        ..default()
    })
    .with_children(|grid| {
        for (index, operation) in OPERATIONS.iter().enumerate() {
            let picked = index == chosen;
            let ink = f.ink(tone_of(picked));
            let node = Node {
                width: px((CONTENT - 3.0 * 6.0) / 4.0),
                height: px(76),
                padding: UiRect::horizontal(px(14)),
                column_gap: px(12),
                justify_content: JustifyContent::FlexStart,
                ..default()
            };
            grid.spawn(option(Choice::Operation(index), picked, node))
                .with_children(|card| {
                    card.spawn(f.glyph(glyphs::OPERATIONS[index], 34.0, ink));
                    card.spawn(column(0.0)).with_children(|words| {
                        words.spawn(f.bold(operation.title, 20.0, ink));
                        if let Some(time) = records.operations.get(operation.title) {
                            words.spawn(row(5.0)).with_children(|line| {
                                line.spawn(f.glyph(Glyph::Check, 14.0, ink));
                                line.spawn(f.text(&format!("{time:.0} s"), 16.0, ink));
                            });
                        }
                    });
                });
        }
    });
    page.spawn((
        Node {
            width: px(860),
            min_height: px(58),
            ..default()
        },
        children![f.paragraph(OPERATIONS[chosen].briefing, 21.0, f.livery.pale)],
    ));
    place_group(page, f, setup, true);
    skill_group(page, f, setup);
    spawn_foot(page, |line| {
        let mode = Mode::Operation(chosen);
        start_button(
            line,
            f,
            "Iniciar operação",
            mode,
            may_start(mode, setup, progress),
        );
    });
}

/// Last row of a page, held at the bottom of the plate.
fn spawn_foot(page: &mut ChildSpawnerCommands, fill: impl FnOnce(&mut ChildSpawnerCommands)) {
    page.spawn(Node {
        flex_grow: 1.0,
        ..default()
    });
    page.spawn(row(18.0)).with_children(fill);
}

fn spawn_survival(
    page: &mut ChildSpawnerCommands,
    f: &Style,
    records: &Records,
    setup: &Setup,
    progress: &Progress,
) {
    page_title(page, f, "Sobrevivência");
    page.spawn((
        Node {
            width: px(820),
            ..default()
        },
        children![f.paragraph(
            "Entre as ondas chega só parte da munição, e o que quebrou continua quebrado.",
            21.0,
            f.livery.pale,
        )],
    ));
    if records.best_wave > 0 {
        page.spawn(row(12.0)).with_children(|line| {
            line.spawn(f.glyph(Glyph::Trophy, 34.0, f.livery.stripe));
            line.spawn(f.title(
                &format!("Onda {}", records.best_wave),
                40.0,
                f.livery.stripe,
            ));
        });
    }
    place_group(page, f, setup, true);
    skill_group(page, f, setup);
    spawn_foot(page, |line| {
        let ready = may_start(Mode::Survival, setup, progress);
        start_button(line, f, "Começar", Mode::Survival, ready);
    });
}

fn spawn_career(page: &mut ChildSpawnerCommands, f: &Style, setup: &Setup, progress: &Progress) {
    page_title(page, f, "Carreira");
    page.spawn((
        Node {
            width: px(860),
            ..default()
        },
        children![f.paragraph(
            "Lute contra naves do seu posto. A pesquisa vai para a nação da nave que você usa, e vencer rende 50% a mais.",
            21.0,
            f.livery.pale,
        )],
    ));
    page.spawn(column(12.0)).with_children(|list| {
        for faction in Faction::ALL {
            let owned = progress.0.owned_of(faction);
            let total = crate::lineage::board(faction).len();
            list.spawn(row(18.0)).with_children(|line| {
                line.spawn(f.flag(faction, 66.0));
                line.spawn((
                    Node {
                        width: px(230),
                        ..default()
                    },
                    children![f.bold(faction.name(), 22.0, f.livery.pale)],
                ));
                line.spawn(meter(
                    250.0,
                    8.0,
                    owned as f32 / total as f32,
                    f.livery.stripe,
                    f.livery.deep,
                ));
                line.spawn((
                    Node {
                        width: px(64),
                        ..default()
                    },
                    children![f.bold(&format!("{owned}/{total}"), 20.0, f.livery.soft)],
                ));
                line.spawn(f.glyph(Glyph::Research, 22.0, f.livery.stripe));
                line.spawn(f.bold(
                    &progress.0.research(faction).to_string(),
                    24.0,
                    f.livery.pale,
                ));
                if let Some((_, amount)) = progress.0.last.filter(|last| last.0 == faction) {
                    line.spawn(f.bold(&format!("+{amount}"), 20.0, f.livery.stripe));
                }
            });
        }
    });
    place_group(page, f, setup, true);
    spawn_foot(page, |line| {
        start_button(
            line,
            f,
            "Lutar",
            Mode::Career,
            may_start(Mode::Career, setup, progress),
        );
    });
}

fn spawn_training(page: &mut ChildSpawnerCommands, f: &Style, records: &Records) {
    page_title(page, f, "Instrução");
    let fresh = (0..LESSONS.len()).find(|index| !records.lessons.contains(index));
    page.spawn(Node {
        width: percent(100),
        flex_grow: 1.0,
        ..column(10.0)
    })
    .with_children(|list| {
        for (index, lesson) in LESSONS.iter().enumerate() {
            let tone = if fresh == Some(index) {
                Tone::Primary
            } else {
                Tone::Plain
            };
            let ink = f.ink(tone);
            let soft = if tone == Tone::Primary {
                ink
            } else {
                f.livery.soft
            };
            list.spawn((
                clickable(
                    tone,
                    Node {
                        width: percent(100),
                        flex_grow: 1.0,
                        max_height: px(170),
                        padding: UiRect::horizontal(px(34)),
                        column_gap: px(34),
                        justify_content: JustifyContent::FlexStart,
                        ..default()
                    },
                ),
                observe(
                    move |_: On<Activate>,
                          commands: Commands,
                          setup: Res<Setup>,
                          next: ResMut<NextState<Screen>>| {
                        let plan = Plan::new(Mode::Lesson(index), &setup);
                        launch(commands, &plan, false, next);
                    },
                ),
            ))
            .with_children(|line| {
                line.spawn(f.glyph(glyphs::LESSONS[index], 68.0, ink));
                line.spawn(Node {
                    flex_grow: 1.0,
                    ..column(0.0)
                })
                .with_children(|words| {
                    words.spawn(f.bold(lesson.title, 38.0, ink));
                    words.spawn(f.text(lesson.about, 21.0, soft));
                });
                if records.lessons.contains(&index) {
                    line.spawn(f.glyph(Glyph::Check, 28.0, f.livery.stripe));
                }
            });
        }
    });
}

/// Side and ships of every nation.
fn spawn_fleets(page: &mut ChildSpawnerCommands, f: &Style, setup: &Setup) {
    let square = |size: f32| Node {
        width: px(size),
        height: px(size),
        ..default()
    };
    for (index, faction) in Faction::ALL.into_iter().enumerate() {
        page.spawn(row(14.0)).with_children(|line| {
            line.spawn(f.flag(faction, 66.0));
            line.spawn(row(2.0)).with_children(|sides| {
                for side in 0..3u8 {
                    let choice = Choice::Side(index, side);
                    let chosen = is_chosen(setup, choice);
                    let label = ["A", "B", "C"][usize::from(side)];
                    sides
                        .spawn(option(choice, chosen, square(38.0)))
                        .with_child(f.bold(label, 19.0, f.ink(tone_of(chosen))));
                }
            });
            line.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                width: px(802),
                column_gap: px(6),
                row_gap: px(6),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|ships| {
                let mut seen: Vec<ShipClass> = Vec::new();
                for &class in &setup.fleets[index].ships {
                    if seen.contains(&class) {
                        continue;
                    }
                    seen.push(class);
                    spawn_chip(ships, f, class, setup.count(class));
                }
                ships.spawn((
                    clickable(Tone::Plain, square(44.0)),
                    children![f.glyph(Glyph::Plus, 20.0, f.livery.pale)],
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
            });
        });
    }
}

/// Ships of one class in a fleet, with the way to take one out.
fn spawn_chip(ships: &mut ChildSpawnerCommands, f: &Style, class: ShipClass, count: usize) {
    ships
        .spawn((
            Node {
                height: px(44),
                padding: UiRect::left(px(8)),
                ..row(8.0)
            },
            BackgroundColor(f.livery.deep),
        ))
        .with_children(|chip| {
            chip.spawn(close_up(f, class, 90.0));
            let label = match count {
                1 => spec(class).name.to_string(),
                count => format!("{count} × {}", spec(class).name),
            };
            chip.spawn(f.bold(&label, 18.0, f.livery.pale));
            let node = Node {
                width: px(34),
                height: px(44),
                ..default()
            };
            chip.spawn(option(Choice::Count(class, -1), false, node))
                .with_child(f.glyph(Glyph::Minus, 16.0, f.livery.pale));
        });
}

fn spawn_custom(page: &mut ChildSpawnerCommands, f: &Style, setup: &Setup) {
    page_title(page, f, "Batalha personalizada");
    page.spawn(row(6.0)).with_children(|line| {
        for (label, choice) in [
            ("Duelo", Preset::Duel),
            ("Esquadras", Preset::Fleets),
            ("Três nações", Preset::ThreeWay),
            ("16 contra 16", Preset::Armada(16)),
            ("32 contra 32", Preset::Armada(32)),
        ] {
            let node = Node {
                height: px(42),
                padding: UiRect::horizontal(px(18)),
                ..default()
            };
            line.spawn(option(Choice::Preset(choice), false, node))
                .with_child(f.bold(label, 19.0, f.livery.pale));
        }
    });
    page.spawn(column(8.0))
        .with_children(|list| spawn_fleets(list, f, setup));
    place_group(page, f, setup, false);
    page.spawn(row(30.0)).with_children(|line| {
        skill_group(line, f, setup);
        let steps = [0u8, 1, 2].map(|i| (DISTANCES[usize::from(i)].0, Choice::Distance(i)));
        group(line, f, setup, "Distância", &steps);
        let rocks = [0u8, 1, 2].map(|i| (ROCKS[usize::from(i)].0, Choice::Rocks(i)));
        group(line, f, setup, "Obstáculos", &rocks);
    });
    spawn_foot(page, |line| {
        let ready = setup.problem().map_or(Ok(()), Err);
        let count = ready.is_ok();
        start_button(line, f, "Iniciar batalha", Mode::Custom, ready);
        if count {
            line.spawn(f.bold(
                &format!("{}/{} naves", setup.total(), setup.most()),
                20.0,
                f.livery.soft,
            ));
        }
    });
}

/// The ship in use, over the space beside the plate.
fn spawn_ship_sheet(
    root: &mut ChildSpawnerCommands,
    f: &Style,
    class: ShipClass,
    errand: Errand,
    full: bool,
) {
    root.spawn(sheet_node()).with_children(|sheet| {
        sheet::spawn_name(sheet, f, class);
        if full {
            sheet::spawn_details(sheet, f, class);
        } else {
            sheet::spawn_arms(sheet, f, class);
        }
        sheet.spawn(row(14.0)).with_children(|line| {
            let label = match errand {
                Errand::Career => "Trocar ou pesquisar",
                _ => "Trocar de nave",
            };
            line.spawn((
                f.action(Tone::Plain, Some(Glyph::Swap), label, None),
                goto(Page::Tree(errand)),
            ));
            spawn_opener(line, f, Bench::Ship(errand));
        });
    });
}

/// Where the ship of a page can be changed; none on pages that are not about it.
fn ship_errand(page: Page) -> Option<Errand> {
    match page {
        Page::Home => Some(Errand::Browse),
        Page::Career => Some(Errand::Career),
        Page::Operations(index) => Some(Errand::Operations(index)),
        Page::Survival => Some(Errand::Survival),
        Page::Custom => Some(Errand::Custom),
        Page::Training
        | Page::Campaign
        | Page::Settings
        | Page::Online
        | Page::Tree(_)
        | Page::Munitions(_) => None,
    }
}

/// Paint worn by a page: that of the ship on it.
fn livery_of(page: Page, setup: &Setup, browsing: &Browsing, journey: &Journey) -> Livery {
    let faction = match (page, &journey.0) {
        (Page::Tree(_), _) => browsing.0.faction(),
        (Page::Munitions(bench), _) => bench.class(setup, browsing, journey).faction(),
        (Page::Campaign, Some(campaign)) => campaign
            .squadron
            .first()
            .map_or_else(|| setup.faction(), |ship| ship.spec().faction),
        _ => setup.faction(),
    };
    Livery::of(faction)
}

/// Rebuilds the page whenever something about it changes.
pub fn show_page(
    mut commands: Commands,
    page: Res<Page>,
    mut style: ResMut<Style>,
    journey: Res<Journey>,
    records: Res<Records>,
    online: Res<Online>,
    setup: Res<Setup>,
    progress: Res<Progress>,
    browsing: Res<Browsing>,
    depth: Res<Depth>,
    opening: Res<super::campaign::Opening>,
    roots: Query<Entity, With<MenuRoot>>,
) {
    if !page.is_changed() && !roots.is_empty() {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    let livery = livery_of(*page, &setup, &browsing, &journey);
    if style.livery != livery {
        style.livery = livery;
    }
    let f = &*style;
    let wide = is_crowded(*page, &journey);
    commands
        .spawn((
            MenuRoot,
            DespawnOnExit(Screen::Menu),
            Pickable::IGNORE,
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
        ))
        .with_children(|root| {
            spawn_plate(root, f, *page, wide).with_children(|plate| match *page {
                Page::Home => spawn_home(plate, f, &journey, &records, &progress),
                Page::Training => spawn_training(plate, f, &records),
                Page::Campaign => super::campaign::spawn_page(plate, f, &journey, &opening),
                Page::Operations(chosen) => {
                    spawn_operations(plate, f, &records, &setup, &progress, chosen);
                }
                Page::Survival => spawn_survival(plate, f, &records, &setup, &progress),
                Page::Custom => spawn_custom(plate, f, &setup),
                Page::Settings => {
                    page_title(plate, f, "Configurações");
                    spawn_form(plate, f, CONTENT, 58.0);
                }
                Page::Online => {
                    super::online::spawn_page(plate, f, &online, &setup, &progress);
                }
                Page::Career => spawn_career(plate, f, &setup, &progress),
                Page::Tree(errand) => super::tree::spawn_page(
                    plate,
                    f,
                    &progress.0,
                    &setup,
                    browsing.0,
                    errand,
                    online.is_open_choice(),
                    depth.0,
                ),
                Page::Munitions(bench) => {
                    let class = bench.class(&setup, &browsing, &journey);
                    let loadout = bench.loadout(class, &progress, &journey);
                    munitions::spawn_page(plate, f, bench, class, &loadout);
                }
            });
            if let Page::Munitions(bench) = *page {
                let class = bench.class(&setup, &browsing, &journey);
                root.spawn(sheet_node()).with_children(|notes| {
                    sheet::spawn_name(notes, f, class);
                    sheet::spawn_details(notes, f, class);
                });
            }
            if let Some(errand) = ship_errand(*page) {
                spawn_ship_sheet(root, f, setup.player, errand, *page != Page::Home);
            }
            match *page {
                Page::Tree(errand) => super::tree::spawn_notes(
                    root,
                    f,
                    &progress.0,
                    &setup,
                    browsing.0,
                    errand,
                    online.is_open_choice(),
                ),
                Page::Online if online.wants_own_ship() => {
                    spawn_ship_sheet(root, f, setup.player, Errand::Online, true);
                }
                _ => {}
            }
            if *page != Page::Online {
                super::online::spawn_banner(root, f);
            }
        });
}

/// The squadron of a campaign needs the room the ship normally takes.
fn is_crowded(page: Page, journey: &Journey) -> bool {
    page == Page::Campaign
        && journey
            .0
            .as_ref()
            .is_some_and(|campaign| !matches!(campaign.phase, Phase::Won | Phase::Lost))
}

/// Painted plate the page is written on, with the band of the nation along its edge.
fn spawn_plate<'a>(
    root: &'a mut ChildSpawnerCommands,
    f: &Style,
    page: Page,
    wide: bool,
) -> EntityCommands<'a> {
    let paint = &f.livery;
    let width = if wide {
        percent(100)
    } else {
        px(plate_width(page))
    };
    if !wide {
        // Two bands, as on the hulls, end the plate against the dark.
        for (gap, thick, color) in [(0.0, 12.0, paint.stripe), (18.0, 4.0, paint.pale)] {
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(plate_width(page) + gap),
                    width: px(thick),
                    height: percent(100),
                    ..default()
                },
                BackgroundColor(color),
                Pickable::IGNORE,
            ));
        }
    }
    root.spawn((
        Node {
            width,
            height: percent(100),
            padding: UiRect::axes(px(MARGIN.x), px(MARGIN.y)),
            overflow: Overflow::clip(),
            align_items: AlignItems::FlexStart,
            ..column(18.0)
        },
        BackgroundColor(paint.field),
    ))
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
            Page::Munitions(bench) => bench.origin(),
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
        | Page::Munitions(_)
        | Page::Custom => return,
    };
    if may_start(mode, &setup, &progress).is_ok() {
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
        // Still being modelled; `await_ship` stands in for it.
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

/// The picture of a ship, in its place until the ship itself is ready.
#[derive(Component)]
struct Awaited(ShipClass);

/// Mark running along the line under it.
#[derive(Component)]
struct Runner;

const WAIT: Vec2 = Vec2::new(620.0, 248.0);
const TRACK: f32 = 220.0;

fn await_ship(
    mut commands: Commands,
    time: Res<Time>,
    page: Res<Page>,
    journey: Res<Journey>,
    style: Res<Style>,
    stage: Res<OnStage>,
    yard: Res<Shipyard>,
    awaited: Query<(Entity, &Awaited)>,
    mut pictures: Query<&mut ImageNode, With<Awaited>>,
    mut runners: Query<&mut Node, With<Runner>>,
) {
    let class = stage.0;
    let waiting = !yard.classes.contains_key(&class) && !is_crowded(*page, &journey);
    let mut shown = false;
    for (entity, picture) in &awaited {
        if waiting && picture.0 == class {
            shown = true;
        } else {
            commands.entity(entity).despawn();
        }
    }
    let beat = time.elapsed_secs();
    for mut picture in &mut pictures {
        let light = 0.26 + 0.10 * (beat * 4.0).sin();
        picture.color = style.livery.soft.with_alpha(light);
    }
    for mut runner in &mut runners {
        runner.left = percent((beat * 0.9).fract() * 130.0 - 30.0);
    }
    if !waiting || shown {
        return;
    }
    let free = plate_width(*page);
    commands
        .spawn((
            DespawnOnExit(Screen::Menu),
            Pickable::IGNORE,
            Awaited(class),
            ImageNode {
                image: style.ship(class),
                color: style.livery.soft.with_alpha(0.26),
                ..default()
            },
            Node {
                position_type: PositionType::Absolute,
                left: percent(50),
                top: percent((1.0 - stage_height(*page)) * 50.0),
                width: px(WAIT.x),
                height: px(WAIT.y),
                margin: UiRect {
                    left: px(free / 2.0 - WAIT.x / 2.0),
                    top: px(-WAIT.y / 2.0),
                    ..default()
                },
                ..default()
            },
        ))
        .with_children(|picture| {
            picture
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px((WAIT.x - TRACK) / 2.0),
                        bottom: px(-14),
                        width: px(TRACK),
                        height: px(4),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(style.livery.lift),
                ))
                .with_child((
                    Runner,
                    Node {
                        position_type: PositionType::Absolute,
                        width: percent(30),
                        height: percent(100),
                        ..default()
                    },
                    BackgroundColor(style.livery.stripe),
                ));
        });
}

/// Where the middle of the ship goes, from -1 to 1 up the window: above the notes, if the
/// page has any.
fn stage_height(page: Page) -> f32 {
    match page {
        Page::Home => 0.14,
        Page::Training | Page::Campaign | Page::Settings => 0.0,
        Page::Online
        | Page::Operations(_)
        | Page::Survival
        | Page::Custom
        | Page::Career
        | Page::Munitions(_)
        | Page::Tree(_) => 0.42,
    }
}

fn clear_stage(
    page: Res<Page>,
    journey: Res<Journey>,
    stage: Res<OnStage>,
    yard: Res<Shipyard>,
    mut displays: Query<&mut Visibility, With<Display>>,
) {
    // The camera already looks for the next ship: the previous one would be out of scale.
    let stale = !yard.classes.contains_key(&stage.0);
    for mut visibility in &mut displays {
        visibility.set_if_neq(if stale || is_crowded(*page, &journey) {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

/// Keeps the whole ship in the space the plate leaves free.
fn orbit(
    stage: Res<OnStage>,
    page: Res<Page>,
    table: Res<Turntable>,
    scale: Res<UiScale>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&mut Transform, &mut Projection), With<MainCamera>>,
) {
    const FOV: f32 = 0.80;
    let (mut transform, mut projection) = camera.into_inner();
    let Projection::Perspective(lens) = &mut *projection else {
        return;
    };
    lens.fov = FOV;
    let length = spec(stage.0).length as f32;
    let taken = (plate_width(*page) * scale.0 / window.width().max(1.0)).clamp(0.0, 0.72);
    // Half of the view, at a distance of one, that is left for the ship.
    let half = (FOV / 2.0).tan();
    let room = half * lens.aspect_ratio * (1.0 - taken);
    // The near end of a ship turned towards the camera needs more than its length.
    let distance = length * (0.50 / room + 0.42) * table.zoom;
    let up = stage_height(*page);
    let eye = Quat::from_rotation_y(table.yaw) * Quat::from_rotation_x(-table.pitch) * Vec3::Z;
    *transform = Transform::from_translation(eye * distance).looking_at(Vec3::ZERO, Vec3::Y);
    let shift = transform.left() * half * distance * lens.aspect_ratio * taken
        + transform.down() * half * distance * up;
    transform.translation += shift;
}
