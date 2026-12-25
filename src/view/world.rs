//! Scenery and shared render assets: materials, sun, stars and the planet behind the battle.

use super::noise::hash;
use super::textures::{self, Icon, Planet, SurfaceImages};
use crate::sim::spec::Faction;
use bevy::asset::{RenderAssetUsages, embedded_asset, load_embedded_asset};
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::light::{
    CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster, NotShadowReceiver,
};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::RenderApp;
use bevy::render::mesh::allocator::MeshAllocatorSettings;
use bevy::render::render_resource::AsBindGroup;
use bevy::render::slab_allocator::SlabAllocatorSettings;
use bevy::shader::ShaderRef;
use std::f32::consts::FRAC_PI_2;

/// Direction toward the sun. The atmosphere shader repeats this value.
pub const SUN: Vec3 = Vec3::new(0.62, 0.38, 0.69);
/// Layer of the hit camera's holograms.
pub const HOLOGRAM_LAYER: usize = 1;
/// Sprites enlarged to stay visible from the main camera; the telescope must not see them.
pub const BEACON_LAYER: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    Plume,
    Atmosphere,
    Hologram,
    Solid,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct GlowMaterial {
    #[uniform(0)]
    pub color: LinearRgba,
    #[uniform(0)]
    pub params: Vec4,
    pub alpha_mode: AlphaMode,
}

impl GlowMaterial {
    pub fn new(effect: Effect, color: LinearRgba, strength: f32) -> Self {
        let (kind, alpha_mode) = match effect {
            Effect::Plume => (0.0, AlphaMode::Add),
            Effect::Atmosphere => (1.0, AlphaMode::Add),
            Effect::Hologram => (2.0, AlphaMode::Add),
            Effect::Solid => (3.0, AlphaMode::Blend),
        };
        Self {
            color,
            params: Vec4::new(kind, strength, 0.0, 0.0),
            alpha_mode,
        }
    }
}

impl Material for GlowMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://cold_vector/view/glow.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        self.alpha_mode
    }
}

/// Handles every other view module draws with.
#[derive(Resource, Clone)]
pub struct Palette {
    pub hull: [Handle<StandardMaterial>; 3],
    pub machinery: Handle<StandardMaterial>,
    /// Same surfaces torn open: scorched, and visible from both sides.
    pub wreck_hull: [Handle<StandardMaterial>; 3],
    pub wreck_machinery: Handle<StandardMaterial>,
    pub glow: Handle<StandardMaterial>,
    /// Cold radiator; ships in battle get their own copy that glows with heat.
    pub radiator: Handle<StandardMaterial>,
    pub flags: [Handle<Image>; 3],
    /// In `Icon::ALL` order.
    pub icons: [Handle<Image>; 6],
    pub flag_materials: [Handle<StandardMaterial>; 3],
    pub sprites_add: Handle<StandardMaterial>,
    pub sprites_blend: Handle<StandardMaterial>,
    pub rock: Handle<StandardMaterial>,
    planets: [Handle<StandardMaterial>; 3],
    ring: Handle<StandardMaterial>,
}

pub fn faction_index(faction: Faction) -> usize {
    match faction {
        Faction::Meridian => 0,
        Faction::Vesper => 1,
        Faction::Rings => 2,
    }
}

/// Moves with the camera, so it never gets closer.
#[derive(Component)]
pub struct Backdrop;

#[derive(Component)]
pub struct PlanetRoot;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "glow.wesl");
        app.add_plugins(MaterialPlugin::<GlowMaterial>::default())
            .insert_resource(ClearColor(Color::BLACK))
            .insert_resource(DirectionalLightShadowMap { size: 2048 })
            .add_systems(PreStartup, load_palette)
            .add_systems(Startup, (spawn_sun, spawn_stars));
        // Buffers grow by copying themselves into a larger one. Smaller buffers keep both
        // the slack and the copies within what a 2 GB card can spare.
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render.insert_resource(MeshAllocatorSettings {
                slab_allocator_settings: SlabAllocatorSettings {
                    max_slab_size: 48 << 20,
                    large_threshold: 24 << 20,
                    ..default()
                },
                ..default()
            });
        }
    }
}

