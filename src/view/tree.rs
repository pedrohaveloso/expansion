//! The technology trees: five lines of eight ships for each nation. One page serves both to
//! research ships and to pick one for a battle.

use super::game::{MAX_SHIPS, Mode, Setup};
use super::menu::{Page, group_title, page_title_to, row, small};
use super::portraits::{Portrait, Portraits, hang_portraits};
use super::ui::{BAD, DIM, Fonts, GOOD, LINE, PANEL, TEXT, Tone, WARN, clickable, ink};
use super::world::{Palette, faction_index};
use crate::career::{COLUMNS, Career, Gate, parents};
use crate::sim::spec::{Faction, ShipClass, ShipSpec, spec};
use crate::store;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};
use bevy::window::PrimaryWindow;

const FILE: &str = "career.json";
const ROMAN: [&str; 8] = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII"];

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

/// Share of the window, from the left, where the tree ends and the ship on display begins.
pub const VIEWER: f32 = 0.56;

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
        .is_some_and(|at| at.x > window.width() * VIEWER);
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

#[derive(Component)]
struct Cell(ShipClass);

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
                (light_cells, turn_wheel, spin, hang_portraits, ask_portraits)
                    .run_if(in_state(super::game::Screen::Menu)),
            );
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

/// Decimal points become commas; full stops stay.
fn comma(text: String) -> String {
    let letters: Vec<char> = text.chars().collect();
    let digit = |at: Option<&char>| at.is_some_and(char::is_ascii_digit);
    letters
        .iter()
        .enumerate()
        .map(|(at, letter)| {
            let inside = at > 0 && digit(letters.get(at - 1)) && digit(letters.get(at + 1));
            if *letter == '.' && inside {
                ','
            } else {
                *letter
            }
        })
        .collect()
}

/// Facts about a class, one subject per line.
pub fn dossier(ship: &ShipSpec) -> Vec<String> {
    let arms = ship.arms;
    let (rail, cannon, missile) = (arms.rail.spec(), arms.cannon.spec(), arms.missile.spec());
    let mount = if ship.has_turrets() {
        "em torre"
    } else {
        "na proa, fixa"
    };
    let turn = ship.turn_rate.to_degrees();
    vec![
        comma(format!(
            "{:.0} m, {} tripulantes. Motor de {:.1} a {:.1} g, giro de {turn:.0}° por segundo",
            ship.length,
            ship.crew.len(),
            ship.cruise_g,
            ship.max_g,
        )),
        comma(format!(
            "{} × railgun {} {mount}: {}. {:.0} km/s, fura {:.0} mm, {:.1} s entre tiros, {} projéteis",
            ship.railguns.len(),
            rail.name,
            rail.role.to_lowercase(),
            rail.speed / 1000.0,
            rail.penetration,
            ship.rail_reload,
            ship.rail_slugs,
        )),
        comma(format!(
            "{} × canhão {}: {}. Alcança naves a {:.1} km",
            ship.pdcs.len(),
            cannon.name,
            cannon.role.to_lowercase(),
            cannon.range / 1000.0,
        )),
        comma(format!(
            "{} mísseis {} em {} tubos: {}. Alcance de {:.0} km, fura {:.0} mm",
            ship.torpedoes,
            missile.name,
            ship.tubes.len(),
            missile.role.to_lowercase(),
            missile.reach(0.0, 0.0) / 1000.0,
            missile.penetration,
        )),
        format!(
            "Blindagem de até {:.0} mm, {} iscas",
            ship.hull
                .iter()
                .map(|volume| volume.armor_mm)
                .fold(0.0, f64::max),
            ship.decoys
        ),
    ]
}

fn rank_name(class: ShipClass) -> &'static str {
    ROMAN[class.rank() - 1]
}

/// Ship in use, with the way to the tree to change it.
pub fn spawn_own_ship(
    page: &mut ChildSpawnerCommands,
    f: &Fonts,
    palette: &Palette,
    class: ShipClass,
    errand: Errand,
) {
    let ship = spec(class);
    page.spawn(row(16.0)).with_children(|line| {
        line.spawn((
            ImageNode::new(palette.flags[faction_index(ship.faction)].clone()),
            Node {
                width: px(66),
                height: px(44),
                ..default()
            },
        ));
        line.spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(2),
            width: px(330),
            ..default()
        })
        .with_children(|block| {
            block.spawn(f.bold(
                &format!("{}, posto {}", ship.name, rank_name(class)),
                19.0,
                TEXT,
            ));
            block.spawn(f.text(ship.role, 13.0, DIM));
        });
        line.spawn((
            clickable(Tone::Plain, small(170.0)),
            children![f.bold("Trocar de nave", 14.0, TEXT)],
            observe(move |_: On<Activate>, mut page: ResMut<Page>| *page = Page::Tree(errand)),
        ));
    });
    for fact in dossier(ship) {
        page.spawn(f.text(&fact, 13.0, DIM));
    }
}

