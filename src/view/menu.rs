//! Main menu: a painted plate with the choices, and the ship in use beside it.

use super::camera::MainCamera;
use super::campaign::Journey;
use super::game::{MAX_SHIPS, Mode, Plan, Screen, Setup, launch};
use super::glyphs::{self, Glyph};
use super::lessons::LESSONS;
use super::munitions::{self, Bench, spawn_opener};
use super::muster::{self, Rolled};
use super::online::Online;
use super::quantity::{self, Typing};
use super::records::Records;
use super::settings::spawn_form;
use super::sheet;
use super::ships::{Shipyard, spawn_display};
use super::tree::{Browsing, Depth, Errand, OnStage, Progress, Turntable};
use super::ui::{Drawing, Style, Tone, WARN, clickable, column, meter, row, tone_of};
use super::vistas::SIZE as VIEW;
use super::world::Palette;
use crate::campaign::{Phase, SECTORS};
use crate::sim::field::Place;
use crate::sim::fit::Fit;
use crate::sim::scenario::OPERATIONS;
use crate::sim::spec::{Faction, ShipClass, spec};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};
use bevy::window::PrimaryWindow;

#[derive(Component)]
struct Display;

#[derive(Clone, Copy, PartialEq)]
enum Choice {
    Skill(u8),
    Place(Place),
    Distance(u8),
    Duel,
    /// Whom a duel or two squadrons are set up against.
    Rival(Faction),
    /// Fleets of equal size: this many nations, and this many ships in all.
    Even(usize, usize),
    Rocks(u8),
    Operation(usize),
}

/// Totals offered for two and for three nations. The first one is where each mode starts.
const TOTALS: [(usize, [usize; 5]); 2] = [(2, [8, 16, 32, 48, 64]), (3, [9, 18, 30, 48, 63])];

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
    /// What a shot does to the ship picked on the tree.
    Analysis(Errand),
    /// Which key does what.
    Keys,
}

/// Every page is painted on the same plate, with the same margins, so nothing moves when
/// one gives way to another. The first page and the campaign map are the exceptions.
pub const PLATE_WIDTH: f32 = 1122.0;
const MARGIN: Vec2 = Vec2::new(48.0, 36.0);
/// Width left for what a page shows.
pub const CONTENT: f32 = PLATE_WIDTH - 2.0 * MARGIN.x;

/// Width of the painted plate on a page, at the usual size of the interface.
fn plate_width(page: Page) -> f32 {
    match page {
        Page::Home => HOME,
        Page::Munitions(_) => super::workshop::COLUMN,
        _ => PLATE_WIDTH,
    }
}

impl Page {
    /// Pages reached by `numbered`.
    pub const COUNT: usize = 13;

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
            11 => Self::Analysis(Errand::Browse),
            12 => Self::Keys,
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
            .init_resource::<Rolled>()
            .init_resource::<Page>()
            .init_resource::<Typing>()
            .init_resource::<super::workshop::Aiming>()
            .add_systems(
                Update,
                (
                    show_page.in_set(Drawing::Build),
                    (await_ship, show_ship, clear_stage).chain(),
                    orbit,
                    (
                        (
                            // Nothing else starts while there is a battle to go back to.
                            start_keys.run_if(not(resource_exists::<super::rescue::Pending>)),
                            quantity::type_digits,
                        )
                            .chain()
                            .before(show_page),
                        quantity::show_digits.in_set(Drawing::Fill),
                    ),
                    munitions::fill_magazines.before(start_keys),
                    super::workshop::try_on,
                    super::workshop::point_out.after(orbit),
                    super::workshop::refresh_sheet.in_set(Drawing::Fill),
                    (muster::roll, muster::show_thumbs).chain(),
                )
                    .run_if(in_state(Screen::Menu)),
            );
    }
}

