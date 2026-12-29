//! How hulls come apart: jagged pieces with their insides showing, thrown from wherever the
//! ship was hit, plus loose plates and beams.

use super::game::{Game, Screen, step_battle};
use super::hulls::{Coat, Section, assemble_painted};
use super::meshes::{Builder, Corner, Paint};
use super::noise::{hash, value3};
use super::ships::Wrecks;
use super::world::{Palette, faction_index};
use crate::sim::ship::Ship;
use crate::sim::spec::{ModuleKind, ShipSpec, spec};
use crate::sim::{Loss, ShipId};
use bevy::asset::RenderAssetUsages;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, channel};

/// Pieces with fewer triangles than this are not worth an entity.
const LEAST_TRIANGLES: usize = 14;
/// Length from which the machinery of a wreck is simplified, metres.
const GIANT: f64 = 220.0;
/// Seconds the torn edges take to go dark.
const COOLING: f32 = 11.0;

/// One piece of a broken hull, modelled around its own centre.
struct Fragment {
    center: Vec3,
    shell: Builder,
    guts: Builder,
    /// Torn edges, still glowing.
    edges: Builder,
}

/// Mesh of a piece while it is being cut; equal vertices are stored once.
#[derive(Default)]
struct Shard {
    mesh: Builder,
    known: HashMap<[u32; 6], u32>,
}

impl Shard {
    fn push(&mut self, corner: Corner) {
        let index = *self
            .known
            .entry(corner.key())
            .or_insert_with(|| self.mesh.push_corner(corner));
        self.mesh.indices.push(index);
    }
}

/// Shell, insides and glowing edges of every piece.
type Shards = [[Shard; 3]];

fn blank(seeds: &[Vec3]) -> Vec<[Shard; 3]> {
    seeds.iter().map(|_| default()).collect()
}

/// Splits a finished hull, and an interior made up for the occasion, into jagged pieces.
fn shatter(ship: &ShipSpec, sections: &[Section; 3]) -> Vec<Fragment> {
    let seeds = seeds(ship);
    let grain = grain(ship);
    let mut guts = interior(ship);
    let mut pieces = blank(&seeds);
    for section in sections {
        scatter(&section.hull, &seeds, &mut pieces, 0, grain);
        // Cut in pieces, the small parts of a giant would weigh more than the ship did.
        let simple;
        let machinery = if ship.length > GIANT {
            simple = section.machinery.simplified(ship.length as f32 / 330.0);
            &simple
        } else {
            &section.machinery
        };
        scatter(machinery, &seeds, &mut pieces, 1, grain * 2.0);
    }
    // The inside never saw the light that was baked into the outside.
    for color in &mut guts.colors {
        *color *= 1.1;
    }
    scatter(&guts, &seeds, &mut pieces, 1, grain * 2.5);
    seeds
        .into_iter()
        .zip(pieces)
        .map(|(center, shards)| (center, shards.map(|shard| shard.mesh)))
        .filter(|(_, [shell, guts, _])| shell.triangles() + guts.triangles() >= LEAST_TRIANGLES)
        .map(|(center, [shell, guts, edges])| Fragment {
            center,
            shell,
            guts,
            edges,
        })
        .collect()
}

/// Centres of the pieces, spread through the hull volumes in proportion to their size.
fn seeds(ship: &ShipSpec) -> Vec<Vec3> {
    let count = (ship.length as f32 / 6.5).clamp(9.0, 26.0) as i32;
    let bulk: Vec<f32> = ship
        .hull
        .iter()
        .map(|volume| {
            let half = volume.shape.half.as_vec3();
            // Long thin parts should break too, so count length more than volume.
            half.z * (half.x * half.y).sqrt()
        })
        .collect();
    let total: f32 = bulk.iter().sum();
    let salt = ship.class.serial() + 900;
    (0..count)
        .map(|index| {
            let mut pick = (index as f32 + 0.5) / count as f32 * total;
            let volume = bulk
                .iter()
                .position(|bulk| {
                    pick -= bulk;
                    pick <= 0.0
                })
                .unwrap_or(0);
            let shape = ship.hull[volume].shape;
            let spread = [0, 1, 2].map(|axis| hash(index, axis, salt) * 1.8 - 0.9);
            shape.center.as_vec3() + shape.half.as_vec3() * Vec3::from_array(spread)
        })
        .collect()
}

