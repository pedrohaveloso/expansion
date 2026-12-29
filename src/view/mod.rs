//! Everything on screen and through the speakers. Reads the simulation, never edits it,
//! except for the controls of the player's ship.

mod analysis;
mod arcs;
mod audio;
mod bearing;
mod blocks;
mod budget;
mod cache;
mod camera;
mod campaign;
mod chart;
mod chronicle;
mod console;
mod damage;
mod flights;
mod fx;
pub(crate) mod game;
mod ghost;
mod glyphs;
mod hud;
mod hulls;
mod keys;
mod lessons;
mod loading;
mod markings;
mod menu;
mod meshes;
mod meter;
mod munitions;
mod muster;
mod noise;
mod online;
mod plan;
mod portraits;
mod quantity;
mod radar;
mod reach;
mod records;
pub mod reel;
mod rescue;
mod roam;
mod rocks;
mod ruins;
mod scores;
mod session;
mod settings;
mod sharpness;
mod sheet;
mod ships;
mod sky;
mod splash;
mod sprites;
mod squad;
mod textures;
mod tour;
mod tree;
mod ui;
mod update;
mod vistas;
mod workshop;
mod world;
mod wrecks;

use crate::sim::fit::Fit;
use crate::sim::spec::ShipClass;
use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::diagnostic::RenderDiagnosticsPlugin;
use bevy::render::settings::{MemoryHints, WgpuSettings};
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{PresentMode, WindowMode, WindowResolution};
use game::{Game, Screen, Setup, step_battle};
use std::path::PathBuf;

/// Command line switches.
#[derive(Resource, Debug, Clone, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent command line switches"
)]
pub struct Options {
    pub windowed: bool,
    /// Corner of the window on the desktop, in pixels: fills the monitor that starts there
    /// instead of the main one.
    pub at: Option<(i32, i32)>,
    /// Start a battle with the computer on every bridge.
    pub demo: bool,
    /// With `--demo`, move the camera around as somebody playing would.
    pub roam: bool,
    /// Save a frame after this many seconds, then quit.
    pub shot: Option<(PathBuf, f32)>,
    /// Save a picture of every menu page in this folder, then quit.
    pub album: Option<PathBuf>,
    /// Frames to save, two seconds apart, numbered when there is more than one.
    pub burst: u32,
    /// Index into `ShipClass::ALL`.
    pub ship: Option<usize>,
    /// 0 duel, 1 fleets, 2 all three factions.
    pub preset: usize,
    pub distance: Option<f64>,
    /// Menu page to open: 1 training, 2 campaign, 3 operations, 4 survival, 5 custom,
    /// 6 settings, 7 playing with friends, 8 career, 9 technology tree,
    /// 10 munitions, 11 protection analysis.
    pub page: usize,
    /// Slot of the workshop to open, from the top of its column.
    pub slot: usize,
    /// With `--demo`: 0 custom, 1.. an operation, 20 survival, 21 career, 30.. a lesson.
    pub mode: usize,
    /// Simulated seconds per second, for captures of late moments.
    pub rate: Option<f64>,
    /// Visit every screen automatically and quit.
    pub tour: bool,
    /// Blow up the player's ship after this many seconds, to look at the wreck.
    pub doom: Option<f64>,
    /// Index into `Place::ALL`.
    pub place: usize,
    /// Open the pause menu, or the board with every key, as soon as the battle starts.
    pub pause: bool,
    pub keys: bool,
    /// Open the tactical chart as soon as the battle starts.
    pub chart: bool,
    /// Open the damage control board as soon as the battle starts.
    pub board: bool,
    /// Keep the table of who did what open.
    pub scores: bool,
    /// Weapon in hand, from 1 to 5, or 6 for the orders of the craft.
    pub weapon: usize,
    /// Open a room at once; with `--demo`, start when `guests` people arrive.
    pub host: bool,
    pub guests: usize,
    /// Enter the room with this code at once.
    pub join: Option<String>,
    /// Percentage of the memory of the card the game may use, to try it on a smaller one.
    pub card: Option<u8>,
    /// Write performance readings to the log every second.
    pub meter: bool,
    /// Save every frame of a stretch of the battle, then quit.
    pub film: Option<reel::Reel>,
    /// How good the crews against us are, from 0 to 1.
    pub skill: Option<f64>,
    /// Parts fitted to the ship of `--ship`, as in the workshop.
    pub fit: Option<Fit>,
    /// Makes a battle happen the same way every time.
    pub seed: Option<u64>,
}

impl Options {
    /// Nobody is at the mouse: a picture is about to be taken.
    pub fn is_capture(&self) -> bool {
        self.shot.is_some() || self.album.is_some()
    }

    /// Runs by itself and closes when it is done: nobody would answer if it opened again.
    fn is_unattended(&self) -> bool {
        self.is_capture() || self.film.is_some() || self.tour
    }