fn is_chosen(setup: &Setup, choice: Choice) -> bool {
    let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
    match choice {
        Choice::Skill(level) => near(setup.skill, SKILLS[usize::from(level)].1),
        Choice::Place(place) => setup.place == place,
        Choice::Distance(step) => near(setup.distance, DISTANCES[usize::from(step)].1),
        Choice::Rocks(step) => setup.rocks == ROCKS[usize::from(step)].1,
        Choice::Even(nations, total) => setup.is_even(nations) && setup.total() == total,
        Choice::Duel => setup.is_even(2) && setup.total() == 2,
        Choice::Rival(nation) => setup.rival() == nation,
        Choice::Operation(_) => false,
    }
}

fn apply(setup: &mut Setup, choice: Choice) {
    match choice {
        Choice::Skill(level) => setup.skill = SKILLS[usize::from(level)].1,
        Choice::Place(place) => setup.place = place,
        Choice::Distance(step) => setup.distance = DISTANCES[usize::from(step)].1,
        Choice::Rocks(step) => setup.rocks = ROCKS[usize::from(step)].1,
        Choice::Operation(_) => {}
        Choice::Duel => setup.apply_duel(),
        Choice::Rival(nation) => setup.face(nation),
        Choice::Even(nations, total) => setup.apply_even(nations, total),
    }
}

/// Button that sets something about the battle and redraws the page.
fn option(choice: Choice, chosen: bool, node: Node) -> impl Bundle {
    let tone = tone_of(chosen);
    (
        clickable(tone, node),
        observe(
            move |_: On<Activate>,
                  mut setup: ResMut<Setup>,
                  mut progress: ResMut<Progress>,
                  mut page: ResMut<Page>| {
                apply(&mut setup, choice);
                match choice {
                    Choice::Operation(index) => *page = Page::Operations(index),
                    Choice::Rival(nation) => {
                        progress.0.foe = nation;
                        progress.store();
                        page.set_changed();
                    }
                    _ => page.set_changed(),
                }
            },
        ),
    )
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
/// How the places are laid out: large ones in two lines, or all of them in one.
#[derive(Clone, Copy)]
enum Places {
    Grid,
    Row,
}

fn place_group(page: &mut ChildSpawnerCommands, f: &Style, setup: &Setup, layout: Places) {
    let (each, height, letters) = match layout {
        Places::Grid => (5.0, 124.0, 18.0),
        Places::Row => (10.0, 60.0, 18.0),
    };
    let width = (CONTENT - (each - 1.0) * 6.0) / each;
    // The view is twice as wide as it is tall; what does not fit is left out evenly.
    let shape = height / (width - 6.0);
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
                        width: px(width),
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
                                    width: px(width - 6.0),
                                    height: px(height),
                                    ..default()
                                },
                            ));
                            card.spawn(f.bold(place.name(), letters, f.ink(tone_of(chosen))));
                        });
                }
            });
        block.spawn(f.text(setup.place.description(), 18.0, f.livery.soft));
    });
}

fn goto(target: Page) -> impl Bundle {
    observe(move |_: On<Activate>, mut page: ResMut<Page>| *page = target)
}

/// Where the way back of a page leads. With a room open, the battles it can play belong to it.
fn way_back(page: Page, in_room: bool) -> Page {
    match page {
        Page::Tree(errand) => errand.origin(),
        Page::Analysis(errand) => Page::Tree(errand),
        Page::Munitions(bench) => bench.origin(),
        Page::Keys => Page::Settings,
        Page::Career | Page::Operations(_) | Page::Survival | Page::Custom | Page::Campaign
            if in_room =>
        {
            Page::Online
        }
        Page::Home
        | Page::Training
        | Page::Campaign
        | Page::Operations(_)
        | Page::Survival
        | Page::Custom
        | Page::Settings
        | Page::Online
        | Page::Career => Page::Home,
    }
}

/// Returns to where the page on screen came from.
pub fn go_back() -> impl Bundle {
    observe(
        |_: On<Activate>, online: Res<Online>, mut page: ResMut<Page>| {
            *page = way_back(*page, online.is_in_room());
        },
    )
}

/// Heading of every inner page, with the way back.
pub fn page_title(page: &mut ChildSpawnerCommands, f: &Style, title: &str) {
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
            go_back(),
        ));
        line.spawn(f.bold(title, 52.0, f.livery.pale));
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
        Mode::Career
        | Mode::Operation(_)
        | Mode::Survival
        | Mode::Campaign
        | Mode::Lesson(_)
        | Mode::Range => Ok(()),
    }
}

