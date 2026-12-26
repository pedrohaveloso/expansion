//! Synthesized sound. Vacuum carries none, so the player hears only what shakes their own
//! hull: guns, launches, impacts, the drive, alarms.

use super::camera::concerns_player;
use super::game::{Game, Screen, step_battle};
use super::noise::hash;
use super::settings::Settings;
use crate::sim::Event;
use crate::sim::damage::Weapon;
use crate::sim::ship::Core;
use bevy::audio::{AudioSource, PlaybackMode, Volume};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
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
    thruster: Handle<AudioSource>,
    drone: Handle<AudioSource>,
    pulse: Handle<AudioSource>,
    drums: Handle<AudioSource>,
    click: Handle<AudioSource>,
}

/// Parts of the score, brought in as the fight heats up.
#[derive(Component)]
enum Layer {
    Calm,
    Tension,
    Combat,
}

#[derive(Component)]
enum Loop {
    Drive,
    Pdc,
    Thruster,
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
            .add_systems(Startup, start_music)
            .add_systems(Update, mix_music)
            .add_observer(click)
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
    let count = (seconds * RATE as f32) as i32;
    encode(
        &(0..count)
            .map(|index| wave(index as f32 / RATE as f32, index))
            .collect::<Vec<_>>(),
    )
}

/// Same, heard through the hull: highs roll off above `cutoff` and peaks are squashed the
/// way a struck structure squashes them. `looped` runs the filter twice so the ends meet.
fn hull_borne(
    seconds: f32,
    cutoff: f32,
    looped: bool,
    wave: impl Fn(f32, i32) -> f32,
) -> AudioSource {
    let count = (seconds * RATE as f32) as i32;
    let mut samples: Vec<f32> = (0..count)
        .map(|index| wave(index as f32 / RATE as f32, index))
        .collect();
    let keep = 1.0 - (-TAU * cutoff / RATE as f32).exp();
    let (mut first, mut second) = (0.0, 0.0);
    for pass in 0..if looped { 2 } else { 1 } {
        for sample in &mut samples {
            // The warm-up pass of a loop only settles the filter.
            let input = *sample;
            first += (input - first) * keep;
            second += (first - second) * keep;
            if !looped || pass == 1 {
                *sample = second;
            }
        }
    }
    // Leave a trace of the direct sound so attacks keep their edge.
    let peak = samples
        .iter()
        .fold(1e-3f32, |peak, sample| peak.max(sample.abs()));
    for sample in &mut samples {
        *sample = (*sample / peak * 1.7).tanh() * 0.93;
    }
    encode(&samples)
}

