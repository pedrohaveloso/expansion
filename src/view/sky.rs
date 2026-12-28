//! What is behind the battle: the planet, its rings, the colour of the sun and, now and
//! then, a comet's tail. Only the sky in use is kept in memory.

use super::game::{Game, Screen, Setup};
use super::textures::{self, Planet};
use super::world::{Backdrop, Effect, GlowMaterial, Palette, SUN, SpriteBatch};
use crate::sim::field::Place;
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, channel};

/// Distance at which planets are drawn. Far enough never to be reached, near enough for the
/// depth buffer.
const FAR: f32 = 1.7e6;

struct Globe {
    planet: Planet,
    radius: f32,
    /// Direction from the battlefield.
    dir: Vec3,
    tilt: f32,
    /// Strength and colour of the lit rim of air.
    air: f32,
    glow: [f32; 3],
    /// Longitude turned to the battlefield, in degrees east.
    facing: f32,
    /// Height above the plane of the rings, when the battle is among them.
    among_rings: Option<f32>,
}

impl Globe {
    /// How the planet is turned, poles and longitude.
    fn turn(&self) -> Quat {
        let turn = Quat::from_rotation_z(self.tilt) * Quat::from_rotation_x(-FRAC_PI_2 + 0.16);
        // Maps begin at the far side of Greenwich.
        let shown = turn.inverse() * -self.dir;
        let spin = shown.y.atan2(shown.x) - (self.facing + 180.0).to_radians();
        turn * Quat::from_rotation_z(spin)
    }
}

struct Sky {
    globe: Option<Globe>,
    sunlight: [f32; 3],
    /// Brightness of the sun on a hull, in lux.
    lux: f32,
}

const AMBER: [f32; 3] = [1.0, 0.78, 0.45];

fn sky(place: Place) -> Sky {
    let globe = |planet, radius, dir: [f32; 3], tilt, air, glow| {
        Some(Globe {
            planet,
            radius,
            dir: Vec3::from_array(dir),
            tilt,
            air,
            glow,
            facing: match planet {
                // The Atlantic with both its shores.
                Planet::Earth => -38.0,
                // The great canyon.
                Planet::Mars => -72.0,
                // The storm.
                Planet::Jupiter => -48.0,
                Planet::Moon | Planet::Saturn | Planet::Venus | Planet::Neptune => 0.0,
            },
            among_rings: None,
        })
    };
    let warm = [1.0, 0.965, 0.91];
    let (globe, sunlight, lux) = match place {
        Place::Saturn => (
            globe(
                Planet::Saturn,
                5.2e5,
                [-0.62, -0.20, -0.75],
                0.42,
                0.12,
                AMBER,
            ),
            warm,
            16_000.0,
        ),
        Place::Rings => (
            globe(
                Planet::Saturn,
                1.1e6,
                [-0.62, 0.0, -0.75],
                0.10,
                0.12,
                AMBER,
            )
            .map(|globe| Globe {
                among_rings: Some(2.6e4),
                ..globe
            }),
            warm,
            15_000.0,
        ),
        Place::Venus => (
            globe(Planet::Venus, 8.6e5, [0.80, -0.42, -0.60], 0.1, 0.9, AMBER),
            [1.0, 0.95, 0.86],
            19_000.0,
        ),
        Place::Moon => (
            globe(Planet::Moon, 5.6e5, [-0.72, -0.34, 0.60], 0.2, 0.0, AMBER),
            [1.0, 0.98, 0.95],
            18_000.0,
        ),
        Place::Earth => (
            globe(
                Planet::Earth,
                9.4e5,
                [-0.55, -0.62, -0.60],
                0.41,
                0.85,
                [0.30, 0.56, 1.0],
            ),
            [1.0, 0.98, 0.95],
            18_000.0,
        ),
        Place::Mars => (
            globe(
                Planet::Mars,
                6.4e5,
                [0.66, -0.28, -0.72],
                0.44,
                0.28,
                [1.0, 0.58, 0.38],
            ),
            warm,
            14_500.0,
        ),
        Place::Jupiter => (
            globe(
                Planet::Jupiter,
                1.0e6,
                [-0.35, -0.12, -0.95],
                0.06,
                0.16,
                [1.0, 0.82, 0.62],
            ),
            [1.0, 0.95, 0.88],
            13_500.0,
        ),
        Place::Belt => (None, [1.0, 0.96, 0.90], 15_000.0),
        Place::Graveyard => (
            globe(
                Planet::Neptune,
                2.6e5,
                [0.74, 0.10, -0.68],
                0.5,
                0.5,
                [0.35, 0.58, 1.0],
            ),
            [0.80, 0.90, 1.0],
            7_500.0,
        ),
        Place::Comet => (None, [1.0, 0.98, 0.94], 19_000.0),
    };
    Sky {
        globe,
        sunlight,
        lux,
    }
}

