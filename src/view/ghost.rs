//! A see-through copy of a ship, for the protection analysis: the hull as a hologram, and
//! inside it everything a shot can hit.

use super::ships::ClassMeshes;
use super::world::{Effect, GlowMaterial};
use crate::sim::ship::{Health, ModuleState, Ship};
use bevy::camera::visibility::RenderLayers;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;

#[derive(Resource)]
pub struct HologramAssets {
    cube: Handle<Mesh>,
    ball: Handle<Mesh>,
    hull: Handle<GlowMaterial>,
    states: [Handle<GlowMaterial>; 4],
    crew: [Handle<GlowMaterial>; 3],
}

pub struct GhostPlugin;

impl Plugin for GhostPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, setup);
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut glows: ResMut<Assets<GlowMaterial>>,
) {
    let mut solid = |r: f32, g: f32, b: f32, a: f32| {
        glows.add(GlowMaterial::new(
            Effect::Solid,
            LinearRgba::new(r, g, b, a),
            1.0,
        ))
    };
    let states = [
        solid(0.46, 0.45, 0.40, 0.24),
        solid(0.95, 0.58, 0.08, 0.72),
        solid(1.0, 0.16, 0.06, 0.82),
        solid(0.30, 0.01, 0.01, 0.95),
    ];
    let crew = [
        solid(0.90, 0.90, 0.82, 0.95),
        solid(1.0, 0.72, 0.10, 1.0),
        solid(1.0, 0.05, 0.03, 1.0),
    ];
    let hull = glows.add(GlowMaterial::new(
        Effect::Hologram,
        LinearRgba::rgb(0.60, 0.60, 0.55),
        0.55,
    ));
    commands.insert_resource(HologramAssets {
        cube: meshes.add(Cuboid::new(2.0, 2.0, 2.0)),
        ball: meshes.add(Capsule3d::new(0.32, 0.8)),
        hull,
        states,
        crew,
    });
}

impl HologramAssets {
    pub fn part(&self, state: ModuleState) -> Handle<GlowMaterial> {
        self.states[match state {
            ModuleState::Working => 0,
            ModuleState::Damaged => 1,
            ModuleState::Critical => 2,
            ModuleState::Destroyed => 3,
        }]
        .clone()
    }

    pub fn person(&self, health: Health) -> Handle<GlowMaterial> {
        self.crew[match health {
            Health::Fit => 0,
            Health::Wounded => 1,
            Health::Dead => 2,
        }]
        .clone()
    }
}

/// Part or person inside a see-through ship, by its place in the lists of the ship.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Inside {
    Module(usize),
    Person(usize),
}

/// A ship one can see into: the hull as a hologram, and everything that can be hit.
pub fn spawn_ghost(
    root: &mut ChildSpawnerCommands,
    assets: &HologramAssets,
    entry: &ClassMeshes,
    ship: &Ship,
    layer: usize,
) {
    let common = (
        RenderLayers::layer(layer),
        NotShadowCaster,
        NotShadowReceiver,
    );
    for mesh in entry
        .sections
        .iter()
        .flat_map(|section| section[..2].iter().flatten())
    {
        root.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(assets.hull.clone()),
            common.clone(),
        ));
    }
    let parts = ship.modules.iter().zip(&ship.spec.modules);
    for (index, (module, spec)) in parts.enumerate() {
        root.spawn((
            Inside::Module(index),
            Mesh3d(assets.cube.clone()),
            MeshMaterial3d(assets.part(module.state())),
            Transform::from_translation(spec.shape.center.as_vec3())
                .with_scale(spec.shape.half.as_vec3().max(Vec3::splat(0.2))),
            common.clone(),
        ));
    }
    // Thrust is "up" inside the ship, so people stand along Z.
    let scale = (ship.spec.length as f32 / 66.0).clamp(0.8, 2.2);
    for (index, member) in ship.crew.iter().enumerate() {
        root.spawn((
            Inside::Person(index),
            Mesh3d(assets.ball.clone()),
            MeshMaterial3d(assets.person(member.health)),
            Transform::from_translation(member.position.as_vec3())
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::splat(scale)),
            common.clone(),
        ));
    }
}