/// Text colour, border and note of a cell.
fn standing(career: &Career, class: ShipClass, free: bool, count: usize) -> (Color, Color, String) {
    if count > 0 {
        return (TEXT, WARN, format!("{count} na frota"));
    }
    if free {
        return (TEXT, LINE, String::new());
    }
    match career.gate(class) {
        Gate::Owned => (TEXT, GOOD.with_alpha(0.75), String::new()),
        Gate::Open(price) => (TEXT, WARN, format!("Pesquisar: {price}")),
        Gate::Short(price, _) => (DIM, LINE, format!("{price} pontos")),
        Gate::Behind => (
            DIM.with_alpha(0.55),
            LINE.with_alpha(0.16),
            format!("{} pontos", Career::price(class)),
        ),
    }
}

pub fn spawn_page(
    page: &mut ChildSpawnerCommands,
    f: &Fonts,
    palette: &Palette,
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
    page_title_to(page, f, title, errand.origin());
    let nation = browsing.faction();
    page.spawn(row(10.0)).with_children(|line| {
        for faction in Faction::ALL {
            let tone = if faction == nation {
                Tone::Primary
            } else {
                Tone::Plain
            };
            line.spawn((
                clickable(
                    tone,
                    Node {
                        width: px(330),
                        padding: UiRect::axes(px(12), px(8)),
                        column_gap: px(12),
                        ..default()
                    },
                ),
                observe(
                    move |_: On<Activate>,
                          mut browsing: ResMut<Browsing>,
                          mut page: ResMut<Page>| {
                        browsing.0 = crate::career::first_ship(faction);
                        page.set_changed();
                    },
                ),
            ))
            .with_children(|tab| {
                tab.spawn((
                    ImageNode::new(palette.flags[faction_index(faction)].clone()),
                    Node {
                        width: px(48),
                        height: px(32),
                        ..default()
                    },
                ));
                tab.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|words| {
                    words.spawn(f.bold(faction.name(), 15.0, ink(tone)));
                    if !free {
                        let note = format!(
                            "{} de 40 naves, {} pontos",
                            career.owned_of(faction),
                            career.research(faction)
                        );
                        words.spawn(f.text(
                            &note,
                            12.0,
                            if tone == Tone::Primary {
                                ink(tone)
                            } else {
                                DIM
                            },
                        ));
                    }
                });
            });
        }
    });
    // The ship on display shows through between the tree and the notes.
    page.spawn(Node {
        column_gap: px(28),
        flex_grow: 1.0,
        min_height: px(0),
        ..default()
    })
    .with_children(|board| {
        board
            .spawn((
                Scroll,
                ScrollPosition(Vec2::new(0.0, scroll)),
                Node {
                    flex_direction: FlexDirection::Column,
                    overflow: Overflow::scroll_y(),
                    height: percent(100),
                    ..default()
                },
            ))
            .with_children(|tree| {
                spawn_columns(tree, f, portraits, career, setup, browsing, errand, free);
            });
        board
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::FlexEnd,
                height: percent(100),
                row_gap: px(6),
                ..default()
            })
            .with_children(|notes| spawn_dossier(notes, f, career, setup, browsing, errand, free));
    });
}

const RANK: f32 = 46.0;
const CARD: Vec2 = Vec2::new(184.0, 88.0);
/// Space between a ship and the next one down, where the line runs.
const STEM: f32 = 18.0;
const GAP: f32 = 10.0;

