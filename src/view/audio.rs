//! Vacuum carries no sound, so the player hears only what shakes their own hull: guns,
//! launches, impacts, the drive, alarms. The effects are recordings mixed by
//! `scripts/sounds.py`; the music and the warnings are computed here.

use super::camera::{Helm, concerns};
use super::game::{Game, Screen, step_battle};
use super::noise::hash;
use super::settings::Settings;
use crate::sim::arms::Method;
use crate::sim::damage::Weapon;
use crate::sim::ship::Core;
use crate::sim::{Event, ShipId};
use bevy::audio::{AudioSource, PlaybackMode, Volume};
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use std::f32::consts::TAU;

const RATE: u32 = 32_000;

/// Several takes of the same thing, so no two sound alike.
struct Takes(Vec<Handle<AudioSource>>);

macro_rules! effects {
    ($($name:ident: [$($file:literal),+],)+) => {
        /// Recordings, by what they are the sound of.
        struct Effects { $($name: Takes,)+ }

        impl Effects {
            fn load(sounds: &mut Assets<AudioSource>) -> Self {
                let mut add = |bytes: &'static [u8]| {
                    sounds.add(AudioSource { bytes: bytes.into() })
                };
                Self {
                    $($name: Takes(vec![
                        $(add(include_bytes!(concat!("../../assets/sounds/", $file, ".ogg"))),)+
                    ]),)+
                }
            }
        }
    };
}

effects! {
    pdc: ["pdc"],
    rail: ["rail0", "rail1", "rail2"],
    launch: ["launch0", "launch1"],
    ping: ["ping0", "ping1", "ping2", "ping3", "ping4"],
    slam: ["slam0", "slam1", "slam2"],
    boom: ["boom0", "boom1"],
    howitzer: ["howitzer0", "howitzer1"],
    coil: ["coil0", "coil1"],
    rocket: ["rocket0", "rocket1", "rocket2"],
    mine: ["mine"],
    laser: ["laser"],
    catapult: ["catapult"],
    clamps: ["clamps"],
    drive: ["drive"],
    thruster: ["thruster"],
    click: ["click"],
}

#[derive(Resource)]
struct Sounds {
    effects: Effects,
    warning: Handle<AudioSource>,
    alarm: Handle<AudioSource>,
    drone: Handle<AudioSource>,
    pulse: Handle<AudioSource>,
    drums: Handle<AudioSource>,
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
    Laser,
    Thruster,
}

/// Seconds until each repeating cue may sound again.
#[derive(Resource, Default)]
struct Cues {
    ping: f32,
    warning: f32,
    alarm: f32,
    /// Explosions and heavy blows, so that a salvo does not become a wall of noise.
    boom: f32,
    slam: f32,
    /// Missiles were already on their way a moment ago.
    hunted: bool,
    /// Advances with every sound, to pick another take.
    dice: i32,
}

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Cues>()
            .add_systems(PreStartup, load)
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

/// Everything computed, on as many cores as there are: warning, alarm, drone, pulse, drums.
pub fn render_all() -> [AudioSource; 5] {
    let recipes: [fn() -> AudioSource; 5] = [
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
        || {
            render(1.0, move |t, _| {
                let pitch = if t < 0.5 { 540.0 } else { 405.0 };
                (tone(t, pitch) + 0.35 * tone(t, pitch * 3.0)) * 0.25
            })
        },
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
        || pulse_music(),
        || drum_music(),
    ];
    std::thread::scope(|scope| {
        let jobs = recipes.map(|recipe| scope.spawn(recipe));
        jobs.map(|job| job.join().unwrap_or_else(|_| encode(&[])))
    })
}

fn load(mut commands: Commands, mut sounds: ResMut<Assets<AudioSource>>) {
    let [warning, alarm, drone, pulse, drums] = render_all().map(|source| sounds.add(source));
    commands.insert_resource(Sounds {
        effects: Effects::load(&mut sounds),
        warning,
        alarm,
        drone,
        pulse,
        drums,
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
        AudioPlayer(sounds.effects.click.0[0].clone()),
        PlaybackSettings {
            mode: PlaybackMode::Despawn,
            volume: Volume::Linear(0.35 * settings.effects_volume()),
            ..default()
        },
    ));
}

fn start_loops(mut commands: Commands, sounds: Res<Sounds>) {
    for (kind, source) in [
        (Loop::Drive, &sounds.effects.drive),
        (Loop::Pdc, &sounds.effects.pdc),
        (Loop::Laser, &sounds.effects.laser),
        (Loop::Thruster, &sounds.effects.thruster),
    ] {
        commands.spawn((
            kind,
            AudioPlayer(source.0[0].clone()),
            PlaybackSettings {
                mode: PlaybackMode::Loop,
                volume: Volume::Linear(0.0),
                ..default()
            },
            DespawnOnExit(Screen::Battle),
        ));
    }
}