/// Width of the hot lip along a tear, in shreds.
const GLOWING: f32 = 0.9;
/// How far the noise can bend a tear away from the straight cut, in metres.
const RAGGED: f32 = 4.5;

/// Closest seed to a point and how much closer it is than the runner-up. The distance is
/// bent by noise, which is what makes the tears ragged.
fn owner(point: Vec3, seeds: &[Vec3]) -> (usize, f32) {
    let straight = seeds
        .iter()
        .map(|seed| point.distance_squared(*seed))
        .fold(f32::INFINITY, f32::min)
        .sqrt();
    let mut best = (0, f32::INFINITY);
    let mut second = f32::INFINITY;
    for (index, seed) in seeds.iter().enumerate() {
        let distance = point.distance(*seed);
        // Out of reach even with the noise in its favour.
        if distance > straight + RAGGED * 2.0 {
            continue;
        }
        let ragged = value3(
            (point * 0.55 + Vec3::splat(index as f32 * 5.3)).to_array(),
            31,
        );
        let distance = distance + ragged * RAGGED;
        if distance < best.1 {
            second = best.1;
            best = (index, distance);
        } else if distance < second {
            second = distance;
        }
    }
    (best.0, second - best.1)
}

/// Vertex with the piece it belongs to and how deep inside that piece it lies.
#[derive(Clone, Copy)]
struct Claimed {
    corner: Corner,
    piece: usize,
    lead: f32,
}

impl Claimed {
    fn new(corner: Corner, seeds: &[Vec3]) -> Self {
        let (piece, lead) = owner(corner.position, seeds);
        Self {
            corner,
            piece,
            lead,
        }
    }
}

/// Deals the triangles of `source` out to the pieces, into the mesh number `slot` of each.
/// Triangles that lie across a tear are split until none is larger than `grain`.
fn scatter(source: &Builder, seeds: &[Vec3], pieces: &mut Shards, slot: usize, grain: f32) {
    let claims: Vec<Claimed> = (0..source.positions.len() as u32)
        .map(|index| Claimed::new(source.corner(index), seeds))
        .collect();
    for triangle in source.indices.as_chunks::<3>().0 {
        let corners = [0, 1, 2].map(|corner| claims[triangle[corner] as usize]);
        if is_whole(&corners, grain) {
            let piece = corners[0].piece;
            for claimed in corners {
                let mut corner = claimed.corner;
                corner.position -= seeds[piece];
                pieces[piece][slot].push(corner);
            }
        } else {
            tear(corners, seeds, pieces, slot, grain);
        }
    }
}

/// Whether a triangle can be handed over uncut.
fn is_whole(corners: &[Claimed; 3], grain: f32) -> bool {
    let [a, b, c] = corners;
    if a.piece != b.piece || b.piece != c.piece {
        return false;
    }
    a.lead.min(b.lead).min(c.lead) > grain * GLOWING || longest_edge(corners) < grain
}

fn longest_edge([a, b, c]: &[Claimed; 3]) -> f32 {
    let gap = |a: &Claimed, b: &Claimed| a.corner.position.distance_squared(b.corner.position);
    gap(a, b).max(gap(b, c)).max(gap(c, a)).sqrt()
}

