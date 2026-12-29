//! Player preferences: stored on disk, applied live, edited from the menu or while paused.

use super::budget::Thrift;
use super::cache;
use super::camera::{MainCamera, TelescopeCamera};
use super::game::Screen;
use super::glyphs::Glyph;
use super::ui::{Clickable, Drawing, Style, Tone, clickable, column, row, set_text};
use crate::store;
use bevy::light::DirectionalLightShadowMap;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

const FILE: &str = "settings.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Quality {
    Low,
    Medium,
    High,
}

/// How much the edges are smoothed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Edges {
    Rough,
    Smooth,
    Smoothest,
}

/// Frames per second nobody needs to go beyond.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Pace {
    /// As many as the screen shows.
    #[default]
    Screen,
    Sixty,
    Forty,
    Thirty,
}

impl Pace {
    const ALL: [Self; 4] = [Self::Screen, Self::Sixty, Self::Forty, Self::Thirty];

    /// Shortest time a frame may take.
    fn frame(self) -> Option<Duration> {
        let rate = match self {
            Self::Screen => return None,
            Self::Sixty => 60,
            Self::Forty => 40,
            Self::Thirty => 30,
        };
        Some(Duration::from_secs(1) / rate)
    }
}

/// How much of the drift the ship handles on its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Flight {
    /// Thrusters wear the sideways drift down; speed along the nose stays.
    #[default]
    Steady,
    /// The drive itself turns to cancel drift, and the speed settles on its own.
    Assisted,
    /// Nothing but the engine.
    Raw,
}

#[derive(Resource, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Volumes in tenths.
    pub effects: u8,
    pub music: u8,
    /// Mouse speed, 10 is the default.
    pub sensitivity: u8,
    pub invert_y: bool,
    pub fullscreen: bool,
    /// What the three below follow until somebody changes one of them.
    pub quality: Quality,
    pub shadows: Option<bool>,
    pub edges: Option<Edges>,
    /// Every spark and wisp of smoke, or half of them.
    pub lavish: Option<bool>,
    pub pace: Pace,
    /// Draw the scene with fewer pixels while the graphics card cannot keep up.
    pub adapt: bool,
    /// Interface size, percent.
    pub interface: u8,
    pub flight: Flight,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            effects: 8,
            music: 6,
            sensitivity: 10,
            invert_y: false,
            fullscreen: true,
            quality: Quality::High,
            shadows: None,
            edges: None,
            lavish: None,
            pace: Pace::Screen,
            adapt: true,
            interface: 100,
            flight: Flight::Steady,
        }
    }
}

impl Settings {
    fn has_shadows(&self) -> bool {
        self.shadows.unwrap_or(self.quality != Quality::Low)
    }

    pub fn edges(&self) -> Edges {
        self.edges.unwrap_or(match self.quality {
            Quality::Low => Edges::Rough,
            Quality::Medium => Edges::Smooth,
            Quality::High => Edges::Smoothest,
        })
    }

    fn is_lavish(&self) -> bool {
        self.lavish.unwrap_or(self.quality != Quality::Low)
    }

    /// Share of the pieces of an explosion that are drawn.
    pub fn effects_share(&self) -> f32 {
        if self.is_lavish() { 1.0 } else { 0.5 }
    }

    pub fn effects_volume(&self) -> f32 {
        f32::from(self.effects) / 10.0
    }

    pub fn music_volume(&self) -> f32 {
        f32::from(self.music) / 10.0
    }

