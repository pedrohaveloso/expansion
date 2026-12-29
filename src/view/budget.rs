//! Watches the memory left on the graphics card. When a battle is about to fill it, shadows and
//! edges are drawn with less, and everything is as the player chose again once the battle ends.
//! What was chosen is never touched.
//!
//! Changing the smoothing makes the card prepare every material again, and ships are missing
//! from the picture for most of a second. So that is settled behind the loading screen.

use super::Options;
use super::game::{Game, Screen};
use super::settings::Edges;
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
};
use bevy::render::renderer::{RenderAdapterInfo, RenderDevice};
use nvml_wrapper::Nvml;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Weak};
use std::time::Duration;

/// Megabytes a battle still takes after it is loaded: holes, wrecks, ships seen up close.
const GROWTH: u64 = 256;
/// Megabytes left at which shadows give way during the battle, which nobody notices.
const TIGHT: u64 = 128;
/// Megabytes left at which ships missing for an instant are better than the game closing. The
/// change itself takes some 50 of them, while old and new pictures are both there.
const LAST_CALL: u64 = 64;
/// Megabytes each step gets back, those before it included.
const SAVED: [u64; 4] = [0, 24, 70, 115];
/// Seconds for a step to show in the readings.
const SETTLE: f32 = 1.5;
/// Seconds between readings.
const PERIOD: Duration = Duration::from_millis(500);
/// Side of the shadow maps, normally and from the first step on.
const SHADOWS: [usize; 2] = [2048, 1024];

/// What is given up so that everything fits, least noticeable first: sharp shadows, then half of
/// the smoothing of the edges, then all of it.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct Thrift {
    step: u8,
    /// Where battles start, once the card has already failed.
    floor: u8,
    rest: f32,
}

impl Thrift {
    const LAST: u8 = 3;

    /// Every battle until the game closes starts with everything given up.
    pub fn stay_low(&mut self) {
        self.floor = Self::LAST;
    }

    pub fn step(self) -> u8 {
        self.step
    }

    pub fn shadow_size(self) -> usize {
        SHADOWS[usize::from(self.step > 0)]
    }

    /// Smoothing in force for whoever asked for `wanted`.
    pub fn edges(self, wanted: Edges) -> Edges {
        match (self.step, wanted) {
            (2, Edges::Smoothest) => Edges::Smooth,
            (0..=2, _) => wanted,
            _ => Edges::Rough,
        }
    }

    /// `free` is how many megabytes are left, where that can be known.
    fn judge(&mut self, free: Option<u64>, stage: Stage, elapsed: f32) {
        if stage == Stage::Away {
            (self.step, self.rest) = (0, 0.0);
            return;
        }
        self.step = self.step.max(self.floor);
        self.rest = (self.rest - elapsed).max(0.0);
        let Some(free) = free.filter(|_| self.rest <= 0.0) else {
            return;
        };
        // Nothing comes back during the battle: it would only fill up and give way again.
        let wanted = match stage {
            Stage::Loading => self.enough_for(GROWTH.saturating_sub(free)),
            Stage::Fighting if free < LAST_CALL => Self::LAST,
            Stage::Fighting if free < TIGHT => 1,
            Stage::Fighting | Stage::Away => 0,
        };
        if wanted > self.step {
            self.step = wanted;
            self.rest = SETTLE;
        }
    }

    /// First step from the present one on that gets this many more megabytes back.
    fn enough_for(self, missing: u64) -> u8 {
        let saved = |step: u8| SAVED[usize::from(step)] - SAVED[usize::from(self.step)];
        (self.step..Self::LAST)
            .find(|step| saved(*step) >= missing)
            .unwrap_or(Self::LAST)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// In the menus, which are never what fills the card.
    Away,
    /// Behind the loading screen.
    Loading,
    Fighting,
}

/// Megabytes left on the card, as last read; `UNKNOWN` until then.
#[derive(Resource)]
pub struct Gauge(Arc<AtomicU64>);

const UNKNOWN: u64 = u64::MAX;

impl Gauge {
    pub fn free(&self) -> Option<u64> {
        Some(self.0.load(Ordering::Relaxed)).filter(|free| *free != UNKNOWN)
    }
}

pub struct BudgetPlugin;

impl Plugin for BudgetPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Thrift>()
            .insert_resource(Gauge(Arc::new(AtomicU64::new(UNKNOWN))))
            .add_systems(Startup, watch)
            .add_systems(PreUpdate, (save, overflow));
    }
}

