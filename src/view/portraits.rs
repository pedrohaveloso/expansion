//! Small pictures of every ship for the technology tree, drawn on the processor from the
//! same models the battle uses, so they are always right and never have to be shipped.

use super::hulls::{ShipModel, Skin, arsenal, assemble, radiator};
use super::meshes::Builder;
use crate::sim::spec::{ModuleKind, ShipClass, ShipSpec, spec};
use bevy::asset::RenderAssetUsages;
use bevy::image::Image;
use bevy::math::{Affine3A, DVec3};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, channel};

/// Size of a card picture, in pixels.
pub const CARD: UVec2 = UVec2::new(360, 144);
/// Every card is drawn to the same scale: the longest ship of all fills one, and the others
/// are as small beside it as they would be in a dock.
pub fn card_scale() -> Scale {
    let longest = ShipClass::ALL
        .iter()
        .map(|class| spec(*class).length)
        .fold(0.0, f64::max) as f32;
    // The Atlantic is also the tallest once its radiators are open, and decides the margin.
    Scale::Metres(CARD.x as f32 * 0.8 / longest)
}

/// How large a model is drawn.
#[derive(Debug, Clone, Copy)]
pub enum Scale {
    /// As large as fits.
    #[cfg_attr(not(test), expect(dead_code, reason = "for the contact sheets"))]
    Fit,
    /// Pixels for each metre.
    Metres(f32),
}

/// Bow towards the viewer, a little from above.
pub const FRONT: Vec3 = Vec3::new(1.0, 0.42, -0.62);

/// Colours with their distance, and how much of each pixel is covered.
pub struct Canvas {
    size: UVec2,
    pixels: Vec<[f32; 3]>,
    depth: Vec<f32>,
}

/// Turns the model towards the viewer and fits it to the canvas.
struct Lens {
    turn: Quat,
    zoom: f32,
    shift: Vec2,
}

impl Lens {
    fn new(ship: &ShipSpec, model: &ShipModel, eye: Vec3, size: UVec2, scale: Scale) -> Self {
        let back = eye.normalize();
        let right = Vec3::Y.cross(back).normalize();
        let turn = Quat::from_mat3(&Mat3::from_cols(right, back.cross(right), back)).inverse();
        // Fit what is there, not the length: some ships are tall, some are wide.
        let (mut low, mut high) = (Vec2::INFINITY, Vec2::NEG_INFINITY);
        let mut include = |point: Vec3| {
            let at = (turn * point).truncate();
            (low, high) = (low.min(at), high.max(at));
        };
        for section in &model.sections {
            for skin in Skin::ALL {
                section
                    .mesh(skin)
                    .positions
                    .iter()
                    .copied()
                    .for_each(&mut include);
            }
        }
        for index in ship.modules_of(ModuleKind::Radiator) {
            let shape = ship.modules[index].shape;
            for corner in 0..8 {
                let side = |bit: i32| if corner >> bit & 1 == 0 { -1.0 } else { 1.0 };
                let half = shape.half.as_vec3() * Vec3::new(side(0), side(1), side(2));
                include(shape.center.as_vec3() + half);
            }
        }
        for mount in ship.railguns.iter().chain(&ship.pdcs) {
            include(mount.muzzle(DVec3::NEG_Z).as_vec3());
            include((mount.position + mount.axis * 2.0).as_vec3());
        }
        let room = size.as_vec2() * 0.93;
        Self {
            turn,
            zoom: match scale {
                Scale::Fit => (room / (high - low)).min_element(),
                Scale::Metres(pixels) => pixels,
            },
            shift: low.midpoint(high),
        }
    }

    fn see(&self, point: Vec3, size: UVec2) -> Vec3 {
        let q = self.turn * point;
        let flat = (q.truncate() - self.shift) * self.zoom;
        let middle = size.as_vec2() * 0.5;
        Vec3::new(middle.x + flat.x, middle.y - flat.y, -q.z)
    }
}