/// The ship whose hull carries the sound, and where it is heard from.
fn ear(game: &Game, helm: &Helm) -> (Option<ShipId>, DVec3) {
    match helm.drone.filter(|_| game.is_out()) {
        Some(drone) => (None, drone.pos),
        None => (Some(game.watched().id), game.watched().pos),
    }
}

fn play_events(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<Game>,
    helm: Res<Helm>,
    settings: Res<Settings>,
    sounds: Res<Sounds>,
    mut cues: ResMut<Cues>,
) {
    let dt = time.delta_secs();
    cues.ping -= dt;
    cues.warning -= dt;
    cues.alarm -= dt;
    cues.boom -= dt;
    cues.slam -= dt;
    if game.paused {
        return;
    }
    let level = settings.effects_volume();
    let cues = &mut *cues;
    let mut start = |source: &Handle<AudioSource>, volume: f32, speed: f32| {
        commands.spawn((
            AudioPlayer(source.clone()),
            PlaybackSettings {
                mode: PlaybackMode::Despawn,
                volume: Volume::Linear(volume * level),
                speed,
                ..default()
            },
        ));
    };
    let mut play = |takes: &Takes, volume: f32| {
        cues.dice = cues.dice.wrapping_add(1);
        let pick = (hash(cues.dice, 1, 31) * takes.0.len() as f32) as usize;
        if let Some(take) = takes.0.get(pick.min(takes.0.len() - 1)) {
            // A little faster or slower: nothing on a ship sounds the same twice.
            start(take, volume, 0.94 + 0.12 * hash(cues.dice, 2, 31));
        }
    };
    let effects = &sounds.effects;
    let (heard, place) = ear(&game, &helm);
    let mut news = false;
    let (mut blow, mut blast) = (0.0f32, 0.0f32);
    for event in game
        .events
        .iter()
        .filter(|event| concerns(heard, place, event))
    {
        match event {
            Event::RailFired { .. } => play(&effects.rail, 0.8),
            Event::TorpedoLaunched { .. } => play(&effects.launch, 0.6),
            Event::DecoyDropped { .. } | Event::InterceptorLaunched { .. } => {
                play(&effects.launch, 0.3);
            }
            Event::SpecialFired { ship, .. } => {
                let special = game.battle.ship(*ship).spec.arms.special;
                match special.map(|special| special.spec().method) {
                    Some(Method::Howitzer) => play(&effects.howitzer, 0.7),
                    Some(Method::Coilgun) => play(&effects.coil, 0.75),
                    Some(Method::Rockets) => play(&effects.rocket, 0.45),
                    Some(Method::Mines(_)) => play(&effects.mine, 0.6),
                    // Heard for as long as it shines, in `mix_loops`.
                    Some(Method::Laser | Method::Jammer) | None => {}
                }
            }
            Event::CraftLaunched { .. } => play(&effects.catapult, 0.55),
            Event::CraftLanded { .. } => play(&effects.clamps, 0.5),
            Event::Impact { impact, .. } => match impact.weapon {
                Weapon::Slug | Weapon::Coil => blow = blow.max(0.85),
                Weapon::Torpedo => blow = blow.max(1.0),
                Weapon::Shell => blow = blow.max(0.55),
                Weapon::Laser => {}
                Weapon::Pdc | Weapon::Fragment | Weapon::Rocket => {
                    if cues.ping <= 0.0 {
                        play(&effects.ping, 0.4);
                        cues.ping = 0.05;
                    }
                }
            },
            Event::Detonation { pos, .. } if pos.distance(place) < 400.0 => {
                blast = blast.max(0.6);
            }
            Event::ShipDestroyed { .. } | Event::Lance { .. } => blast = 1.0,
            Event::Collision { speed, .. } => {
                blow = blow.max((*speed as f32 / 60.0).clamp(0.3, 1.0));
            }
            Event::Reinforcements { .. } | Event::Wave { .. } => news = true,
            Event::RockHit { .. }
            | Event::Defeated { .. }
            | Event::Detonation { .. }
            | Event::TorpedoKilled { .. }
            | Event::ModuleDamaged { .. }
            | Event::ModuleRepaired { .. }
            | Event::CrewHurt { .. }
            | Event::OfficerHurt { .. }
            | Event::HelmRelieved { .. }
            | Event::FireStarted { .. }
            | Event::CoreBreaching { .. }
            | Event::CoreEjected { .. } => {}
        }
    }
    if blow > 0.0 && cues.slam <= 0.0 {
        play(&effects.slam, blow);
        cues.slam = 0.16;
    }
    if blast > 0.0 && cues.boom <= 0.0 {
        play(&effects.boom, blast);
        cues.boom = 0.4;
    }
    if news {
        start(&sounds.warning, 0.5, 1.0);
    }
    let Some(me) = heard.map(|id| game.battle.ship(id)) else {
        return;
    };
    if me.destroyed {
        return;
    }
    if matches!(me.core, Core::Breaching(_)) && cues.alarm <= 0.0 {
        start(&sounds.alarm, 0.6, 1.0);
        cues.alarm = 1.0;
    }
    let threats = game.battle.inbound(me.id);
    let first = threats.first().map(|(_, impact)| *impact as f32);
    if let Some(volume) = cues.warn(first) {
        start(&sounds.warning, volume, 1.0);
    }
}