/// Line from a ship to one it leads to, straight down or with a bend halfway.
fn spawn_link(stems: &mut ChildSpawnerCommands, from: usize, to: usize, open: bool) {
    const THICK: f32 = 3.0;
    let center = |column: usize| RANK + GAP + column as f32 * (CARD.x + GAP) + CARD.x / 2.0;
    let color = if open {
        Color::srgb(0.30, 0.58, 0.45)
    } else {
        Color::srgb(0.17, 0.22, 0.27)
    };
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
    f: &Fonts,
    portraits: &Portraits,
    career: &Career,
    setup: &Setup,
    browsing: ShipClass,
    errand: Errand,
    free: bool,
) {
    let lines = ShipClass::tree(browsing.faction());
    tree.spawn(row(GAP)).with_children(|heads| {
        heads.spawn(Node {
            width: px(RANK),
            ..default()
        });
        for branch in COLUMNS {
            let tint = if browsing.branch() == branch {
                WARN
            } else {
                TEXT
            };
            heads.spawn((
                Node {
                    width: px(CARD.x),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                children![f.bold(branch.name(), 15.0, tint)],
            ));
        }
    });
    for (step, rank) in ROMAN.into_iter().enumerate() {
        if step > 0 {
            tree.spawn(Node {
                width: percent(100),
                height: px(STEM),
                ..default()
            })
            .with_children(|stems| {
                for (column, branch) in COLUMNS.into_iter().enumerate() {
                    for parent in parents(lines[branch as usize][step]) {
                        let from = COLUMNS.iter().position(|line| *line == parent.branch());
                        let open = free || career.owns(parent);
                        spawn_link(stems, from.unwrap_or(column), column, open);
                    }
                }
            });
        }
        tree.spawn(row(GAP)).with_children(|cards| {
            cards.spawn((
                Node {
                    width: px(RANK),
                    height: px(CARD.y),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.45, 0.58, 0.70, 0.08)),
                children![f.bold(rank, 17.0, DIM)],
            ));
            for branch in COLUMNS {
                let class = lines[branch as usize][step];
                let count = if errand == Errand::Fleet {
                    setup.count(class)
                } else {
                    0
                };
                spawn_card(cards, f, portraits, career, class, free, count);
            }
        });
    }
}

fn spawn_card(
    cards: &mut ChildSpawnerCommands,
    f: &Fonts,
    portraits: &Portraits,
    career: &Career,
    class: ShipClass,
    free: bool,
    count: usize,
) {
    let (tint, border, note) = standing(career, class, free, count);
    // Ships still out of reach stay in the shadows.
    let light = if free || career.owns(class) {
        Color::WHITE
    } else if matches!(career.gate(class), Gate::Behind) {
        Color::srgba(0.42, 0.48, 0.56, 0.5)
    } else {
        Color::srgba(0.75, 0.80, 0.88, 0.85)
    };
    cards
        .spawn((
            Cell(class),
            Button,
            Hovered::default(),
            Node {
                width: px(CARD.x),
                height: px(CARD.y),
                border: UiRect::all(px(1)),
                overflow: Overflow::clip(),
                ..default()
            },
            BorderColor::all(border),
            BackgroundColor(PANEL),
            observe(
                move |_: On<Activate>, mut browsing: ResMut<Browsing>, mut page: ResMut<Page>| {
                    browsing.0 = class;
                    page.set_changed();
                },
            ),
        ))
        .with_children(|card| {
            card.spawn((
                Portrait(class),
                ImageNode {
                    image: portraits.get(class).unwrap_or_default(),
                    color: light,
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(1),
                    top: px(12),
                    width: px(180),
                    height: px(72),
                    ..default()
                },
            ));
            card.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(7),
                    top: px(3),
                    ..default()
                },
                children![f.bold(spec(class).name, 14.0, tint)],
            ));
            card.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    right: px(6),
                    bottom: px(2),
                    ..default()
                },
                children![f.text(
                    &note,
                    11.0,
                    if tint == TEXT && count == 0 {
                        DIM
                    } else {
                        tint
                    }
                )],
            ));
        });
}

fn ask_portraits(page: Res<Page>, browsing: Res<Browsing>, mut portraits: ResMut<Portraits>) {
    if matches!(*page, Page::Tree(_)) {
        portraits.ask(ShipClass::of(browsing.0.faction()));
    }
}