    /// What `--mode` stands for.
    fn battle_mode(&self) -> game::Mode {
        match self.mode {
            0 => game::Mode::Custom,
            20 => game::Mode::Survival,
            21 => game::Mode::Career,
            22 => game::Mode::Range,
            lesson @ 30.. => game::Mode::Lesson((lesson - 30) % lessons::LESSONS.len()),
            number => game::Mode::Operation((number - 1) % crate::sim::scenario::OPERATIONS.len()),
        }
    }
}

/// Memory of the card is reserved a block at a time, and a block only goes back when nothing is
/// left in it. The sizes the library offers left 200 MB of a large battle unused.
const BLOCK: u64 = 8 << 20;

pub fn run(options: Options) -> AppExit {
    let mode = if options.windowed || options.at.is_some() {
        WindowMode::Windowed
    } else {
        WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
    };
    let window = Window {
        title: "Expansion".into(),
        name: Some("expansion".into()),
        resolution: WindowResolution::new(1920, 1080),
        present_mode: PresentMode::AutoVsync,
        // Monitors are not known yet at this point, but the desktop has fixed coordinates.
        position: options.at.map_or(WindowPosition::Automatic, |(x, y)| {
            WindowPosition::At(IVec2::new(x, y))
        }),
        decorations: options.at.is_none(),
        // Nobody plays a capture, and whoever is at the computer is typing somewhere else.
        focused: !options.is_capture(),
        mode,
        ..default()
    };
    let classes = ShipClass::ALL;
    let (ship, foe) = tree::last_choices();
    let mut setup = Setup {
        player: options
            .ship
            .map_or(ship, |ship| classes[ship % classes.len()]),
        foe,
        ..default()
    };
    match options.preset {
        0 => setup.apply_duel(),
        1 => setup.apply_even(2, 8),
        2 => setup.apply_even(3, 9),
        3 => setup.apply_even(2, 32),
        _ => setup.apply_even(2, 64),
    }
    if let Some(distance) = options.distance {
        setup.distance = distance;
    }
    if let Some(skill) = options.skill {
        setup.skill = skill;
    }
    let places = crate::sim::field::Place::ALL;
    setup.place = places[options.place % places.len()];
    let (class, fit) = (setup.player, options.fit);
    let mut app = App::new();
    if options.film.is_some() {
        app.add_plugins(reel::ReelPlugin);
    }
    if options.meter {
        app.add_plugins(meter::MeterPlugin);
    }
    if options.tour {
        app.add_plugins(tour::TourPlugin);
    }
    let graphics = WgpuSettings {
        memory_hints: MemoryHints::Manual {
            suballocated_device_memory_block_size: BLOCK..BLOCK + 1,
        },
        ..default()
    };
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(window),
                ..default()
            })
            .set(RenderPlugin {
                render_creation: graphics.into(),
                ..default()
            }),
    )
    .add_plugins((
        FrameTimeDiagnosticsPlugin::default(),
        // How long the card works on a frame, which `sharpness.rs` goes by.
        RenderDiagnosticsPlugin,
    ))
    .insert_resource(menu::AutoStart(
        (options.demo && !options.host && options.join.is_none()).then(|| options.battle_mode()),
    ))
    .insert_resource(setup)
    .insert_resource(menu::Page::numbered(options.page))
    .insert_resource(workshop::Slot::numbered(options.slot))
    .insert_resource(options)
    .init_state::<Screen>()
    .add_systems(PreStartup, ui::load_style.after(world::load_palette))
    .add_systems(PostStartup, |mut next: ResMut<NextState<Screen>>| {
        next.set(Screen::Menu);
    })
    .add_plugins((
        (world::WorldPlugin, sky::SkyPlugin, ui::UiKitPlugin),
        (settings::SettingsPlugin, keys::KeysPlugin),
        session::SessionPlugin,
        (radar::RadarPlugin, loading::LoadingPlugin),
        records::RecordsPlugin,
        lessons::LessonsPlugin,
        campaign::CampaignPlugin,
        (ships::ShipsPlugin, wrecks::WrecksPlugin, ruins::RuinsPlugin),
        rocks::RocksPlugin,
        (
            fx::FxPlugin,
            sprites::SpritesPlugin,
            sharpness::SharpnessPlugin,
            (budget::BudgetPlugin, rescue::RescuePlugin),
        ),
        (camera::CameraPlugin, chart::ChartPlugin),
        (
            hud::HudPlugin,
            console::ConsolePlugin,
            squad::SquadPlugin,
            (scores::ScoresPlugin, bearing::BearingPlugin),
            flights::FlightsPlugin,
            reach::ReachPlugin,
            damage::DamagePlugin,
        ),
        (ghost::GhostPlugin, chronicle::ChroniclePlugin),
        (
            menu::MenuPlugin,
            online::OnlinePlugin,
            tree::TreePlugin,
            (analysis::AnalysisPlugin, arcs::ArcsPlugin),
        ),
        (audio::SoundPlugin, update::UpdatePlugin),
    ))
    .add_systems(Update, step_battle.run_if(in_state(Screen::Battle)))
    .add_systems(Startup, move |mut progress: ResMut<tree::Progress>| {
        if let Some(fit) = fit {
            let mut loadout = progress.0.loadout(class);
            loadout.set_fit(class, fit);
            progress.0.set_loadout(class, loadout);
        }
    })
    .add_systems(
        Update,
        (
            pause_when_unfocused,
            stage,
            take_shot,
            (turn_album, fill_album).chain(),
        ),
    );

    splash::install(&mut app);
    app.run()
}