impl Cues {
    /// Whether to warn about missiles now, and how loud: once when a salvo appears, however
    /// many are in it, and then now and again until it is over. The screen has the count.
    fn warn(&mut self, impact: Option<f32>) -> Option<f32> {
        let Some(impact) = impact else {
            self.hunted = false;
            return None;
        };
        let fresh = !std::mem::replace(&mut self.hunted, true);
        if self.warning > 0.0 {
            return None;
        }
        self.warning = (impact * 0.3).clamp(2.0, 6.0);
        Some(if fresh { 0.4 } else { 0.22 })
    }
}

fn mix_loops(
    game: Res<Game>,
    helm: Res<Helm>,
    settings: Res<Settings>,
    time: Res<Time>,
    mut loops: Query<(&Loop, &mut AudioSink)>,
) {
    let (heard, _) = ear(&game, &helm);
    let me = game.battle.ship(heard.unwrap_or(game.player));
    // Sound travels through a hull. A camera adrift has none.
    let quiet = game.paused || heard.is_none() || me.destroyed;
    for (kind, mut sink) in &mut loops {
        let wanted = match kind {
            _ if quiet => 0.0,
            Loop::Drive => (me.burn as f32).sqrt() * 0.75,
            Loop::Laser => {
                let lit = game.battle.beams.iter().any(|beam| beam.ship == me.id);
                if lit { 0.4 } else { 0.0 }
            }
            Loop::Thruster => {
                let slide = me.controls.strafe.length() + me.torque.length();
                (slide as f32).min(1.0) * 0.08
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
    use bevy::audio::Decodable;

    #[test]
    fn a_swarm_of_missiles_does_not_become_a_swarm_of_beeps() {
        let mut cues = Cues::default();
        let mut beeps = 0;
        // For fifteen seconds there is always one more about to hit.
        for _ in 0..150 {
            cues.warning -= 0.1;
            beeps += usize::from(cues.warn(Some(1.5)).is_some());
        }
        assert!((3..=8).contains(&beeps), "{beeps}");
        // Quiet once they are gone, and loud again for the next salvo.
        assert_eq!(cues.warn(None), None);
        cues.warning = 0.0;
        assert_eq!(cues.warn(Some(9.0)), Some(0.4));
    }

    #[test]
    fn wav_header_matches_its_payload() {
        let source = render(0.1, |t, _| (t * 440.0).sin());
        assert_eq!(&source.bytes[..4], b"RIFF");
        let length = u32::from_le_bytes([40, 41, 42, 43].map(|at| source.bytes[at]));
        assert_eq!(length as usize, source.bytes.len() - 44);
    }

    fn heard(sounds: &Assets<AudioSource>, handle: &Handle<AudioSource>) -> Vec<f32> {
        let source = sounds.get(handle).expect("loaded");
        source.decoder().collect()
    }

    #[test]
    fn every_recording_plays_and_none_is_clipped_or_silent() {
        let mut sounds = Assets::default();
        let effects = Effects::load(&mut sounds);
        for (name, takes) in [
            ("rail", &effects.rail),
            ("launch", &effects.launch),
            ("ping", &effects.ping),
            ("slam", &effects.slam),
            ("boom", &effects.boom),
            ("howitzer", &effects.howitzer),
            ("coil", &effects.coil),
            ("rocket", &effects.rocket),
            ("mine", &effects.mine),
            ("catapult", &effects.catapult),
            ("clamps", &effects.clamps),
            ("click", &effects.click),
        ] {
            for take in &takes.0 {
                let wave = heard(&sounds, take);
                let peak = wave
                    .iter()
                    .fold(0.0f32, |peak, sample| peak.max(sample.abs()));
                assert!((0.6..1.1).contains(&peak), "{name} peaks at {peak}");
                let end = wave.last().copied().unwrap_or_default().abs();
                assert!(end < 0.05, "{name} is cut off at {end}");
            }
        }
    }

    #[test]
    fn loops_do_not_click() {
        let mut sounds = Assets::default();
        let effects = Effects::load(&mut sounds);
        for (name, takes) in [
            ("pdc", &effects.pdc),
            ("laser", &effects.laser),
            ("drive", &effects.drive),
            ("thruster", &effects.thruster),
        ] {
            let wave = heard(&sounds, &takes.0[0]);
            let steps = wave.windows(2).map(|pair| (pair[1] - pair[0]).abs());
            let usual = steps.fold(0.0f32, f32::max);
            let jump = (wave[wave.len() - 1] - wave[0]).abs();
            assert!(
                jump <= usual * 1.5,
                "{name} jumps by {jump}, usually {usual}"
            );
        }
    }

    #[test]
    fn looped_noise_closes() {
        assert!((looped_noise(0, 150, 640, 9) - looped_noise(96_000, 150, 640, 9)).abs() < 1e-6);
    }
}