fn turn_wheel(
    wheel: Res<AccumulatedMouseScroll>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut depth: ResMut<Depth>,
    tree: Option<Single<(&mut ScrollPosition, &ComputedNode), With<Scroll>>>,
) {
    let Some(tree) = tree else {
        return;
    };
    if window
        .cursor_position()
        .is_none_or(|at| at.x > window.width() * VIEWER)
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

fn light_cells(browsing: Res<Browsing>, mut cells: Query<(&Cell, &Hovered, &mut BackgroundColor)>) {
    for (cell, hovered, mut fill) in &mut cells {
        let color = if cell.0 == browsing.0 {
            Color::srgba(0.30, 0.21, 0.06, 0.9)
        } else if hovered.get() {
            Color::srgba(0.08, 0.12, 0.17, 0.9)
        } else {
            PANEL
        };
        fill.set_if_neq(BackgroundColor(color));
    }
}

/// Six qualities of a class, each a share of the best there is.
fn ratings(ship: &ShipSpec) -> [(&'static str, f32); 6] {
    static BEST: std::sync::OnceLock<[f64; 6]> = std::sync::OnceLock::new();
    let qualities = |ship: &ShipSpec| {
        let arms = ship.arms;
        let (rail, cannon, missile) = (arms.rail.spec(), arms.cannon.spec(), arms.missile.spec());
        let armor = ship
            .hull
            .iter()
            .map(|volume| volume.armor_mm)
            .fold(0.0, f64::max);
        let shots = ship.railguns.len() as f64 / ship.rail_reload;
        let volley = rail.damage * rail.pellets as f64 * rail.penetration.sqrt();
        let salvo = missile.damage + missile.fragments as f64;
        [
            ship.max_g,
            ship.turn_rate,
            armor,
            shots * volley,
            salvo * f64::from(ship.torpedoes).sqrt() * missile.reach(0.0, 0.0).sqrt(),
            ship.pdcs.len() as f64 * cannon.stopping_power() / cannon.interval,
        ]
    };
    let best = BEST.get_or_init(|| {
        ShipClass::ALL.iter().fold([0.0; 6], |best, class| {
            let own = qualities(spec(*class));
            std::array::from_fn(|index| best[index].max(own[index]))
        })
    });
    let own = qualities(ship);
    let names = [
        "Aceleração",
        "Giro",
        "Blindagem",
        "Railgun",
        "Mísseis",
        "Defesa",
    ];
    std::array::from_fn(|index| (names[index], (own[index] / best[index]) as f32))
}

fn spawn_rating(column: &mut ChildSpawnerCommands, f: &Fonts, name: &str, share: f32) {
    const WIDTH: f32 = 190.0;
    column.spawn(row(10.0)).with_children(|line| {
        line.spawn((
            Node {
                width: px(82),
                ..default()
            },
            children![f.text(name, 13.0, DIM)],
        ));
        line.spawn((
            Node {
                width: px(WIDTH),
                height: px(9),
                border: UiRect::all(px(1)),
                ..default()
            },
            BorderColor::all(LINE),
            BackgroundColor(PANEL),
            children![(
                Node {
                    width: px((WIDTH - 2.0) * share.clamp(0.02, 1.0)),
                    height: percent(100),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.42, 0.74, 1.0)),
            )],
        ));
    });
}

/// Notes on the ship being looked at, and what can be done about it.
fn spawn_dossier(
    page: &mut ChildSpawnerCommands,
    f: &Fonts,
    career: &Career,
    setup: &Setup,
    class: ShipClass,
    errand: Errand,
    free: bool,
) {
    let ship = spec(class);
    let line = class.branch();
    page.spawn(f.text(
        "Arraste a nave para girar e use a roda para aproximar",
        12.0,
        DIM,
    ));
    page.spawn(f.bold(ship.name, 30.0, TEXT));
    page.spawn(f.text(
        &format!("{}. {}, posto {}", ship.role, line.name(), rank_name(class)),
        15.0,
        WARN,
    ));
    page.spawn(f.text(line.description(), 13.0, DIM));
    page.spawn(Node {
        column_gap: px(26),
        margin: UiRect::vertical(px(4)),
        ..default()
    })
    .with_children(|columns| {
        for half in ratings(ship).chunks(3) {
            columns
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(5),
                    ..default()
                })
                .with_children(|column| {
                    for (name, share) in half {
                        spawn_rating(column, f, name, *share);
                    }
                });
        }
    });
    for fact in dossier(ship) {
        page.spawn(f.text(&fact, 13.0, TEXT));
    }
    page.spawn(Node {
        margin: UiRect::top(px(4)),
        ..row(14.0)
    })
    .with_children(|line| {
        if errand == Errand::Fleet {
            spawn_counter(line, f, setup, class);
            return;
        }
        let gate = if free { Gate::Owned } else { career.gate(class) };
        match gate {
            Gate::Owned if errand == Errand::Browse && setup.player == class => {
                line.spawn(f.bold("É a sua nave", 15.0, GOOD));
            }
            Gate::Owned => {
                line.spawn((
                    clickable(Tone::Primary, small(220.0)),
                    children![f.bold("Usar esta nave", 15.0, ink(Tone::Primary))],
                    observe(move |_: On<Activate>, mut setup: ResMut<Setup>, mut progress: ResMut<Progress>, mut page: ResMut<Page>| {
                        setup.player = class;
                        progress.0.ship = class;
                        progress.store();
                        if errand == Errand::Browse {
                            page.set_changed();
                        } else {
                            *page = errand.origin();
                        }
                    }),
                ));
            }
            Gate::Open(price) => {
                line.spawn((
                    clickable(Tone::Primary, small(260.0)),
                    children![f.bold(&format!("Pesquisar por {price} pontos"), 15.0, ink(Tone::Primary))],
                    observe(move |_: On<Activate>, mut progress: ResMut<Progress>, mut page: ResMut<Page>| {
                        if progress.0.develop(class) {
                            progress.store();
                            page.set_changed();
                        }
                    }),
                ));
            }
            Gate::Short(price, missing) => {
                line.spawn(f.bold(
                    &format!("Custa {price} pontos, faltam {missing}. Lute com naves desta nação para ganhar mais."),
                    14.0,
                    WARN,
                ));
            }
            Gate::Behind => {
                let names: Vec<&str> = parents(class).iter().map(|c| spec(*c).name).collect();
                line.spawn(f.bold(&format!("Pesquise antes: {}", names.join(" ou ")), 14.0, WARN));
            }
        }
    });
}

