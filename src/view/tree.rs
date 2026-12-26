//! The technology trees: five lines of eight ships for each nation. One page serves both to
//! research ships and to pick one for a battle.

use super::game::{MAX_SHIPS, Mode, Setup};
use super::glyphs::{Glyph, of_branch};
use super::menu::{Page, page_title_to, plate_width};
use super::portraits::{Portrait, Portraits, ask_portraits, hang_portraits};
use super::sheet::{self, ROMAN};
use super::ui::{BAD, GOOD, Style, TEXT, Tone, WARN, clickable, column, row};
use crate::career::{COLUMNS, Career, FILE, Gate, parents};
use crate::sim::spec::{Faction, ShipClass, spec};
use crate::store;
use bevy::image::TRANSPARENT_IMAGE_HANDLE;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};
use bevy::window::PrimaryWindow;

/// Why the tree was opened, and where to go afterwards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Errand {
    #[default]
    Browse,
    Career,
    Operations(usize),
    Survival,
    Custom,
    /// Adding ships to the fleets of a custom battle.
    Fleet,
    Online,
}

impl Errand {
    /// Only what was researched, or anything at all.
    pub fn is_free(self, open_room: bool) -> bool {
        match self {
            Self::Custom | Self::Fleet => true,
            Self::Online => open_room,
            Self::Browse | Self::Career | Self::Operations(_) | Self::Survival => false,
        }
    }

    pub fn origin(self) -> Page {
        match self {
            Self::Browse => Page::Home,
            Self::Career => Page::Career,
            Self::Operations(index) => Page::Operations(index),
            Self::Survival => Page::Survival,
            Self::Custom | Self::Fleet => Page::Custom,
            Self::Online => Page::Online,
        }
    }

    /// Battle being prepared, for whoever waits in the room.
    pub fn mode(self) -> Option<Mode> {
        match self {
            Self::Career => Some(Mode::Career),
            Self::Operations(index) => Some(Mode::Operation(index)),
            Self::Survival => Some(Mode::Survival),
            Self::Custom | Self::Fleet => Some(Mode::Custom),
            Self::Browse | Self::Online => None,
        }
    }
}

#[derive(Resource)]
pub struct Progress(pub Career);

impl Progress {
    pub fn store(&self) {
        if let Err(error) = store::save(FILE, &self.0) {
            warn!("career not saved: {error}");
        }
    }
}

/// Ship used the last time the game was open.
pub fn last_ship() -> ShipClass {
    store::load::<Career>(FILE).unwrap_or_default().ship
}

/// Ship being looked at on the tree. It only becomes ours when asked to.
#[derive(Resource)]
pub struct Browsing(pub ShipClass);

/// Where the tree ends and the ship on display begins, from the left of the window.
fn viewer(scale: &UiScale) -> f32 {
    plate_width(Page::Tree(Errand::Browse)) * scale.0
}

/// How the ship on display is being held.
#[derive(Resource)]
pub struct Turntable {
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
    /// Seconds since somebody last touched it; it turns by itself when left alone.
    pub idle: f32,
    /// The drag began over the ship, not over a button.
    held: bool,
}

impl Default for Turntable {
    fn default() -> Self {
        Self {
            yaw: 2.35,
            pitch: 0.30,
            zoom: 1.0,
            idle: f32::INFINITY,
            held: false,
        }
    }
}

fn spin(
    time: Res<Time>,
    page: Res<Page>,
    window: Single<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    wheel: Res<AccumulatedMouseScroll>,
    scale: Res<UiScale>,
    browsing: Res<Browsing>,
    buttons: Query<&Hovered>,
    mut shown: Local<Option<ShipClass>>,
    mut table: ResMut<Turntable>,
) {
    if *shown != Some(browsing.0) {
        *shown = Some(browsing.0);
        table.zoom = 1.0;
    }
    table.idle += time.delta_secs();
    if table.idle > 2.5 {
        table.yaw += time.delta_secs() * 0.07;
    }
    if !matches!(*page, Page::Tree(_)) {
        table.pitch = 0.30;
        table.zoom = 1.0;
        table.held = false;
        return;
    }
    let over = window
        .cursor_position()
        .is_some_and(|at| at.x > viewer(&scale));
    if mouse.just_pressed(MouseButton::Left) {
        table.held = over && !buttons.iter().any(Hovered::get);
    }
    if !mouse.pressed(MouseButton::Left) {
        table.held = false;
    }
    if table.held && motion.delta != Vec2::ZERO {
        table.yaw -= motion.delta.x * 0.008;
        table.pitch = (table.pitch + motion.delta.y * 0.006).clamp(-1.35, 1.35);
        table.idle = 0.0;
    }
    if over && wheel.delta.y != 0.0 {
        let turn = wheel.delta.y.clamp(-3.0, 3.0);
        table.zoom = (table.zoom * 0.88f32.powf(turn)).clamp(0.32, 1.6);
        table.idle = 0.0;
    }
}