fn tear(corners: [Claimed; 3], seeds: &[Vec3], pieces: &mut Shards, slot: usize, grain: f32) {
    let [a, b, c] = corners;
    if longest_edge(&corners) > grain && !is_whole(&corners, grain) {
        let middle = |a: &Claimed, b: &Claimed| Claimed::new(a.corner.halfway(&b.corner), seeds);
        // Halving the longest edge keeps slivers from being cut into dust.
        let gap = |a: &Claimed, b: &Claimed| a.corner.position.distance_squared(b.corner.position);
        let (ab, bc, ca) = (gap(&a, &b), gap(&b, &c), gap(&c, &a));
        let halves = if ab >= bc && ab >= ca {
            let m = middle(&a, &b);
            [[a, m, c], [m, b, c]]
        } else if bc >= ca {
            let m = middle(&b, &c);
            [[a, b, m], [a, m, c]]
        } else {
            let m = middle(&c, &a);
            [[a, b, m], [m, b, c]]
        };
        for half in halves {
            tear(half, seeds, pieces, slot, grain);
        }
        return;
    }
    let deepest = [a, b, c]
        .into_iter()
        .max_by(|a, b| a.lead.total_cmp(&b.lead))
        .unwrap_or(a);
    let piece = deepest.piece;
    let mut place = |slot: usize, mut corner: Corner| {
        corner.position -= seeds[piece];
        pieces[piece][slot].push(corner);
    };
    for claimed in corners {
        place(slot, claimed.corner);
    }
    // Signed distance to the tear, which the ember texture turns into a thin hot line.
    let depth = corners.map(|claimed| {
        let side = if claimed.piece == piece { 1.0 } else { -1.0 };
        side * claimed.lead / (grain * GLOWING)
    });
    if depth.iter().any(|depth| depth.abs() < 1.0) {
        for (claimed, depth) in corners.into_iter().zip(depth) {
            let mut ember = claimed.corner.raised(0.04);
            ember.uv = Vec2::new(0.5 + depth.clamp(-1.0, 1.0) * 0.5, 0.5);
            ember.color = Vec3::ONE;
            place(2, ember);
        }
    }
}

/// Size of the smallest shred: finer on small ships, which are seen from closer.
fn grain(ship: &ShipSpec) -> f32 {
    let beam = ship
        .hull
        .iter()
        .map(|volume| volume.shape.half.x.max(volume.shape.half.y) as f32)
        .fold(0.0, f32::max);
    let most = if ship.length > GIANT { 3.4 } else { 1.7 };
    ((ship.length as f32 * beam).sqrt() / 32.0).clamp(0.4, most)
}

/// Decks, frames and machinery: what a cut through the hull would show.
fn interior(ship: &ShipSpec) -> Builder {
    let mut b = Builder::new();
    let salt = ship.class.serial() as i32 * 100;
    for (part, volume) in ship.hull.iter().enumerate() {
        let (center, half) = (volume.shape.center.as_vec3(), volume.shape.half.as_vec3());
        let inner = half * 0.88;
        let (highest, link) = if ship.length > GIANT {
            (12.0, 4.0)
        } else {
            (6.0, 1.6)
        };
        let pitch = (half.z * 0.24).clamp(2.6, highest);
        let decks = (inner.z * 2.0 / pitch) as i32;
        for deck in 0..=decks {
            let z = -inner.z + inner.z * 2.0 * deck as f32 / decks.max(1) as f32;
            let at = center + Vec3::Z * z;
            b.block(at, inner.truncate().extend(0.14), 0.05, [0.42, 0.44, 0.46]);
            // A few cabinets and pumps standing on each deck.
            for item in 0..4 {
                let roll = |n| hash(salt + deck * 7 + part as i32 * 53, item * 5 + n, 77);
                let size = Vec3::new(0.12 + 0.2 * roll(0), 0.12 + 0.2 * roll(1), 0.0) * inner;
                let place = Vec3::new(roll(2) * 1.4 - 0.7, roll(3) * 1.4 - 0.7, 0.0) * inner;
                let height = pitch * (0.15 + 0.2 * roll(4));
                let tone = [[0.30, 0.31, 0.33], [0.46, 0.34, 0.16], [0.18, 0.26, 0.30]]
                    [(roll(5) * 2.99) as usize];
                b.block(
                    at + place - Vec3::Z * height,
                    size + Vec3::Z * height,
                    0.08,
                    tone,
                );
            }
        }
        for (x, y) in [
            (1.0, 1.0),
            (-1.0, 1.0),
            (1.0, -1.0),
            (-1.0, -1.0),
            (1.0, 0.0),
            (-1.0, 0.0),
            (0.0, 1.0),
            (0.0, -1.0),
        ] {
            let edge = center + Vec3::new(x, y, 0.0) * inner * 0.96;
            let reach = Vec3::Z * inner.z;
            // Cut into lengths, so beams snap instead of vanishing whole.
            let lengths = (inner.z / link).ceil().max(1.0) as i32;
            for length in 0..lengths {
                let (from, to) = (
                    length as f32 / lengths as f32,
                    (length + 1) as f32 / lengths as f32,
                );
                b.pipe(
                    edge - reach + reach * 2.0 * from,
                    edge - reach + reach * 2.0 * to,
                    0.22,
                    6,
                    [0.34, 0.33, 0.32],
                );
            }
        }
    }
    for module in ship
        .modules
        .iter()
        .filter(|module| !module.kind.is_external())
    {
        let tone = match module.kind {
            ModuleKind::Reactor => [0.62, 0.60, 0.56],
            ModuleKind::Magazine | ModuleKind::Tube => [0.44, 0.20, 0.12],
            ModuleKind::Tank => [0.52, 0.55, 0.58],
            ModuleKind::Railgun => [0.40, 0.38, 0.34],
            _ => [0.26, 0.30, 0.34],
        };
        let half = module.shape.half.as_vec3() * 0.9;
        b.block(module.shape.center.as_vec3(), half, 0.3, tone);
    }
    b
}

