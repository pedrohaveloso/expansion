//! Asteroids: a few noisy shapes, scaled and turned to stand in for every rock in the field.

use super::game::{Game, Screen, step_battle};
use super::noise::{fbm3, value3};
use super::world::Palette;
use crate::sim::field::Rock;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;

const SHAPES: u32 = 6;

#[derive(Resource)]
struct RockShapes(Vec<Handle<Mesh>>);

#[derive(Component)]
struct RockView(usize);

pub struct RocksPlugin;

impl Plugin for RocksPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, carve).add_systems(
            Update,
            (spawn_rocks, place_rocks)
                .chain()
                .after(step_battle)
                .run_if(in_state(Screen::Battle)),
        );
    }
}

fn carve(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    let shapes: Vec<Mesh> = std::thread::scope(|scope| {
        let jobs: Vec<_> = (0..SHAPES)
            .map(|seed| scope.spawn(move || rock_mesh(seed)))
            .collect();
        jobs.into_iter().filter_map(|job| job.join().ok()).collect()
    });
    commands.insert_resource(RockShapes(
        shapes.into_iter().map(|mesh| meshes.add(mesh)).collect(),
    ));
}

/// Distance of the surface from the centre along `dir`, close to 1 so shots stop where the
/// rock is drawn.
fn relief(dir: Vec3, seed: u32) -> f32 {
    let at = |scale: f32| (dir * scale + Vec3::splat(seed as f32 * 9.1)).to_array();
    let lumps = value3(at(1.6), 700 + seed) - 0.5;
    let ridges = (fbm3(at(3.4), 4, 720 + seed) - 0.5).abs();
    let grain = fbm3(at(13.0), 3, 740 + seed) - 0.5;
    1.0 + lumps * 0.20 - ridges * 0.28 + grain * 0.035
}

pub fn rock_mesh(seed: u32) -> Mesh {
    /// Texture repeats across one radius.
    const TILES: f32 = 2.6;
    let point = |dir: Vec3| dir * relief(dir, seed);
    let normal = |dir: Vec3| {
        let side = dir.any_orthonormal_vector() * 0.012;
        let up = dir.cross(side);
        let here = point(dir);
        let slope =
            (point((dir + side).normalize()) - here).cross(point((dir + up).normalize()) - here);
        let slope = slope.normalize_or(dir);
        if slope.dot(dir) < 0.0 { -slope } else { slope }
    };
    let ball = Sphere::new(1.0)
        .mesh()
        .ico(22)
        .unwrap_or_else(|_| Sphere::new(1.0).mesh().uv(64, 32));
    let corners: Vec<Vec3> = ball
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .and_then(|values| values.as_float3())
        .map_or_else(Vec::new, |values| {
            values
                .iter()
                .map(|p| Vec3::from_array(*p).normalize())
                .collect()
        });
    let indices: Vec<usize> = ball
        .indices()
        .map_or_else(Vec::new, |list| list.iter().collect());
    let shaded: Vec<(Vec3, Vec3, f32)> = corners
        .iter()
        .map(|&dir| {
            let hollow = ((relief(dir, seed) - 0.86) * 4.0).clamp(0.45, 1.0);
            (point(dir), normal(dir), hollow)
        })
        .collect();
    let (mut positions, mut normals, mut tangents, mut uvs, mut colors) =
        (vec![], vec![], vec![], vec![], vec![]);
    for face in indices.as_chunks::<3>().0 {
        // Each face is mapped along its flattest axis; vertices are not shared, so no seams.
        let facing: Vec3 = face.iter().map(|&i| corners[i]).sum::<Vec3>();
        let size = facing.abs();
        let (across, along) = if size.x >= size.y && size.x >= size.z {
            (Vec3::Z, Vec3::Y)
        } else if size.y >= size.z {
            (Vec3::X, Vec3::Z)
        } else {
            (Vec3::X, Vec3::Y)
        };
        for &corner in face {
            let (position, normal, shade) = shaded[corner];
            let tangent = (across - normal * across.dot(normal)).normalize_or(Vec3::X);
            let hand = if normal.cross(tangent).dot(along) >= 0.0 {
                1.0
            } else {
                -1.0
            };
            positions.push(position);
            normals.push(normal);
            tangents.push(tangent.extend(hand));
            uvs.push(Vec2::new(position.dot(across), position.dot(along)) * TILES);
            colors.push([shade * 0.40, shade * 0.37, shade * 0.34, 1.0]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

fn spawn_rocks(
    mut commands: Commands,
    game: Res<Game>,
    shapes: Res<RockShapes>,
    palette: Res<Palette>,
    views: Query<(), With<RockView>>,
) {
    if shapes.0.is_empty() || !views.is_empty() {
        return;
    }
    for (index, rock) in game.battle.rocks.iter().enumerate() {
        commands.spawn((
            RockView(index),
            Mesh3d(shapes.0[rock.seed as usize % shapes.0.len()].clone()),
            MeshMaterial3d(palette.rock.clone()),
            pose(&game, rock),
            DespawnOnExit(Screen::Battle),
        ));
    }
}

fn pose(game: &Game, rock: &Rock) -> Transform {
    let turn = |shift: u32| (rock.seed >> shift & 0xFF) as f32 / 255.0 * std::f32::consts::TAU;
    Transform::from_translation(game.place(rock.center))
        .with_rotation(Quat::from_euler(EulerRot::XYZ, turn(3), turn(11), turn(19)))
        .with_scale(Vec3::splat(rock.radius as f32))
}

fn place_rocks(game: Res<Game>, mut views: Query<(&RockView, &mut Transform)>) {
    for (view, mut transform) in &mut views {
        transform.translation = game.place(game.battle.rocks[view.0].center);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawn_rocks_match_their_hit_radius() {
        for seed in 0..SHAPES {
            for step in 0..400 {
                let angle = step as f32 * 2.399_963;
                let z = 1.0 - (step as f32 + 0.5) / 200.0;
                let ring = (1.0 - z * z).sqrt();
                let radius = relief(Vec3::new(ring * angle.cos(), ring * angle.sin(), z), seed);
                assert!((0.8..1.12).contains(&radius), "shape {seed}: {radius}");
            }
        }
    }
}