/// A sheet in the lower part of the page. The ship is shown in the middle of what it leaves
/// free above it.
#[derive(Component)]
pub struct Below;

/// Where the ship of a page is described. It hangs from the edge of the page and not from its
/// own contents, so it never covers what is beside it.
pub fn spawn_sheet<'a>(root: &'a mut ChildSpawnerCommands, f: &Style) -> EntityCommands<'a> {
    root.spawn((
        Below,
        Node {
            position_type: PositionType::Absolute,
            left: px(PLATE_WIDTH + 20.0),
            right: px(20),
            bottom: px(20),
            max_width: px(sheet::WIDTH + 80.0),
            padding: UiRect::axes(px(26), px(20)),
            overflow: Overflow::clip(),
            ..column(12.0)
        },
        f.plate(),
    ))
}

/// The ship on the first page, in the corner over the scene.
fn spawn_plaque<'a>(root: &'a mut ChildSpawnerCommands, f: &Style) -> EntityCommands<'a> {
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: px(20),
            bottom: px(20),
            padding: UiRect::axes(px(26), px(20)),
            ..column(12.0)
        },
        f.plate(),
    ))
}

/// One line of the first page.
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
        Some(campaign) if !matches!(campaign.phase, Phase::Won | Phase::Lost) => {
            format!("setor {} de {SECTORS}", campaign.sector)
        }
        Some(_) | None => String::new(),
    };
    let survival = match records.best_wave {
        0 => String::new(),
        wave => format!("onda {wave}"),
    };
    let owned: usize = Faction::ALL
        .iter()
        .map(|faction| progress.0.owned_of(*faction))
        .sum();
    vec![
        entry(Page::Career, Glyph::Career, "Carreira", String::new()),
        entry(Page::Campaign, Glyph::Campaign, "Campanha", campaign),
        entry(
            Page::Operations(0),
            Glyph::Operations,
            "Operações",
            format!("{} de {}", records.operations.len(), OPERATIONS.len()),
        ),
        entry(Page::Survival, Glyph::Survival, "Sobrevivência", survival),
        entry(Page::Custom, Glyph::Custom, "Batalha livre", String::new()),
        entry(Page::Online, Glyph::Online, "Com amigos", String::new()),
        entry(
            Page::Training,
            Glyph::Training,
            "Instrução",
            format!("{} de {}", records.lessons.len(), LESSONS.len()),
        ),
        entry(
            Page::Tree(Errand::Browse),
            Glyph::Tree,
            "Naves",
            format!("{owned} de {}", ShipClass::ALL.len()),
        ),
    ]
}

/// What to play next: the first lesson, then a voyage under way, then the career.
fn next_step(journey: &Journey, records: &Records) -> Page {
    let voyage = super::campaign::is_under_way(journey);
    if records.lessons.is_empty() {
        Page::Training
    } else if voyage {
        Page::Campaign
    } else {
        Page::Career
    }
}

/// Width of the column of the first page.
const HOME: f32 = 404.0;

