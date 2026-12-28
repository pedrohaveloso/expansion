//! The technology trees, one board of ships and eras for each nation. One page serves both to
//! research ships and to pick one for a battle. What stands where is decided in `lineage`.

use super::game::{MAX_SHIPS, Mode, Setup};
use super::glyphs::{Glyph, of_branch};
use super::menu::{CONTENT, PLATE_WIDTH, Page, page_title_to, spawn_sheet};
use super::munitions::{Bench, spawn_opener};
use super::muster::spawn_count;
use super::portraits::CARD as PICTURE;
use super::quantity;
use super::sheet::{self, ROMAN};
use super::ui::{BAD, DIM, GOOD, Style, TEXT, Tone, WARN, clickable, row};
use super::vistas::SIZE as VIEW;
use crate::career::{Career, FILE, Gate};
use crate::lineage::{self, COLUMNS, Era, Place, ROWS, parents};
use crate::sim::field;
use crate::sim::fit::Fit;
use crate::sim::spec::{Faction, ShipClass, ShipSpec, spec};
use crate::store;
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
pub fn viewer(scale: &UiScale) -> f32 {
    PLATE_WIDTH * scale.0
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

impl Turntable {
    pub fn is_held(&self) -> bool {
        self.held
    }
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
    setup: Res<Setup>,
    buttons: Query<&Hovered>,
    mut shown: Local<Option<ShipClass>>,
    mut table: ResMut<Turntable>,
) {
    if *shown != Some(browsing.0) {
        *shown = Some(browsing.0);
        table.zoom = 1.0;
    }
    table.idle += time.delta_secs();
    if matches!(*page, Page::Home | Page::Campaign) {
        // The planet beside the ship, and a slow sway so the light moves on the hull.
        let sway = (time.elapsed_secs() * 0.13).sin() * 0.16;
        table.yaw = super::sky::planet_behind(setup.place) + 0.34 + sway;
    } else if table.idle > 2.5 {
        table.yaw += time.delta_secs() * 0.07;
    }
    if !matches!(
        *page,
        Page::Tree(_) | Page::Analysis(_) | Page::Munitions(_)
    ) {
        table.pitch = 0.30;
        table.zoom = 1.0;
        table.held = false;
        return;
    }
    let over = window.cursor_position().is_some_and(|at| match *page {
        // Between the column and the figures, above the table.
        Page::Munitions(_) => {
            let edge = super::workshop::COLUMN * scale.0;
            at.x > edge && at.x < window.width() - edge && at.y < window.height() * 0.46
        }
        _ => at.x > viewer(&scale),
    });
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

/// Ship on display behind the menu, with the parts chosen for it.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnStage {
    pub class: ShipClass,
    pub fit: Fit,
}

impl OnStage {
    pub fn spec(self) -> ShipSpec {
        self.fit.build(self.class)
    }
}

/// Parts tried on by pointing at them, until the pointer leaves.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tried(pub Option<Fit>);

/// A ship on the tree.
#[derive(Component)]
struct Cell {
    class: ShipClass,
    gate: Gate,
    chosen: bool,
}

/// Ship likely to be asked for next.
#[derive(Resource, Default, PartialEq, Eq)]
pub struct Anticipated(pub Option<ShipClass>);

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
            .insert_resource(OnStage {
                class: first,
                fit: Fit::default(),
            })
            .init_resource::<Tried>()
            .init_resource::<Depth>()
            .init_resource::<Anticipated>()
            .init_resource::<Turntable>()
            .add_systems(
                Update,
                (follow_choice, set_stage)
                    .chain()
                    .before(super::menu::show_page)
                    .run_if(in_state(super::game::Screen::Menu)),
            )
            .add_systems(
                Update,
                (light_cells, anticipate, turn_wheel, spin)
                    .run_if(in_state(super::game::Screen::Menu)),
            );
    }
}

/// Opening the tree starts at the ship in use.
fn follow_choice(
    page: Res<Page>,
    setup: Res<Setup>,
    mut browsing: ResMut<Browsing>,
    mut depth: ResMut<Depth>,
    mut was_open: Local<bool>,
) {
    // A ship's munitions are a detour: the tree is still where it was.
    let open = matches!(
        *page,
        Page::Tree(_) | Page::Analysis(_) | Page::Munitions(Bench::Tree(_))
    );
    if open && !*was_open {
        if !matches!(*page, Page::Tree(Errand::Fleet)) {
            browsing.0 = setup.player;
        }
        let row = lineage::place(browsing.0).map_or(0, |place| place.row);
        depth.0 = (top(browsing.0.faction(), row) - 170.0).max(0.0);
    }
    *was_open = open;
}