    fn nudge(&mut self, entry: Entry, step: i8) {
        let shift = |value: u8, size: u8, low: u8, high: u8| {
            let moved = i16::from(value) + i16::from(step) * i16::from(size);
            moved.clamp(i16::from(low), i16::from(high)) as u8
        };
        match entry {
            Entry::Effects => self.effects = shift(self.effects, 1, 0, 10),
            Entry::Music => self.music = shift(self.music, 1, 0, 10),
            Entry::Sensitivity => self.sensitivity = shift(self.sensitivity, 1, 2, 30),
            Entry::Interface => self.interface = shift(self.interface, 10, 70, 160),
            Entry::InvertY
            | Entry::Fullscreen
            | Entry::Flight
            | Entry::Quality
            | Entry::Shadows
            | Entry::Edges
            | Entry::Lavish
            | Entry::Pace
            | Entry::Adapt => {}
        }
    }

    /// Position of an entry between its ends, and the words beside it.
    fn read(&self, entry: Entry) -> (f32, String) {
        let level = |value: u8, low: u8, high: u8, percent: u32| {
            let share = f32::from(value - low) / f32::from(high - low);
            (share, format!("{percent}%"))
        };
        match entry {
            Entry::Effects => level(self.effects, 0, 10, u32::from(self.effects) * 10),
            Entry::Music => level(self.music, 0, 10, u32::from(self.music) * 10),
            Entry::Sensitivity => level(self.sensitivity, 2, 30, u32::from(self.sensitivity) * 10),
            Entry::Interface => level(self.interface, 70, 160, u32::from(self.interface)),
            Entry::InvertY
            | Entry::Fullscreen
            | Entry::Flight
            | Entry::Quality
            | Entry::Shadows
            | Entry::Edges
            | Entry::Lavish
            | Entry::Pace
            | Entry::Adapt => (0.0, String::new()),
        }
    }

    /// Which of `Entry::options` is in force.
    fn option(&self, entry: Entry) -> usize {
        match entry {
            Entry::InvertY => usize::from(self.invert_y),
            Entry::Fullscreen => usize::from(self.fullscreen),
            Entry::Flight => self.flight as usize,
            Entry::Quality => self.quality as usize,
            Entry::Shadows => usize::from(self.has_shadows()),
            Entry::Edges => self.edges() as usize,
            Entry::Lavish => usize::from(self.is_lavish()),
            Entry::Pace => self.pace as usize,
            Entry::Adapt => usize::from(self.adapt),
            Entry::Effects | Entry::Music | Entry::Sensitivity | Entry::Interface => 0,
        }
    }

    fn choose(&mut self, entry: Entry, option: usize) {
        match entry {
            Entry::InvertY => self.invert_y = option == 1,
            Entry::Fullscreen => self.fullscreen = option == 1,
            Entry::Adapt => self.adapt = option == 1,
            Entry::Flight => self.flight = [Flight::Steady, Flight::Assisted, Flight::Raw][option],
            Entry::Quality => {
                self.quality = [Quality::Low, Quality::Medium, Quality::High][option];
                (self.shadows, self.edges, self.lavish) = (None, None, None);
            }
            Entry::Shadows => self.shadows = Some(option == 1),
            Entry::Edges => {
                self.edges = Some([Edges::Rough, Edges::Smooth, Edges::Smoothest][option]);
            }
            Entry::Lavish => self.lavish = Some(option == 1),
            Entry::Pace => self.pace = Pace::ALL[option],
            Entry::Effects | Entry::Music | Entry::Sensitivity | Entry::Interface => {}
        }
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Entry {
    Effects,
    Music,
    Sensitivity,
    InvertY,
    Fullscreen,
    Quality,
    Shadows,
    Edges,
    Lavish,
    Pace,
    Adapt,
    Interface,
    Flight,
}

impl Entry {
    /// Grouped by what they are about.
    const GROUPS: [(Glyph, &'static [(Self, &'static str)]); 3] = [
        (
            Glyph::Training,
            &[
                (Self::Flight, "Pilotagem"),
                (Self::Sensitivity, "Velocidade do mouse"),
                (Self::InvertY, "Inverter eixo vertical"),
            ],
        ),
        (
            Glyph::Signal,
            &[
                (Self::Effects, "Volume dos efeitos"),
                (Self::Music, "Volume da música"),
            ],
        ),
        (
            Glyph::Hunter,
            &[
                (Self::Fullscreen, "Tela cheia"),
                (Self::Quality, "Qualidade gráfica"),
                (Self::Shadows, "Sombras"),
                (Self::Edges, "Serrilhado"),
                (Self::Lavish, "Efeitos"),
                (Self::Pace, "Quadros por segundo"),
                (Self::Adapt, "Resolução automática"),
                (Self::Interface, "Tamanho da interface"),
            ],
        ),
    ];