fn pause_when_unfocused(
    window: Single<&Window>,
    options: Res<Options>,
    game: Option<ResMut<Game>>,
) {
    if let Some(mut game) = game
        && !options.demo
        && !options.tour
        && game.hold.away == window.focused
    {
        game.hold.away = !window.focused;
    }
}

/// Development switches that act on the battle itself.
fn stage(
    options: Res<Options>,
    game: Option<ResMut<Game>>,
    mut chart: ResMut<chart::Chart>,
    mut helm: ResMut<camera::Helm>,
    mut board: ResMut<damage::Board>,
) {
    let Some(mut game) = game else {
        return;
    };
    if options.chart {
        chart.open = true;
    }
    if options.board {
        board.open = true;
    }
    if options.keys {
        helm.help = true;
    }
    helm.take(options.weapon);
    if options.pause && !game.hold.loading {
        game.hold.menu = true;
    }
    if options.doom.is_some_and(|time| game.battle.time > time) && !game.me().destroyed {
        let player = game.player.0;
        let mut events = Vec::new();
        game.battle.ships[player].blow_up(crate::sim::Loss::Magazine, &mut events);
        game.battle.events.append(&mut events);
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

/// One launch for every page: opening the game takes longer than looking at it.
fn fill_album(
    mut commands: Commands,
    time: Res<Time>,
    options: Res<Options>,
    mut page: ResMut<menu::Page>,
    mut next: Local<(usize, f32)>,
    mut exit: MessageWriter<AppExit>,
) {
    /// Seconds for the ship and its pictures to arrive, first at startup and then on a page.
    const OPENING: f32 = 3.0;
    const SETTLE: f32 = 1.0;
    let Some(folder) = &options.album else {
        return;
    };
    let (shown, due) = &mut *next;
    if *shown == 0 {
        *due = OPENING;
        *shown = 1;
        *page = menu::Page::numbered(0);
    }
    if time.elapsed_secs() < *due {
        return;
    }
    if *shown > menu::Page::COUNT {
        exit.write(AppExit::Success);
        return;
    }
    let path = folder.join(format!("page{}.png", *shown - 1));
    commands
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(path));
    // The picture is taken at the end of this frame, so the page may only turn on the next.
    commands.insert_resource(Turn(*shown));
    *shown += 1;
    *due = time.elapsed_secs() + SETTLE;
}

/// Page of the album to show once the last picture was taken.
#[derive(Resource)]
struct Turn(usize);

fn turn_album(
    mut commands: Commands,
    turn: Option<Res<Turn>>,
    pending: Query<(), With<Screenshot>>,
    mut page: ResMut<menu::Page>,
) {
    if let Some(turn) = turn
        && pending.is_empty()
    {
        *page = menu::Page::numbered(turn.0);
        commands.remove_resource::<Turn>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    /// Where startup time goes: `cargo test --lib startup_report -- --ignored --nocapture`.
    #[test]
    #[ignore = "timing report, not a check"]
    #[expect(clippy::print_stdout, reason = "the report is the point")]
    fn startup_report() {
        let clock = |name: &str, work: &mut dyn FnMut()| {
            let start = Instant::now();
            work();
            println!("{name:24} {:.2} s", start.elapsed().as_secs_f32());
        };
        let faction = crate::sim::spec::Faction::Earth;
        clock("hull texture", &mut || {
            drop(textures::hull_surface(faction));
        });
        clock("machinery texture", &mut || {
            drop(textures::machinery_surface());
        });
        clock("rock texture", &mut || drop(textures::rock_surface()));
        clock("planet", &mut || {
            drop(textures::planet(textures::Planet::Saturn, None));
        });
        clock("flag", &mut || drop(textures::flag(faction)));
        clock("pictograms", &mut || {
            for glyph in glyphs::Glyph::ALL {
                drop(glyphs::draw(*glyph));
            }
        });
        clock("views of the places", &mut || {
            drop(vistas::views());
        });
        clock("arsenal", &mut || drop(portraits::armory()));
        clock("sprite atlas", &mut || drop(textures::sprite_atlas()));
        clock("sounds", &mut || drop(audio::render_all()));
        clock("every ship model", &mut || {
            for class in ShipClass::EVERY {
                drop(hulls::model(hulls::Coat::plain(class)));
            }
        });
        clock("one rock shape", &mut || drop(rocks::rock_mesh(1)));
    }
}