fn spawn_home(
    page: &mut ChildSpawnerCommands,
    f: &Style,
    journey: &Journey,
    records: &Records,
    progress: &Progress,
) {
    const SIDE: f32 = 26.0;
    page.spawn((
        Node {
            margin: UiRect::new(px(SIDE), px(0), px(40), px(32)),
            ..default()
        },
        children![(
            row(16.0),
            children![f.badge(68.0), f.bold("Expansion", 54.0, f.livery.pale)]
        )],
    ));
    let first = next_step(journey, records);
    let mut list = entries(journey, records, progress);
    list.sort_by_key(|entry| entry.page != first);
    for entry in list {
        let main = entry.page == first;
        let (tone, height, size) = if main {
            (Tone::Primary, 72.0, 27.0)
        } else {
            (Tone::Quiet, 54.0, 24.0)
        };
        let ink = f.ink(tone);
        // The ships stand apart from the ways to play.
        let above = if matches!(entry.page, Page::Tree(_)) {
            26.0
        } else {
            0.0
        };
        page.spawn((
            clickable(
                tone,
                Node {
                    width: px(HOME),
                    height: px(height),
                    padding: UiRect::horizontal(px(SIDE)),
                    margin: UiRect::new(px(0), px(0), px(above), px(if main { 18.0 } else { 0.0 })),
                    column_gap: px(16),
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
            let soft = if main {
                ink.with_alpha(0.7)
            } else {
                f.livery.soft
            };
            line.spawn(f.text(&entry.standing, 18.0, soft));
        });
    }
    page.spawn(Node {
        flex_grow: 1.0,
        ..default()
    });
    page.spawn(Node {
        width: px(HOME),
        padding: UiRect::new(px(SIDE - 14.0), px(SIDE), px(0), px(20)),
        ..row(4.0)
    })
    .with_children(|line| {
        let node = || Node {
            height: px(48),
            padding: UiRect::horizontal(px(14)),
            column_gap: px(10),
            ..default()
        };
        line.spawn((clickable(Tone::Quiet, node()), goto(Page::Settings)))
            .with_children(|button| {
                button.spawn(f.glyph(Glyph::Settings, 20.0, f.livery.pale));
                button.spawn(f.bold("Configurações", 21.0, f.livery.pale));
            });
        line.spawn((
            clickable(Tone::Quiet, node()),
            observe(|_: On<Activate>, mut exit: MessageWriter<AppExit>| {
                exit.write(AppExit::Success);
            }),
        ))
        .with_children(|button| {
            button.spawn(f.glyph(Glyph::Exit, 20.0, f.livery.pale));
            button.spawn(f.bold("Sair", 21.0, f.livery.pale));
        });
        line.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        line.spawn(f.text(
            &crate::update::current_version().to_string(),
            18.0,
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
                                line.spawn(f.text(&format!("{time:.0} s"), 18.0, ink));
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
    place_group(page, f, setup, Places::Grid);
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
            line.spawn(f.glyph(Glyph::Trophy, 34.0, f.livery.mark));
            line.spawn(f.bold(&format!("Onda {}", records.best_wave), 40.0, f.livery.mark));
        });
    }
    place_group(page, f, setup, Places::Grid);
    skill_group(page, f, setup);
    spawn_foot(page, |line| {
        let ready = may_start(Mode::Survival, setup, progress);
        start_button(line, f, "Começar", Mode::Survival, ready);
    });
}

fn spawn_career(page: &mut ChildSpawnerCommands, f: &Style, setup: &Setup, progress: &Progress) {
    page_title(page, f, "Carreira");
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
                    f.livery.mark,
                    f.livery.deep,
                ));
                line.spawn((
                    Node {
                        width: px(64),
                        ..default()
                    },
                    children![f.bold(&format!("{owned}/{total}"), 20.0, f.livery.soft)],
                ));
                line.spawn(f.glyph(Glyph::Research, 22.0, f.livery.mark));
                line.spawn(f.bold(
                    &progress.0.research(faction).to_string(),
                    24.0,
                    f.livery.pale,
                ));
                if let Some((_, amount)) = progress.0.last.filter(|last| last.0 == faction) {
                    line.spawn(f.bold(&format!("+{amount}"), 20.0, f.livery.mark));
                }
            });
        }
    });
    place_group(page, f, setup, Places::Grid);
    spawn_foot(page, |line| {
        start_button(
            line,
            f,
            "Lutar",
            Mode::Career,
            may_start(Mode::Career, setup, progress),
        );
        // Where the research goes, and what winning is worth.
        line.spawn(f.flag(setup.faction(), 36.0));
        line.spawn(f.glyph(Glyph::Research, 22.0, f.livery.mark));
        line.spawn(f.bold("+50% com vitória", 20.0, f.livery.mark));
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
                    line.spawn(f.glyph(Glyph::Check, 28.0, f.livery.mark));
                }
            });
        }
    });
}