    /// Names of the options; empty for what is set along a scale.
    fn options(self) -> &'static [&'static str] {
        match self {
            Self::InvertY | Self::Fullscreen | Self::Shadows | Self::Adapt => &["Não", "Sim"],
            Self::Flight => &["Estabilizada", "Assistida", "Inércia pura"],
            Self::Quality => &["Baixa", "Média", "Alta"],
            Self::Edges => &["Normal", "Suave", "Mais suave"],
            Self::Lavish => &["Metade", "Todos"],
            Self::Pace => &["Tela", "60", "40", "30"],
            Self::Effects | Self::Music | Self::Sensitivity | Self::Interface => &[],
        }
    }
}

/// One option of an entry.
#[derive(Component)]
struct Pick(Entry, usize);

/// Words on an option, which change colour with it.
#[derive(Component)]
struct PickLabel(Entry, usize);

/// Filled part of a scale.
#[derive(Component)]
struct Fill(Entry);

/// Bytes the cache takes on disk, as last measured.
#[derive(Resource, Default)]
struct Kept {
    bytes: u64,
    /// Seconds until it is worth looking again.
    due: f32,
}

/// Where that is written.
#[derive(Component)]
struct KeptLabel;

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(store::load::<Settings>(FILE).unwrap_or_default())
            .init_resource::<Kept>()
            .add_systems(
                Update,
                (
                    apply,
                    fit_interface,
                    keep.run_if(resource_changed::<Settings>),
                    (show_values, show_kept).in_set(Drawing::Fill),
                ),
            )
            .add_systems(Last, hold_pace);
    }
}

/// Waits out the rest of a frame that ended too soon. Sleeping alone wakes up late, so the
/// last stretch is spent awake.
fn hold_pace(settings: Res<Settings>, mut last: Local<Option<Instant>>) {
    const AWAKE: Duration = Duration::from_micros(1_500);
    if let (Some(frame), Some(before)) = (settings.pace.frame(), *last) {
        let due = before + frame;
        if let Some(rest) = due.checked_duration_since(Instant::now() + AWAKE) {
            std::thread::sleep(rest);
        }
        while Instant::now() < due {
            std::thread::yield_now();
        }
        // Counting from when it was due keeps the rate even; a long frame starts it anew.
        let now = Instant::now();
        *last = Some(if now - due < frame { due } else { now });
        return;
    }
    *last = Some(Instant::now());
}

fn keep(settings: Res<Settings>) {
    if settings.is_added() {
        return;
    }
    if let Err(error) = store::save(FILE, &*settings) {
        warn!("settings not saved: {error}");
    }
}

/// Pushes preferences into the engine whenever they change, including on the first frame.
fn apply(
    mut commands: Commands,
    settings: Res<Settings>,
    thrift: Res<Thrift>,
    options: Res<super::Options>,
    mut shadows: ResMut<DirectionalLightShadowMap>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut suns: Query<&mut DirectionalLight>,
    main: Single<(Entity, &mut Bloom), With<MainCamera>>,
    telescope: Single<Entity, With<TelescopeCamera>>,
) {
    if !settings.is_changed() && !thrift.is_changed() {
        return;
    }
    shadows.size = thrift.shadow_size();
    let placed = options.windowed || options.at.is_some();
    let mode = if settings.fullscreen && !placed {
        WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
    } else {
        WindowMode::Windowed
    };
    if window.mode != mode {
        window.mode = mode;
    }
    let samples = match thrift.edges(settings.edges()) {
        Edges::Rough => Msaa::Off,
        Edges::Smooth => Msaa::Sample2,
        Edges::Smoothest => Msaa::Sample4,
    };
    for mut sun in &mut suns {
        sun.shadow_maps_enabled = settings.has_shadows();
    }
    let (camera, mut bloom) = main.into_inner();
    bloom.intensity = if settings.quality == Quality::Low {
        0.10
    } else {
        0.14
    };
    commands.entity(camera).insert(samples);
    commands.entity(*telescope).insert(samples);
}