/// Ship on display behind the menu.
#[derive(Resource, PartialEq, Eq)]
pub struct OnStage(pub ShipClass);

/// A ship on the tree.
#[derive(Component)]
struct Cell {
    gate: Gate,
    chosen: bool,
}

/// The tree, when it is taller than the window.
#[derive(Component)]
struct Scroll;

/// How far down the tree was, so choosing a ship does not jump back to the top.
#[derive(Resource, Default)]
pub struct Depth(pub f32);

pub struct TreePlugin;

impl Plugin for TreePlugin {
    fn build(&self, app: &mut App) {
        let first = app
            .world()
            .get_resource::<Setup>()
            .map_or(ShipClass::Gibraltar, |setup| setup.player);
        app.insert_resource(Progress(store::load::<Career>(FILE).unwrap_or_default()))
            .insert_resource(Browsing(first))
            .insert_resource(OnStage(first))
            .init_resource::<Portraits>()
            .init_resource::<Depth>()
            .init_resource::<Turntable>()
            .add_systems(
                PreUpdate,
                (follow_choice, set_stage)
                    .chain()
                    .run_if(in_state(super::game::Screen::Menu)),
            )
            .add_systems(
                Update,
                (light_cells, turn_wheel, spin).run_if(in_state(super::game::Screen::Menu)),
            )
            .add_systems(Update, (hang_portraits, ask_portraits));
    }
}

/// Opening the tree starts at the ship in use.
fn follow_choice(
    page: Res<Page>,
    setup: Res<Setup>,
    mut browsing: ResMut<Browsing>,
    mut was_open: Local<bool>,
) {
    let open = matches!(*page, Page::Tree(_));
    if open && !*was_open && !matches!(*page, Page::Tree(Errand::Fleet)) {
        browsing.0 = setup.player;
    }
    *was_open = open;
}

fn set_stage(
    page: Res<Page>,
    setup: Res<Setup>,
    browsing: Res<Browsing>,
    mut stage: ResMut<OnStage>,
) {
    let class = if matches!(*page, Page::Tree(_)) {
        browsing.0
    } else {
        setup.player
    };
    stage.set_if_neq(OnStage(class));
}

pub fn spawn_page(
    page: &mut ChildSpawnerCommands,
    f: &Style,
    career: &Career,
    setup: &Setup,
    browsing: ShipClass,
    errand: Errand,
    open_room: bool,
    portraits: &Portraits,
    scroll: f32,
) {
    let free = errand.is_free(open_room);
    let title = match errand {
        Errand::Browse => "Árvore de tecnologia",
        Errand::Fleet => "Adicionar naves",
        _ => "Escolher nave",
    };
    page.spawn(Node {
        width: percent(100),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        ..default()
    })
    .with_children(|line| {
        page_title_to(line, f, title, errand.origin());
        line.spawn(row(2.0))
            .with_children(|tabs| spawn_nations(tabs, f, career, browsing.faction(), free));
    });
    page.spawn((
        Scroll,
        ScrollPosition(Vec2::new(0.0, scroll)),
        Node {
            flex_direction: FlexDirection::Column,
            overflow: Overflow::scroll_y(),
            flex_grow: 1.0,
            min_height: px(0),
            ..default()
        },
    ))
    .with_children(|tree| {
        spawn_columns(tree, f, portraits, career, setup, browsing, errand, free);
    });
}