/// Ways to fill the fleets, and for the even ones how many ships there are in all.
fn spawn_modes(line: &mut ChildSpawnerCommands, f: &Style, setup: &Setup) {
    let node = |side: f32| Node {
        height: px(42),
        padding: UiRect::horizontal(px(side)),
        ..default()
    };
    let duel = is_chosen(setup, Choice::Duel);
    line.spawn(option(Choice::Duel, duel, node(18.0)))
        .with_child(f.bold("Duelo", 19.0, f.ink(tone_of(duel))));
    let current = TOTALS
        .into_iter()
        .find(|(nations, _)| !duel && setup.is_even(*nations));
    for ((nations, totals), label) in TOTALS.into_iter().zip(["Esquadras", "Três nações"]) {
        let chosen = current.is_some_and(|(even, _)| even == nations);
        // Going from one to the other keeps the size of the battle.
        let total = setup.total().max(totals[0]) / nations * nations;
        line.spawn(option(Choice::Even(nations, total), chosen, node(18.0)))
            .with_child(f.bold(label, 19.0, f.ink(tone_of(chosen))));
    }
    if duel || current.is_some_and(|(nations, _)| nations == 2) {
        spawn_rivals(line, f, setup);
    }
    let Some((nations, totals)) = current else {
        return;
    };
    let total = setup.total();
    line.spawn((
        Node {
            margin: UiRect::left(px(16)),
            ..default()
        },
        children![f.text("Naves", 18.0, f.livery.soft)],
    ));
    let size = quantity::Size {
        button: Vec2::new(42.0, 42.0),
        glyph: 14.0,
        field: 56.0,
        text: 24.0,
    };
    let step = |sign: i8| {
        let next = total.saturating_add_signed(isize::from(sign) * nations as isize);
        observe(
            move |_: On<Activate>, mut setup: ResMut<Setup>, mut page: ResMut<Page>| {
                setup.apply_even(nations, Setup::even_total(nations, next));
                page.set_changed();
            },
        )
    };
    quantity::spawn(line, f, total, size, step, move |world, wanted| {
        let mut setup = world.resource_mut::<Setup>();
        setup.apply_even(nations, Setup::even_total(nations, wanted));
        world.resource_mut::<Page>().set_changed();
    });
    line.spawn(Node {
        margin: UiRect::left(px(8)),
        ..row(2.0)
    })
    .with_children(|line| {
        for size in totals {
            let choice = Choice::Even(nations, size);
            let chosen = is_chosen(setup, choice);
            line.spawn(option(choice, chosen, node(13.0)))
                .with_child(f.bold(&size.to_string(), 19.0, f.ink(tone_of(chosen))));
        }
    });
}

/// The nation a duel or a pair of squadrons is fought against, by its flag.
fn spawn_rivals(line: &mut ChildSpawnerCommands, f: &Style, setup: &Setup) {
    line.spawn(Node {
        margin: UiRect::left(px(16)),
        ..row(2.0)
    })
    .with_children(|pick| {
        pick.spawn(Node {
            margin: UiRect::right(px(6)),
            ..default()
        })
        .with_child(f.text("Contra", 18.0, f.livery.soft));
        let foes = Faction::ALL.into_iter();
        for nation in foes.filter(|nation| *nation != setup.faction()) {
            let choice = Choice::Rival(nation);
            let node = Node {
                height: px(42),
                padding: UiRect::horizontal(px(9)),
                ..default()
            };
            pick.spawn(option(choice, is_chosen(setup, choice), node))
                .with_child(f.flag(nation, 42.0));
        }
    });
}