impl Canvas {
    fn new(size: UVec2) -> Self {
        let count = (size.x * size.y) as usize;
        Self {
            size,
            pixels: vec![[0.0; 3]; count],
            depth: vec![f32::INFINITY; count],
        }
    }

    fn draw(&mut self, mesh: &Builder, place: Affine3A, lens: &Lens, lit: bool, tint: f32) {
        for triangle in 0..mesh.triangles() {
            let corners = mesh.triangle(triangle).map(|p| place.transform_point3(p));
            let normal = (corners[1] - corners[0])
                .cross(corners[2] - corners[0])
                .normalize_or_zero();
            let paint = mesh.colors[mesh.indices[triangle * 3] as usize] * tint;
            let key = normal
                .dot(Vec3::new(0.45, 0.72, -0.52).normalize())
                .max(0.0);
            let rim = normal.dot(Vec3::new(-0.7, -0.2, 0.5).normalize()).max(0.0);
            let light = if lit {
                1.0
            } else {
                0.12 + 1.15 * key + 0.25 * rim
            };
            let seen = corners.map(|p| lens.see(p, self.size));
            self.fill(seen, (paint * light).to_array());
        }
    }

    fn fill(&mut self, [a, b, c]: [Vec3; 3], color: [f32; 3]) {
        let area = (b - a).truncate().perp_dot((c - a).truncate());
        if area.abs() < 1e-6 {
            return;
        }
        let (low, high) = (a.min(b).min(c), a.max(b).max(c));
        let edge = self.size.as_vec2() - 1.0;
        let range = |low: f32, high: f32, edge: f32| {
            (low.clamp(0.0, edge) as u32)..=(high.clamp(0.0, edge) as u32)
        };
        for y in range(low.y, high.y, edge.y) {
            for x in range(low.x, high.x, edge.x) {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let w = [(b, c), (c, a), (a, b)]
                    .map(|(s, e)| (e - s).truncate().perp_dot(p - s.truncate()) / area);
                if w.iter().any(|w| *w < 0.0) {
                    continue;
                }
                let depth = a.z * w[0] + b.z * w[1] + c.z * w[2];
                let at = (y * self.size.x + x) as usize;
                if depth < self.depth[at] {
                    self.depth[at] = depth;
                    self.pixels[at] = color;
                }
            }
        }
    }

    /// Straight-alpha sRGB bytes, each pixel averaged over a square of `shrink` samples.
    pub fn bytes(&self, shrink: u32) -> Vec<u8> {
        let size = self.size / shrink;
        let mut bytes = Vec::with_capacity((size.x * size.y * 4) as usize);
        for y in 0..size.y {
            for x in 0..size.x {
                let (mut sum, mut covered) = ([0.0f32; 3], 0.0f32);
                for sample in 0..shrink * shrink {
                    let (sx, sy) = (x * shrink + sample % shrink, y * shrink + sample / shrink);
                    let at = (sy * self.size.x + sx) as usize;
                    if self.depth[at].is_finite() {
                        covered += 1.0;
                        for (sum, value) in sum.iter_mut().zip(self.pixels[at]) {
                            *sum += value.clamp(0.0, 1.0);
                        }
                    }
                }
                let color = sum.map(|sum| (sum / covered.max(1.0)).powf(1.0 / 2.2));
                bytes.extend(color.map(|c| (c * 255.0) as u8));
                bytes.push((covered / (shrink * shrink) as f32 * 255.0) as u8);
            }
        }
        bytes
    }
}