/// Where a ship was torn from, in its own space.
fn origin(ship: &crate::sim::ship::Ship) -> Vec3 {
    let part = ship.lost_to.map_or(ModuleKind::Bridge, Loss::part);
    let center = ship
        .spec
        .modules_of(part)
        .next()
        .map_or(Vec3::ZERO, |index| {
            ship.spec.modules[index].shape.center.as_vec3()
        });
    if ship.lost_to == Some(Loss::Collision) {
        Vec3::NEG_Z * ship.spec.length as f32 * 0.42
    } else {
        center
    }
}

#[derive(Component)]
pub struct Piece {
    pub ship: ShipId,
    pub center: Vec3,
    pub velocity: Vec3,
    axis: Vec3,
    rate: f32,
}

#[derive(Component)]
struct Edges {
    ship: ShipId,
    material: Handle<StandardMaterial>,
}

/// Ships already replaced by their pieces.
#[derive(Resource, Default)]
pub struct Broken(HashSet<ShipId>);

impl Broken {
    pub fn contains(&self, ship: ShipId) -> bool {
        self.0.contains(&ship)
    }
}

/// Meshes of one piece, shared by every ship of the class.
struct Debris {
    center: Vec3,
    /// Shell, insides and glowing edges; `None` where the piece has nothing of the kind.
    meshes: [Option<Mesh3d>; 3],
}

/// A piece still in main memory.
struct Cut {
    center: Vec3,
    meshes: [Option<Mesh>; 3],
}

/// Pieces of the classes on the field. They are cut on another thread when a class first
/// shows up, long before anybody can shoot at it. They take as much room as the ship itself,
/// so they only go to the graphics card once a ship of the class breaks up.
#[derive(Resource, Default)]
struct Breakers {
    cut: HashMap<Coat, Vec<Cut>>,
    ready: HashMap<Coat, Vec<Debris>>,
    working: HashMap<Coat, Mutex<Receiver<Vec<Cut>>>>,
}

impl Breakers {
    fn debris(&mut self, coat: Coat, meshes: &mut Assets<Mesh>) -> Option<&[Debris]> {
        if let Some(pieces) = self.cut.remove(&coat) {
            let debris = pieces.into_iter().map(|piece| Debris {
                center: piece.center,
                meshes: piece
                    .meshes
                    .map(|mesh| mesh.map(|mesh| Mesh3d(meshes.add(mesh)))),
            });
            self.ready.insert(coat, debris.collect());
        }
        self.ready.get(&coat).map(Vec::as_slice)
    }
}

/// Shapes shared by every loose bit.
#[derive(Resource)]
struct Scrap([Handle<Mesh>; 4]);

/// Heat across a tear: a narrow line at the middle of the texture.
#[derive(Resource)]
struct Embers(Handle<Image>);

pub struct WrecksPlugin;