fn load_palette(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    server: Res<AssetServer>,
) {
    // Keeps the shader loaded even while nothing glows.
    let shader: Handle<Shader> = load_embedded_asset!(&*server, "glow.wesl");
    commands.insert_resource(ShaderKeeper { _shader: shader });

    // Painting takes a while; every texture is independent, so use all cores.
    let (hulls, machinery, rock, flags, planets) = std::thread::scope(|scope| {
        let hulls = Faction::ALL.map(|f| scope.spawn(move || textures::hull_surface(f)));
        let flags = Faction::ALL.map(|f| scope.spawn(move || textures::flag(f)));
        let planets = [Planet::Saturn, Planet::Venus, Planet::Moon]
            .map(|p| scope.spawn(move || textures::planet(p)));
        let machinery = scope.spawn(textures::machinery_surface);
        let rock = scope.spawn(textures::rock_surface);
        (
            hulls.map(|job| job.join().ok()),
            machinery.join().ok(),
            rock.join().ok(),
            flags.map(|job| job.join().ok()),
            planets.map(|job| job.join().ok()),
        )
    });
    let mut surface = |maps: Option<SurfaceImages>, reflectance: f32| {
        let maps = maps.map(|m| [m.color, m.normal, m.orm].map(|image| images.add(image)));
        let [color, normal, orm] = maps.map_or([None, None, None], |maps| maps.map(Some));
        materials.add(StandardMaterial {
            base_color_texture: color,
            normal_map_texture: normal,
            metallic_roughness_texture: orm.clone(),
            occlusion_texture: orm,
            metallic: 1.0,
            perceptual_roughness: 1.0,
            reflectance,
            ..default()
        })
    };
    let hull = hulls.map(|maps| surface(maps, 0.45));
    let machinery = surface(machinery, 0.5);
    let rock = surface(rock, 0.2);
    let torn = |materials: &mut Assets<StandardMaterial>, whole: &Handle<StandardMaterial>| {
        let whole = materials.get(whole).cloned().unwrap_or_default();
        materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.97, 0.94),
            cull_mode: None,
            double_sided: true,
            ..whole
        })
    };
    let wreck_hull = hull.clone().map(|whole| torn(&mut materials, &whole));
    let wreck_machinery = torn(&mut materials, &machinery);
    let icons = Icon::ALL.map(|icon| images.add(textures::icon(icon)));
    let flags = flags.map(|image| images.add(image.unwrap_or_default()));
    let flag_materials = flags.clone().map(|texture| {
        materials.add(StandardMaterial {
            base_color_texture: Some(texture),
            base_color: Color::srgb(0.86, 0.86, 0.86),
            perceptual_roughness: 0.6,
            depth_bias: 40.0,
            ..default()
        })
    });
    let atlas = images.add(textures::sprite_atlas());
    let mut sprite = |alpha_mode| {
        materials.add(StandardMaterial {
            base_color_texture: Some(atlas.clone()),
            unlit: true,
            alpha_mode,
            cull_mode: None,
            fog_enabled: false,
            ..default()
        })
    };
    let (sprites_add, sprites_blend) = (sprite(AlphaMode::Add), sprite(AlphaMode::Blend));
    let planets = planets.map(|image| {
        materials.add(StandardMaterial {
            base_color_texture: Some(images.add(image.unwrap_or_default())),
            // Lit by the vertex colours of `planet_mesh`.
            unlit: true,
            ..default()
        })
    });
    let ring = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(textures::ring_profile())),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    let glow = materials.add(StandardMaterial {
        unlit: true,
        ..default()
    });
    let radiator = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.16, 0.17),
        perceptual_roughness: 0.45,
        metallic: 0.6,
        ..default()
    });
    commands.insert_resource(Palette {
        hull,
        machinery,
        wreck_hull,
        wreck_machinery,
        glow,
        radiator,
        flags,
        icons,
        flag_materials,
        sprites_add,
        sprites_blend,
        rock,
        planets,
        ring,
    });
}

#[derive(Resource)]
struct ShaderKeeper {
    _shader: Handle<Shader>,
}

fn spawn_sun(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            illuminance: 16_000.0,
            color: Color::srgb(1.0, 0.965, 0.91),
            shadow_maps_enabled: true,
            shadow_depth_bias: 0.05,
            shadow_normal_bias: 1.2,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 2,
            first_cascade_far_bound: 170.0,
            maximum_distance: 620.0,
            ..default()
        }
        .build(),
        Transform::from_translation(SUN).looking_at(Vec3::ZERO, Vec3::Y),
        RenderLayers::layer(0),
    ));
}