/// Picture of a finished model, guns and radiators included.
pub fn portrait(
    class: ShipClass,
    model: &ShipModel,
    eye: Vec3,
    size: UVec2,
    scale: Scale,
) -> Canvas {
    let ship = spec(class);
    let lens = Lens::new(ship, model, eye, size, scale);
    let mut canvas = Canvas::new(size);
    for section in &model.sections {
        for skin in Skin::ALL {
            canvas.draw(
                section.mesh(skin),
                Affine3A::IDENTITY,
                &lens,
                skin == Skin::Glow,
                1.0,
            );
        }
    }
    for index in ship.modules_of(ModuleKind::Radiator) {
        let shape = ship.modules[index].shape;
        let panel = radiator(shape.half.as_vec3());
        let place = Affine3A::from_translation(shape.center.as_vec3());
        canvas.draw(&panel, place, &lens, false, 0.3);
    }
    let (cannon, gun) = (
        arsenal::cannon(ship.arms.cannon),
        arsenal::rail(ship.arms.rail),
    );
    for mount in &ship.pdcs {
        let up = mount.axis.as_vec3();
        let ahead = (Vec3::NEG_Z - up * Vec3::NEG_Z.dot(up)).normalize_or(Vec3::Y);
        let turn = Mat3::from_cols(ahead.cross(up), up, -ahead);
        let place = Affine3A::from_mat3_translation(turn, mount.position.as_vec3());
        for skin in [Skin::Hull, Skin::Machinery] {
            canvas.draw(cannon.mesh(skin), place, &lens, false, 1.0);
        }
    }
    for mount in ship.railguns.iter().filter(|mount| mount.is_turret()) {
        let over = if mount.position.y < 0.0 {
            std::f32::consts::PI
        } else {
            0.0
        };
        let place = Affine3A::from_scale_rotation_translation(
            Vec3::splat(mount.scale as f32),
            Quat::from_rotation_z(over),
            mount.position.as_vec3(),
        );
        for skin in [Skin::Hull, Skin::Machinery] {
            canvas.draw(gun.mesh(skin), place, &lens, false, 1.0);
        }
    }
    canvas
}

/// Pictures already drawn, and the ones on their way.
#[derive(Resource, Default)]
pub struct Portraits {
    ready: HashMap<ShipClass, Handle<Image>>,
    arriving: Option<Mutex<Receiver<(ShipClass, Vec<u8>)>>>,
    asked: Vec<ShipClass>,
}

impl Portraits {
    pub fn get(&self, class: ShipClass) -> Option<Handle<Image>> {
        self.ready.get(&class).cloned()
    }

    /// Starts drawing the classes nobody has asked for yet. They arrive a few at a time.
    pub fn ask(&mut self, classes: impl Iterator<Item = ShipClass>) {
        let fresh: Vec<ShipClass> = classes
            .filter(|class| !self.asked.contains(class))
            .collect();
        if fresh.is_empty() || self.arriving.is_some() {
            return;
        }
        self.asked.extend(&fresh);
        let queue = std::sync::Arc::new(Mutex::new(fresh.into_iter()));
        let (sender, receiver) = channel();
        let Scale::Metres(pixels) = card_scale() else {
            return;
        };
        // The ship on display is being modelled at the same time; leave it some room.
        let hands = std::thread::available_parallelism().map_or(1, |cores| cores.get().div_ceil(2));
        for _ in 0..hands {
            let (queue, sender) = (queue.clone(), sender.clone());
            std::thread::spawn(move || {
                loop {
                    let next = queue.lock().ok().and_then(|mut queue| queue.next());
                    let Some(class) = next else {
                        return;
                    };
                    let picture = portrait(
                        class,
                        &assemble(class),
                        FRONT,
                        CARD * 2,
                        Scale::Metres(pixels * 2.0),
                    )
                    .bytes(2);
                    if sender.send((class, picture)).is_err() {
                        return;
                    }
                }
            });
        }
        self.arriving = Some(Mutex::new(receiver));
    }
}

/// Picture on a card, empty until it arrives.
#[derive(Component)]
pub struct Portrait(pub ShipClass);

