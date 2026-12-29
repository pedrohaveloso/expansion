//! Performance readings for development, one line per second in the log with `--meter`.

use super::budget::{Gauge, Thrift};
use super::game::Game;
use super::sharpness::{Sharpness, recent};
use bevy::diagnostic::DiagnosticsStore;
use bevy::prelude::*;
use std::collections::BTreeMap;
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
    (gauge, thrift): (Res<Gauge>, Res<Thrift>),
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
        .flat_map(|entry| {
            let path = entry.path().as_str();
            let readings = entry
                .measurements()
                .map(|reading| (reading.time, reading.value));
            let [main, telescope] = by_camera(readings);
            [
                (main, path.to_owned()),
                (telescope, format!("telescope:{path}")),
            ]
        })
        .filter(|(cost, _)| *cost > 0.05)
        .collect();
    passes.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut detail = String::new();
    for (cost, path) in &passes {
        let name = path.replace("render/", "").replace("/elapsed_gpu", "");
        // Writing to a string never fails.
        let _ = write!(detail, " {name} {cost:.1}");
    }
    let clock = game.as_ref().map_or(0.0, |game| game.battle.time);
    let shots = game.as_ref().map_or(0, |game| game.battle.rounds.len());
    info!(
        "meter t={clock:.0} shots={shots} fps={} worst={:.0}ms work={:.1}ms ram={}MB left={}MB thrift={} step={} card={:.1}ms passes:{detail}",
        frames.len(),
        frames.iter().copied().fold(0.0, f32::max) * 1000.0,
        works.iter().sum::<f32>() / works.len() as f32 * 1000.0,
        resident(),
        gauge.free().map_or(-1, |free| free as i64),
        thrift.step(),
        sharpness.step,
        recent(&store).map_or(0.0, |(card, _)| card),
    );
}

/// Average cost of a pass for the main camera and for the telescope. Both write under the same
/// name, and the telescope, which draws first, comes first among the readings of a frame.
fn by_camera(readings: impl Iterator<Item = (Instant, f64)>) -> [f64; 2] {
    let mut frames: BTreeMap<Instant, Vec<f64>> = BTreeMap::new();
    for (time, cost) in readings {
        frames.entry(time).or_default().push(cost);
    }
    let (mut main, mut telescope) = ((0.0, 0u32), (0.0, 0u32));
    for costs in frames.values() {
        if let Some((last, rest)) = costs.split_last() {
            main = (main.0 + last, main.1 + 1);
            if let Some(first) = rest.first() {
                telescope = (telescope.0 + first, telescope.1 + 1);
            }
        }
    }
    [main, telescope].map(|(sum, count)| sum / f64::from(count.max(1)))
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn the_last_reading_of_a_frame_is_the_main_camera() {
        let start = Instant::now();
        let next = start + Duration::from_millis(16);
        // The telescope sits out the second frame.
        let readings = [(start, 0.2), (start, 1.0), (next, 3.0)];
        let [main, telescope] = by_camera(readings.into_iter());
        assert!((main - 2.0).abs() < 1e-9 && (telescope - 0.2).abs() < 1e-9);
        assert_eq!(by_camera(std::iter::empty()), [0.0, 0.0]);
    }
}