/// Turn of a camera around the middle of the world that has the planet of a place behind it.
pub fn planet_behind(place: Place) -> f32 {
    let dir = sky(place).globe.map_or(Vec3::NEG_Z, |globe| globe.dir);
    (-dir.x).atan2(-dir.z)
}

/// Everything that belongs to the current sky.
#[derive(Component)]
struct SkyRoot;

/// What a planet is painted with: its map and, on Saturn, where the sun stands as the planet
/// sees it, because the shadow of the rings is part of the picture.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Canvas {
    planet: Planet,
    rings: Option<Vec3>,
}

impl Canvas {
    fn of(globe: &Globe) -> Self {
        let sun = globe.turn().inverse() * SUN.normalize();
        Self {
            planet: globe.planet,
            rings: (globe.planet == Planet::Saturn).then_some(sun),
        }
    }
}

/// The sky on display and the painting of the next one.
#[derive(Resource, Default)]
struct Skies {
    shown: Option<Place>,
    /// Texture of the last planet, kept while the next place uses it too.
    painted: Option<(Canvas, Handle<StandardMaterial>)>,
    painting: Option<(Canvas, Mutex<Receiver<Image>>)>,
}

pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Skies>()
            .add_systems(Update, show_sky.run_if(not(in_state(Screen::Loading))));
    }
}

fn show_sky(
    mut commands: Commands,
    screen: Res<State<Screen>>,
    setup: Res<Setup>,
    game: Option<Res<Game>>,
    palette: Res<Palette>,
    mut skies: ResMut<Skies>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut glows: ResMut<Assets<GlowMaterial>>,
    mut suns: Query<&mut DirectionalLight>,
    roots: Query<Entity, With<SkyRoot>>,
) {
    let place = match game {
        Some(game) if *screen.get() == Screen::Battle => game.battle.place,
        _ => setup.place,
    };
    if skies.shown == Some(place) {
        return;
    }
    let sky = sky(place);
    if let Some(globe) = &sky.globe
        && skies
            .painted
            .as_ref()
            .is_none_or(|(canvas, _)| *canvas != Canvas::of(globe))
    {
        let canvas = Canvas::of(globe);
        if skies
            .painting
            .as_ref()
            .is_none_or(|(other, _)| *other != canvas)
        {
            let (sender, receiver) = channel();
            std::thread::spawn(move || {
                // Nobody waits for it any more if the game is closing.
                sender
                    .send(textures::planet(canvas.planet, canvas.rings))
                    .ok();
            });
            skies.painting = Some((canvas, Mutex::new(receiver)));
        }
        let arrived = skies
            .painting
            .as_ref()
            .and_then(|(_, receiver)| receiver.lock().ok()?.try_recv().ok());
        let Some(image) = arrived else {
            // The previous sky stays until the new one is ready.
            return;
        };
        skies.painting = None;
        let material = materials.add(StandardMaterial {
            base_color_texture: Some(images.add(image)),
            // Lit by the vertex colours of `planet_mesh`.
            unlit: true,
            ..default()
        });
        skies.painted = Some((canvas, material));
    }
    skies.shown = Some(place);
    for root in &roots {
        commands.entity(root).despawn();
    }
    for mut sun in &mut suns {
        let [r, g, b] = sky.sunlight;
        sun.color = Color::srgb(r, g, b);
        sun.illuminance = sky.lux;
    }
    let mut root = commands.spawn((
        Transform::default(),
        Visibility::default(),
        Backdrop,
        SkyRoot,
    ));
    if let (Some(globe), Some((_, surface))) = (&sky.globe, &skies.painted) {
        root.with_children(|root| {
            spawn_globe(root, globe, surface, &palette, &mut meshes, &mut glows);
        });
    } else {
        skies.painted = None;
    }
    if place == Place::Comet {
        root.with_children(|root| {
            root.spawn((
                Mesh3d(meshes.add(tail_mesh())),
                MeshMaterial3d(palette.sprites_add.clone()),
                Transform::default(),
                NoFrustumCulling,
                NotShadowCaster,
                NotShadowReceiver,
            ));
        });
    }
}

