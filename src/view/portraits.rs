//! Small pictures of every ship for the technology tree, drawn on the processor from the
//! same models the battle uses, so they are always right and never have to be shipped.

use super::hulls::{Section, ShipModel, Skin, arsenal, assemble, radiator};
use super::meshes::Builder;
use crate::sim::arms::{Cannon, Missile, Rail};
use crate::sim::spec::{ModuleKind, ShipClass, ShipSpec, spec};
use bevy::asset::RenderAssetUsages;
use bevy::image::{Image, TRANSPARENT_IMAGE_HANDLE};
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
        // Fit what is there, not the length: some ships are tall, some are wide.
        let mut points: Vec<Vec3> = Vec::new();
        for section in &model.sections {
            for skin in Skin::ALL {
                points.extend(&section.mesh(skin).positions);
            }
        }
        for index in ship.modules_of(ModuleKind::Radiator) {
            let shape = ship.modules[index].shape;
            for corner in 0..8 {
                let side = |bit: i32| if corner >> bit & 1 == 0 { -1.0 } else { 1.0 };
                let half = shape.half.as_vec3() * Vec3::new(side(0), side(1), side(2));
                points.push(shape.center.as_vec3() + half);
            }
        }
        for mount in ship.railguns.iter().chain(&ship.pdcs) {
            points.push(mount.muzzle(DVec3::NEG_Z).as_vec3());
            points.push((mount.position + mount.axis * 2.0).as_vec3());
        }
        Self::over(&points, eye, size, scale)
    }

    fn over(points: &[Vec3], eye: Vec3, size: UVec2, scale: Scale) -> Self {
        let back = eye.normalize();
        let right = Vec3::Y.cross(back).normalize();
        let turn = Quat::from_mat3(&Mat3::from_cols(right, back.cross(right), back)).inverse();
        let (low, high) = points
            .iter()
            .map(|point| (turn * *point).truncate())
            .fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(low, high), at| {
                (low.min(at), high.max(at))
            });
        let fit = (size.as_vec2() * 0.93 / (high - low)).min_element();
        Self {
            turn,
            zoom: match scale {
                Scale::Fit => fit,
                Scale::Metres(pixels) => pixels.min(fit),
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

/// Size of a weapon picture, in pixels.
const GEAR: UVec2 = UVec2::new(320, 96);

/// A weapon from its side, pointing right.
fn gear(model: &Section, scale: Scale) -> Image {
    const SIDE: Vec3 = Vec3::new(1.0, 0.34, -0.22);
    let size = GEAR * 3;
    let points: Vec<Vec3> = Skin::ALL
        .iter()
        .flat_map(|skin| model.mesh(*skin).positions.iter().copied())
        .collect();
    let lens = Lens::over(&points, SIDE, size, scale);
    let mut canvas = Canvas::new(size);
    for skin in Skin::ALL {
        // Brighter than in space: these sit on painted plates.
        canvas.draw(
            model.mesh(skin),
            Affine3A::IDENTITY,
            &lens,
            skin == Skin::Glow,
            1.7,
        );
    }
    picture(GEAR, canvas.bytes(3))
}

/// Pictures of the whole arsenal, in the order of `ALL` of each kind. Missiles share one
/// scale, so a small one looks small; guns are sized by their calibre.
pub struct Armory {
    pub missiles: Vec<Image>,
    pub rails: Vec<Image>,
    pub cannons: Vec<Image>,
}

pub fn armory() -> Armory {
    let metre = GEAR.x as f32 * 3.0 * 0.96 / arsenal::LONGEST;
    std::thread::scope(|scope| {
        let missiles = Missile::ALL
            .map(|model| scope.spawn(move || gear(&arsenal::missile(model), Scale::Metres(metre))));
        let rails = Rail::ALL.map(|model| {
            // From the 0.4 m of the lightest to the 1.7 m of the heaviest.
            let size = 0.78 + 0.22 * ((model.spec().bore as f32 - 0.4) / 1.3).clamp(0.0, 1.0);
            let width = GEAR.x as f32 * 3.0 * 0.93 / 18.0;
            scope.spawn(move || gear(&arsenal::rail(model), Scale::Metres(width * size)))
        });
        let cannons =
            Cannon::ALL.map(|model| scope.spawn(move || gear(&arsenal::cannon(model), Scale::Fit)));
        Armory {
            missiles: missiles.map(|job| job.join().unwrap_or_default()).into(),
            rails: rails.map(|job| job.join().unwrap_or_default()).into(),
            cannons: cannons.map(|job| job.join().unwrap_or_default()).into(),
        }
    })
}

fn picture(size: UVec2, bytes: Vec<u8>) -> Image {
    Image::new(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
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
    fn ask(&mut self, classes: impl Iterator<Item = ShipClass>) {
        let mut fresh: Vec<ShipClass> = Vec::new();
        for class in classes {
            if !self.asked.contains(&class) && !fresh.contains(&class) {
                fresh.push(class);
            }
        }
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

/// Picture of a ship on its own, closer the smaller the ship is: away from the tree there is
/// nothing to compare its size with.
pub fn close_up(class: ShipClass, width: f32) -> impl Bundle {
    let size = CARD.as_vec2();
    let zoom = (150.0 / spec(class).length as f32).clamp(1.0, 4.0);
    let middle = size / 2.0;
    (
        Portrait(class),
        ImageNode {
            image: TRANSPARENT_IMAGE_HANDLE,
            rect: Some(Rect::from_center_size(middle, size / zoom)),
            ..default()
        },
        Node {
            width: px(width),
            height: px(width * size.y / size.x),
            flex_shrink: 0.0,
            ..default()
        },
    )
}

/// Orders the pictures of the cards on screen that are still empty.
pub fn ask_portraits(mut portraits: ResMut<Portraits>, frames: Query<&Portrait>) {
    let missing: Vec<ShipClass> = frames
        .iter()
        .map(|portrait| portrait.0)
        .filter(|class| portraits.get(*class).is_none())
        .collect();
    if !missing.is_empty() {
        portraits.ask(missing.into_iter());
    }
}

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
        portraits
            .ready
            .insert(class, images.add(picture(CARD, bytes)));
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

    /// The arsenal, the pictograms and the places on one sheet, `target/gallery/kit.png`:
    /// `cargo test --lib kit_sheet -- --ignored`.
    #[test]
    #[ignore = "draws pictures instead of checking anything"]
    fn kit_sheet() {
        use crate::sim::field::Place;
        use crate::view::{glyphs, vistas};
        const SHEET: UVec2 = UVec2::new(1960, 1560);
        let mut sheet = [19u8, 41, 79, 255].repeat((SHEET.x * SHEET.y) as usize);
        let mut place = |picture: Image, x: usize, y: usize, size: UVec2| {
            // Only the first level: the smaller copies follow it.
            let from = picture.texture_descriptor.size;
            let bytes = picture.data.expect("data");
            for row in 0..size.y {
                for column in 0..size.x {
                    let (sx, sy) = (column * from.width / size.x, row * from.height / size.y);
                    let source = ((sy * from.width + sx) * 4) as usize;
                    let to = ((y as u32 + row) * SHEET.x + x as u32 + column) as usize * 4;
                    let cover = f32::from(bytes[source + 3]) / 255.0;
                    for channel in 0..3 {
                        let (new, old) = (bytes[source + channel], sheet[to + channel]);
                        sheet[to + channel] =
                            (f32::from(new) * cover + f32::from(old) * (1.0 - cover)) as u8;
                    }
                }
            }
        };
        let gear = armory();
        for (row, list) in [gear.missiles, gear.rails, gear.cannons]
            .into_iter()
            .enumerate()
        {
            for (index, picture) in list.into_iter().enumerate() {
                let y = [0, 330, 550][row] + index / 6 * 105;
                place(picture, index % 6 * 325, y, GEAR);
            }
        }
        for (index, glyph) in glyphs::Glyph::ALL.iter().enumerate() {
            let (x, y) = (index % 22 * 88 + 10, 790 + index / 22 * 88);
            place(glyphs::draw(*glyph), x, y, UVec2::splat(64));
        }
        for (index, view) in Place::ALL.into_iter().enumerate() {
            let (x, y) = (index % 5 * 390, 1160 + index / 5 * 200);
            place(vistas::draw(view), x, y, UVec2::new(380, 190));
        }
        std::fs::create_dir_all("target/gallery").expect("folder");
        let sheet = picture(SHEET, sheet).try_into_dynamic().expect("picture");
        sheet.save("target/gallery/kit.png").expect("saved");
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
