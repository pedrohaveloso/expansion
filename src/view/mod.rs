//! Everything on screen and through the speakers. Reads the simulation, never edits it,
//! except for the controls of the player's ship.

mod audio;
mod camera;
mod fx;
mod game;
mod hitcam;
mod hud;
mod hulls;
mod menu;
mod meshes;
mod noise;
mod ships;
mod textures;
mod ui;
mod world;

use crate::sim::spec::ShipClass;
use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{PresentMode, WindowMode, WindowResolution};
use game::{Game, Screen, Setup, step_battle};
use std::path::PathBuf;

/// Command line switches.
#[derive(Resource, Debug, Clone, Default)]
pub struct Options {
    pub windowed: bool,
    /// Start a battle with the computer on every bridge.
    pub demo: bool,
    /// Save a frame after this many seconds, then quit.
    pub shot: Option<(PathBuf, f32)>,
    /// Frames to save, two seconds apart, numbered when there is more than one.
    pub burst: u32,
    /// Index into `ShipClass::ALL`.
    pub ship: usize,
    /// 0 duel, 1 fleets, 2 all three factions.
    pub preset: usize,
    pub distance: Option<f64>,
}

pub fn run(options: Options) -> AppExit {
    let mode = if options.windowed {
        WindowMode::Windowed
    } else {
        WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
    };
    let window = Window {
        title: "Cold Vector".into(),
        name: Some("cold-vector".into()),
        resolution: WindowResolution::new(1920, 1080),
        present_mode: PresentMode::AutoVsync,
        mode,
        ..default()
    };
    let classes = ShipClass::ALL;
    let mut setup = Setup {
        player: classes[options.ship % classes.len()],
        ..default()
    };
    match options.preset {
        0 => setup.apply_duel(),
        1 => setup.apply_fleet_battle(),
        _ => setup.apply_three_way(),
    }
    if let Some(distance) = options.distance {
        setup.distance = distance;
    }
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(window),
            ..default()
        }))
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .insert_resource(menu::AutoStart(options.demo))
        .insert_resource(setup)
        .insert_resource(options)
        .init_state::<Screen>()
        .add_systems(PreStartup, ui::load_fonts)
        .add_systems(PostStartup, |mut next: ResMut<NextState<Screen>>| {
            next.set(Screen::Menu);
        })
        .add_plugins((
            world::WorldPlugin,
            ships::ShipsPlugin,
            fx::FxPlugin,
            camera::CameraPlugin,
            hud::HudPlugin,
            hitcam::HitCamPlugin,
            menu::MenuPlugin,
            audio::SoundPlugin,
        ))
        .add_systems(Update, step_battle.run_if(in_state(Screen::Battle)))
        .add_systems(Update, (pause_when_unfocused, take_shot))
        .run()
}

fn pause_when_unfocused(
    window: Single<&Window>,
    options: Res<Options>,
    game: Option<ResMut<Game>>,
) {
    if let Some(mut game) = game
        && !options.demo
        && game.paused == window.focused
    {
        game.paused = !window.focused;
    }
}

fn take_shot(
    mut commands: Commands,
    time: Res<Time>,
    options: Res<Options>,
    diagnostics: Res<DiagnosticsStore>,
    mut taken: Local<u32>,
    mut exit: MessageWriter<AppExit>,
) {
    const SPACING: f32 = 2.0;
    let Some((path, after)) = &options.shot else {
        return;
    };
    if time.elapsed_secs() < after + *taken as f32 * SPACING {
        return;
    }
    let burst = options.burst.max(1);
    if *taken == burst {
        exit.write(AppExit::Success);
        return;
    }
    let path = if burst > 1 {
        path.with_extension(format!("{taken}.png", taken = *taken))
    } else {
        path.clone()
    };
    *taken += 1;
    commands
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(path));
    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(bevy::diagnostic::Diagnostic::average);
    info!("average fps: {:.0}", fps.unwrap_or_default());
}
