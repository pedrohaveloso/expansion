//! Synthesized sound. Vacuum carries none, so the player hears only what shakes their own
//! hull: guns, launches, impacts, the drive, alarms.

use super::camera::concerns_player;
use super::game::{Game, Screen, step_battle};
use super::noise::hash;
use crate::sim::Event;
use crate::sim::damage::Weapon;
use crate::sim::ship::Core;
use bevy::audio::{AudioSource, PlaybackMode, Volume};
use bevy::prelude::*;
use std::f32::consts::TAU;

const RATE: u32 = 32_000;

#[derive(Resource)]
struct Sounds {
    pdc: Handle<AudioSource>,
    rail: Handle<AudioSource>,
    launch: Handle<AudioSource>,
    ping: Handle<AudioSource>,
    slam: Handle<AudioSource>,
    boom: Handle<AudioSource>,
    warning: Handle<AudioSource>,
    alarm: Handle<AudioSource>,
    rumble: Handle<AudioSource>,
    drone: Handle<AudioSource>,
}

#[derive(Component)]
enum Loop {
    Drive,
    Pdc,
}

/// Seconds until each repeating cue may sound again.
#[derive(Resource, Default)]
struct Cues {
    ping: f32,
    warning: f32,
    alarm: f32,
}

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Cues>()
            .add_systems(PreStartup, synthesize)
            .add_systems(Startup, start_ambience)
            .add_systems(OnEnter(Screen::Battle), start_loops)
            .add_systems(
                Update,
                (play_events, mix_loops)
                    .after(step_battle)
                    .run_if(in_state(Screen::Battle)),
            );
    }
}