fn spawn_custom(
    page: &mut ChildSpawnerCommands,
    f: &Style,
    setup: &Setup,
    rolled: &Rolled,
    online: &Online,
) {
    page_title(page, f, "Batalha livre");
    page.spawn(row(6.0)).with_children(|line| {
        spawn_modes(line, f, setup);
    });
    super::online::spawn_sides(page, f, online, setup);
    muster::spawn(page, f, setup, rolled);
    place_group(page, f, setup, Places::Row);
    page.spawn(row(30.0)).with_children(|line| {
        skill_group(line, f, setup);
        let steps = [0u8, 1, 2].map(|i| (DISTANCES[usize::from(i)].0, Choice::Distance(i)));
        group(line, f, setup, "Distância", &steps);
        let rocks = [0u8, 1, 2].map(|i| (ROCKS[usize::from(i)].0, Choice::Rocks(i)));
        group(line, f, setup, "Obstáculos", &rocks);
    });
    spawn_foot(page, |line| {
        let ready = setup.problem().map_or(Ok(()), Err);
        // The even fleets already have their total at the top of the page.
        let by_hand = ready.is_ok() && !TOTALS.iter().any(|(nations, _)| setup.is_even(*nations));
        start_button(line, f, "Iniciar batalha", Mode::Custom, ready);
        if by_hand {
            line.spawn(f.bold(
                &format!("{}/{} naves", setup.total(), MAX_SHIPS),
                20.0,
                f.livery.soft,
            ));
        }
    });
}

/// The ship in use, in the corner beside the page.
fn spawn_ship_sheet(
    root: &mut ChildSpawnerCommands,
    f: &Style,
    (class, fit): (ShipClass, Fit),
    errand: Errand,
    full: bool,
) {
    let mut plate = if full {
        spawn_sheet(root, f)
    } else {
        spawn_plaque(root, f)
    };
    plate.with_children(|sheet| {
        sheet::spawn_name(sheet, f, class);
        if full {
            sheet::spawn_details(sheet, f, &fit.build(class), spec(class));
        } else {
            sheet::spawn_arms(sheet, f, &fit.build(class));
        }
        sheet
            .spawn(Node {
                margin: UiRect::top(px(6)),
                ..row(3.0)
            })
            .with_children(|line| {
                line.spawn((
                    f.action(Tone::Plain, Some(Glyph::Swap), "Trocar", None),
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
        | Page::Keys
        | Page::Online
        | Page::Tree(_)
        | Page::Analysis(_)
        | Page::Munitions(_) => None,
    }
}

/// Rebuilds the page whenever something about it changes.
pub fn show_page(
    mut commands: Commands,
    page: Res<Page>,
    style: Res<Style>,
    journey: Res<Journey>,
    records: Res<Records>,
    online: Res<Online>,
    setup: Res<Setup>,
    progress: Res<Progress>,
    browsing: Res<Browsing>,
    depth: Res<Depth>,
    opening: Res<super::campaign::Opening>,
    rolled: Res<Rolled>,
    (stand, slot): (Res<super::analysis::Stand>, Res<super::workshop::Slot>),
    keyboard: super::keys::Keyboard,
    roots: Query<Entity, With<MenuRoot>>,
) {
    if !page.is_changed() && !roots.is_empty() {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    let f = &*style;
    let wide = is_crowded(*page, &journey);
    let ours = (setup.player, progress.0.loadout(setup.player).fit);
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
                Page::Custom => spawn_custom(plate, f, &setup, &rolled, &online),
                Page::Settings => {
                    plate
                        .spawn(Node {
                            width: px(CONTENT),
                            justify_content: JustifyContent::SpaceBetween,
                            ..row(0.0)
                        })
                        .with_children(|head| {
                            page_title(head, f, "Configurações");
                            head.spawn((
                                f.action(Tone::Plain, Some(Glyph::Settings), "Teclas", None),
                                goto(Page::Keys),
                            ));
                        });
                    spawn_form(plate, f, CONTENT, 50.0);
                }
                Page::Keys => {
                    super::keys::spawn_page(plate, f, &keyboard.map, keyboard.waiting());
                }
                Page::Online => {
                    super::online::spawn_page(plate, f, &online, &setup, &progress);
                }
                Page::Career => spawn_career(plate, f, &setup, &progress),
                Page::Tree(errand) => {
                    let show = super::tree::Show {
                        career: &progress.0,
                        setup: &setup,
                        errand,
                        free: errand.is_free(online.is_open_choice()),
                    };
                    super::tree::spawn_page(plate, f, show, browsing.0, depth.0);
                }
                Page::Munitions(bench) => {
                    let class = bench.class(&setup, &browsing, &journey);
                    let loadout = bench.loadout(class, &progress, &journey);
                    let slot = slot.on(class);
                    super::workshop::spawn_column(plate, f, bench, class, &loadout, slot);
                }
                Page::Analysis(_) => {
                    super::analysis::spawn_page(plate, f, &stand);
                }
            });
            if wide && let Some(campaign) = &journey.0 {
                super::campaign::spawn_voyage(root, f, campaign);
            }
            if matches!(*page, Page::Analysis(_)) {
                super::analysis::spawn_results(root, f, browsing.0);
            }
            if let Page::Munitions(bench) = *page {
                let class = bench.class(&setup, &browsing, &journey);
                let loadout = bench.loadout(class, &progress, &journey);
                let slot = slot.on(class);
                if slot == super::workshop::Slot::Magazine {
                    munitions::spawn_magazine(root, f, bench, class, &loadout);
                } else {
                    super::workshop::spawn_leader(root, f, class, slot);
                    super::workshop::spawn_table(root, f, bench, class, &loadout, slot);
                    super::workshop::spawn_figures(root, f);
                }
            }
            if let Some(errand) = ship_errand(*page) {
                spawn_ship_sheet(root, f, ours, errand, *page != Page::Home);
            }
            match *page {
                Page::Tree(errand) => {
                    let show = super::tree::Show {
                        career: &progress.0,
                        setup: &setup,
                        errand,
                        free: errand.is_free(online.is_open_choice()),
                    };
                    super::tree::spawn_notes(root, f, show, browsing.0);
                }
                Page::Online if online.wants_own_ship() => {
                    spawn_ship_sheet(root, f, ours, Errand::Online, true);
                }
                _ => {}
            }
            if *page != Page::Online {
                super::online::spawn_banner(root, f, *page);
            }
        });
}

/// The squadron of a campaign needs the room the ship normally takes.
fn is_crowded(page: Page, journey: &Journey) -> bool {
    page == Page::Campaign && super::campaign::is_under_way(journey)
}

/// Sheet of metal the page is written on.
fn spawn_plate<'a>(
    root: &'a mut ChildSpawnerCommands,
    f: &Style,
    page: Page,
    wide: bool,
) -> EntityCommands<'a> {
    let width = px(if wide {
        super::campaign::PANEL
    } else {
        plate_width(page)
    });
    // The lines of these two go from edge to edge.
    let margin = if matches!(page, Page::Home | Page::Munitions(_)) {
        Vec2::ZERO
    } else if wide {
        Vec2::new(30.0, MARGIN.y)
    } else {
        MARGIN
    };
    root.spawn((
        Node {
            width,
            height: percent(100),
            padding: UiRect::axes(px(margin.x), px(margin.y)),
            overflow: Overflow::clip(),
            align_items: AlignItems::FlexStart,
            ..column(if margin == Vec2::ZERO { 0.0 } else { 18.0 })
        },
        f.plate(),
    ))
}