/// Space the screens are laid out for. The console of the battle takes the whole width.
const MENU: Vec2 = Vec2::new(1900.0, 1010.0);
const BATTLE: Vec2 = Vec2::new(1920.0, 1000.0);

/// Interface size that was asked for, or the largest at which nothing overlaps.
fn fitted(interface: u8, window: Vec2, layout: Vec2) -> f32 {
    let room = (window / layout).min_element().max(0.1);
    (f32::from(interface) / 100.0).min(room)
}

fn fit_interface(
    settings: Res<Settings>,
    screen: Res<State<Screen>>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut scale: ResMut<UiScale>,
) {
    let layout = if *screen.get() == Screen::Battle {
        BATTLE
    } else {
        MENU
    };
    let size = fitted(settings.interface, window.size(), layout);
    if (scale.0 - size).abs() > 1e-3 {
        scale.0 = size;
    }
}

/// The whole form, `width` wide and with lines of the given height.
pub fn spawn_form(parent: &mut ChildSpawnerCommands, f: &Style, width: f32, height: f32) {
    for (glyph, entries) in Entry::GROUPS {
        spawn_group(parent, f, glyph, height, |rows| {
            for (entry, label) in entries {
                spawn_line(rows, f, label, [width, height], |control| {
                    if entry.options().is_empty() {
                        spawn_scale(control, f, *entry);
                    } else {
                        spawn_options(control, f, *entry);
                    }
                });
            }
        });
    }
    spawn_group(parent, f, Glyph::Crate, height, |rows| {
        spawn_line(
            rows,
            f,
            "Cache de naves e texturas",
            [width, height],
            |control| {
                control.spawn((
                    Node {
                        margin: UiRect::right(px(14)),
                        ..default()
                    },
                    children![(f.bold("", 20.0, f.livery.pale), KeptLabel)],
                ));
                control.spawn((
                    clickable(Tone::Plain, button()),
                    children![f.bold("Apagar", 18.0, f.livery.pale)],
                    observe(|_: On<Activate>, mut kept: ResMut<Kept>| {
                        if let Err(error) = cache::clear() {
                            warn!("cache not cleared: {error}");
                        }
                        kept.due = 0.0;
                    }),
                ));
            },
        );
    });
}

fn spawn_group(
    parent: &mut ChildSpawnerCommands,
    f: &Style,
    glyph: Glyph,
    height: f32,
    fill: impl FnOnce(&mut ChildSpawnerCommands),
) {
    parent
        .spawn(Node {
            column_gap: px(18),
            margin: UiRect::bottom(px(height * 0.3)),
            ..default()
        })
        .with_children(|group| {
            group.spawn((
                Node {
                    height: px(height),
                    ..row(0.0)
                },
                children![f.glyph(glyph, 28.0, f.livery.mark)],
            ));
            group.spawn(column(6.0)).with_children(fill);
        });
}

fn spawn_line(
    rows: &mut ChildSpawnerCommands,
    f: &Style,
    label: &str,
    [width, height]: [f32; 2],
    fill: impl FnOnce(&mut ChildSpawnerCommands),
) {
    rows.spawn(Node {
        width: px(width - 46.0),
        height: px(height),
        justify_content: JustifyContent::SpaceBetween,
        ..row(12.0)
    })
    .with_children(|line| {
        line.spawn(f.bold(label, 23.0, f.livery.pale));
        line.spawn(row(2.0)).with_children(fill);
    });
}