/// Renders `seconds` of audio from a function of (time, sample index).
fn render(seconds: f32, wave: impl Fn(f32, i32) -> f32) -> AudioSource {
    let count = (seconds * RATE as f32) as u32;
    let bytes = count * 2;
    let mut wav = Vec::with_capacity(44 + bytes as usize);
    wav.extend(b"RIFF");
    wav.extend((36 + bytes).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(RATE.to_le_bytes());
    wav.extend((RATE * 2).to_le_bytes());
    wav.extend(2u16.to_le_bytes());
    wav.extend(16u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend(bytes.to_le_bytes());
    for index in 0..count {
        let sample = wave(index as f32 / RATE as f32, index as i32).clamp(-1.0, 1.0);
        wav.extend(((sample * 32_000.0) as i16).to_le_bytes());
    }
    AudioSource { bytes: wav.into() }
}

/// Noise held for `hold` samples and interpolated: larger values sound duller.
fn noise(index: i32, hold: i32, seed: u32) -> f32 {
    let cell = index.div_euclid(hold);
    let t = index.rem_euclid(hold) as f32 / hold as f32;
    let (a, b) = (hash(cell, 0, seed), hash(cell + 1, 0, seed));
    (a + (b - a) * t) * 2.0 - 1.0
}

/// The same noise wrapped to a whole number of cells so loops have no click.
fn looped_noise(index: i32, hold: i32, cells: i32, seed: u32) -> f32 {
    let cell = index.div_euclid(hold);
    let t = index.rem_euclid(hold) as f32 / hold as f32;
    let at = |cell: i32| hash(cell.rem_euclid(cells), 0, seed);
    (at(cell) + (at(cell + 1) - at(cell)) * t) * 2.0 - 1.0
}

fn synthesize(mut commands: Commands, mut sounds: ResMut<Assets<AudioSource>>) {
    let tone = |t: f32, frequency: f32| (t * frequency * TAU).sin();
    let mut add = |source| sounds.add(source);
    commands.insert_resource(Sounds {
        // Twelve thuds per loop, felt through the deck.
        pdc: add(render(0.5, move |t, i| {
            let beat = (t * 24.0).fract() / 24.0;
            let thud = tone(beat, 88.0) * (-beat * 70.0).exp();
            (thud * 0.8 + noise(i, 7, 3) * (-beat * 130.0).exp() * 0.35) * 0.7
        })),
        rail: add(render(1.6, move |t, i| {
            let sweep = (-t * 9.0).exp();
            let crack = noise(i, 2, 4) * (-t * 45.0).exp();
            let body = (TAU * (34.0 * t + 14.0 * (1.0 - sweep))).sin() * (-t * 3.6).exp();
            let ring = tone(t, 412.0) * (-t * 7.0).exp() * 0.10;
            crack * 0.6 + body * 0.85 + ring
        })),
        launch: add(render(1.3, move |t, i| {
            let clunk = tone(t, 62.0) * (-t * 16.0).exp();
            let hiss = noise(i, 5, 5) * (t * 14.0).min(1.0) * (-t * 3.4).exp();
            clunk * 0.8 + hiss * 0.35
        })),
        ping: add(render(0.35, move |t, i| {
            let metal = tone(t, 1130.0) + 0.6 * tone(t, 1790.0) + 0.4 * tone(t, 2630.0);
            metal * (-t * 24.0).exp() * 0.22 + noise(i, 4, 6) * (-t * 70.0).exp() * 0.5
        })),
        slam: add(render(2.2, move |t, i| {
            let boom = tone(t, 41.0) * (-t * 3.0).exp();
            let tear = noise(i, 6, 7) * (-t * 9.0).exp();
            let groan = (tone(t, 143.0) + tone(t, 197.0) * 0.7) * (-t * 2.2).exp() * 0.16;
            boom * 0.85 + tear * 0.6 + groan
        })),
        boom: add(render(2.8, move |t, i| {
            let low = tone(t, 29.0) * (-t * 1.7).exp();
            low * 0.8 + noise(i, 60, 8) * (-t * 2.6).exp() * 0.8
        })),
        warning: add(render(0.42, move |t, _| {
            let gate = if t < 0.16 || (0.22..0.38).contains(&t) {
                1.0
            } else {
                0.0
            };
            (tone(t, 830.0) + 0.3 * tone(t, 1660.0)) * gate * 0.28
        })),
        alarm: add(render(1.0, move |t, _| {
            let pitch = if t < 0.5 { 540.0 } else { 405.0 };
            (tone(t, pitch) + 0.35 * tone(t, pitch * 3.0)) * 0.25
        })),
        rumble: add(render(3.0, move |t, i| {
            let low = looped_noise(i, 150, 640, 9) * 0.7 + looped_noise(i, 48, 2000, 10) * 0.25;
            low + tone(t, 37.0) * 0.25
        })),
        drone: add(render(24.0, move |t, i| {
            // Every partial completes whole cycles in 24 s.
            let slow =
                |cycles: f32, phase: f32| (t / 24.0 * cycles * TAU + phase).sin() * 0.5 + 0.5;
            let low = tone(t, 55.0) * 0.30 + tone(t, 55.125) * 0.22;
            let fifth = tone(t, 82.5) * 0.17 * slow(1.0, 0.0);
            let third = tone(t, 130.75) * 0.08 * slow(2.0, 1.9);
            let high = tone(t, 220.25) * 0.035 * slow(3.0, 4.0);
            let air = looped_noise(i, 400, 1920, 12) * 0.09 * slow(1.0, 2.5);
            (low + fifth + third + high + air) * 0.8
        })),
    });
}

fn start_ambience(mut commands: Commands, sounds: Res<Sounds>) {
    commands.spawn((
        AudioPlayer(sounds.drone.clone()),
        PlaybackSettings {
            mode: PlaybackMode::Loop,
            volume: Volume::Linear(0.22),
            ..default()
        },
    ));
}

fn start_loops(mut commands: Commands, sounds: Res<Sounds>) {
    for (kind, source) in [(Loop::Drive, &sounds.rumble), (Loop::Pdc, &sounds.pdc)] {
        commands.spawn((
            kind,
            AudioPlayer(source.clone()),
            PlaybackSettings {
                mode: PlaybackMode::Loop,
                volume: Volume::Linear(0.0),
                ..default()
            },
            DespawnOnExit(Screen::Battle),
        ));
    }
}

fn play_events(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<Game>,
    sounds: Res<Sounds>,
    mut cues: ResMut<Cues>,
) {
    let dt = time.delta_secs();
    cues.ping -= dt;
    cues.warning -= dt;
    cues.alarm -= dt;
    if game.paused {
        return;
    }
    let mut play = |source: &Handle<AudioSource>, volume: f32| {
        commands.spawn((
            AudioPlayer(source.clone()),
            PlaybackSettings {
                mode: PlaybackMode::Despawn,
                volume: Volume::Linear(volume),
                ..default()
            },
        ));
    };
    for event in game
        .events
        .iter()
        .filter(|event| concerns_player(&game, event))
    {
        match event {
            Event::RailFired { .. } => play(&sounds.rail, 0.7),
            Event::TorpedoLaunched { .. } => play(&sounds.launch, 0.6),
            Event::DecoyDropped { .. } => play(&sounds.launch, 0.35),
            Event::Impact { impact, .. } => match impact.weapon {
                Weapon::Slug => play(&sounds.slam, 0.8),
                Weapon::Torpedo => play(&sounds.slam, 1.0),
                Weapon::Pdc | Weapon::Fragment => {
                    if cues.ping <= 0.0 {
                        play(&sounds.ping, 0.4);
                        cues.ping = 0.05;
                    }
                }
            },
            Event::Detonation { pos, .. } if pos.distance(game.me().pos) < 400.0 => {
                play(&sounds.boom, 0.7);
            }
            Event::ShipDestroyed { .. } => play(&sounds.boom, 1.0),
            Event::Detonation { .. }
            | Event::TorpedoKilled { .. }
            | Event::ModuleDamaged { .. }
            | Event::ModuleRepaired { .. }
            | Event::CrewHurt { .. }
            | Event::HelmRelieved { .. }
            | Event::FireStarted { .. }
            | Event::CoreBreaching { .. }
            | Event::CoreEjected { .. } => {}
        }
    }
    let me = game.me();
    if me.destroyed {
        return;
    }
    if matches!(me.core, Core::Breaching(_)) && cues.alarm <= 0.0 {
        play(&sounds.alarm, 0.6);
        cues.alarm = 1.0;
    }
    if let Some((_, impact)) = game.battle.inbound(game.player).first()
        && cues.warning <= 0.0
    {
        play(&sounds.warning, 0.45);
        // Beeps close up as the torpedo does.
        cues.warning = (*impact as f32 * 0.16).clamp(0.45, 2.4);
    }
}

fn mix_loops(game: Res<Game>, time: Res<Time>, mut loops: Query<(&Loop, &mut AudioSink)>) {
    let me = game.me();
    let quiet = game.paused || me.destroyed;
    for (kind, mut sink) in &mut loops {
        let wanted = match kind {
            _ if quiet => 0.0,
            Loop::Drive => (me.burn as f32).sqrt() * 0.75,
            Loop::Pdc => {
                let firing = me.pdcs.iter().filter(|pdc| pdc.firing).count();
                if firing == 0 {
                    0.0
                } else {
                    (0.3 + firing as f32 * 0.07).min(0.7)
                }
            }
        };
        let current = sink.volume().to_linear();
        let ease = (time.delta_secs() * 14.0).min(1.0);
        sink.set_volume(Volume::Linear(current + (wanted - current) * ease));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_header_matches_its_payload() {
        let source = render(0.1, |t, _| (t * 440.0).sin());
        assert_eq!(&source.bytes[..4], b"RIFF");
        let length = u32::from_le_bytes([40, 41, 42, 43].map(|at| source.bytes[at]));
        assert_eq!(length as usize, source.bytes.len() - 44);
    }

    #[test]
    fn looped_noise_closes() {
        assert!((looped_noise(0, 150, 640, 9) - looped_noise(96_000, 150, 640, 9)).abs() < 1e-6);
    }
}
