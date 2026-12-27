//! Draws the scene with fewer pixels while the graphics card cannot keep up, and with all of
//! them again as soon as it can. The interface is never touched.

use super::camera::MainCamera;
use super::game::Screen;
use super::settings::Settings;
use bevy::asset::embedded_asset;
use bevy::camera::MainPassResolutionOverride;
use bevy::core_pipeline::Core3dSystems;
use bevy::core_pipeline::fullscreen_material::{
    FullscreenMaterial, FullscreenMaterialPipelineId, FullscreenMaterialPlugin,
};
use bevy::diagnostic::DiagnosticsStore;
use bevy::ecs::schedule::ScheduleConfigs;
use bevy::ecs::system::BoxedSystem;
use bevy::prelude::*;
use bevy::render::extract_component::ExtractComponent;
use bevy::render::render_resource::{PipelineCache, ShaderType};
use bevy::render::view::ExtractedView;
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::shader::ShaderRef;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

/// Share of the width and of the height drawn at each step.
const STEPS: [f32; 4] = [1.0, 0.9, 0.8, 0.7];
/// Time the card has for a frame, milliseconds: sixty of them in a second.
const FRAME: f32 = 1000.0 / 60.0;

/// On the camera while the scene covers only a corner of its picture.
#[derive(Component, ExtractComponent, ShaderType, Debug, Clone, Copy, Default)]
#[extract_app(RenderApp)]
struct Upscale {
    share: Vec2,
    limit: Vec2,
}

impl Upscale {
    fn new(picture: UVec2, step: usize) -> Self {
        let share = Self::size(picture, STEPS[step]).as_vec2() / picture.as_vec2();
        Self {
            share,
            limit: share - 0.5 / picture.as_vec2(),
        }
    }

    /// Whole pixels the scene takes up.
    fn size(picture: UVec2, share: f32) -> UVec2 {
        (picture.as_vec2() * share)
            .round()
            .as_uvec2()
            .max(UVec2::ONE)
    }
}

impl FullscreenMaterial for Upscale {
    fn fragment_shader() -> ShaderRef {
        "embedded://expansion/view/upscale.wesl".into()
    }

    fn schedule_configs(system: ScheduleConfigs<BoxedSystem>) -> ScheduleConfigs<BoxedSystem> {
        // Bloom and everything after it work on the full picture.
        system.in_set(Core3dSystems::EarlyPostProcess)
    }
}

/// Decides how sharp the scene can be.
#[derive(Resource, Debug, Default)]
pub struct Sharpness {
    /// Index into `STEPS`.
    pub step: usize,
    since: f32,
    /// Readings in a row with time to spare.
    calm: u8,
}

/// Seconds between decisions.
const PERIOD: f32 = 0.5;

impl Sharpness {
    /// `card` and `frame` are how long the card worked on a frame and how long the frame
    /// lasted, in milliseconds.
    fn judge(&mut self, card: f32, frame: f32) {
        /// Readings with room to spare before trying more pixels.
        const PATIENCE: u8 = 4;
        // A late frame is not always the card's fault, and then fewer pixels would not help.
        if frame > FRAME * 1.06 && card > FRAME * 0.85 {
            self.calm = 0;
            self.step = (self.step + 1).min(STEPS.len() - 1);
            return;
        }
        let Some(sharper) = self.step.checked_sub(1) else {
            return;
        };
        let cost = card * (STEPS[sharper] / STEPS[self.step]).powi(2);
        if cost > FRAME * 0.75 {
            self.calm = 0;
            return;
        }
        self.calm += 1;
        if self.calm >= PATIENCE {
            self.calm = 0;
            self.step = sharper;
        }
    }
}

pub struct SharpnessPlugin;

impl Plugin for SharpnessPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "upscale.wesl");
        app.init_resource::<Sharpness>()
            .add_plugins(FullscreenMaterialPlugin::<Upscale>::default())
            .add_systems(Update, adapt);
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render.add_systems(
                Render,
                narrow
                    .after(RenderSystems::ExtractCommands)
                    .before(RenderSystems::PrepareAssets),
            );
        }
    }
}

