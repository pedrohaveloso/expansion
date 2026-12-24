//! Main menu: pick a side, a ship and an opponent, with the ship on display behind.

use super::camera::{MainCamera, grab};
use super::game::{Game, Screen, Setup};
use super::ships::{Shipyard, spawn_display};
use super::textures::Planet;
use super::ui::{DIM, Fonts, LINE, PANEL, TEXT, WARN, set_text};
use super::world::{GlowMaterial, Palette, PlanetRoot, faction_index, spawn_planet};
use crate::sim::spec::{Faction, ShipClass, spec};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};
use bevy::window::{CursorOptions, PrimaryWindow};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Component)]
struct Display;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Choice {
    Faction(Faction),
    Heavy(bool),
    Enemy(Faction),
    Allies(usize),
    Enemies(usize),
    Skill(u8),
    Planet(Planet),
}

#[derive(Component)]
enum Caption {
    Description,
    Ship,
    Statistics,
}

const SKILLS: [(&str, f64); 3] = [("Recruta", 0.2), ("Regular", 0.5), ("Veterano", 0.9)];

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
    match choice {
        Choice::Faction(faction) => setup.faction == faction,
        Choice::Heavy(heavy) => setup.heavy == heavy,
        Choice::Enemy(faction) => setup.enemy == faction,
        Choice::Allies(count) => setup.allies == count,
        Choice::Enemies(count) => setup.enemies == count,
        Choice::Skill(level) => {
            let (_, skill) = SKILLS[usize::from(level)];
            (setup.skill - skill).abs() < 1e-6
        }
        Choice::Planet(planet) => setup.planet == planet,
    }
}

fn apply(setup: &mut Setup, choice: Choice) {
    match choice {
        Choice::Faction(faction) => setup.faction = faction,
        Choice::Heavy(heavy) => setup.heavy = heavy,
        Choice::Enemy(faction) => setup.enemy = faction,
        Choice::Allies(count) => setup.allies = count,
        Choice::Enemies(count) => setup.enemies = count,
        Choice::Skill(level) => setup.skill = SKILLS[usize::from(level)].1,
        Choice::Planet(planet) => setup.planet = planet,
    }
}

fn option(choice: Choice, content: impl Bundle, node: Node) -> impl Bundle {
    (
        choice,
        Button,
        Hovered::default(),
        Node {
            padding: UiRect::axes(px(13), px(7)),
            border: UiRect::all(px(1)),
            align_items: AlignItems::Center,
            column_gap: px(8),
            ..node
        },
        BorderColor::all(LINE),
        BackgroundColor(PANEL),
        children![content],
        observe(move |_: On<Activate>, mut setup: ResMut<Setup>| apply(&mut setup, choice)),
    )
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
            column
                .spawn(Node {
                    column_gap: px(6),
                    ..default()
                })
                .with_children(|row| {
                    for (label, choice) in options {
                        row.spawn(option(
                            *choice,
                            fonts.text(label, 14.0, TEXT),
                            Node::default(),
                        ));
                    }
                });
        });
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
                padding: UiRect::axes(px(56), px(40)),
                flex_direction: FlexDirection::Column,
                row_gap: px(17),
                ..default()
            },
        ))
        .with_children(|page| {
            page.spawn(f.bold("COLD VECTOR", 52.0, TEXT));
            page.spawn(Node {
                column_gap: px(10),
                ..default()
            })
            .with_children(|row| {
                for faction in Faction::ALL {
                    let flag = palette.flags[faction_index(faction)].clone();
                    row.spawn(option(
                        Choice::Faction(faction),
                        (
                            Node {
                                flex_direction: FlexDirection::Column,
                                row_gap: px(8),
                                ..default()
                            },
                            children![
                                (
                                    ImageNode::new(flag),
                                    Node {
                                        width: px(150),
                                        height: px(100),
                                        ..default()
                                    },
                                ),
                                f.bold(faction.name(), 15.0, TEXT),
                            ],
                        ),
                        Node::default(),
                    ));
                }
            });
            page.spawn((f.text("", 14.0, DIM), Caption::Description));
            group(
                page,
                f,
                "Nave",
                &[
                    ("Leve", Choice::Heavy(false)),
                    ("Pesada", Choice::Heavy(true)),
                ],
            );
            page.spawn((f.bold("", 18.0, TEXT), Caption::Ship));
            page.spawn((f.text("", 14.0, TEXT), Caption::Statistics));
            group(
                page,
                f,
                "Adversário",
                &Faction::ALL.map(|faction| (faction.name(), Choice::Enemy(faction))),
            );
            page.spawn(Node {
                column_gap: px(34),
                ..default()
            })
            .with_children(|row| {
                group(
                    row,
                    f,
                    "Aliadas",
                    &[
                        ("0", Choice::Allies(0)),
                        ("1", Choice::Allies(1)),
                        ("2", Choice::Allies(2)),
                        ("3", Choice::Allies(3)),
                    ],
                );
                group(
                    row,
                    f,
                    "Inimigas",
                    &[
                        ("1", Choice::Enemies(1)),
                        ("2", Choice::Enemies(2)),
                        ("3", Choice::Enemies(3)),
                        ("4", Choice::Enemies(4)),
                    ],
                );
            });
            page.spawn(Node {
                column_gap: px(34),
                ..default()
            })
            .with_children(|row| {
                group(
                    row,
                    f,
                    "Tripulações inimigas",
                    &[
                        (SKILLS[0].0, Choice::Skill(0)),
                        (SKILLS[1].0, Choice::Skill(1)),
                        (SKILLS[2].0, Choice::Skill(2)),
                    ],
                );
                group(
                    row,
                    f,
                    "Local",
                    &[
                        ("Saturno", Choice::Planet(Planet::Saturn)),
                        ("Vênus", Choice::Planet(Planet::Venus)),
                        ("Lua", Choice::Planet(Planet::Moon)),
                    ],
                );
            });
            page.spawn((
                Button,
                Hovered::default(),
                Node {
                    padding: UiRect::axes(px(34), px(13)),
                    margin: UiRect::top(px(6)),
                    align_self: AlignSelf::FlexStart,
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
        });
}

fn start(mut commands: Commands, setup: &Setup, demo: bool, mut next: ResMut<NextState<Screen>>) {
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
    let class = setup.class();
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

fn write_captions(setup: Res<Setup>, mut captions: Query<(&Caption, &mut Text)>) {
    if !setup.is_changed() && captions.iter().all(|(_, text)| !text.is_empty()) {
        return;
    }
    let ship = spec(setup.class());
    for (caption, mut text) in &mut captions {
        let content = match caption {
            Caption::Description => setup.faction.description().to_string(),
            Caption::Ship => format!("Classe {}: {}", ship.name, ship.role.to_lowercase()),
            Caption::Statistics => format!(
                "{:.0} m, {} tripulantes, até {:.0} g\n{} railgun, {} canhões de defesa, {} torpedos em {} tubos",
                ship.length,
                ship.crew.len(),
                ship.max_g,
                ship.railguns.len(),
                ship.pdcs.len(),
                ship.torpedoes,
                ship.tubes.len()
            ),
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
    let length = spec(setup.class()).length as f32;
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