impl Plugin for WrecksPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Broken>()
            .init_resource::<Breakers>()
            .add_systems(Startup, (cut_scrap, light_embers))
            .add_systems(OnEnter(Screen::Battle), clear_field)
            .add_systems(
                Update,
                (cut_hulls, break_ships, clear_remains, drift)
                    .chain()
                    .after(step_battle)
                    .run_if(in_state(Screen::Battle)),
            );
    }
}

fn clear_field(game: Res<Game>, mut broken: ResMut<Broken>, mut breakers: ResMut<Breakers>) {
    broken.0.clear();
    let present = |coat: &Coat| game.battle.ships.iter().any(|s| Coat::of(&s.spec) == *coat);
    breakers.ready.retain(|coat, _| present(coat));
    breakers.cut.retain(|coat, _| present(coat));
}

/// Classes being cut at the same time. A whole fleet at once would take every core from the
/// battle that has just begun.
const CUTTERS: usize = 3;

fn cut_hulls(game: Res<Game>, mut breakers: ResMut<Breakers>) {
    let Breakers {
        cut,
        ready,
        working,
    } = &mut *breakers;
    let whole = |ship: &&Ship| !ship.destroyed;
    for ship in game.battle.ships.iter().filter(whole) {
        let coat = Coat::of(&ship.spec);
        if cut.contains_key(&coat) || ready.contains_key(&coat) || working.contains_key(&coat) {
            continue;
        }
        if working.len() >= CUTTERS {
            break;
        }
        let (sender, receiver) = channel();
        std::thread::spawn(move || {
            let mut pieces = Vec::new();
            for fragment in shatter(spec(coat.class), &assemble_painted(coat).sections) {
                pieces.push(Cut {
                    center: fragment.center,
                    meshes: [fragment.shell, fragment.guts, fragment.edges]
                        .map(|mesh| (!mesh.is_empty()).then(|| mesh.into_mesh())),
                });
            }
            // Nobody is left to receive it if the game closed meanwhile.
            let _ = sender.send(pieces);
        });
        working.insert(coat, Mutex::new(receiver));
    }
    let mut finished = Vec::new();
    for (class, receiver) in &*working {
        if let Some(pieces) = receiver
            .lock()
            .ok()
            .and_then(|pieces| pieces.try_recv().ok())
        {
            finished.push((*class, pieces));
        }
    }
    for (class, pieces) in finished {
        working.remove(&class);
        cut.insert(class, pieces);
    }
}