fn watch(adapter: Res<RenderAdapterInfo>, options: Res<Options>, gauge: Res<Gauge>) {
    let (address, share) = (
        adapter.device_pci_bus_id.clone(),
        options.card.unwrap_or(100),
    );
    let left = Arc::downgrade(&gauge.0);
    // The driver can take a while to answer, which no frame should wait for.
    std::thread::spawn(move || read_on(&address, u64::from(share), &left));
}

fn read_on(address: &str, share: u64, left: &Weak<AtomicU64>) {
    let driver = nvidia();
    let mut known = false;
    while let Some(left) = left.upgrade() {
        let reading = driver
            .as_ref()
            .and_then(|driver| ask(driver, address))
            .or_else(|| amd(address));
        if reading.is_none() && !known {
            info!("this card does not say how much memory is left");
            return;
        }
        known = true;
        let free = reading.map_or(UNKNOWN, |Reading { total, used }| {
            (total * share / 100).saturating_sub(used) >> 20
        });
        left.store(free, Ordering::Relaxed);
        drop(left);
        std::thread::sleep(PERIOD);
    }
}

/// Bytes on the card, everybody's programs included.
#[derive(Debug, PartialEq)]
struct Reading {
    total: u64,
    used: u64,
}

fn nvidia() -> Option<Nvml> {
    // Linux only has the plain name where development packages are installed.
    let named = || {
        Nvml::builder()
            .lib_path("libnvidia-ml.so.1".as_ref())
            .init()
    };
    Nvml::init().or_else(|_| named()).ok()
}

fn ask(driver: &Nvml, address: &str) -> Option<Reading> {
    let memory = driver
        .device_by_pci_bus_id(address)
        .ok()?
        .memory_info()
        .ok()?;
    Some(Reading {
        total: memory.total,
        used: memory.used,
    })
}

/// The driver of AMD cards on Linux writes it to a file.
fn amd(address: &str) -> Option<Reading> {
    if address.is_empty() {
        return None;
    }
    let folder = PathBuf::from("/sys/bus/pci/devices").join(address);
    let read = |name: &str| parse(&std::fs::read_to_string(folder.join(name)).ok()?);
    Some(Reading {
        total: read("mem_info_vram_total")?,
        used: read("mem_info_vram_used")?,
    })
}

fn parse(text: &str) -> Option<u64> {
    text.trim().parse().ok()
}

fn save(
    time: Res<Time<Real>>,
    screen: Res<State<Screen>>,
    game: Option<Res<Game>>,
    gauge: Res<Gauge>,
    mut thrift: ResMut<Thrift>,
) {
    let mut next = *thrift;
    let stage = match game.filter(|_| *screen.get() == Screen::Battle) {
        Some(game) if game.hold.loading => Stage::Loading,
        Some(_) => Stage::Fighting,
        None => Stage::Away,
    };
    next.judge(gauge.free(), stage, time.delta_secs());
    if next.step == thrift.step {
        // Nobody needs to know that time went by.
        *thrift.bypass_change_detection() = next;
        return;
    }
    info!(
        "memory left on the card: {:?} MB, thrift {}",
        gauge.free(),
        next.step
    );
    *thrift = next;
}