fn encode(samples: &[f32]) -> AudioSource {
    let bytes = samples.len() as u32 * 2;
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
    for sample in samples {
        wav.extend(((sample.clamp(-1.0, 1.0) * 32_000.0) as i16).to_le_bytes());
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

fn tone(t: f32, frequency: f32) -> f32 {
    (t * frequency * TAU).sin()
}

/// Tone whose pitch slides from `high` to `low`; `rate` sets how fast.
fn drop(t: f32, high: f32, low: f32, rate: f32) -> f32 {
    let phase = low * t + (high - low) / rate * (1.0 - (-t * rate).exp());
    (TAU * phase).sin()
}

/// Twelve blows of the cannon mounts felt through the deck; no two hit equally hard.
fn pdc_sound() -> AudioSource {
    hull_borne(1.0, 620.0, true, |t, i| {
        let blow = (t * 24.0).floor();
        let beat = t - blow / 24.0;
        let force = 0.72 + 0.28 * hash(blow as i32, 1, 21);
        let pitch = 74.0 + 14.0 * hash(blow as i32, 2, 21);
        let thud = drop(beat, pitch * 2.2, pitch, 90.0) * (-beat * 46.0).exp();
        let rattle = noise(i, 9, 3) * (-beat * 95.0).exp() * 0.55;
        // The frame keeps humming between blows.
        let frame = tone(t, 52.0) * 0.22 + looped_noise(i, 40, 800, 4) * 0.10;
        (thud + rattle) * force + frame
    })
}

/// Capacitors let go: a crack, a falling shove, and the spine of the ship ringing after.
fn rail_sound() -> AudioSource {
    hull_borne(2.6, 700.0, false, |t, i| {
        let crack = noise(i, 3, 4) * (-t * 38.0).exp() * 1.3;
        let shove = drop(t, 210.0, 31.0, 13.0) * (-t * 2.7).exp() * 1.25;
        let ring = (tone(t, 96.0) + 0.6 * tone(t, 147.0)) * (-t * 3.4).exp() * 0.28;
        let settle = noise(i, 110, 14) * (-t * 2.0).exp() * 0.35;
        crack + shove + ring + settle
    })
}

fn launch_sound() -> AudioSource {
    hull_borne(1.9, 540.0, false, |t, i| {
        let clamp = drop(t, 130.0, 48.0, 30.0) * (-t * 11.0).exp();
        let later = (t - 0.16).max(0.0);
        let door = drop(later, 100.0, 60.0, 20.0)
            * (-later * 15.0).exp()
            * if t > 0.16 { 0.6 } else { 0.0 };
        let gas = noise(i, 11, 5) * (t * 9.0).min(1.0) * (-t * 2.4).exp() * 0.75;
        clamp + door + gas
    })
}

fn slam_sound() -> AudioSource {
    hull_borne(3.0, 640.0, false, |t, i| {
        let blow = drop(t, 160.0, 34.0, 18.0) * (-t * 2.6).exp() * 1.3;
        let tear = noise(i, 7, 7) * (-t * 7.0).exp() * 0.9;
        // Plates groan as they settle.
        let bend = 1.0 + 0.03 * tone(t, 3.1);
        let groan = (tone(t, 118.0 * bend) + 0.7 * tone(t, 163.0 * bend)) * (-t * 1.7).exp() * 0.22;
        blow + tear + groan
    })
}

fn boom_sound() -> AudioSource {
    hull_borne(3.4, 330.0, false, |t, i| {
        let low = drop(t, 92.0, 26.0, 7.0) * (-t * 1.4).exp() * 1.2;
        low + noise(i, 70, 8) * (-t * 2.1).exp() * 0.9
    })
}

fn rumble_sound() -> AudioSource {
    hull_borne(4.0, 260.0, true, |t, i| {
        let gas = looped_noise(i, 160, 800, 9) * 0.8 + looped_noise(i, 50, 2560, 10) * 0.35;
        // Every partial completes whole cycles in 4 s.
        gas + tone(t, 36.0) * 0.30 + tone(t, 54.25) * 0.16
    })
}

/// Seconds per beat; the 24 s loop holds exactly 48 of them.
const BEAT: f32 = 0.5;

/// Low repeated figure in A minor, eight beats long, under a slow swell.
fn pulse_music() -> AudioSource {
    const FIGURE: [f32; 16] = [
        55.0, 55.0, 82.41, 55.0, 65.41, 55.0, 82.41, 73.42, 55.0, 55.0, 82.41, 55.0, 98.0, 82.41,
        73.42, 65.41,
    ];
    hull_borne(24.0, 900.0, true, |t, _| {
        let step = (t / (BEAT * 0.5)) as usize;
        let since = t - step as f32 * BEAT * 0.5;
        let pitch = FIGURE[step % FIGURE.len()] * 2.0;
        let pluck = (tone(t, pitch) + 0.45 * tone(t, pitch * 2.0) + 0.2 * tone(t, pitch * 3.0))
            * (-since * 7.5).exp();
        let swell = 0.75 + 0.25 * (t / 12.0 * TAU).sin();
        pluck * swell * (since * 220.0).min(1.0)
    })
}

/// Heavy hits every other beat with lighter ones between, never quite the same twice.
fn drum_music() -> AudioSource {
    hull_borne(24.0, 1600.0, true, |t, i| {
        let step = (t / (BEAT * 0.5)) as i32;
        let since = t - step as f32 * BEAT * 0.5;
        let accent = match step % 16 {
            0 | 10 => 1.0,
            6 | 13 => 0.6,
            _ if hash(step, 4, 77) > 0.72 => 0.28,
            _ => 0.0,
        };
        let skin = drop(since, 150.0, 46.0, 26.0) * (-since * 8.0).exp();
        let slap = noise(i, 5, 78) * (-since * 42.0).exp() * 0.5;
        (skin + slap) * accent
    })
}

/// Cold gas rushing through the thruster pods.
fn thruster_sound() -> AudioSource {
    hull_borne(2.0, 1100.0, true, |_, i| {
        looped_noise(i, 6, 10_000, 15) * 0.8 + looped_noise(i, 60, 1000, 16) * 0.7
    })
}

/// Every sound of the game, rendered on as many cores as there are.
pub fn render_all() -> Vec<AudioSource> {
    let recipes: [fn() -> AudioSource; 14] = [
        // pdc
        || pdc_sound(),
        // rail
        || rail_sound(),
        // launch
        || launch_sound(),
        // ping
        || {
            hull_borne(0.4, 1500.0, false, |t, i| {
                let plate = tone(t, 310.0) + 0.5 * tone(t, 487.0);
                plate * (-t * 26.0).exp() * 0.5 + noise(i, 5, 6) * (-t * 60.0).exp()
            })
        },
        // slam
        || slam_sound(),
        // boom
        || boom_sound(),
        // thruster
        || thruster_sound(),
        // warning
        || {
            render(0.42, move |t, _| {
                let gate = if t < 0.16 || (0.22..0.38).contains(&t) {
                    1.0
                } else {
                    0.0
                };
                (tone(t, 830.0) + 0.3 * tone(t, 1660.0)) * gate * 0.28
            })
        },
        // alarm
        || {
            render(1.0, move |t, _| {
                let pitch = if t < 0.5 { 540.0 } else { 405.0 };
                (tone(t, pitch) + 0.35 * tone(t, pitch * 3.0)) * 0.25
            })
        },
        // rumble
        || rumble_sound(),
        // pulse
        || pulse_music(),
        // drums
        || drum_music(),
        // click
        || render(0.05, |t, _| tone(t, 1250.0) * (-t * 110.0).exp() * 0.5),
        // drone
        || {
            render(24.0, move |t, i| {
                // Every partial completes whole cycles in 24 s.
                let slow =
                    |cycles: f32, phase: f32| (t / 24.0 * cycles * TAU + phase).sin() * 0.5 + 0.5;
                let low = tone(t, 55.0) * 0.30 + tone(t, 55.125) * 0.22;
                let fifth = tone(t, 82.5) * 0.17 * slow(1.0, 0.0);
                let third = tone(t, 130.75) * 0.08 * slow(2.0, 1.9);
                let high = tone(t, 220.25) * 0.035 * slow(3.0, 4.0);
                let air = looped_noise(i, 400, 1920, 12) * 0.09 * slow(1.0, 2.5);
                (low + fifth + third + high + air) * 0.8
            })
        },
    ];
    std::thread::scope(|scope| {
        let jobs = recipes.map(|recipe| scope.spawn(recipe));
        jobs.into_iter().filter_map(|job| job.join().ok()).collect()
    })
}

fn synthesize(mut commands: Commands, mut sounds: ResMut<Assets<AudioSource>>) {
    let mut ready = render_all().into_iter().map(|source| sounds.add(source));
    // Same order as the recipes in `render_all`.
    let mut next = || ready.next().unwrap_or_default();
    commands.insert_resource(Sounds {
        pdc: next(),
        rail: next(),
        launch: next(),
        ping: next(),
        slam: next(),
        boom: next(),
        thruster: next(),
        warning: next(),
        alarm: next(),
        rumble: next(),
        pulse: next(),
        drums: next(),
        click: next(),
        drone: next(),
    });
}

/// All layers play in lockstep from the start; only their volumes change.
fn start_music(mut commands: Commands, sounds: Res<Sounds>) {
    for (layer, source) in [
        (Layer::Calm, &sounds.drone),
        (Layer::Tension, &sounds.pulse),
        (Layer::Combat, &sounds.drums),
    ] {
        commands.spawn((
            layer,
            AudioPlayer(source.clone()),
            PlaybackSettings {
                mode: PlaybackMode::Loop,
                volume: Volume::Linear(0.0),
                ..default()
            },
        ));
    }
}

/// 0 is a quiet drift, 1 is the worst moment of the battle.
fn intensity(game: &Game) -> f32 {
    let me = game.watched();
    if game.verdict.is_some() || me.destroyed {
        return 0.0;
    }
    let range = game.battle.pursuit(me.id) as f32;
    let near = 1.0 - ((range - 3_000.0) / 14_000.0).clamp(0.0, 1.0);
    let inbound = game.battle.inbound(me.id).len() as f32 * 0.16;
    let hurt = if matches!(me.core, Core::Breaching(_)) {
        0.5
    } else {
        0.0
    };
    (near * 0.65 + inbound + hurt).min(1.0)
}

fn mix_music(
    game: Option<Res<Game>>,
    settings: Res<Settings>,
    time: Res<Time>,
    mut layers: Query<(&Layer, &mut AudioSink)>,
) {
    let heat = game.as_ref().map_or(0.0, |game| intensity(game));
    let hushed = game.as_ref().is_some_and(|game| game.paused);
    for (layer, mut sink) in &mut layers {
        let level = match layer {
            Layer::Calm => 0.30 - 0.10 * heat,
            Layer::Tension => ((heat - 0.12) * 1.6).clamp(0.0, 1.0) * 0.26,
            Layer::Combat => ((heat - 0.45) * 2.2).clamp(0.0, 1.0) * 0.34,
        };
        let wanted = level * settings.music_volume() * if hushed { 0.4 } else { 1.0 };
        let current = sink.volume().to_linear();
        // Rise in a couple of seconds, fall back slowly.
        let pace = if wanted > current { 0.9 } else { 0.35 };
        let ease = (time.delta_secs() * pace).min(1.0);
        sink.set_volume(Volume::Linear(current + (wanted - current) * ease));
    }
}

fn click(_: On<Activate>, mut commands: Commands, sounds: Res<Sounds>, settings: Res<Settings>) {
    commands.spawn((
        AudioPlayer(sounds.click.clone()),
        PlaybackSettings {
            mode: PlaybackMode::Despawn,
            volume: Volume::Linear(0.35 * settings.effects_volume()),
            ..default()
        },
    ));
}

fn start_loops(mut commands: Commands, sounds: Res<Sounds>) {
    for (kind, source) in [
        (Loop::Drive, &sounds.rumble),
        (Loop::Pdc, &sounds.pdc),
        (Loop::Thruster, &sounds.thruster),
    ] {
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
    settings: Res<Settings>,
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
                volume: Volume::Linear(volume * settings.effects_volume()),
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
                Weapon::Shell => play(&sounds.slam, 0.6),
                Weapon::Laser => {}
                Weapon::Pdc | Weapon::Fragment | Weapon::Rocket => {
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
            Event::Collision { speed, .. } => {
                play(&sounds.slam, (*speed as f32 / 60.0).clamp(0.3, 1.0));
            }
            Event::Reinforcements { .. } | Event::Wave { .. } => play(&sounds.warning, 0.5),
            Event::SpecialFired { .. } => play(&sounds.launch, 0.4),
            Event::CraftLaunched { .. } | Event::CraftLanded { .. } => play(&sounds.launch, 0.5),
            Event::RockHit { .. }
            | Event::Defeated { .. }
            | Event::Detonation { .. }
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

fn mix_loops(
    game: Res<Game>,
    settings: Res<Settings>,
    time: Res<Time>,
    mut loops: Query<(&Loop, &mut AudioSink)>,
) {
    let me = game.me();
    let quiet = game.paused || me.destroyed;
    for (kind, mut sink) in &mut loops {
        let wanted = match kind {
            _ if quiet => 0.0,
            Loop::Drive => (me.burn as f32).sqrt() * 0.75,
            Loop::Thruster => {
                let slide = me.controls.strafe.length() + me.torque.length();
                (slide as f32).min(1.0) * 0.26
            }
            Loop::Pdc => {
                let firing = me.pdcs.iter().filter(|pdc| pdc.firing).count();
                if firing == 0 {
                    0.0
                } else {
                    (0.3 + firing as f32 * 0.07).min(0.7)
                }
            }
        };
        let wanted = wanted * settings.effects_volume();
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

    /// Share of a sound's energy left after a gentle 200 Hz low-pass.
    fn low_share(source: &AudioSource) -> f32 {
        let samples = source.bytes[44..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| f32::from(i16::from_le_bytes(*pair)));
        let keep = 1.0 - (-TAU * 200.0 / RATE as f32).exp();
        let (mut low, mut all, mut state) = (0.0f64, 0.0f64, 0.0);
        for sample in samples {
            state += (sample - state) * keep;
            low += f64::from(state * state);
            all += f64::from(sample * sample);
        }
        (low / all) as f32
    }

    #[test]
    fn weapons_sound_muffled_by_the_hull() {
        for (name, source) in [
            ("pdc", pdc_sound()),
            ("rail", rail_sound()),
            ("slam", slam_sound()),
            ("boom", boom_sound()),
            ("rumble", rumble_sound()),
        ] {
            let share = low_share(&source);
            assert!(share > 0.55, "{name}: only {share:.2} of the energy is low");
        }
    }

    #[test]
    fn loops_do_not_click() {
        for source in [pdc_sound(), rumble_sound(), thruster_sound()] {
            let sample = |at: usize| {
                let at = 44 + at * 2;
                f32::from(i16::from_le_bytes([source.bytes[at], source.bytes[at + 1]])) / 32_768.0
            };
            let last = (source.bytes.len() - 44) / 2 - 1;
            let jump = (sample(last) - sample(0)).abs();
            assert!(jump < 0.12, "loop jumps by {jump}");
        }
    }

    #[test]
    fn looped_noise_closes() {
        assert!((looped_noise(0, 150, 640, 9) - looped_noise(96_000, 150, 640, 9)).abs() < 1e-6);
    }
}