fn spawn_globe(
    root: &mut ChildSpawnerCommands,
    globe: &Globe,
    surface: &Handle<StandardMaterial>,
    palette: &Palette,
    meshes: &mut Assets<Mesh>,
    glows: &mut Assets<GlowMaterial>,
) {
    let turn = globe.turn();
    let sphere = meshes.add(planet_mesh(turn, globe.planet));
    let mut position = globe.dir.normalize() * FAR;
    if let Some(height) = globe.among_rings {
        // Slide the planet so that its ring plane passes just below us.
        let pole = turn * Vec3::Z;
        let pole = pole * pole.y.signum();
        position = (position - pole * position.dot(pole)).normalize() * FAR - pole * height;
    }
    let center = Transform::from_translation(position).with_rotation(turn);
    let far_away = (NoFrustumCulling, NotShadowCaster, NotShadowReceiver);
    root.spawn((
        Mesh3d(sphere.clone()),
        MeshMaterial3d(surface.clone()),
        center.with_scale(Vec3::splat(globe.radius)),
        far_away.clone(),
    ));
    if globe.air > 0.0 {
        let [r, g, b] = globe.glow;
        let air = GlowMaterial::new(Effect::Atmosphere, LinearRgba::rgb(r, g, b), globe.air);
        root.spawn((
            Mesh3d(sphere),
            MeshMaterial3d(glows.add(air)),
            center.with_scale(Vec3::splat(globe.radius * 1.022)),
            far_away.clone(),
        ));
    }
    if globe.planet == Planet::Saturn {
        root.spawn((
            Mesh3d(meshes.add(ring_mesh(textures::RINGS, turn))),
            MeshMaterial3d(palette.ring.clone()),
            center.with_scale(Vec3::splat(globe.radius)),
            far_away,
        ));
    }
}

/// Dust and gas blown straight away from the sun, seen from inside: streaks that run to the
/// point opposite to it.
fn tail_mesh() -> Mesh {
    use super::noise::hash;
    const STREAKS: i32 = 46;
    const PIECES: i32 = 6;
    let away = -SUN.normalize();
    let side = away.any_orthonormal_vector();
    let up = away.cross(side);
    let mut sprites = SpriteBatch::default();
    for streak in 0..STREAKS {
        let roll = |salt| hash(streak, salt, 515);
        let around = roll(1) * std::f32::consts::TAU;
        let out = side * around.cos() + up * around.sin();
        // Gas runs straight and blue; dust lags behind, pale and wide.
        let dust = roll(2) < 0.55;
        let color = if dust {
            Vec3::new(1.0, 0.90, 0.74)
        } else {
            Vec3::new(0.42, 0.70, 1.0)
        };
        let light = (0.006 + 0.016 * roll(3)) * if dust { 1.0 } else { 1.5 };
        let start = 0.5 + 1.1 * roll(4);
        let end = 0.03 + 0.10 * roll(5);
        let at = |angle: f32| (away * angle.cos() + out * angle.sin()) * 3.2e6;
        let across = away.cross(out);
        let width = 3.2e6 * (0.03 + 0.09 * roll(6)) * if dust { 1.4 } else { 0.6 };
        for piece in 0..PIECES {
            let share = |step: i32| step as f32 / PIECES as f32;
            let angle = |t: f32| start + (end - start) * t;
            let (a, b) = (share(piece), share(piece + 1));
            let fade = (a * 1.6).min(1.0) * (1.0 - a * 0.35);
            sprites.ribbon(
                [at(angle(a)), at(angle(b))],
                [
                    across * width * (1.0 - 0.75 * a),
                    across * width * (1.0 - 0.75 * b),
                ],
                (color * light * fade).extend(1.0),
            );
        }
    }
    sprites.into_mesh(RenderAssetUsages::RENDER_WORLD)
}