fn start_keys(
    keys: Res<ButtonInput<KeyCode>>,
    commands: Commands,
    setup: Res<Setup>,
    mut page: ResMut<Page>,
    mut auto: ResMut<AutoStart>,
    online: Res<Online>,
    typing: Res<Typing>,
    options: Res<super::Options>,
    progress: Res<Progress>,
    next: ResMut<NextState<Screen>>,
) {
    if let Some(mode) = auto.0.take() {
        let plan = Plan {
            fixed: options.seed,
            ..Plan::new(mode, &setup)
        };
        // A rehearsal is a battle as anybody would have it, only with idle hands.
        launch(commands, &plan, options.card.is_none(), next);
        return;
    }
    if online.is_typing() || typing.is_open() {
        return;
    }
    if keys.just_pressed(KeyCode::Escape) && *page != Page::Home {
        *page = way_back(*page, online.is_in_room());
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
        | Page::Keys
        | Page::Online
        | Page::Tree(_)
        | Page::Analysis(_)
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
    mut shown: Local<Option<OnStage>>,
) {
    if *shown == Some(*stage) && !displays.is_empty() {
        return;
    }
    let ship = stage.spec();
    if !yard.is_ready(&ship) {
        // Still being modelled; `await_ship` stands in for it.
        return;
    }
    *shown = Some(*stage);
    for display in &displays {
        commands.entity(display).despawn();
    }
    let root = spawn_display(&mut commands, &yard, &palette, &ship);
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
    let class = stage.class;
    let waiting = yard.hull(&stage.spec()).is_none() && !is_crowded(*page, &journey);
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
                    BackgroundColor(style.livery.mark),
                ));
        });
}

