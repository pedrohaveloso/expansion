//! Loading screens. Models take a moment to build and the first frames that draw them are the
//! slowest, so both happen behind a plate, and time only starts once everything runs smoothly.

use super::game::{Game, Screen, step_battle};
use super::menu::AutoStart;
use super::portraits::close_up;
use super::ships::{Shipyard, wait_for_hulls};
use super::splash::{Splash, Unready};
use super::tree::OnStage;
use super::ui::{Style, column};
use super::vistas::SIZE as VIEW;
use crate::sim::spec::{ShipClass, spec};
use bevy::prelude::*;

/// Frames in a row that have to be quick before the plate goes away.
const CALM: u8 = 6;
/// A frame that takes longer than this still stutters, seconds.
const SLOW: f32 = 0.05;
/// A slow computer never calms down: after this long with everything ready it starts anyway.
const PATIENCE: f32 = 6.0;
/// Models shown by name; the rest only count.
const SHOWN: usize = 20;

/// The plate, and how things have been going since everything it waits for was ready.
#[derive(Component)]
struct Cover {
    calm: u8,
    ready_for: f32,
}

/// Picture of a class, dim until its model is ready.
#[derive(Component)]
struct Pending(ShipClass);

#[derive(Component)]
struct Bar;

pub struct LoadingPlugin;

impl Plugin for LoadingPlugin {
    fn build(&self, app: &mut App) {
        // A battle asked for on the command line opens right after the menu.
        let staying = |auto: Res<AutoStart>| auto.0.is_none();
        app.add_systems(
            OnEnter(Screen::Menu),
            (cover_launch, retire_splash.run_if(staying)),
        )
        .add_systems(OnEnter(Screen::Battle), (cover_battle, retire_splash))
        .add_systems(
            Update,
            uncover
                .after(wait_for_hulls)
                .before(step_battle)
                .run_if(any_with_component::<Cover>),
        );
    }
}

/// The plate goes over the first screen, which can leave now.
fn retire_splash(mut commands: Commands, splash: Query<Entity, With<Splash>>) {
    for entity in &splash {
        commands.entity(entity).despawn();
    }
}

fn plate(f: &Style) -> impl Bundle + use<> {
    (
        Cover {
            calm: 0,
            ready_for: 0.0,
        },
        GlobalZIndex(100),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..column(26.0)
        },
        BackgroundColor(f.livery.field),
    )
}

fn spawn_bar(parent: &mut ChildSpawnerCommands, f: &Style, width: f32) {
    parent
        .spawn((
            Node {
                width: px(width),
                height: px(6),
                ..default()
            },
            BackgroundColor(f.livery.deep),
        ))
        .with_child((
            Bar,
            Node {
                width: percent(0),
                height: percent(100),
                ..default()
            },
            BackgroundColor(f.livery.stripe),
        ));
}

/// The first time the menu shows up. Later on it only waits for one ship, in its own place.
fn cover_launch(
    mut commands: Commands,
    style: Res<Style>,
    stage: Res<OnStage>,
    auto: Res<AutoStart>,
    mut launched: Local<bool>,
) {
    if std::mem::replace(&mut *launched, true) || auto.0.is_some() {
        return;
    }
    let f = &*style;
    commands
        .spawn((plate(f), DespawnOnExit(Screen::Menu)))
        .with_children(|plate| {
            plate.spawn(f.title("EXPANSION", 128.0, f.livery.pale));
            plate.spawn((Pending(stage.class), close_up(f, stage.class, 420.0)));
            spawn_bar(plate, f, 420.0);
        });
}

fn cover_battle(mut commands: Commands, style: Res<Style>, game: Res<Game>) {
    const WIDTH: f32 = 900.0;
    let f = &*style;
    let place = game.battle.place;
    let classes = classes(&game);
    commands
        .spawn((plate(f), DespawnOnExit(Screen::Battle)))
        .with_children(|plate| {
            plate.spawn(f.title(place.name(), 76.0, f.livery.pale));
            plate.spawn((
                ImageNode {
                    image: f.place(place),
                    rect: Some(Rect::from_center_size(
                        VIEW / 2.0,
                        Vec2::new(VIEW.x, VIEW.y * 0.74),
                    )),
                    ..default()
                },
                Node {
                    width: px(WIDTH),
                    height: px(WIDTH * VIEW.y * 0.74 / VIEW.x),
                    ..default()
                },
            ));
            plate
                .spawn(Node {
                    width: px(WIDTH),
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::Center,
                    column_gap: px(10),
                    row_gap: px(8),
                    ..default()
                })
                .with_children(|ships| {
                    for class in classes.into_iter().take(SHOWN) {
                        ships
                            .spawn(Node {
                                width: px(82),
                                align_items: AlignItems::Center,
                                ..column(1.0)
                            })
                            .with_children(|ship| {
                                ship.spawn((Pending(class), close_up(f, class, 82.0)));
                                ship.spawn(f.text(spec(class).name, 18.0, f.livery.soft));
                            });
                    }
                });
            spawn_bar(plate, f, WIDTH);
        });
}

/// Every class on the field once, the player's first.
fn classes(game: &Game) -> Vec<ShipClass> {
    let mut classes = vec![game.me().spec.class];
    for ship in &game.battle.ships {
        if !classes.contains(&ship.spec.class) {
            classes.push(ship.spec.class);
        }
    }
    classes
}

fn uncover(
    mut commands: Commands,
    time: Res<Time>,
    style: Res<Style>,
    stage: Res<OnStage>,
    unready: Res<Unready>,
    yard: Res<Shipyard>,
    mut game: Option<ResMut<Game>>,
    screen: Res<State<Screen>>,
    cover: Single<(Entity, &mut Cover)>,
    mut pictures: Query<(&Pending, &mut ImageNode)>,
    mut bars: Query<&mut Node, With<Bar>>,
) {
    let (entity, mut cover) = cover.into_inner();
    let mut battle = game.as_mut().filter(|_| *screen.get() == Screen::Battle);
    let wanted = battle
        .as_ref()
        .map_or_else(|| vec![stage.class], |game| classes(game));
    let ready = |class: &ShipClass| yard.classes.contains_key(class);
    let done = wanted.iter().filter(|class| ready(class)).count();
    for (pending, mut image) in &mut pictures {
        let tint = if ready(&pending.0) {
            Color::WHITE
        } else {
            style.livery.soft.with_alpha(0.3)
        };
        if image.color != tint {
            image.color = tint;
        }
    }
    // The last stretch is the wait for the picture to run smoothly.
    let steps = wanted.len() as f32 + 1.0;
    let share = (done as f32 + f32::from(cover.calm) / f32::from(CALM)) / steps;
    for mut bar in &mut bars {
        bar.width = percent(share * 100.0);
    }
    if done == wanted.len() {
        cover.ready_for += time.delta_secs();
        cover.calm = if time.delta_secs() < SLOW && unready.is_settled() {
            cover.calm + 1
        } else {
            0
        };
    }
    let over = is_over(&cover);
    if over {
        commands.entity(entity).despawn();
    }
    if let Some(game) = &mut battle
        && game.hold.loading == over
    {
        game.hold.loading = !over;
    }
}

fn is_over(cover: &Cover) -> bool {
    cover.calm >= CALM || cover.ready_for > PATIENCE
}