fn adapt(
    mut commands: Commands,
    time: Res<Time<Real>>,
    store: Res<DiagnosticsStore>,
    settings: Res<Settings>,
    screen: Res<State<Screen>>,
    mut sharpness: ResMut<Sharpness>,
    camera: Single<(Entity, &Camera, Option<&Upscale>), With<MainCamera>>,
) {
    if !settings.adapt || *screen.get() != Screen::Battle {
        *sharpness = Sharpness::default();
    } else {
        sharpness.since += time.delta_secs();
        if sharpness.since >= PERIOD {
            sharpness.since = 0.0;
            if let Some((card, frame)) = recent(&store) {
                sharpness.judge(card, frame);
            }
        }
    }
    let (entity, camera, current) = *camera;
    let wanted = camera
        .physical_viewport_size()
        .filter(|_| sharpness.step > 0)
        .map(|picture| Upscale::new(picture, sharpness.step));
    match (wanted, current) {
        (Some(wanted), current) if current.is_none_or(|now| now.share != wanted.share) => {
            commands.entity(entity).insert(wanted);
        }
        (None, Some(_)) => {
            commands.entity(entity).remove::<Upscale>();
        }
        (Some(_) | None, _) => {}
    }
}

/// Average work of the card on each recent frame and how long those frames lasted, in
/// milliseconds. `None` on cards that do not measure themselves.
pub fn recent(store: &DiagnosticsStore) -> Option<(f32, f32)> {
    let after = Instant::now().checked_sub(Duration::from_secs_f32(PERIOD))?;
    // Every reading of a frame is taken in at the same instant.
    let mut frames: BTreeMap<Instant, f64> = BTreeMap::new();
    for entry in store.iter() {
        let path = entry.path().as_str();
        // Deeper paths are parts of these.
        if !path.ends_with("/elapsed_gpu") || path.split('/').count() != 3 {
            continue;
        }
        for reading in entry.measurements().filter(|reading| reading.time > after) {
            *frames.entry(reading.time).or_default() += reading.value;
        }
    }
    let (first, last) = (*frames.keys().next()?, *frames.keys().next_back()?);
    let count = frames.len() as f32;
    if count < 4.0 {
        return None;
    }
    let card = frames.values().sum::<f64>() as f32 / count;
    let frame = (last - first).as_secs_f32() * 1000.0 / (count - 1.0);
    Some((card, frame))
}

/// Confines the scene to its corner, once the pass that spreads it out again is ready.
fn narrow(
    mut commands: Commands,
    pipelines: Res<PipelineCache>,
    mut views: Query<(
        Entity,
        &mut ExtractedView,
        Option<&Upscale>,
        Option<&FullscreenMaterialPipelineId<Upscale>>,
        Has<MainPassResolutionOverride>,
    )>,
) {
    for (entity, mut view, upscale, pipeline, confined) in &mut views {
        let ready = pipeline.is_some_and(|id| pipelines.get_render_pipeline(id.0).is_some());
        if let Some(upscale) = upscale.filter(|_| ready) {
            let size = (view.viewport.zw().as_vec2() * upscale.share)
                .round()
                .as_uvec2();
            // Lights are looked up by the position of each pixel in the view.
            (view.viewport.z, view.viewport.w) = (size.x, size.y);
            commands
                .entity(entity)
                .insert(MainPassResolutionOverride(size));
        } else if confined {
            commands
                .entity(entity)
                .remove::<MainPassResolutionOverride>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(readings: &[(f32, f32)]) -> usize {
        let mut sharpness = Sharpness::default();
        for (card, frame) in readings {
            sharpness.judge(*card, *frame);
        }
        sharpness.step
    }

    #[test]
    fn only_a_struggling_card_loses_pixels() {
        assert_eq!(after(&[(24.0, 26.0)]), 1);
        assert_eq!(after(&[(24.0, 26.0); 9]), STEPS.len() - 1);
        // The processor is the one that is late, or nobody is.
        assert_eq!(after(&[(6.0, 30.0); 9]), 0);
        assert_eq!(after(&[(15.9, 16.7); 9]), 0);
    }

    #[test]
    fn pixels_come_back_only_when_they_fit() {
        let mut readings = vec![(24.0, 26.0); 3];
        readings.extend([(12.0, 16.7); 20]);
        assert_eq!(after(&readings), 3, "it would be late again");
        readings.extend([(5.0, 16.7); 3]);
        assert_eq!(after(&readings), 3, "too soon to tell");
        readings.extend([(5.0, 16.7); 30]);
        assert_eq!(after(&readings), 0);
    }

    #[test]
    fn the_scene_never_reads_past_its_corner() {
        for picture in [UVec2::new(1920, 1080), UVec2::new(1366, 768), UVec2::ONE] {
            for (step, share) in STEPS.into_iter().enumerate() {
                let upscale = Upscale::new(picture, step);
                let size = Upscale::size(picture, share);
                let last = upscale.limit * picture.as_vec2();
                assert!((last - (size.as_vec2() - 0.5)).abs().max_element() < 0.01);
                assert!(size.cmple(picture).all());
            }
        }
    }
}
