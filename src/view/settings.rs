//! Player preferences: stored on disk, applied live, edited from the menu or while paused.

use super::camera::{MainCamera, TelescopeCamera};
use super::ui::{Clickable, DIM, Fonts, Tone, clickable, set_text};
use crate::store;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};
use serde::{Deserialize, Serialize};

const FILE: &str = "settings.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Quality {
    Low,
    Medium,
    High,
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

impl Flight {
    pub fn name(self) -> &'static str {
        match self {
            Self::Steady => "Estabilizada",
            Self::Assisted => "Assistida",
            Self::Raw => "Inércia pura",
        }
    }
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
    pub quality: Quality,
    /// Interface size, percent.
    pub interface: u8,
    pub show_keys: bool,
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
            interface: 100,
            show_keys: true,
            flight: Flight::Steady,
        }
    }
}

impl Settings {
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
            Entry::InvertY => self.invert_y = !self.invert_y,
            Entry::Fullscreen => self.fullscreen = !self.fullscreen,
            Entry::Keys => self.show_keys = !self.show_keys,
            Entry::Flight => {
                self.flight = match (self.flight, step > 0) {
                    (Flight::Steady, true) | (Flight::Raw, false) => Flight::Assisted,
                    (Flight::Assisted | Flight::Raw, true) => Flight::Raw,
                    (Flight::Assisted | Flight::Steady, false) => Flight::Steady,
                }
            }
            Entry::Quality => {
                self.quality = match (self.quality, step > 0) {
                    (Quality::Low, true) | (Quality::High, false) => Quality::Medium,
                    (Quality::Medium | Quality::High, true) => Quality::High,
                    (Quality::Medium | Quality::Low, false) => Quality::Low,
                }
            }
        }
    }

    fn read(&self, entry: Entry) -> String {
        let yes = |on: bool| if on { "Sim" } else { "Não" }.to_string();
        match entry {
            Entry::Effects => format!("{}%", u32::from(self.effects) * 10),
            Entry::Music => format!("{}%", u32::from(self.music) * 10),
            Entry::Sensitivity => format!("{}%", u32::from(self.sensitivity) * 10),
            Entry::Interface => format!("{}%", self.interface),
            Entry::InvertY => yes(self.invert_y),
            Entry::Fullscreen => yes(self.fullscreen),
            Entry::Keys => yes(self.show_keys),
            Entry::Flight => self.flight.name().to_string(),
            Entry::Quality => match self.quality {
                Quality::Low => "Baixa",
                Quality::Medium => "Média",
                Quality::High => "Alta",
            }
            .to_string(),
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
    Interface,
    Keys,
    Flight,
}

impl Entry {
    const ALL: [(Self, &'static str); 9] = [
        (Self::Flight, "Pilotagem"),
        (Self::Effects, "Volume dos efeitos"),
        (Self::Music, "Volume da música"),
        (Self::Sensitivity, "Velocidade do mouse"),
        (Self::InvertY, "Inverter eixo vertical"),
        (Self::Fullscreen, "Tela cheia"),
        (Self::Quality, "Qualidade gráfica"),
        (Self::Interface, "Tamanho da interface"),
        (Self::Keys, "Mostrar teclas na batalha"),
    ];
}

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(store::load::<Settings>(FILE).unwrap_or_default())
            .add_systems(
                Update,
                (
                    apply,
                    keep.run_if(resource_changed::<Settings>),
                    show_values,
                ),
            );
    }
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
    options: Res<super::Options>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut scale: ResMut<UiScale>,
    mut suns: Query<&mut DirectionalLight>,
    main: Single<(Entity, &mut Bloom), With<MainCamera>>,
    telescope: Single<Entity, With<TelescopeCamera>>,
) {
    if !settings.is_changed() {
        return;
    }
    scale.0 = f32::from(settings.interface) / 100.0;
    let mode = if settings.fullscreen && !options.windowed {
        WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
    } else {
        WindowMode::Windowed
    };
    if window.mode != mode {
        window.mode = mode;
    }
    let (samples, shadows) = match settings.quality {
        Quality::Low => (Msaa::Off, false),
        Quality::Medium => (Msaa::Sample2, true),
        Quality::High => (Msaa::Sample4, true),
    };
    for mut sun in &mut suns {
        sun.shadow_maps_enabled = shadows;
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

/// Rows of the settings form; the caller provides the surrounding column.
pub fn spawn_form(parent: &mut ChildSpawnerCommands, f: &Fonts) {
    for (entry, label) in Entry::ALL {
        parent
            .spawn(Node {
                align_items: AlignItems::Center,
                column_gap: px(8),
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Node {
                        width: px(230),
                        ..default()
                    },
                    children![f.text(label, 15.0, DIM)],
                ));
                let mut step = |sign: &str, change: i8| {
                    row.spawn((
                        clickable(
                            Tone::Plain,
                            Node {
                                width: px(30),
                                height: px(30),
                                ..default()
                            },
                        ),
                        children![f.bold(sign, 16.0, super::ui::TEXT)],
                        observe(move |_: On<Activate>, mut settings: ResMut<Settings>| {
                            settings.nudge(entry, change);
                        }),
                    ));
                };
                step("\u{2212}", -1);
                step("+", 1);
                row.spawn((
                    Node {
                        width: px(70),
                        margin: UiRect::left(px(8)),
                        ..default()
                    },
                    children![(f.bold("", 15.0, super::ui::TEXT), entry)],
                ));
            });
    }
}

fn show_values(
    settings: Res<Settings>,
    mut values: Query<(&Entry, &mut Text), Without<Clickable>>,
) {
    for (entry, mut text) in &mut values {
        set_text(&mut text, settings.read(*entry));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::published;

    #[test]
    fn every_entry_stays_in_range() {
        for (entry, _) in Entry::ALL {
            let mut settings = Settings::default();
            for step in [1, -1] {
                for _ in 0..40 {
                    settings.nudge(entry, step);
                    assert!(settings.effects <= 10 && settings.music <= 10);
                    assert!((70..=160).contains(&settings.interface));
                    assert!((2..=30).contains(&settings.sensitivity));
                }
            }
        }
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
            published::read::<Settings>(&version, &text, &["flight_assist"]);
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
            interface: 130,
            show_keys: false,
            flight: Flight::Raw,
        };
        published::write(FILE, &sample);
    }
}