/// Stars as sprites on a sphere, denser along a galactic band, plus the sun's disc.
fn spawn_stars(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, palette: Res<Palette>) {
    const DISTANCE: f32 = 6.0e6;
    let mut sprites = SpriteBatch::default();
    let band = Vec3::new(0.35, 0.86, -0.36).normalize();
    for index in 0..11000 {
        let roll = |salt| hash(index, salt, 404);
        let z = roll(1) * 2.0 - 1.0;
        let angle = roll(2) * std::f32::consts::TAU;
        let ring = (1.0 - z * z).sqrt();
        let mut dir = Vec3::new(ring * angle.cos(), z, ring * angle.sin());
        if roll(3) < 0.55 {
            // Pull toward the galactic plane.
            let height = dir.dot(band);
            dir = (dir - band * height * (0.80 + 0.17 * roll(4))).normalize();
        }
        let bright = 0.05 + 2.4 * roll(5).powi(22) + 0.28 * roll(6).powi(5);
        let warmth = roll(7);
        let tint = if warmth < 0.6 {
            Vec3::new(0.86, 0.92, 1.0)
        } else if warmth < 0.85 {
            Vec3::new(1.0, 0.95, 0.86)
        } else {
            Vec3::new(1.0, 0.78, 0.58)
        };
        let size = DISTANCE * (0.0008 + 0.0009 * bright.min(1.6));
        let (side, up) = plane(dir);
        sprites.quad(
            dir * DISTANCE,
            side * size,
            up * size,
            (tint * bright * 4.2).extend(1.0),
            0,
        );
    }
    for cloud in 0..220 {
        // Unresolved starlight along the band.
        let roll = |salt| hash(cloud, salt, 777);
        let (side, up) = plane(band);
        let angle = roll(1) * std::f32::consts::TAU;
        let dir =
            (side * angle.cos() + up * angle.sin() + band * (roll(2) - 0.5) * 0.24).normalize();
        let size = DISTANCE * (0.09 + 0.2 * roll(3));
        let (side, up) = plane(dir);
        let light = 0.001 + 0.0025 * roll(4);
        let tint = Vec3::new(0.8, 0.84, 1.0).lerp(Vec3::new(1.0, 0.8, 0.62), roll(5));
        sprites.quad(
            dir * DISTANCE,
            side * size,
            up * size * 0.7,
            (tint * light).extend(1.0),
            0,
        );
    }
    let sun = SUN.normalize();
    let (side, up) = plane(sun);
    for (size, light) in [(0.012, 90.0), (0.05, 3.0), (0.24, 0.16)] {
        let color = Vec3::new(1.0, 0.95, 0.86) * light;
        let size = DISTANCE * size;
        sprites.quad(sun * DISTANCE, side * size, up * size, color.extend(1.0), 0);
    }
    commands.spawn((
        Mesh3d(meshes.add(sprites.into_mesh(RenderAssetUsages::RENDER_WORLD))),
        MeshMaterial3d(palette.sprites_add.clone()),
        Transform::default(),
        Backdrop,
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
    ));
}

fn plane(dir: Vec3) -> (Vec3, Vec3) {
    let side = dir.any_orthonormal_vector();
    (side, dir.cross(side))
}

/// Puts `planet` behind the battlefield, replacing any other.
pub fn spawn_planet(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    glows: &mut Assets<GlowMaterial>,
    palette: &Palette,
    planet: Planet,
) {
    let (index, radius, dir, tilt, air) = match planet {
        Planet::Saturn => (0, 5.2e5, Vec3::new(-0.62, -0.20, -0.75), 0.42, 0.12),
        Planet::Venus => (1, 8.6e5, Vec3::new(0.80, -0.42, -0.60), 0.1, 0.9),
        Planet::Moon => (2, 5.6e5, Vec3::new(-0.72, -0.34, 0.60), 0.2, 0.0),
    };
    let distance = 1.7e6;
    let turn = Quat::from_rotation_z(tilt) * Quat::from_rotation_x(-FRAC_PI_2 + 0.16);
    let sphere = meshes.add(planet_mesh(turn, planet));
    commands
        .spawn((
            Transform::from_scale(Vec3::ONE),
            Visibility::default(),
            Backdrop,
            PlanetRoot,
        ))
        .with_children(|root| {
            let center =
                Transform::from_translation(dir.normalize() * distance).with_rotation(turn);
            root.spawn((
                Mesh3d(sphere.clone()),
                MeshMaterial3d(palette.planets[index].clone()),
                center.with_scale(Vec3::splat(radius)),
                NoFrustumCulling,
                NotShadowCaster,
                NotShadowReceiver,
            ));
            if air > 0.0 {
                let color = LinearRgba::rgb(1.0, 0.78, 0.45);
                root.spawn((
                    Mesh3d(sphere),
                    MeshMaterial3d(glows.add(GlowMaterial::new(Effect::Atmosphere, color, air))),
                    center.with_scale(Vec3::splat(radius * 1.022)),
                    NoFrustumCulling,
                    NotShadowCaster,
                    NotShadowReceiver,
                ));
            }
            if planet == Planet::Saturn {
                root.spawn((
                    Mesh3d(meshes.add(ring_mesh(1.24, 2.27, turn))),
                    MeshMaterial3d(palette.ring.clone()),
                    center.with_scale(Vec3::splat(radius)),
                    NoFrustumCulling,
                    NotShadowCaster,
                    NotShadowReceiver,
                ));
            }
        });
}

