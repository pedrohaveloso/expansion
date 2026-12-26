//! Asteroids: a few noisy shapes, scaled and turned to stand in for every rock in the field.

use super::game::{Game, Screen, step_battle};
use super::meshes::Builder;
use super::noise::{fbm3, hash, value3};
use super::world::Palette;
use crate::sim::field::{Rock, Terrain};
use bevy::asset::RenderAssetUsages;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use std::f32::consts::TAU;

const SHAPES: u32 = 6;

/// Different heaps of scrap and different tanks.
const HEAPS: u32 = 3;
const SPHERES: u32 = 2;

#[derive(Resource)]
struct RockShapes(Vec<Handle<Mesh>>);

/// Hull and machinery meshes of what is not rock, built when first needed.
#[derive(Resource, Default)]
struct Salvage {
    heaps: Vec<[Handle<Mesh>; 2]>,
    tanks: Vec<[Handle<Mesh>; 2]>,
}

#[derive(Component)]
struct RockView(usize);

pub struct RocksPlugin;

impl Plugin for RocksPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Salvage>()
            .add_systems(Startup, carve)
            .add_systems(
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

/// Knot of wreckage filling a unit ball: bent plates, girders, pipes and burst drums.
fn heap(seed: u32) -> [Builder; 2] {
    let (mut hull, mut bones) = (Builder::new(), Builder::new());
    let roll = |index: i32, salt: i32| hash(index, salt, 1_300 + seed);
    let dir = |index: i32, salt: i32| {
        let z = roll(index, salt) * 2.0 - 1.0;
        let turn = roll(index, salt + 1) * TAU;
        let ring = (1.0 - z * z).sqrt();
        Vec3::new(ring * turn.cos(), ring * turn.sin(), z)
    };
    let paints = [
        [0.30, 0.31, 0.33],
        [0.10, 0.14, 0.22],
        [0.34, 0.29, 0.22],
        [0.20, 0.07, 0.07],
        [0.13, 0.12, 0.11],
        [0.12, 0.20, 0.19],
    ];
    // A core nobody can see through, so shots stop at something.
    bones.sphere(Vec3::ZERO, 0.62, 10, |row| {
        [0.07 + 0.02 * (row % 3) as f32; 3]
    });
    for piece in 0..150 {
        let out = dir(piece, 1);
        let place = Transform::from_translation(out * (0.62 + 0.26 * roll(piece, 3)))
            .with_rotation(
                Quat::from_rotation_arc(Vec3::Z, out)
                    * Quat::from_euler(
                        EulerRot::XYZ,
                        (roll(piece, 4) - 0.5) * 1.7,
                        (roll(piece, 5) - 0.5) * 1.7,
                        roll(piece, 6) * TAU,
                    ),
            );
        let paint = paints[(roll(piece, 7) * paints.len() as f32) as usize % paints.len()];
        let size = 0.10 + 0.17 * roll(piece, 8);
        match piece % 6 {
            0..=2 => hull.at(place, |b| {
                let half = Vec3::new(size, size * (0.4 + 0.5 * roll(piece, 9)), 0.014);
                b.block(Vec3::ZERO, half, 0.004, paint);
            }),
            3 => bones.at(place, |b| {
                b.truss(
                    [-size * 1.6, size * 1.6],
                    0.022,
                    0.12,
                    0.0035,
                    [0.24, 0.23, 0.21],
                );
            }),
            4 => hull.at(place, |b| {
                let r = size * 0.42;
                b.lathe(
                    &[
                        (-size, 0.0),
                        (-size, r),
                        (size, r),
                        (size, r * 0.8),
                        (-size * 0.4, r * 0.8),
                        (-size * 0.4, 0.0),
                    ],
                    18,
                    |segment| if segment < 3 { paint } else { [0.04; 3] },
                );
            }),
            _ => bones.at(place, |b| {
                b.pipe(
                    Vec3::NEG_X * size * 1.5,
                    Vec3::X * size * 1.5,
                    0.012,
                    8,
                    [0.2; 3],
                );
            }),
        }
    }
    [hull, bones]
}

/// Propellant sphere of an orbital depot: gores, belts, a manifold and warning bands.
fn tank(seed: u32) -> [Builder; 2] {
    let (mut hull, mut bones) = (Builder::new(), Builder::new());
    let white = [0.52, 0.52, 0.50];
    let band = [[0.50, 0.24, 0.05], [0.06, 0.16, 0.30]][seed as usize % 2];
    hull.sphere(Vec3::ZERO, 0.955, 40, |row| match row {
        18..=21 => band,
        _ if row % 8 == 0 => [0.36; 3],
        _ => white,
    });
    for gore in 0..6 {
        let turn =
            Quat::from_rotation_y(TAU / 4.0) * Quat::from_rotation_x(gore as f32 * TAU / 12.0);
        bones.at(Transform::from_rotation(turn), |b| {
            b.lathe(
                &[
                    (-0.010, 0.95),
                    (-0.010, 0.975),
                    (0.010, 0.975),
                    (0.010, 0.95),
                ],
                64,
                |_| [0.22; 3],
            );
        });
    }
    for ring in [-0.42f32, 0.42] {
        let r = (0.965f32.powi(2) - ring * ring).sqrt();
        bones.lathe(
            &[
                (ring - 0.02, r),
                (ring - 0.02, r + 0.03),
                (ring + 0.02, r + 0.03),
                (ring + 0.02, r),
            ],
            64,
            |_| [0.16; 3],
        );
    }
    for pole in [1.0f32, -1.0] {
        bones.at(
            Transform::from_rotation(Quat::from_rotation_arc(Vec3::Z, Vec3::Z * pole)),
            |b| {
                b.lathe(
                    &[
                        (0.90, 0.20),
                        (0.985, 0.20),
                        (0.985, 0.12),
                        (1.0, 0.12),
                        (1.0, 0.0),
                    ],
                    28,
                    |_| [0.26; 3],
                );
            },
        );
        for spot in 0..8 {
            let out = Vec2::from_angle(spot as f32 * TAU / 8.0);
            let foot = (out * 0.52).extend(pole * 0.81);
            bones.pipe(
                (out * 0.17).extend(pole * 0.96),
                foot,
                0.012,
                8,
                [0.3, 0.26, 0.2],
            );
            bones.block(foot, Vec3::splat(0.035), 0.008, [0.14; 3]);
        }
    }
    [hull, bones]
}

fn spawn_rocks(
    mut commands: Commands,
    game: Res<Game>,
    shapes: Res<RockShapes>,
    palette: Res<Palette>,
    mut salvage: ResMut<Salvage>,
    mut meshes: ResMut<Assets<Mesh>>,
    views: Query<(), With<RockView>>,
) {
    if shapes.0.is_empty() || !views.is_empty() {
        return;
    }
    let uses = |terrain| game.battle.rocks.iter().any(|rock| rock.terrain == terrain);
    let mut build = |wanted: bool,
                     ready: &mut Vec<[Handle<Mesh>; 2]>,
                     count: u32,
                     make: fn(u32) -> [Builder; 2]| {
        if !wanted {
            ready.clear();
        } else if ready.is_empty() {
            ready
                .extend((0..count).map(|seed| make(seed).map(|part| meshes.add(part.into_mesh()))));
        }
    };
    let Salvage { heaps, tanks } = &mut *salvage;
    build(uses(Terrain::Scrap), heaps, HEAPS, heap);
    build(uses(Terrain::Tanks), tanks, SPHERES, tank);
    for (index, rock) in game.battle.rocks.iter().enumerate() {
        let mut view = commands.spawn((
            RockView(index),
            pose(&game, rock),
            Visibility::default(),
            DespawnOnExit(Screen::Battle),
        ));
        let pick = |list: &[[Handle<Mesh>; 2]]| list[rock.seed as usize % list.len()].clone();
        let stone = shapes.0[rock.seed as usize % shapes.0.len()].clone();
        let (parts, skin) = match rock.terrain {
            Terrain::Stone => {
                view.insert((Mesh3d(stone), MeshMaterial3d(palette.rock.clone())));
                continue;
            }
            Terrain::Ice => {
                view.insert((Mesh3d(stone), MeshMaterial3d(palette.ice.clone())));
                continue;
            }
            Terrain::Scrap => (
                pick(heaps),
                palette.wreck_hull[rock.seed as usize / 7 % 3].clone(),
            ),
            Terrain::Tanks => (pick(tanks), palette.hull[0].clone()),
        };
        let skins = [skin, palette.machinery.clone()];
        view.with_children(|view| {
            for (mesh, material) in parts.into_iter().zip(skins) {
                view.spawn((Mesh3d(mesh), MeshMaterial3d(material)));
            }
        });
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
    fn scrap_and_tanks_fill_the_ball_that_stops_shots() {
        let made = (0..HEAPS).map(heap).chain((0..SPHERES).map(tank));
        for [hull, bones] in made {
            let farthest = hull
                .positions
                .iter()
                .chain(&bones.positions)
                .map(|p| p.length())
                .fold(0.0, f32::max);
            assert!((0.9..1.25).contains(&farthest), "{farthest}");
            let triangles = hull.triangles() + bones.triangles();
            assert!(triangles < 60_000, "{triangles}");
        }
    }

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
