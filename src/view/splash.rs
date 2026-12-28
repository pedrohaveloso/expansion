//! The first thing on screen. Painting the textures takes seconds, and the engine shows
//! nothing until everything it is given at the start is done. So the painting happens on other
//! threads, a small loop shows the name of the game meanwhile, and only then does the engine
//! start in earnest.

use super::cache::{self, kept};
use super::glyphs::{self, Glyph};
use super::portraits::{Armory, armory, cards};
use super::textures::{self, SurfaceImages};
use super::ui::{Livery, column};
use super::vistas;
use crate::sim::spec::Faction;
use bevy::app::Main;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::prelude::*;
use bevy::render::render_resource::PipelineCache;
use bevy::render::{Render, RenderApp, RenderSystems};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};

/// Every picture that takes time to paint. Whoever needs one takes it out.
#[derive(Resource, Default)]
pub struct Drafts {
    pub hulls: [Option<SurfaceImages>; 3],
    pub machinery: Option<SurfaceImages>,
    pub rock: Option<SurfaceImages>,
    pub flags: [Option<Image>; 3],
    pub sprites: Option<Image>,
    pub noise: Option<Image>,
    pub glyphs: Vec<Image>,
    pub gear: Option<Armory>,
    pub ships: Vec<Image>,
    pub views: Vec<Image>,
}

impl Drafts {
    /// Each one is independent, so they use all cores.
    fn paint() -> Self {
        std::thread::scope(|scope| {
            scope.spawn(cache::retire);
            let hulls = Faction::ALL.map(|f| {
                let paint = move || textures::hull_surface(f);
                scope.spawn(move || SurfaceImages::kept(&format!("hull-{f:?}"), paint))
            });
            let flags = Faction::ALL.map(|f| {
                let paint = move || [textures::flag(f)];
                scope.spawn(move || kept(&format!("flag-{f:?}"), paint))
            });
            let machinery =
                scope.spawn(|| SurfaceImages::kept("machinery", textures::machinery_surface));
            let rock = scope.spawn(|| SurfaceImages::kept("rock", textures::rock_surface));
            let sprites = scope.spawn(|| kept("sprites", || [textures::sprite_atlas()]));
            let noise = scope.spawn(|| kept("noise", || [textures::cloud_noise()]));
            let glyphs = scope.spawn(|| Glyph::ALL.iter().map(|g| glyphs::draw(*g)).collect());
            let (ships, views) = (scope.spawn(cards), scope.spawn(vistas::views));
            Self {
                gear: Some(armory()),
                hulls: hulls.map(|job| job.join().ok()),
                machinery: machinery.join().ok(),
                rock: rock.join().ok(),
                flags: flags.map(|job| job.join().ok().map(|[image]| image)),
                sprites: sprites.join().ok().map(|[image]| image),
                noise: noise.join().ok().map(|[image]| image),
                glyphs: glyphs.join().unwrap_or_default(),
                ships: ships.join().unwrap_or_default(),
                views: views.join().unwrap_or_default(),
            }
        })
    }
}

/// Runs in the place of `Main`, and hands over to it once the drafts are here.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
struct Boot;

/// How many ways of drawing the video card is still preparing. Whatever needs one of them
/// is missing from the picture until it is done.
#[derive(Resource, Clone)]
pub struct Unready(Arc<AtomicUsize>);

impl Unready {
    pub fn is_settled(&self) -> bool {
        self.0.load(Ordering::Relaxed) == 0
    }
}

/// Where the drafts arrive. Empty until the painting starts.
#[derive(Resource, Default)]
struct Studio(Option<Mutex<Receiver<Drafts>>>);

/// Everything the first screen is made of; the loading screen that follows takes it away.
#[derive(Component)]
pub struct Splash;

/// Its camera, which gives way to the real one.
#[derive(Component)]
struct Lens;

/// Mark running along the line.
#[derive(Component)]
struct Runner;

#[derive(Resource)]
struct Paint(Livery);

pub fn install(app: &mut App) {
    // Nothing is settled before the first count.
    let unready = Unready(Arc::new(AtomicUsize::new(1)));
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.insert_resource(unready.clone()).add_systems(
            Render,
            (|cache: Res<PipelineCache>, unready: Res<Unready>| {
                let count = cache.waiting_pipelines().count();
                unready.0.store(count, Ordering::Relaxed);
            })
            .in_set(RenderSystems::Cleanup),
        );
    }
    app.insert_resource(unready)
        .init_resource::<Studio>()
        .insert_resource(Paint(Livery::house()))
        .add_systems(Boot, boot);
    app.main_mut().update_schedule = Some(Boot.intern());
}