/// Unit globe with its poles on Z and sunlight baked into the vertex colours.
fn planet_mesh(turn: Quat, planet: Planet) -> Mesh {
    const COLUMNS: u32 = 192;
    const ROWS: u32 = 96;
    let sun = turn.inverse() * SUN.normalize();
    // Clouds scatter light past the terminator; bare rock does not.
    let softness = if planet == Planet::Moon { 0.02 } else { 0.18 };
    let (mut positions, mut normals, mut uvs, mut colors) = (vec![], vec![], vec![], vec![]);
    let mut indices = Vec::new();
    for row in 0..=ROWS {
        let v = row as f32 / ROWS as f32;
        let (sin, cos) = ((0.5 - v) * std::f32::consts::PI).sin_cos();
        for column in 0..=COLUMNS {
            let u = column as f32 / COLUMNS as f32;
            let around = Vec2::from_angle(u * std::f32::consts::TAU) * cos;
            let point = around.extend(sin);
            let mut light = ((point.dot(sun) + softness) / (1.0 + softness)).max(0.0);
            if planet == Planet::Saturn && sun.z.abs() > 1e-3 {
                // Shadow of the rings: follow the sunbeam back to the ring plane.
                let reach = -point.z / sun.z;
                let crossing = (point + sun * reach).truncate().length();
                if reach > 0.0 && (1.5..2.2).contains(&crossing) {
                    light *= 0.35;
                }
            }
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
fn ring_mesh(inner: f32, outer: f32, turn: Quat) -> Mesh {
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

/// Camera-independent accumulator of textured quads from the sprite atlas.
#[derive(Default)]
pub struct SpriteBatch {
    positions: Vec<Vec3>,
    uvs: Vec<Vec2>,
    colors: Vec<Vec4>,
    indices: Vec<u32>,
}

impl SpriteBatch {
    /// `tile`: 0 glow, 1 smoke, 2 streak, 3 scorch.
    pub fn quad(&mut self, center: Vec3, side: Vec3, up: Vec3, color: Vec4, tile: u32) {
        const INSET: f32 = 0.004;
        let first = self.positions.len() as u32;
        let corner = Vec2::new((tile % 2) as f32, (tile / 2) as f32) * 0.5;
        for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            self.positions.push(center + side * x + up * y);
            let uv = Vec2::new(x, y) * (0.25 - INSET) + 0.25;
            self.uvs.push(corner + uv);
            self.colors.push(color);
        }
        self.indices
            .extend([0, 1, 2, 0, 2, 3].map(|offset| first + offset));
    }

    /// Streak between two points with its own half width at each end.
    pub fn ribbon(&mut self, ends: [Vec3; 2], sides: [Vec3; 2], color: Vec4) {
        const INSET: f32 = 0.004;
        let first = self.positions.len() as u32;
        for (end, across) in [(0, -1.0f32), (1, -1.0), (1, 1.0), (0, 1.0)] {
            self.positions.push(ends[end] + sides[end] * across);
            let uv = Vec2::new(end as f32 * 2.0 - 1.0, across) * (0.25 - INSET) + 0.25;
            self.uvs.push(Vec2::new(0.0, 0.5) + uv);
            self.colors.push(color);
        }
        self.indices
            .extend([0, 1, 2, 0, 2, 3].map(|offset| first + offset));
    }

    pub fn write(self, mesh: &mut Mesh) {
        let normals = vec![Vec3::Y; self.positions.len()];
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.colors);
        mesh.insert_indices(Indices::U32(self.indices));
    }

    pub fn into_mesh(self, usage: RenderAssetUsages) -> Mesh {
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, usage);
        self.write(&mut mesh);
        mesh
    }
}