/// Where the middle of the ship goes on a page without a sheet, from -1 to 1 up the window.
fn stage_height(page: Page) -> f32 {
    if page == Page::Home { 0.20 } else { 0.0 }
}

fn clear_stage(
    page: Res<Page>,
    journey: Res<Journey>,
    stage: Res<OnStage>,
    yard: Res<Shipyard>,
    mut displays: Query<&mut Visibility, With<Display>>,
) {
    // The camera already looks for the next ship: the previous one would be out of scale.
    let stale = yard.hull(&stage.spec()).is_none();
    for mut visibility in &mut displays {
        let hidden = stale || is_crowded(*page, &journey) || super::analysis::is_open(*page);
        visibility.set_if_neq(if hidden {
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
    time: Res<Time>,
    sheets: Query<&ComputedNode, With<Below>>,
    mut height: Local<f32>,
    camera: Single<(&mut Transform, &mut Projection), With<MainCamera>>,
) {
    const FOV: f32 = 0.80;
    let (mut transform, mut projection) = camera.into_inner();
    let Projection::Perspective(lens) = &mut *projection else {
        return;
    };
    lens.fov = FOV;
    let length = spec(stage.class).length as f32;
    let share = |width: f32| (width * scale.0 / window.width().max(1.0)).clamp(0.0, 0.72);
    let left = share(plate_width(*page));
    // The figures of the workshop stand on the other side.
    let right = if matches!(*page, Page::Munitions(_)) {
        share(super::workshop::FIGURES)
    } else {
        0.0
    };
    // Half of the view, at a distance of one, that is left for the ship.
    let half = (FOV / 2.0).tan();
    let room = half * lens.aspect_ratio * (1.0 - left - right);
    // The near end of a ship turned towards the camera needs more than its length.
    let distance = length * (0.50 / room + 0.42) * table.zoom;
    // Share of the window under the ship. A sheet just written has no size for a frame.
    let under = sheets.iter().map(|node| node.size.y).fold(0.0, f32::max);
    let gaps = 40.0 * scale.0 * window.scale_factor();
    let wanted = if under > 0.0 {
        (under + gaps) / window.physical_height().max(1) as f32
    } else if sheets.is_empty() {
        stage_height(*page)
    } else {
        *height
    };
    *height += (wanted - *height) * (time.delta_secs() * 12.0).min(1.0);
    let up = *height;
    // Neither may the ship be taller than what is left above the sheet.
    let distance = distance.max(length * 0.24 / (half * (1.0 - up).max(0.2)));
    let eye = Quat::from_rotation_y(table.yaw) * Quat::from_rotation_x(-table.pitch) * Vec3::Z;
    *transform = Transform::from_translation(eye * distance).looking_at(Vec3::ZERO, Vec3::Y);
    let shift = transform.left() * half * distance * lens.aspect_ratio * (left - right)
        + transform.down() * half * distance * up;
    transform.translation += shift;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_battle_set_up_from_a_room_leads_back_to_it() {
        let shared = [
            Page::Custom,
            Page::Career,
            Page::Operations(2),
            Page::Survival,
            Page::Campaign,
        ];
        for page in shared {
            assert_eq!(way_back(page, true), Page::Online);
            assert_eq!(way_back(page, false), Page::Home);
        }
        // The room itself, and what has nothing to do with it, lead to the first page.
        for page in [Page::Online, Page::Training, Page::Settings] {
            assert_eq!(way_back(page, true), Page::Home);
        }
        assert_eq!(way_back(Page::Tree(Errand::Custom), true), Page::Custom);
    }
}