fn spawn_nations(
    tabs: &mut ChildSpawnerCommands,
    f: &Style,
    career: &Career,
    nation: Faction,
    free: bool,
) {
    for faction in Faction::ALL {
        let tone = if faction == nation {
            Tone::Chosen
        } else {
            Tone::Plain
        };
        tabs.spawn((
            clickable(
                tone,
                Node {
                    height: px(52),
                    padding: UiRect::horizontal(px(12)),
                    column_gap: px(12),
                    ..default()
                },
            ),
            observe(
                move |_: On<Activate>, mut browsing: ResMut<Browsing>, mut page: ResMut<Page>| {
                    browsing.0 = crate::career::first_ship(faction);
                    page.set_changed();
                },
            ),
        ))
        .with_children(|tab| {
            tab.spawn(f.flag(faction, 54.0));
            if !free {
                tab.spawn(f.glyph(Glyph::Research, 18.0, f.ink(tone)));
                tab.spawn(f.bold(&career.research(faction).to_string(), 22.0, f.ink(tone)));
            }
        });
    }
}

const RANK: f32 = 40.0;
const CARD: Vec2 = Vec2::new(190.0, 90.0);
/// Space between a ship and the next one down, where the line runs.
const STEM: f32 = 18.0;
const GAP: f32 = 10.0;

/// Line from a ship to one it leads to, straight down or with a bend halfway.
fn spawn_link(stems: &mut ChildSpawnerCommands, from: usize, to: usize, color: Color, open: bool) {
    const THICK: f32 = 4.0;
    let center = |column: usize| RANK + GAP + column as f32 * (CARD.x + GAP) + CARD.x / 2.0;
    let mut bar = |left: f32, top: f32, width: f32, height: f32| {
        stems.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(left),
                top: px(top),
                width: px(width),
                height: px(height),
                ..default()
            },
            BackgroundColor(color),
            // Open ways are drawn over closed ones where they share a stretch.
            ZIndex(i32::from(open)),
        ));
    };
    // Offshoots leave and arrive beside the straight line, not on top of it.
    let aside = (to as f32 - from as f32) * 16.0;
    let (start, end) = (center(from) + aside, center(to) - aside);
    if from == to {
        bar(start - THICK / 2.0, 0.0, THICK, STEM);
        return;
    }
    let bend = STEM / 2.0 - THICK / 2.0;
    bar(start - THICK / 2.0, 0.0, THICK, bend);
    bar(
        start.min(end) - THICK / 2.0,
        bend,
        (end - start).abs() + THICK,
        THICK,
    );
    bar(end - THICK / 2.0, bend, THICK, STEM - bend);
}