pub fn hang_portraits(
    mut portraits: ResMut<Portraits>,
    mut images: ResMut<Assets<Image>>,
    mut frames: Query<(&Portrait, &mut ImageNode)>,
) {
    let mut done = false;
    let mut arrived = Vec::new();
    if let Some(receiver) = &portraits.arriving
        && let Ok(receiver) = receiver.lock()
    {
        loop {
            match receiver.try_recv() {
                Ok(picture) => arrived.push(picture),
                Err(error) => {
                    done = error == std::sync::mpsc::TryRecvError::Disconnected;
                    break;
                }
            }
        }
    }
    if done {
        portraits.arriving = None;
    }
    for (class, bytes) in arrived {
        let image = Image::new(
            Extent3d {
                width: CARD.x,
                height: CARD.y,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            bytes,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        portraits.ready.insert(class, images.add(image));
    }
    for (portrait, mut node) in &mut frames {
        if let Some(picture) = portraits.ready.get(&portrait.0)
            && node.image != *picture
        {
            node.image = picture.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_show_ships_at_their_relative_size_and_whole() {
        let mut widths = Vec::new();
        for class in ShipClass::ALL {
            let bytes = portrait(class, &assemble(class), FRONT, CARD, card_scale()).bytes(1);
            let covered = |x: u32, y: u32| bytes[((y * CARD.x + x) * 4 + 3) as usize] > 0;
            let all = (0..CARD.x * CARD.y).filter(|at| covered(at % CARD.x, at / CARD.x));
            let (mut low, mut high) = (CARD.x, 0);
            for at in all {
                (low, high) = (low.min(at % CARD.x), high.max(at % CARD.x));
            }
            widths.push((spec(class).length, high.saturating_sub(low)));
            let edge = (0..CARD.x).any(|x| covered(x, 0) || covered(x, CARD.y - 1))
                || (0..CARD.y).any(|y| covered(0, y) || covered(CARD.x - 1, y));
            assert!(!edge, "{class:?} is cut off");
        }
        for (length, width) in widths {
            let expected = length as f32 * CARD.x as f32 / 218.0;
            let ratio = width as f32 / expected;
            assert!(
                (0.6..1.45).contains(&ratio),
                "{length} m drawn {width} pixels wide"
            );
        }
    }

    /// Contact sheets for people to look at, one per line of ships:
    /// `GALLERY=earth:0,venus:3 cargo test --lib gallery -- --ignored`.
    #[test]
    #[ignore = "draws pictures instead of checking anything"]
    fn gallery() {
        use crate::sim::spec::Faction;
        const TILE: UVec2 = UVec2::new(900, 420);
        let wanted = std::env::var("GALLERY").unwrap_or_else(|_| "earth:0".into());
        std::fs::create_dir_all("target/gallery").expect("folder");
        for request in wanted.split(',') {
            let (nation, line) = request.split_once(':').expect("nation:line");
            let faction = match nation {
                "earth" => Faction::Earth,
                "venus" => Faction::Venus,
                _ => Faction::Saturn,
            };
            let classes = ShipClass::tree(faction)[line.parse::<usize>().expect("line")];
            let eyes = [FRONT, Vec3::new(-0.8, -0.35, 0.9)];
            let jobs: Vec<_> = classes
                .into_iter()
                .flat_map(|class| {
                    eyes.map(|eye| {
                        std::thread::spawn(move || {
                            portrait(class, &assemble(class), eye, TILE, Scale::Fit).bytes(1)
                        })
                    })
                })
                .collect();
            let tiles: Vec<Vec<u8>> = jobs.into_iter().map(|j| j.join().expect("drawn")).collect();
            let mut sheet = Vec::new();
            for pair in tiles.chunks(2) {
                for y in 0..TILE.y as usize {
                    let span = y * TILE.x as usize * 4..(y + 1) * TILE.x as usize * 4;
                    sheet.extend(&pair[0][span.clone()]);
                    sheet.extend(&pair[1][span]);
                }
            }
            let image = Image::new(
                Extent3d {
                    width: TILE.x * 2,
                    height: TILE.y * classes.len() as u32,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                sheet,
                TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::all(),
            );
            let picture = image.try_into_dynamic().expect("picture");
            picture
                .save(format!("target/gallery/{nation}{line}.png"))
                .expect("saved");
        }
    }
}