fn light_embers(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    const WIDTH: u32 = 128;
    let pixels = (0..WIDTH).flat_map(|x| {
        let depth = (x as f32 + 0.5) / WIDTH as f32 * 2.0 - 1.0;
        let heat = (-(depth / 0.11).powi(2)).exp();
        [heat, 0.34 * heat.powi(2), 0.07 * heat.powi(4), 1.0].map(|channel| (channel * 255.0) as u8)
    });
    let image = Image::new(
        Extent3d {
            width: WIDTH,
            height: 1,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels.collect(),
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    commands.insert_resource(Embers(images.add(image)));
}

fn cut_scrap(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    let grey: Paint = [0.34, 0.34, 0.35];
    let shape = |build: &dyn Fn(&mut Builder)| {
        let mut b = Builder::new();
        build(&mut b);
        b.into_mesh()
    };
    let plate = shape(&|b| {
        b.block(
            Vec3::ZERO,
            Vec3::new(1.5, 0.07, 1.0),
            0.03,
            [0.5, 0.5, 0.52],
        );
        b.block(
            Vec3::new(1.1, 0.3, 0.2),
            Vec3::new(0.5, 0.05, 0.7),
            0.02,
            grey,
        );
    });
    let beam = shape(&|b| {
        b.pipe(Vec3::NEG_Z * 2.4, Vec3::Z * 2.4, 0.14, 6, grey);
        b.pipe(Vec3::Z * 0.6, Vec3::new(0.8, 0.3, 1.3), 0.1, 6, grey);
    });
    let box_ = shape(&|b| {
        b.block(
            Vec3::ZERO,
            Vec3::new(0.6, 0.45, 0.8),
            0.1,
            [0.42, 0.32, 0.17],
        );
        b.pipe(Vec3::X * 0.5, Vec3::new(1.3, 0.5, 0.1), 0.09, 6, grey);
    });
    let rib = shape(&|b| {
        for step in 0..6 {
            let at = |s: i32| {
                let angle = s as f32 * 0.26;
                Vec3::new(angle.cos(), angle.sin(), 0.0) * 2.6 - Vec3::X * 2.4
            };
            b.pipe(at(step), at(step + 1), 0.16, 6, grey);
        }
    });
    commands.insert_resource(Scrap([plate, beam, box_, rib].map(|mesh| meshes.add(mesh))));
}

fn break_ships(
    mut commands: Commands,
    game: Res<Game>,
    mut breakers: ResMut<Breakers>,
    mut meshes: ResMut<Assets<Mesh>>,
    embers: Res<Embers>,
    palette: Res<Palette>,
    scrap: Res<Scrap>,
    mut broken: ResMut<Broken>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    views: Query<(Entity, &super::ships::ShipView)>,
) {
    for (entity, view) in &views {
        let ship = game.battle.ship(view.0);
        if !ship.destroyed || broken.0.contains(&ship.id) {
            continue;
        }
        let Some(debris) = breakers.debris(Coat::of(&ship.spec), &mut meshes) else {
            continue;
        };
        broken.0.insert(ship.id);
        let origin = origin(ship);
        let size = ship.spec.length as f32;
        // A reactor lets go harder than anything else aboard.
        let force = match ship.lost_to {
            Some(Loss::Reactor | Loss::Cargo) => 1.0,
            Some(Loss::Magazine) => 0.8,
            Some(Loss::Collision) | None => 0.35,
        };
        let hull = palette.wreck_hull[faction_index(ship.spec.faction)].clone();
        let glow = materials.add(StandardMaterial {
            unlit: true,
            base_color_texture: Some(embers.0.clone()),
            alpha_mode: AlphaMode::Add,
            cull_mode: None,
            ..default()
        });
        let id = ship.id;
        let salt = id.0 as u32 * 31 + 7;
        commands.entity(entity).with_children(|root| {
            for (index, fragment) in debris.iter().enumerate() {
                let away = fragment.center - origin;
                let near = away.length() / size;
                if near < 0.07 * force {
                    // Close enough to the blast to be vapour.
                    continue;
                }
                let roll = |n| hash(index as i32, n, salt) * 2.0 - 1.0;
                let jitter = Vec3::new(roll(1), roll(2), roll(3));
                let push = size * 0.55 * force * (-near * 3.2).exp() + size * 0.035;
                let velocity = (away.normalize_or(Vec3::Y) + jitter * 0.55) * push;
                let motion = Piece {
                    ship: id,
                    center: fragment.center,
                    velocity,
                    axis: Vec3::new(roll(4), roll(5), roll(6)).normalize_or(Vec3::X),
                    rate: (0.06 + 0.9 * force * (-near * 4.0).exp()) * (0.4 + roll(7).abs()),
                };
                root.spawn((
                    motion,
                    Transform::from_translation(fragment.center),
                    Visibility::default(),
                ))
                .with_children(|piece| {
                    let [shell, guts, edges] = &fragment.meshes;
                    for (mesh, material) in [(shell, &hull), (guts, &palette.wreck_machinery)] {
                        if let Some(mesh) = mesh {
                            piece.spawn((mesh.clone(), MeshMaterial3d(material.clone())));
                        }
                    }
                    if let Some(edges) = edges {
                        piece.spawn((
                            Edges {
                                ship: id,
                                material: glow.clone(),
                            },
                            edges.clone(),
                            MeshMaterial3d(glow.clone()),
                            NotShadowCaster,
                            NotShadowReceiver,
                        ));
                    }
                });
            }
            for bit in 0..(size * 0.45).clamp(24.0, 80.0) as i32 {
                let roll = |n| hash(bit, n, salt + 500) * 2.0 - 1.0;
                let way = Vec3::new(roll(1), roll(2), roll(3)).normalize_or(Vec3::Y);
                let start = origin + way * size * 0.05 * roll(4).abs();
                root.spawn((
                    Piece {
                        ship: id,
                        center: start,
                        velocity: way * size * (0.10 + 0.75 * roll(5).abs()) * force.max(0.4),
                        axis: Vec3::new(roll(6), roll(7), roll(8)).normalize_or(Vec3::X),
                        rate: 0.6 + 5.0 * roll(9).abs(),
                    },
                    Mesh3d(scrap.0[bit as usize % scrap.0.len()].clone()),
                    MeshMaterial3d(palette.wreck_machinery.clone()),
                    Transform::from_translation(start).with_scale(Vec3::splat(
                        (size / 90.0).clamp(0.5, 1.8) * (0.5 + roll(10).abs()),
                    )),
                ));
            }
        });
    }
}

/// Seconds a wreck stays in sight.
pub const REMAINS: f32 = 75.0;

/// Takes away the wrecks nobody sees any more, and the pieces of a class once none is left.
/// Those are cut again, away from the graphics card, while a ship of the class still flies.
fn clear_remains(
    mut commands: Commands,
    game: Res<Game>,
    wrecks: Res<Wrecks>,
    broken: Res<Broken>,
    mut breakers: ResMut<Breakers>,
    pieces: Query<(Entity, &Piece)>,
) {
    for (entity, piece) in &pieces {
        if wrecks.age(piece.ship) > REMAINS {
            commands.entity(entity).despawn();
        }
    }
    let ships = &game.battle.ships;
    breakers.ready.retain(|coat, _| {
        let mut wrecked = ships.iter().filter(|ship| broken.contains(ship.id));
        wrecked.any(|ship| Coat::of(&ship.spec) == *coat && wrecks.age(ship.id) <= REMAINS)
    });
}

fn drift(
    wrecks: Res<Wrecks>,
    mut pieces: Query<(&Piece, &mut Transform)>,
    edges: Query<&Edges>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (piece, mut transform) in &mut pieces {
        let age = wrecks.age(piece.ship);
        transform.translation = piece.center + piece.velocity * age;
        transform.rotation = Quat::from_axis_angle(piece.axis, piece.rate * age);
    }
    let mut done = HashSet::<ShipId>::default();
    for edge in &edges {
        if done.insert(edge.ship)
            && let Some(mut material) = materials.get_mut(&edge.material)
        {
            let heat = (1.0 - wrecks.age(edge.ship) / COOLING).max(0.0);
            // Colour cools from orange to deep red before it goes out.
            material.base_color =
                (LinearRgba::rgb(heat * heat, heat.powi(3), heat.powi(4)) * 3.2).into();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::spec::ShipClass;

    fn area(mesh: &Builder) -> f32 {
        (0..mesh.triangles())
            .map(|index| {
                let [a, b, c] = mesh.triangle(index);
                (b - a).cross(c - a).length() * 0.5
            })
            .sum()
    }

    #[test]
    fn hulls_break_into_many_pieces_without_losing_any_plate() {
        for class in ShipClass::EVERY {
            let ship = spec(class);
            let sections = assemble_painted(Coat::plain(class)).sections;
            let plates: f32 = sections.iter().map(|section| area(&section.hull)).sum();
            let seeds = seeds(ship);
            let mut pieces = blank(&seeds);
            for section in &sections {
                scatter(&section.hull, &seeds, &mut pieces, 0, grain(ship));
            }
            let dealt: f32 = pieces.iter().map(|piece| area(&piece[0].mesh)).sum();
            assert!(
                (dealt / plates - 1.0).abs() < 0.01,
                "{class:?}: {dealt} of {plates} m²"
            );
            let fragments = shatter(ship, &sections);
            assert!(
                fragments.len() >= 6,
                "{class:?}: {} pieces",
                fragments.len()
            );
            let shreds: usize = fragments
                .iter()
                .map(|f| f.shell.triangles() + f.guts.triangles() + f.edges.triangles())
                .sum();
            let most = if ship.length > GIANT {
                600_000
            } else {
                450_000
            };
            assert!(shreds < most, "{class:?}: {shreds} triangles");
            // No single piece should still look like the ship.
            let largest = fragments.iter().map(|f| area(&f.shell)).fold(0.0, f32::max);
            assert!(
                largest < plates * 0.6,
                "{class:?}: {largest} of {plates} in one piece"
            );
        }
    }
}