/// The tree itself: a column for each line, going down from the first rank to the last.
fn spawn_columns(
    tree: &mut ChildSpawnerCommands,
    f: &Style,
    portraits: &Portraits,
    career: &Career,
    setup: &Setup,
    browsing: ShipClass,
    errand: Errand,
    free: bool,
) {
    let lines = ShipClass::tree(browsing.faction());
    tree.spawn(Node {
        margin: UiRect::bottom(px(8)),
        ..row(GAP)
    })
    .with_children(|heads| {
        heads.spawn(Node {
            width: px(RANK),
            ..default()
        });
        for branch in COLUMNS {
            let tint = if browsing.branch() == branch {
                f.livery.stripe
            } else {
                f.livery.pale
            };
            heads
                .spawn(Node {
                    width: px(CARD.x),
                    ..row(8.0)
                })
                .with_children(|head| {
                    head.spawn(f.glyph(of_branch(branch), 22.0, tint));
                    head.spawn(f.bold(branch.name(), 22.0, tint));
                });
        }
    });
    for (step, rank) in ROMAN.into_iter().enumerate() {
        if step > 0 {
            tree.spawn(Node {
                width: percent(100),
                height: px(STEM),
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(|stems| {
                for (column, branch) in COLUMNS.into_iter().enumerate() {
                    for parent in parents(lines[branch as usize][step]) {
                        let from = COLUMNS.iter().position(|line| *line == parent.branch());
                        let open = free || career.owns(parent);
                        let color = if open { f.livery.stripe } else { f.livery.lift };
                        spawn_link(stems, from.unwrap_or(column), column, color, open);
                    }
                }
            });
        }
        tree.spawn(Node {
            flex_shrink: 0.0,
            ..row(GAP)
        })
        .with_children(|cards| {
            cards
                .spawn(Node {
                    width: px(RANK),
                    justify_content: JustifyContent::Center,
                    ..default()
                })
                .with_child(f.title(rank, 26.0, f.livery.soft));
            for branch in COLUMNS {
                let class = lines[branch as usize][step];
                let count = if errand == Errand::Fleet {
                    setup.count(class)
                } else {
                    0
                };
                spawn_card(
                    cards,
                    f,
                    portraits,
                    career,
                    class,
                    class == browsing,
                    free,
                    count,
                );
            }
        });
    }
}

fn spawn_card(
    cards: &mut ChildSpawnerCommands,
    f: &Style,
    portraits: &Portraits,
    career: &Career,
    class: ShipClass,
    chosen: bool,
    free: bool,
    count: usize,
) {
    let gate = if free {
        Gate::Owned
    } else {
        career.gate(class)
    };
    let paint = &f.livery;
    // Ships still out of reach stay in the shadows.
    let (tint, light) = match gate {
        _ if chosen => (f.ink(Tone::Chosen), Color::WHITE),
        Gate::Owned => (paint.pale, Color::WHITE),
        Gate::Open(_) | Gate::Short(..) => (paint.pale, Color::srgba(0.75, 0.80, 0.88, 0.85)),
        Gate::Behind => (paint.soft, Color::srgba(0.5, 0.56, 0.64, 0.5)),
    };
    let note = match gate {
        _ if count > 0 => Some((Glyph::Follow, count.to_string())),
        Gate::Owned if free => None,
        Gate::Owned => Some((Glyph::Check, String::new())),
        Gate::Open(price) | Gate::Short(price, _) => Some((Glyph::Research, price.to_string())),
        Gate::Behind => Some((Glyph::Lock, Career::price(class).to_string())),
    };
    // A ship that can be researched right now wears the bright band.
    let ready = matches!(gate, Gate::Open(_)) || count > 0;
    cards
        .spawn((
            Cell { gate, chosen },
            Button,
            Hovered::default(),
            Node {
                width: px(CARD.x),
                height: px(CARD.y),
                border: UiRect::all(px(if ready { 3.0 } else { 0.0 })),
                overflow: Overflow::clip(),
                ..default()
            },
            BorderColor::all(paint.stripe),
            BackgroundColor(paint.field),
            observe(
                move |_: On<Activate>, mut browsing: ResMut<Browsing>, mut page: ResMut<Page>| {
                    browsing.0 = class;
                    page.set_changed();
                },
            ),
        ))
        .with_children(|card| {
            let corner = |left: Val, right: Val, top: Val, bottom: Val| Node {
                position_type: PositionType::Absolute,
                left,
                right,
                top,
                bottom,
                ..row(4.0)
            };
            card.spawn((
                Portrait(class),
                ImageNode {
                    image: portraits.get(class).unwrap_or(TRANSPARENT_IMAGE_HANDLE),
                    color: light,
                    ..default()
                },
                Node {
                    width: px(180),
                    height: px(72),
                    ..corner(px(2), Val::Auto, px(12), Val::Auto)
                },
            ));
            card.spawn(corner(px(8), Val::Auto, px(3), Val::Auto))
                .with_child(f.bold(spec(class).name, 19.0, tint));
            if let Some((glyph, words)) = note {
                card.spawn(corner(Val::Auto, px(7), Val::Auto, px(3)))
                    .with_children(|line| {
                        line.spawn(f.glyph(glyph, 14.0, tint));
                        if !words.is_empty() {
                            line.spawn(f.bold(&words, 17.0, tint));
                        }
                    });
            }
        });
}

fn turn_wheel(
    wheel: Res<AccumulatedMouseScroll>,
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    mut depth: ResMut<Depth>,
    tree: Option<Single<(&mut ScrollPosition, &ComputedNode), With<Scroll>>>,
) {
    let Some(tree) = tree else {
        return;
    };
    if window
        .cursor_position()
        .is_none_or(|at| at.x > viewer(&scale))
    {
        // The wheel belongs to the ship there.
        return;
    }
    let (mut position, node) = tree.into_inner();
    let room = (node.content_size.y - node.size.y).max(0.0) * node.inverse_scale_factor;
    let step = match wheel.unit {
        MouseScrollUnit::Line => 60.0,
        MouseScrollUnit::Pixel => 1.0,
    };
    let goal = (position.y - wheel.delta.y * step).clamp(0.0, room);
    if (goal - position.y).abs() > 0.1 {
        position.y = goal;
        depth.0 = goal;
    }
}

fn light_cells(style: Res<Style>, mut cells: Query<(&Cell, &Hovered, &mut BackgroundColor)>) {
    let paint = &style.livery;
    for (cell, hovered, mut fill) in &mut cells {
        let color = if cell.chosen {
            paint.pale
        } else if hovered.get() {
            paint.lift.lighter(0.08)
        } else if matches!(cell.gate, Gate::Owned) {
            paint.lift
        } else {
            paint.deep
        };
        fill.set_if_neq(BackgroundColor(color));
    }
}

/// Notes on the ship being looked at, beside the tree, and what can be done about it.
pub fn spawn_notes(
    root: &mut ChildSpawnerCommands,
    f: &Style,
    career: &Career,
    setup: &Setup,
    class: ShipClass,
    errand: Errand,
    open_room: bool,
) {
    const WIDTH: f32 = 730.0;
    let free = errand.is_free(open_room);
    root.spawn(Node {
        position_type: PositionType::Absolute,
        right: px(28),
        bottom: px(34),
        width: px(WIDTH),
        ..column(14.0)
    })
    .with_children(|notes| {
        sheet::spawn_name(notes, f, class);
        sheet::spawn_details(notes, f, class, WIDTH);
        notes
            .spawn(Node {
                height: px(52),
                ..row(14.0)
            })
            .with_children(|line| spawn_deed(line, f, career, setup, class, errand, free));
    });
}

/// What can be done with the ship being looked at.
fn spawn_deed(
    line: &mut ChildSpawnerCommands,
    f: &Style,
    career: &Career,
    setup: &Setup,
    class: ShipClass,
    errand: Errand,
    free: bool,
) {
    if errand == Errand::Fleet {
        spawn_counter(line, f, setup, class);
        return;
    }
    let gate = if free {
        Gate::Owned
    } else {
        career.gate(class)
    };
    match gate {
        Gate::Owned if errand == Errand::Browse && setup.player == class => {
            line.spawn(f.glyph(Glyph::Check, 24.0, GOOD));
            line.spawn(f.bold("Sua nave", 22.0, GOOD));
        }
        Gate::Owned => {
            line.spawn((
                f.action(Tone::Primary, None, "Usar esta nave", None),
                observe(
                    move |_: On<Activate>,
                          mut setup: ResMut<Setup>,
                          mut progress: ResMut<Progress>,
                          mut page: ResMut<Page>| {
                        setup.player = class;
                        progress.0.ship = class;
                        progress.store();
                        if errand == Errand::Browse {
                            page.set_changed();
                        } else {
                            *page = errand.origin();
                        }
                    },
                ),
            ));
        }
        Gate::Open(price) => {
            let label = format!("Pesquisar por {price}");
            line.spawn((
                f.action(Tone::Primary, Some(Glyph::Research), &label, None),
                observe(
                    move |_: On<Activate>,
                          mut progress: ResMut<Progress>,
                          mut page: ResMut<Page>| {
                        if progress.0.develop(class) {
                            progress.store();
                            page.set_changed();
                        }
                    },
                ),
            ));
        }
        Gate::Short(_, missing) => {
            line.spawn(f.glyph(Glyph::Research, 24.0, WARN));
            line.spawn(f.bold(&format!("Faltam {missing} de pesquisa"), 22.0, WARN));
        }
        Gate::Behind => {
            let names: Vec<&str> = parents(class).iter().map(|c| spec(*c).name).collect();
            line.spawn(f.glyph(Glyph::Lock, 24.0, WARN));
            line.spawn(f.bold(
                &format!("Pesquise antes: {}", names.join(" ou ")),
                22.0,
                WARN,
            ));
        }
    }
}

fn spawn_counter(line: &mut ChildSpawnerCommands, f: &Style, setup: &Setup, class: ShipClass) {
    let button = |tone: Tone, glyph: Glyph, change: i8| {
        (
            clickable(
                tone,
                Node {
                    width: px(64),
                    height: px(52),
                    ..default()
                },
            ),
            children![f.glyph(glyph, 24.0, f.ink(tone))],
            observe(
                move |_: On<Activate>, mut setup: ResMut<Setup>, mut page: ResMut<Page>| {
                    setup.change_count(class, change);
                    page.set_changed();
                },
            ),
        )
    };
    line.spawn(button(Tone::Plain, Glyph::Minus, -1));
    line.spawn((
        Node {
            width: px(44),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![f.title(&setup.count(class).to_string(), 40.0, TEXT)],
    ));
    line.spawn(button(Tone::Primary, Glyph::Plus, 1));
    let full = setup.total() >= MAX_SHIPS;
    line.spawn(f.bold(
        &format!("{}/{MAX_SHIPS} na batalha", setup.total()),
        20.0,
        if full { BAD } else { TEXT },
    ));
}
