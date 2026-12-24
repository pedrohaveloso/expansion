//! Main menu: pick a side, a ship and an opponent, with the ship on display behind.

use super::camera::{MainCamera, grab};
use super::game::{Game, MAX_SHIPS, Screen, Setup};
use super::ships::{Shipyard, spawn_display};
use super::textures::Planet;
use super::ui::{BAD, DIM, Fonts, LINE, PANEL, TEXT, WARN, set_text};
use super::world::{GlowMaterial, Palette, PlanetRoot, faction_index, spawn_planet};
use crate::sim::spec::{Faction, ShipClass, spec};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};
use bevy::window::{CursorOptions, PrimaryWindow};
use std::time::{SystemTime, UNIX_EPOCH};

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

/// Skips the menu, for `--demo` runs.
#[derive(Resource, Default)]
pub struct AutoStart(pub bool);

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Setup>()
            .init_resource::<AutoStart>()
            .add_systems(OnEnter(Screen::Menu), spawn_menu)
            .add_systems(
                Update,
                (
                    show_ship,
                    show_planet,
                    paint_choices,
                    write_captions,
                    orbit,
                    start_keys,
                )
                    .run_if(in_state(Screen::Menu)),
            )
            .add_systems(Update, battle_keys.run_if(in_state(Screen::Battle)));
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
        Choice::Count(..) | Choice::Preset(_) => false,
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
        observe(move |_: On<Activate>, mut setup: ResMut<Setup>| apply(&mut setup, choice)),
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

/// One line per faction with its four classes: the player's own ship.
fn spawn_hangar(page: &mut ChildSpawnerCommands, f: &Fonts, palette: &Palette) {
    page.spawn(f.text("Sua nave", 13.0, DIM));
    for faction in Faction::ALL {
        page.spawn(row(6.0)).with_children(|line| {
            line.spawn(flag(palette, faction, 54.0));
            line.spawn((
                Node {
                    width: px(150),
                    padding: UiRect::left(px(6)),
                    ..default()
                },
                children![f.bold(faction.name(), 14.0, TEXT)],
            ));
            for class in ShipClass::of(faction) {
                let node = Node {
                    width: px(104),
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
                    width: px(96),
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

fn spawn_menu(mut commands: Commands, fonts: Res<Fonts>, palette: Res<Palette>) {
    let f = &*fonts;
    commands
        .spawn((
            DespawnOnExit(Screen::Menu),
            Pickable::IGNORE,
            Node {
                width: percent(100),
                height: percent(100),
                padding: UiRect::axes(px(52), px(30)),
                flex_direction: FlexDirection::Column,
                row_gap: px(10),
                ..default()
            },
        ))
        .with_children(|page| {
            page.spawn(f.bold("COLD VECTOR", 44.0, TEXT));
            spawn_hangar(page, f, &palette);
            page.spawn((f.text("", 13.0, DIM), Caption::Description));
            page.spawn((f.bold("", 17.0, TEXT), Caption::Ship));
            page.spawn((f.text("", 13.0, TEXT), Caption::Statistics));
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
            spawn_fleets(page, f, &palette);
            page.spawn(row(30.0)).with_children(|line| {
                let skills = [0u8, 1, 2].map(|i| (SKILLS[usize::from(i)].0, Choice::Skill(i)));
                group(line, f, "Tripulações", &skills);
                let steps = [0u8, 1, 2].map(|i| (DISTANCES[usize::from(i)].0, Choice::Distance(i)));
                group(line, f, "Distância inicial", &steps);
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
            });
            page.spawn(row(18.0)).with_children(|line| {
                line.spawn((
                    Button,
                    Hovered::default(),
                    Node {
                        padding: UiRect::axes(px(32), px(12)),
                        ..default()
                    },
                    BackgroundColor(WARN),
                    children![f.bold(
                        "Iniciar batalha (Enter)",
                        17.0,
                        Color::srgb(0.06, 0.05, 0.03)
                    )],
                    observe(
                        |_: On<Activate>,
                         commands: Commands,
                         setup: Res<Setup>,
                         next: ResMut<NextState<Screen>>| {
                            start(commands, &setup, false, next);
                        },
                    ),
                ));
                line.spawn((f.text("", 14.0, TEXT), Caption::Total));
            });
        });
}

fn start(mut commands: Commands, setup: &Setup, demo: bool, mut next: ResMut<NextState<Screen>>) {
    if setup.problem().is_some() {
        return;
    }
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(1, |now| now.as_nanos() as u64);
    commands.insert_resource(Game::new(setup, seed, demo));
    next.set(Screen::Battle);
}

fn start_keys(
    keys: Res<ButtonInput<KeyCode>>,
    commands: Commands,
    setup: Res<Setup>,
    mut auto: ResMut<AutoStart>,
    next: ResMut<NextState<Screen>>,
) {
    let demo = std::mem::take(&mut auto.0);
    if demo || keys.just_pressed(KeyCode::Enter) {
        start(commands, &setup, demo, next);
    }
}

fn battle_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    setup: Res<Setup>,
    game: Res<Game>,
    mut next: ResMut<NextState<Screen>>,
    mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        grab(&mut cursor, false);
        commands.remove_resource::<Game>();
        next.set(Screen::Menu);
    }
    let over = game.verdict.is_some() || game.me().destroyed;
    if over && keys.just_pressed(KeyCode::Enter) {
        start(commands, &setup, false, next);
    }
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
    *shown = Some(class);
    for display in &displays {
        commands.entity(display).despawn();
    }
    let root = spawn_display(&mut commands, &yard, &palette, class);
    commands
        .entity(root)
        .insert((Display, DespawnOnExit(Screen::Menu)));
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
    mut options: Query<(&Choice, &Hovered, &mut BorderColor, &mut BackgroundColor)>,
) {
    for (choice, hovered, mut border, mut fill) in &mut options {
        let (line, back) = if is_chosen(&setup, *choice) {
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