fn set_stage(
    page: Res<Page>,
    setup: Res<Setup>,
    browsing: Res<Browsing>,
    progress: Res<Progress>,
    journey: Res<super::campaign::Journey>,
    tried: Res<Tried>,
    mut stage: ResMut<OnStage>,
) {
    let class = match *page {
        Page::Munitions(bench) => bench.class(&setup, &browsing, &journey),
        Page::Tree(_) | Page::Analysis(_) => browsing.0,
        _ => setup.player,
    };
    let fit = match *page {
        Page::Munitions(bench) => tried
            .0
            .unwrap_or_else(|| bench.loadout(class, &progress, &journey).fit),
        _ => progress.0.loadout(class).fit,
    };
    stage.set_if_neq(OnStage { class, fit });
}

pub fn spawn_page(
    page: &mut ChildSpawnerCommands,
    f: &Style,
    career: &Career,
    setup: &Setup,
    browsing: ShipClass,
    errand: Errand,
    open_room: bool,
    scroll: f32,
) {
    let free = errand.is_free(open_room);
    let title = match errand {
        Errand::Browse => "Naves",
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
            width: px(CONTENT),
            flex_direction: FlexDirection::Column,
            overflow: Overflow::scroll_y(),
            flex_grow: 1.0,
            flex_basis: px(0),
            min_height: px(0),
            ..default()
        },
    ))
    .with_children(|tree| {
        spawn_board(tree, f, career, setup, browsing, errand, free);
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

const CARD: Vec2 = Vec2::new(138.0, 88.0);
/// From one column to the next.
const PITCH: f32 = (CONTENT - CARD.x) / (COLUMNS as f32 - 1.0);
/// Space under a row of ships, where the lines run.
const GAP: f32 = 26.0;
/// Heading of an era.
const HEAD: f32 = 50.0;

/// Where a row of ships begins, from the top of the board.
fn top(faction: Faction, row: usize) -> f32 {
    let heads = lineage::eras(faction)
        .iter()
        .filter(|era| era.row <= row)
        .count();
    heads as f32 * HEAD + row as f32 * (CARD.y + GAP)
}

fn left(column: usize) -> f32 {
    column as f32 * PITCH
}

/// The skies each nation fought under, era by era.
fn skies(faction: Faction) -> [field::Place; 5] {
    use field::Place::{Belt, Comet, Earth, Graveyard, Jupiter, Mars, Moon, Rings, Saturn, Venus};
    match faction {
        Faction::Earth => [Earth, Moon, Mars, Belt, Jupiter],
        Faction::Venus => [Venus, Moon, Comet, Mars, Saturn],
        Faction::Saturn => [Rings, Belt, Saturn, Graveyard, Jupiter],
    }
}

fn block(left: f32, top: f32, width: f32, height: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(left),
        top: px(top),
        width: px(width),
        height: px(height),
        ..default()
    }
}

/// The board of a nation: eras from the oldest down, and the ships of each with the lines
/// that tell what became of them.
fn spawn_board(
    tree: &mut ChildSpawnerCommands,
    f: &Style,
    career: &Career,
    setup: &Setup,
    browsing: ShipClass,
    errand: Errand,
    free: bool,
) {
    let faction = browsing.faction();
    let board = lineage::board(faction);
    tree.spawn(Node {
        width: px(CONTENT),
        height: px(top(faction, ROWS - 1) + CARD.y + 12.0),
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|sheet| {
        let eras = lineage::eras(faction);
        for (index, era) in eras.iter().enumerate() {
            let next = eras.get(index + 1).map_or(ROWS, |next| next.row);
            let from = top(faction, era.row) - HEAD;
            let until = top(faction, next - 1) + CARD.y + GAP * 0.4;
            spawn_era(sheet, f, *era, skies(faction)[index], from, until);
        }
        for place in board {
            for parent in place.parents {
                if let Some(parent) = lineage::place(*parent) {
                    let open = free || career.owns(parent.class);
                    spawn_link(sheet, f, parent, place, open, place.class == browsing);
                }
            }
        }
        for place in board {
            let class = place.class;
            let count = if errand == Errand::Fleet {
                setup.count(class)
            } else {
                0
            };
            spawn_card(sheet, f, career, place, class == browsing, free, count);
        }
    });
}

/// Band of an era: its sky, fading behind the ships, with its name and years on top.
fn spawn_era(
    sheet: &mut ChildSpawnerCommands,
    f: &Style,
    era: Era,
    sky: field::Place,
    from: f32,
    until: f32,
) {
    let paint = &f.livery;
    let height = until - from;
    // The view is twice as wide as it is tall; the band shows as much of it as fits.
    let shape = height / CONTENT;
    let tall = (VIEW.x * shape).min(VIEW.y);
    let wide = tall / shape;
    let rect = Rect::from_center_size(VIEW / 2.0, Vec2::new(wide, tall));
    sheet.spawn((
        ImageNode {
            image: f.place(sky),
            rect: Some(rect),
            color: Color::WHITE.with_alpha(0.30),
            ..default()
        },
        block(0.0, from, CONTENT, height),
        BackgroundColor(paint.deep),
    ));
    sheet
        .spawn((
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::horizontal(px(12)),
                ..block(0.0, from, CONTENT, HEAD - 12.0)
            },
            // Lines pass behind the name.
            ZIndex(3),
            BackgroundColor(paint.deep.with_alpha(0.92)),
        ))
        .with_children(|line| {
            line.spawn(f.bold(era.name, 25.0, paint.pale));
            line.spawn(f.bold(&format!("{} a {}", era.from, era.until), 19.0, paint.mark));
        });
}

/// Line from a ship to one it led to: down from the first, across in the gap under it, and
/// down the column of the second.
fn spawn_link(
    sheet: &mut ChildSpawnerCommands,
    f: &Style,
    from: &Place,
    to: &Place,
    open: bool,
    chosen: bool,
) {
    let faction = from.class.faction();
    let color = match (chosen, open) {
        (true, _) => f.livery.pale,
        (false, true) => f.livery.mark,
        (false, false) => f.livery.lift.lighter(0.06),
    };
    let thick = if chosen { 5.0 } else { 4.0 };
    let mut bar = |a: Vec2, b: Vec2| {
        let low = a.min(b) - thick / 2.0;
        let size = (a - b).abs() + thick;
        sheet.spawn((
            block(low.x, low.y, size.x, size.y),
            BackgroundColor(color),
            // Open ways are drawn over closed ones where they share a stretch.
            ZIndex(i32::from(open) + 2 * i32::from(chosen)),
        ));
    };
    // Offshoots leave and arrive beside the straight line, not on top of it.
    let shift = match to.column.cmp(&from.column) {
        std::cmp::Ordering::Less => -18.0,
        std::cmp::Ordering::Equal => 0.0,
        std::cmp::Ordering::Greater => 18.0,
    };
    let start = Vec2::new(
        left(from.column) + CARD.x / 2.0 + shift,
        top(faction, from.row) + CARD.y,
    );
    let end = Vec2::new(left(to.column) + CARD.x / 2.0 - shift, top(faction, to.row));
    if from.column == to.column {
        bar(start, end);
        return;
    }
    // Lines that share a gap take turns, by the column they come from.
    let bend = start.y + GAP * (0.28 + 0.44 * (from.column % 3) as f32 / 2.0);
    bar(start, Vec2::new(start.x, bend));
    bar(Vec2::new(start.x, bend), Vec2::new(end.x, bend));
    bar(Vec2::new(end.x, bend), end);
}

fn spawn_card(
    sheet: &mut ChildSpawnerCommands,
    f: &Style,
    career: &Career,
    place: &Place,
    chosen: bool,
    free: bool,
    count: usize,
) {
    let class = place.class;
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
        Gate::Open(_) | Gate::Short(..) => (paint.pale, Color::srgba(0.80, 0.84, 0.92, 0.9)),
        Gate::Behind => (paint.soft, Color::srgba(0.55, 0.60, 0.68, 0.6)),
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
    let node = block(
        left(place.column),
        top(class.faction(), place.row),
        CARD.x,
        CARD.y,
    );
    sheet
        .spawn((
            Cell {
                class,
                gate,
                chosen,
            },
            Button,
            Hovered::default(),
            ZIndex(4),
            Node {
                border: UiRect::all(px(if ready { 3.0 } else { 0.0 })),
                overflow: Overflow::clip(),
                ..node
            },
            BorderColor::all(paint.mark),
            BackgroundColor(paint.field),
            observe(
                move |_: On<Activate>, mut browsing: ResMut<Browsing>, mut page: ResMut<Page>| {
                    browsing.0 = class;
                    page.set_changed();
                },
            ),
        ))
        .with_children(|card| {
            let edge = if ready { 0.0 } else { 3.0 };
            let corner = |left: Val, right: Val, top: Val, bottom: Val| Node {
                position_type: PositionType::Absolute,
                left,
                right,
                top,
                bottom,
                ..row(4.0)
            };
            let width = CARD.x - 6.0;
            card.spawn((
                ImageNode {
                    image: f.ship(class),
                    color: light,
                    ..default()
                },
                Node {
                    width: px(width),
                    height: px(width * PICTURE.y as f32 / PICTURE.x as f32),
                    ..corner(px(edge), Val::Auto, px(edge + 16.0), Val::Auto)
                },
            ));
            card.spawn(corner(px(edge + 4.0), Val::Auto, px(edge - 1.0), Val::Auto))
                .with_child(f.bold(spec(class).name, 18.0, tint));
            card.spawn(corner(px(edge + 4.0), Val::Auto, Val::Auto, px(edge)))
                .with_children(|line| {
                    line.spawn(f.glyph(of_branch(class.branch()), 13.0, tint));
                    line.spawn(f.bold(ROMAN[class.rank() - 1], 18.0, tint));
                });
            if let Some((glyph, words)) = note {
                card.spawn(corner(Val::Auto, px(edge + 4.0), Val::Auto, px(edge)))
                    .with_children(|line| {
                        line.spawn(f.glyph(glyph, 13.0, tint));
                        if !words.is_empty() {
                            line.spawn(f.bold(&words, 18.0, tint));
                        }
                    });
            }
        });
}

/// Starts modelling the ship under the pointer, so it is ready by the time it is chosen.
fn anticipate(
    time: Res<Time>,
    cells: Query<(&Cell, &Hovered)>,
    mut resting: Local<Option<(ShipClass, f32)>>,
    mut next: ResMut<Anticipated>,
) {
    /// Seconds of rest that tell interest from passing by.
    const REST: f32 = 0.12;
    let under = cells
        .iter()
        .find(|(_, hovered)| hovered.get())
        .map(|(cell, _)| cell.class);
    let rested = match (*resting, under) {
        (Some((before, rest)), Some(class)) if before == class => rest + time.delta_secs(),
        _ => 0.0,
    };
    *resting = under.map(|class| (class, rested));
    let wanted = under.filter(|_| rested > REST);
    next.set_if_neq(Anticipated(wanted));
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
    let free = errand.is_free(open_room);
    spawn_sheet(root, f).with_children(|notes| {
        sheet::spawn_name(notes, f, class);
        if let Some(place) = lineage::place(class) {
            notes.spawn((
                Node {
                    width: px(sheet::WIDTH),
                    ..default()
                },
                children![f.paragraph(&format!("{}. {}", place.year, place.story), 18.0, DIM)],
            ));
        }
        let ship = career.loadout(class).fit.build(class);
        sheet::spawn_details(notes, f, &ship, spec(class));
        notes
            .spawn(Node {
                height: px(52),
                ..row(14.0)
            })
            .with_children(|line| {
                spawn_deed(line, f, career, setup, class, errand, free);
                if errand != Errand::Fleet && (free || career.owns(class)) {
                    spawn_opener(line, f, Bench::Tree(errand));
                }
                line.spawn((
                    f.action(Tone::Plain, Some(Glyph::Pierce), "Proteção", None),
                    observe(move |_: On<Activate>, mut page: ResMut<Page>| {
                        *page = Page::Analysis(errand);
                    }),
                ));
            });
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
    let size = quantity::Size {
        button: Vec2::new(64.0, 52.0),
        glyph: 24.0,
        field: 64.0,
        text: 34.0,
    };
    spawn_count(line, f, class, setup.count(class), size);
    let full = setup.total() >= MAX_SHIPS;
    line.spawn(f.bold(
        &format!("{}/{MAX_SHIPS} na batalha", setup.total()),
        20.0,
        if full { BAD } else { TEXT },
    ));
}
