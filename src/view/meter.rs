//! Performance readings for development, one line per second in the log with `--meter`.

use super::game::Game;
use super::sharpness::{Sharpness, recent};
use bevy::diagnostic::DiagnosticsStore;
use bevy::prelude::*;
use std::fmt::Write;
use std::time::Instant;

/// Frame times of the last second, and when the current frame began.
#[derive(Resource, Default)]
struct Meter {
    frames: Vec<f32>,
    /// Work of the main thread, without the wait for the card.
    works: Vec<f32>,
    began: Option<Instant>,
}

pub struct MeterPlugin;

impl Plugin for MeterPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Meter>()
            .add_systems(First, begin)
            .add_systems(Last, report);
    }
}

fn begin(mut meter: ResMut<Meter>) {
    meter.began = Some(Instant::now());
}

fn report(
    time: Res<Time<Real>>,
    store: Res<DiagnosticsStore>,
    game: Option<Res<Game>>,
    sharpness: Res<Sharpness>,
    mut meter: ResMut<Meter>,
) {
    let work = meter.began.map(|began| began.elapsed().as_secs_f32());
    meter.works.extend(work);
    meter.frames.push(time.delta_secs());
    if meter.frames.iter().sum::<f32>() < 1.0 {
        return;
    }
    let (frames, works) = (
        std::mem::take(&mut meter.frames),
        std::mem::take(&mut meter.works),
    );
    let mut passes: Vec<(f64, String)> = store
        .iter()
        .filter(|entry| entry.path().as_str().ends_with("elapsed_gpu"))
        .filter_map(|entry| Some((entry.smoothed()?, entry.path().as_str().to_owned())))
        .filter(|(cost, _)| *cost > 0.05)
        .collect();
    passes.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut detail = String::new();
    for (cost, path) in &passes {
        let name = path
            .trim_start_matches("render/")
            .trim_end_matches("/elapsed_gpu");
        // Writing to a string never fails.
        let _ = write!(detail, " {name} {cost:.1}");
    }
    let clock = game.as_ref().map_or(0.0, |game| game.battle.time);
    let shots = game.as_ref().map_or(0, |game| game.battle.rounds.len());
    info!(
        "meter t={clock:.0} shots={shots} fps={} worst={:.0}ms work={:.1}ms ram={}MB step={} card={:.1}ms passes:{detail}",
        frames.len(),
        frames.iter().copied().fold(0.0, f32::max) * 1000.0,
        works.iter().sum::<f32>() / works.len() as f32 * 1000.0,
        resident(),
        sharpness.step,
        recent(&store).map_or(0.0, |(card, _)| card),
    );
}

/// Main memory in use, in megabytes; zero where the system does not say it this way.
fn resident() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            let line = status.lines().find(|line| line.starts_with("VmRSS"))?;
            line.split_whitespace().nth(1)?.parse::<u64>().ok()
        })
        .map_or(0, |kilobytes| kilobytes / 1024)
}