fn commission() -> Studio {
    let (sender, receiver) = channel();
    std::thread::spawn(move || {
        // Nobody is left to receive it if the window closed meanwhile.
        let _ = sender.send(Drafts::paint());
    });
    Studio(Some(Mutex::new(receiver)))
}

fn boot(world: &mut World, mut frames: Local<u32>) {
    /// The card gets this many frames to show the first screen before painting takes every
    /// core for itself.
    const FIRST: std::ops::Range<u32> = 5..90;
    let Some(studio) = world.get_resource::<Studio>() else {
        world.run_schedule(Main);
        return;
    };
    let commissioned = studio.0.is_some();
    let drafts = studio
        .0
        .as_ref()
        .and_then(|inbox| inbox.lock().ok()?.try_recv().ok());
    if let Some(drafts) = drafts {
        world.insert_resource(drafts);
        world.remove_resource::<Studio>();
        let lenses: Vec<Entity> = world
            .query_filtered::<Entity, With<Lens>>()
            .iter(world)
            .collect();
        for lens in lenses {
            world.despawn(lens);
        }
        world.run_schedule(Main);
        return;
    }
    world.run_schedule(First);
    world.run_schedule(PreUpdate);
    if *frames == 0 {
        raise(world);
    } else {
        run_mark(world);
    }
    *frames += 1;
    let shown = *frames >= FIRST.start && world.resource::<Unready>().is_settled();
    if !commissioned && (shown || *frames >= FIRST.end) {
        world.insert_resource(commission());
    }
    world.run_schedule(PostUpdate);
    world.run_schedule(Last);
}

fn raise(world: &mut World) {
    let display = include_bytes!("../../assets/fonts/IBMPlexSansCondensed-SemiBold.ttf");
    let font = world
        .resource_mut::<Assets<Font>>()
        .add(Font::from_bytes(display.to_vec()));
    let paint = &world.resource::<Paint>().0;
    let (field, pale, deep) = (paint.field, paint.pale, paint.deep);
    world.spawn((Lens, Camera2d));
    world.spawn((
        Splash,
        GlobalZIndex(99),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..column(26.0)
        },
        BackgroundColor(field),
        children![
            (
                Text::new("Expansion"),
                TextFont {
                    font: font.into(),
                    font_size: FontSize::Px(112.0),
                    ..default()
                },
                TextColor(pale)
            ),
            // The picture of the ship comes here on the next screen.
            Node {
                width: px(420),
                height: px(168),
                ..default()
            },
            (
                Node {
                    width: px(420),
                    height: px(6),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(deep),
                children![(
                    Runner,
                    Node {
                        position_type: PositionType::Absolute,
                        width: percent(24),
                        height: percent(100),
                        ..default()
                    },
                    BackgroundColor(pale)
                )]
            )
        ],
    ));
}

fn run_mark(world: &mut World) {
    let beat = world.resource::<Time>().elapsed_secs();
    let mut marks = world.query_filtered::<&mut Node, With<Runner>>();
    for mut mark in marks.iter_mut(world) {
        mark.left = percent((beat * 0.8).fract() * 124.0 - 24.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Resource, Default)]
    struct Turns(u32);

    #[test]
    fn the_game_only_starts_once_the_drafts_arrive() {
        let (sender, receiver) = channel();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Font>()
            .init_resource::<Turns>()
            .insert_resource(Unready(Arc::new(AtomicUsize::new(0))))
            .insert_resource(Studio(Some(Mutex::new(receiver))))
            .insert_resource(Paint(Livery::of(Faction::Earth)))
            .add_systems(Startup, |drafts: Option<Res<Drafts>>| {
                assert!(drafts.is_some(), "started without the drafts");
            })
            .add_systems(Update, |mut turns: ResMut<Turns>| turns.0 += 1)
            .add_systems(Boot, boot);
        app.main_mut().update_schedule = Some(Boot.intern());
        let count = |app: &mut App| {
            let world = app.world_mut();
            let splash = world.query::<&Splash>().iter(world).count();
            let lens = world.query::<&Lens>().iter(world).count();
            (world.resource::<Turns>().0, splash, lens)
        };
        app.update();
        app.update();
        assert_eq!(count(&mut app), (0, 1, 1));
        assert!(sender.send(Drafts::default()).is_ok());
        app.update();
        assert_eq!(count(&mut app), (1, 1, 0));
        app.update();
        assert_eq!(count(&mut app), (2, 1, 0));
    }
}