/// Unit globe with its poles on Z and sunlight baked into the vertex colours.
fn planet_mesh(turn: Quat, planet: Planet) -> Mesh {
    const COLUMNS: u32 = 192;
    const ROWS: u32 = 96;
    let sun = turn.inverse() * SUN.normalize();
    // Clouds scatter light past the terminator; bare rock does not.
    let softness = match planet {
        Planet::Moon => 0.02,
        Planet::Mars => 0.07,
        Planet::Earth => 0.10,
        Planet::Saturn | Planet::Venus | Planet::Jupiter | Planet::Neptune => 0.18,
    };
    let (mut positions, mut normals, mut uvs, mut colors) = (vec![], vec![], vec![], vec![]);
    let mut indices = Vec::new();
    for row in 0..=ROWS {
        let v = row as f32 / ROWS as f32;
        let (sin, cos) = ((0.5 - v) * std::f32::consts::PI).sin_cos();
        for column in 0..=COLUMNS {
            let u = column as f32 / COLUMNS as f32;
            let around = Vec2::from_angle(u * std::f32::consts::TAU) * cos;
            let point = around.extend(sin);
            let light = ((point.dot(sun) + softness) / (1.0 + softness)).max(0.0);
            positions.push(point);
            normals.push(point);
            uvs.push(Vec2::new(u, v));
            colors.push([light, light, light, 1.0]);
            if row < ROWS && column < COLUMNS {
                let at = row * (COLUMNS + 1) + column;
                let below = at + COLUMNS + 1;
                indices.extend([at, below, below + 1, at, below + 1, at + 1]);
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

/// Flat annulus in the local XY plane, darkened where the planet's shadow falls.
fn ring_mesh([inner, outer]: [f32; 2], turn: Quat) -> Mesh {
    const SIDES: u32 = 240;
    const BANDS: u32 = 14;
    let sun = turn.inverse() * SUN.normalize();
    let (mut positions, mut normals, mut uvs, mut colors) = (vec![], vec![], vec![], vec![]);
    let mut indices = Vec::new();
    for side in 0..=SIDES {
        let dir = Vec2::from_angle(side as f32 / SIDES as f32 * std::f32::consts::TAU);
        for band in 0..=BANDS {
            let t = band as f32 / BANDS as f32;
            let point = (dir * (inner + (outer - inner) * t)).extend(0.0);
            // Distance from the axis of the shadow cylinder behind the planet.
            let along = point.dot(sun);
            let off_axis = (point - sun * along).length();
            let lit = if along < 0.0 {
                ((off_axis - 0.97) * 18.0).clamp(0.03, 1.0)
            } else {
                1.0
            };
            positions.push(point);
            normals.push(Vec3::Z);
            uvs.push(Vec2::new(t, 0.5));
            colors.push([lit * 0.9, lit * 0.9, lit * 0.9, 1.0]);
            if side < SIDES && band < BANDS {
                let at = side * (BANDS + 1) + band;
                let next = at + BANDS + 1;
                indices.extend([at, at + 1, next + 1, at, next + 1, next]);
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn planets_never_swallow_the_battlefield() {
        for place in Place::ALL {
            let sky = sky(place);
            assert!(sky.lux > 5_000.0, "{place:?}");
            if let Some(globe) = sky.globe {
                assert!(globe.radius < FAR * 0.7, "{place:?}");
                assert!(globe.dir.length() > 0.5, "{place:?}");
            }
        }
    }
}