fn spawn_counter(line: &mut ChildSpawnerCommands, f: &Fonts, setup: &Setup, class: ShipClass) {
    let count = setup.count(class);
    for (label, change) in [("Tirar uma", -1i8), ("Adicionar uma", 1)] {
        let tone = if change > 0 {
            Tone::Primary
        } else {
            Tone::Plain
        };
        line.spawn((
            clickable(tone, small(170.0)),
            children![f.bold(label, 15.0, ink(tone))],
            observe(
                move |_: On<Activate>, mut setup: ResMut<Setup>, mut page: ResMut<Page>| {
                    setup.change_count(class, change);
                    page.set_changed();
                },
            ),
        ));
    }
    let full = setup.total() >= MAX_SHIPS;
    line.spawn(f.bold(
        &format!(
            "{count} na frota, {} de {MAX_SHIPS} naves na batalha",
            setup.total()
        ),
        14.0,
        if full { BAD } else { TEXT },
    ));
}

/// The career page: what it is, the ship in use and the way in.
pub fn spawn_career(
    page: &mut ChildSpawnerCommands,
    f: &Fonts,
    palette: &Palette,
    career: &Career,
    setup: &Setup,
) {
    page_title_to(page, f, "Carreira", Page::Home);
    page.spawn(Node {
        width: px(860),
        ..default()
    })
    .with_children(|block| {
        block.spawn(f.paragraph(
            "Batalhas entre esquadras do mesmo posto que o seu. O que você faz rende pontos de pesquisa \
             para a nação da sua nave, e com eles você abre a próxima da árvore. Vencer rende 50% a mais. \
             Operações, sobrevivência e campanha também rendem.",
            16.0,
            TEXT,
        ));
    });
    page.spawn(row(26.0)).with_children(|line| {
        for faction in Faction::ALL {
            line.spawn(row(GAP)).with_children(|entry| {
                entry.spawn((
                    ImageNode::new(palette.flags[faction_index(faction)].clone()),
                    Node {
                        width: px(42),
                        height: px(28),
                        ..default()
                    },
                ));
                entry.spawn(f.text(
                    &format!(
                        "{} pontos, {} de 40 naves",
                        career.research(faction),
                        career.owned_of(faction)
                    ),
                    14.0,
                    DIM,
                ));
            });
        }
    });
    group_title(page, f, "Sua nave");
    if career.owns(setup.player) {
        spawn_own_ship(page, f, palette, setup.player, Errand::Career);
    } else {
        page.spawn(f.bold(
            &format!(
                "Você ainda não pesquisou a {}. Escolha uma nave que já seja sua.",
                spec(setup.player).name
            ),
            15.0,
            WARN,
        ));
        page.spawn((
            clickable(Tone::Primary, small(200.0)),
            children![f.bold("Escolher nave", 15.0, ink(Tone::Primary))],
            observe(|_: On<Activate>, mut page: ResMut<Page>| *page = Page::Tree(Errand::Career)),
        ));
    }
    if let Some((faction, amount)) = career.last {
        page.spawn(f.text(
            &format!("Última batalha: {amount} pontos para {}", faction.name()),
            13.0,
            GOOD,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_can_be_described() {
        for class in ShipClass::EVERY {
            for line in dossier(spec(class)) {
                assert!(line.chars().count() < 170, "{line}");
                assert!(!line.contains("NaN") && !line.contains("inf"), "{line}");
            }
        }
    }
}