fn button() -> Node {
    Node {
        height: px(38),
        min_width: px(64),
        padding: UiRect::horizontal(px(12)),
        ..default()
    }
}

/// The game adds to the cache while the form is open, so it looks again now and then.
fn show_kept(
    time: Res<Time<Real>>,
    mut kept: ResMut<Kept>,
    mut labels: Query<(&mut Text, Ref<KeptLabel>)>,
) {
    if labels.is_empty() {
        return;
    }
    kept.due -= time.delta_secs();
    if kept.due <= 0.0 || labels.iter().any(|(_, label)| label.is_added()) {
        *kept = Kept {
            bytes: cache::size(),
            due: 1.0,
        };
    }
    for (mut text, _) in &mut labels {
        set_text(&mut text, megabytes(kept.bytes));
    }
}

fn megabytes(bytes: u64) -> String {
    format!("{} MB", bytes.div_ceil(1_000_000))
}

fn spawn_options(control: &mut ChildSpawnerCommands, f: &Style, entry: Entry) {
    for (index, name) in entry.options().iter().enumerate() {
        control.spawn((
            clickable(Tone::Plain, button()),
            Pick(entry, index),
            children![(f.bold(name, 18.0, f.livery.pale), PickLabel(entry, index))],
            observe(move |_: On<Activate>, mut settings: ResMut<Settings>| {
                settings.choose(entry, index);
            }),
        ));
    }
}

fn spawn_scale(control: &mut ChildSpawnerCommands, f: &Style, entry: Entry) {
    control.spawn((
        Node {
            width: px(60),
            justify_content: JustifyContent::FlexEnd,
            margin: UiRect::right(px(10)),
            ..default()
        },
        children![(f.bold("", 20.0, f.livery.pale), entry)],
    ));
    let step = |glyph: Glyph, change: i8| {
        (
            clickable(
                Tone::Plain,
                Node {
                    width: px(38),
                    height: px(38),
                    ..default()
                },
            ),
            children![f.glyph(glyph, 16.0, f.livery.pale)],
            observe(move |_: On<Activate>, mut settings: ResMut<Settings>| {
                settings.nudge(entry, change);
            }),
        )
    };
    control.spawn(step(Glyph::Minus, -1));
    control.spawn((
        Node {
            width: px(150),
            height: px(8),
            margin: UiRect::horizontal(px(8)),
            ..default()
        },
        BackgroundColor(f.livery.deep),
        children![(
            Fill(entry),
            Node {
                height: percent(100),
                ..default()
            },
            BackgroundColor(f.livery.mark),
        )],
    ));
    control.spawn(step(Glyph::Plus, 1));
}