/// In a rehearsal with `--card`, fails as a full card does once the smaller one would be full.
fn overflow(
    options: Res<Options>,
    gauge: Res<Gauge>,
    device: Res<RenderDevice>,
    mut done: Local<bool>,
) {
    if *done || options.card.is_none() || gauge.free() != Some(0) {
        return;
    }
    *done = true;
    // No card this is meant for has 8 GB in one piece, and the refusal takes up nothing.
    device.create_texture(&TextureDescriptor {
        label: Some("rehearsal"),
        size: Extent3d {
            width: 8192,
            height: 8192,
            depth_or_array_layers: 8,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Rgba32Float,
        usage: TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    fn after(thrift: &mut Thrift, free: u64, stage: Stage, seconds: f32) -> u8 {
        for _ in 0..(seconds / FRAME) as usize {
            thrift.judge(Some(free), stage, FRAME);
        }
        thrift.step
    }

    #[test]
    fn nothing_changes_while_there_is_room() {
        let mut thrift = Thrift::default();
        assert_eq!(after(&mut thrift, GROWTH, Stage::Loading, 20.0), 0);
        assert_eq!(after(&mut thrift, TIGHT, Stage::Fighting, 60.0), 0);
        thrift.judge(None, Stage::Loading, FRAME);
        thrift.judge(None, Stage::Fighting, FRAME);
        assert_eq!(thrift.step, 0, "nothing is known");
        assert_eq!(thrift.shadow_size(), 2048);
        for wanted in [Edges::Rough, Edges::Smooth, Edges::Smoothest] {
            assert_eq!(thrift.edges(wanted), wanted);
        }
    }

    #[test]
    fn loading_gives_up_only_what_is_missing() {
        let step = |missing| {
            after(
                &mut Thrift::default(),
                GROWTH - missing,
                Stage::Loading,
                1.0,
            )
        };
        assert_eq!([1, 24, 25, 70, 71, 256].map(step), [1, 1, 2, 2, 3, 3]);
        // What was given up counts from then on.
        let mut thrift = Thrift::default();
        assert_eq!(after(&mut thrift, GROWTH - 20, Stage::Loading, 1.0), 1);
        assert_eq!(after(&mut thrift, GROWTH - 40, Stage::Loading, 1.0), 2);
    }

    #[test]
    fn edges_only_change_in_battle_when_nothing_else_is_left() {
        let mut thrift = Thrift::default();
        assert_eq!(after(&mut thrift, LAST_CALL, Stage::Fighting, 60.0), 1);
        assert_eq!(thrift.shadow_size(), 1024);
        assert_eq!(thrift.edges(Edges::Smoothest), Edges::Smoothest);
        // All at once: ships should not go missing twice.
        thrift.judge(Some(LAST_CALL - 1), Stage::Fighting, FRAME);
        assert_eq!(thrift.step, Thrift::LAST);
        assert_eq!(thrift.edges(Edges::Smoothest), Edges::Rough);
        assert_eq!(after(&mut thrift, 900, Stage::Fighting, 60.0), Thrift::LAST);
    }

    #[test]
    fn nobody_gets_more_smoothing_than_asked_for() {
        for step in 0..=Thrift::LAST {
            let thrift = Thrift { step, ..default() };
            for wanted in [Edges::Rough, Edges::Smooth, Edges::Smoothest] {
                assert!(thrift.edges(wanted) as u8 <= wanted as u8);
            }
        }
    }

    #[test]
    fn everything_is_back_after_the_battle() {
        let mut thrift = Thrift::default();
        after(&mut thrift, 0, Stage::Fighting, 30.0);
        thrift.judge(Some(0), Stage::Away, FRAME);
        assert_eq!(thrift, Thrift::default());
        // Unless the card already failed once: then the next battle starts low.
        thrift.stay_low();
        thrift.judge(Some(900), Stage::Away, FRAME);
        assert_eq!(thrift.step, 0, "the menus are not what fills it");
        thrift.judge(Some(900), Stage::Loading, FRAME);
        assert_eq!(thrift.step, Thrift::LAST);
    }

    #[test]
    fn a_card_that_says_nothing_is_not_a_full_one() {
        let gauge = Gauge(Arc::new(AtomicU64::new(UNKNOWN)));
        assert_eq!(gauge.free(), None);
        assert_eq!(amd(""), None);
        assert_eq!(amd("ffff:ff:1f.7"), None);
        assert_eq!(parse("2147483648\n"), Some(2_147_483_648));
        assert_eq!(parse("N/A"), None);
    }
}
