//! A see-through copy of a ship, for the protection analysis: the hull as a hologram, and
//! inside it everything a shot can hit.

use super::ships::ClassMeshes;
use super::world::{Effect, GlowMaterial};
use crate::sim::crew::{Health, Squad};
use crate::sim::ship::{ModuleState, Ship};
use crate::sim::spec::ShipSpec;
use bevy::camera::visibility::RenderLayers;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::math::DVec3;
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

/// Most figures that stand for the people of a squad.
const MOST_FIGURES: u32 = 12;

/// Part or figure inside a see-through ship: the module, or the squad and the seat.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Inside {
    Module(usize),
    Person(usize, usize),
}

/// Where the figures of a squad stand. In a large crew each one is worth several people.
pub fn seats(ship: &ShipSpec, squad: usize) -> impl Iterator<Item = Vec3> + '_ {
    let berths = ship.crew[squad];
    let shape = ship.modules[berths.station].shape;
    let count = u32::from(berths.people).min(MOST_FIGURES);
    (0..count).map(move |seat| {
        // Points of a sequence that fills a box evenly, however many are taken.
        let step = f64::from(seat) + squad as f64 * 41.0 + 1.0;
        let spot = DVec3::new(0.819_172_5, 0.671_043_6, 0.549_700_5) * step;
        (shape.center + (spot.fract() * 2.0 - 1.0) * shape.half * 0.82).as_vec3()
    })
}

/// How the person at a seat is: the dead first, then the wounded.
pub fn health_at(squad: &Squad, seat: usize) -> Health {
    let count = squad.aboard().min(MOST_FIGURES);
    let figures = |people: u32| (people * count).div_ceil(squad.aboard().max(1)) as usize;
    let dead = figures(squad.dead.into());
    if seat < dead {
        Health::Dead
    } else if seat < dead + figures(squad.wounded.into()) {
        Health::Wounded
    } else {
        Health::Fit
    }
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
    for (index, squad) in ship.crew.iter().enumerate() {
        for (seat, place) in seats(&ship.spec, index).enumerate() {
            root.spawn((
                Inside::Person(index, seat),
                Mesh3d(assets.ball.clone()),
                MeshMaterial3d(assets.person(health_at(squad, seat))),
                Transform::from_translation(place)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::splat(scale)),
                common.clone(),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::spec::{Role, ShipClass, spec};

    #[test]
    fn figures_stand_in_their_station_and_show_the_first_death() {
        for class in ShipClass::EVERY {
            let ship = spec(class);
            for (index, berths) in ship.crew.iter().enumerate() {
                let shape = ship.modules[berths.station].shape;
                for place in seats(ship, index) {
                    let offset = (place.as_dvec3() - shape.center).abs();
                    assert!(offset.cmple(shape.half + 1e-3).all(), "{class:?}");
                }
            }
        }
        let mut squad = Squad {
            role: Role::Gunner,
            station: 0,
            fit: 299,
            wounded: 0,
            dead: 1,
        };
        assert_eq!(health_at(&squad, 0), Health::Dead);
        assert_eq!(health_at(&squad, 1), Health::Fit);
        (squad.fit, squad.dead) = (0, 300);
        assert_eq!(health_at(&squad, 11), Health::Dead);
    }
}