fn show_values(
    settings: Res<Settings>,
    style: Res<Style>,
    mut values: Query<(&Entry, &mut Text)>,
    mut fills: Query<(&Fill, &mut Node)>,
    mut picks: Query<(&Pick, &mut Clickable)>,
    mut labels: Query<(&PickLabel, &mut TextColor)>,
) {
    for (entry, mut text) in &mut values {
        set_text(&mut text, settings.read(*entry).1);
    }
    for (fill, mut node) in &mut fills {
        let width = percent(settings.read(fill.0).0 * 100.0);
        if node.width != width {
            node.width = width;
        }
    }
    let tone = |entry: Entry, option: usize| {
        if settings.option(entry) == option {
            Tone::Chosen
        } else {
            Tone::Plain
        }
    };
    for (pick, mut button) in &mut picks {
        let tone = tone(pick.0, pick.1);
        if button.0 != tone {
            button.0 = tone;
        }
    }
    for (label, mut color) in &mut labels {
        color.set_if_neq(TextColor(style.ink(tone(label.0, label.1))));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::published;

    #[test]
    fn the_quality_rules_whatever_nobody_changed() {
        let mut settings = Settings::default();
        settings.choose(Entry::Quality, 0);
        assert_eq!(
            (settings.has_shadows(), settings.edges()),
            (false, Edges::Rough)
        );
        assert!(settings.effects_share() < 1.0);
        settings.choose(Entry::Shadows, 1);
        assert_eq!(
            (settings.has_shadows(), settings.edges()),
            (true, Edges::Rough)
        );
        // Asking for a quality again starts over.
        settings.choose(Entry::Quality, 1);
        assert_eq!(
            (settings.has_shadows(), settings.edges()),
            (true, Edges::Smooth)
        );
    }

    #[test]
    fn only_an_empty_cache_shows_zero() {
        for (bytes, text) in [(0, "0 MB"), (1, "1 MB"), (62_400_000, "63 MB")] {
            assert_eq!(megabytes(bytes), text);
        }
    }

    #[test]
    fn a_pace_is_the_length_of_a_frame() {
        assert_eq!(Pace::Screen.frame(), None);
        for (pace, millis) in [(Pace::Sixty, 16), (Pace::Forty, 25), (Pace::Thirty, 33)] {
            assert_eq!(pace.frame().map(|frame| frame.as_millis()), Some(millis));
        }
    }

    #[test]
    fn every_entry_stays_in_range() {
        let entries = Entry::GROUPS.iter().flat_map(|(_, entries)| *entries);
        for &(entry, _) in entries {
            let mut settings = Settings::default();
            for option in 0..entry.options().len() {
                settings.choose(entry, option);
                assert_eq!(settings.option(entry), option);
            }
            for step in [1, -1] {
                for _ in 0..40 {
                    settings.nudge(entry, step);
                    assert!(settings.effects <= 10 && settings.music <= 10);
                    assert!((70..=160).contains(&settings.interface));
                    assert!((2..=30).contains(&settings.sensitivity));
                    assert!((0.0..=1.0).contains(&settings.read(entry).0));
                }
            }
        }
    }

    #[test]
    fn the_interface_never_outgrows_the_window() {
        let full = Vec2::new(1920.0, 1080.0);
        assert!((fitted(100, full, MENU) - 1.0).abs() < 1e-6);
        assert!((fitted(70, full, MENU) - 0.7).abs() < 1e-6);
        for window in [full, Vec2::new(1366.0, 768.0), Vec2::new(1280.0, 1024.0)] {
            for layout in [MENU, BATTLE] {
                let size = fitted(160, window, layout);
                assert!((layout * size).cmple(window + 0.01).all(), "{window}");
            }
        }
        // A larger screen gives the setting its whole range back.
        assert!((fitted(130, full * 2.0, MENU) - 1.3).abs() < 1e-6);
    }

    #[test]
    fn files_from_older_versions_fill_in_defaults() {
        let settings: Settings = serde_json::from_str(r#"{ "music": 2 }"#).expect("parsed");
        assert_eq!(settings.music, 2);
        assert_eq!(settings.effects, Settings::default().effects);
    }

    #[test]
    fn published_saves_still_load() {
        for (version, text) in published::saves(FILE) {
            published::read::<Settings>(&version, &text, &["flight_assist", "show_keys"]);
        }
    }

    /// One of the files `scripts/publish.sh` keeps in `tests/saves`. No field has its
    /// default value, so a loss shows.
    #[test]
    #[ignore = "writes a save file"]
    fn sample_save() {
        let sample = Settings {
            effects: 3,
            music: 1,
            sensitivity: 17,
            invert_y: true,
            fullscreen: false,
            quality: Quality::Low,
            shadows: Some(true),
            edges: Some(Edges::Rough),
            lavish: Some(false),
            pace: Pace::Forty,
            adapt: false,
            interface: 130,
            flight: Flight::Raw,
        };
        published::write(FILE, &sample);
    }
}
