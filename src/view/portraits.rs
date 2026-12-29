//! Small pictures of ships and weapons, drawn on the processor from the same models the
//! battle uses. Those of the weapons are drawn at startup. Those of the ships take longer, so
//! they are drawn ahead of time and shipped in `assets/portraits.png`; a test tells when a
//! model changed and its picture did not.

use super::hulls::{Section, Skin, arsenal, trim};
#[cfg(test)]
use super::hulls::{ShipModel, assemble, radiator};
use super::meshes::Builder;
use super::textures::unpack;
use super::ui::Style;
use crate::sim::arms::{Belt, Cannon, Method, Missile, Rail, Slug, Special};
use crate::sim::fit::{Bay, Cooling, Plating};
#[cfg(test)]
use crate::sim::spec::spec;
use crate::sim::spec::{Faction, ShipClass};
#[cfg(test)]
use crate::sim::spec::{ModuleKind, Mount, ShipSpec};
use bevy::asset::RenderAssetUsages;
use bevy::math::Affine3A;
#[cfg(test)]
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// Size of a card picture, in pixels.
pub const CARD: UVec2 = UVec2::new(300, 120);

/// Share of a card a ship fills from end to end. Large ships look larger, but a corvette
/// ten times shorter than a dreadnought still has to be recognised.
#[cfg(test)]
fn share(class: ShipClass) -> f32 {
    static LONGEST: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    let longest = LONGEST.get_or_init(|| {
        let lengths = ShipClass::EVERY.iter().map(|class| spec(*class).length);
        lengths.fold(0.0, f64::max)
    });
    ((spec(class).length / longest) as f32).powf(0.3)
}

/// How large a model is drawn.
#[derive(Debug, Clone, Copy)]
enum Scale {
    /// As large as fits.
    Fit,
    /// Pixels for each metre.
    Metres(f32),
}

/// Bow towards the viewer, a little from above.
#[cfg(test)]
const FRONT: Vec3 = Vec3::new(1.0, 0.42, -0.62);

/// Colours with their distance, and how much of each pixel is covered.
struct Canvas {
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
    #[cfg(test)]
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
        let mounts = ship.railguns.iter().chain(&ship.pdcs).chain(&ship.specials);
        for mount in mounts {
            points.push(mount.muzzle(DVec3::NEG_Z).as_vec3());
            points.push((mount.position + mount.axis * 2.6 * mount.scale.max(1.0)).as_vec3());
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
        let fit = (size.as_vec2() * 0.90 / (high - low)).min_element();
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
    fn bytes(&self, shrink: u32) -> Vec<u8> {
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

/// Way a gun at rest points: to the bow, or as close to it as its ring allows.
#[cfg(test)]
fn ahead(mount: &Mount) -> Vec3 {
    let up = mount.axis.as_vec3();
    (Vec3::NEG_Z - up * Vec3::NEG_Z.dot(up)).normalize_or(Vec3::NEG_Z)
}

/// Picture of a finished model, guns and radiators included.
#[cfg(test)]
fn portrait(class: ShipClass, model: &ShipModel, eye: Vec3, size: UVec2, scale: Scale) -> Canvas {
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
        arsenal::ship_cannon(ship.arms.cannon, super::hulls::Coat::of(ship)),
        arsenal::rail(ship.arms.rail),
    );
    for mount in &ship.pdcs {
        let (up, ahead) = (mount.axis.as_vec3(), ahead(mount));
        let turn = Mat3::from_cols(ahead.cross(up), up, -ahead);
        let place = Affine3A::from_mat3_translation(turn, mount.position.as_vec3());
        for skin in [Skin::Hull, Skin::Machinery] {
            canvas.draw(cannon.mesh(skin), place, &lens, false, 1.0);
        }
    }
    if let Some(special) = ship.arms.special {
        let head = arsenal::special(special);
        for mount in &ship.specials {
            let place = super::ships::special_transform(mount, special, ahead(mount));
            for skin in Skin::ALL {
                let lit = skin == Skin::Glow;
                canvas.draw(head.mesh(skin), place.compute_affine(), &lens, lit, 1.0);
            }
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
    gear_from(model, scale, Vec3::new(1.0, 0.34, -0.22))
}

fn gear_from(model: &Section, scale: Scale, side: Vec3) -> Image {
    let size = GEAR * 3;
    let points: Vec<Vec3> = Skin::ALL
        .iter()
        .flat_map(|skin| model.mesh(*skin).positions.iter().copied())
        .collect();
    let lens = Lens::over(&points, side, size, scale);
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
#[derive(Default)]
pub struct Armory {
    pub missiles: Vec<Image>,
    /// One for each nation, and the directed warhead after them.
    pub interceptors: Vec<Image>,
    pub rails: Vec<Image>,
    pub cannons: Vec<Image>,
    pub specials: Vec<Image>,
    pub slugs: Vec<Image>,
    pub belts: Vec<Image>,
    pub platings: Vec<Image>,
    pub coolings: Vec<Image>,
    pub bays: Vec<Image>,
}

pub fn armory() -> Armory {
    let metre = GEAR.x as f32 * 3.0 * 0.96 / arsenal::LONGEST;
    std::thread::scope(|scope| {
        let missiles = Missile::ALL
            .map(|model| scope.spawn(move || gear(&arsenal::missile(model), Scale::Metres(metre))));
        let models = Faction::ALL.map(Missile::interceptor);
        let [earth, venus, saturn] = models;
        let interceptors = [earth, venus, saturn, Missile::Aurora]
            .map(|model| scope.spawn(move || gear(&arsenal::missile(model), Scale::Metres(metre))));
        let rails = Rail::ALL.map(|model| {
            // From the 0.4 m of the lightest to the 1.7 m of the heaviest.
            let size = 0.78 + 0.22 * ((model.spec().bore as f32 - 0.4) / 1.3).clamp(0.0, 1.0);
            let width = GEAR.x as f32 * 3.0 * 0.93 / 18.0;
            scope.spawn(move || gear(&arsenal::rail(model), Scale::Metres(width * size)))
        });
        let cannons =
            Cannon::ALL.map(|model| scope.spawn(move || gear(&arsenal::cannon(model), Scale::Fit)));
        let specials = Special::ALL.map(|model| {
            // An antenna is flat: from the side there is nothing to see.
            let side = match model.spec().method {
                Method::Jammer => Vec3::new(0.62, 0.30, -0.80),
                _ => Vec3::new(1.0, 0.34, -0.22),
            };
            scope.spawn(move || gear_from(&arsenal::special(model), Scale::Fit, side))
        });
        let slugs = Slug::ALL
            .map(|kind| scope.spawn(move || gear(&arsenal::slug(kind), Scale::Metres(metre))));
        let belts =
            Belt::ALL.map(|kind| scope.spawn(move || gear(&arsenal::belt(kind), Scale::Fit)));
        let platings =
            Plating::ALL.map(|kind| scope.spawn(move || gear(&trim::plating(kind), Scale::Fit)));
        let coolings =
            Cooling::ALL.map(|kind| scope.spawn(move || gear(&trim::cooling(kind), Scale::Fit)));
        let bays = Bay::ALL.map(|kind| scope.spawn(move || gear(&trim::bay(kind), Scale::Fit)));
        Armory {
            missiles: missiles.map(|job| job.join().unwrap_or_default()).into(),
            interceptors: interceptors
                .map(|job| job.join().unwrap_or_default())
                .into(),
            rails: rails.map(|job| job.join().unwrap_or_default()).into(),
            cannons: cannons.map(|job| job.join().unwrap_or_default()).into(),
            specials: specials.map(|job| job.join().unwrap_or_default()).into(),
            slugs: slugs.map(|job| job.join().unwrap_or_default()).into(),
            belts: belts.map(|job| job.join().unwrap_or_default()).into(),
            platings: platings.map(|job| job.join().unwrap_or_default()).into(),
            coolings: coolings.map(|job| job.join().unwrap_or_default()).into(),
            bays: bays.map(|job| job.join().unwrap_or_default()).into(),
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

/// Cards of every ship, one under the other in the order of `ShipClass::EVERY`.
static SHEET: &[u8] = include_bytes!("../../assets/portraits.png");

/// Pictures of every class, in the order of `ShipClass::EVERY`.
pub fn cards() -> Vec<Image> {
    let bytes = unpack(SHEET, "png").map_or_else(Vec::new, |(_, texels)| texels);
    let size = (CARD.x * CARD.y * 4) as usize;
    let mut cards: Vec<Image> = bytes
        .chunks_exact(size)
        .map(|card| picture(CARD, card.into()))
        .collect();
    cards.resize_with(ShipClass::EVERY.len(), || picture(CARD, vec![0; size]));
    cards
}

/// Part of each card its ship takes up, in the proportions of a card. Away from the tree
/// there is nothing to compare its size with, so a ship may fill the whole picture.
pub fn crops(cards: &[Image]) -> Vec<Rect> {
    let mut crops = Vec::new();
    for card in cards {
        let (mut low, mut high) = (CARD, UVec2::ZERO);
        let texels = card.data.as_deref().unwrap_or_default().as_chunks::<4>().0;
        for (at, texel) in texels.iter().enumerate() {
            if texel[3] > 0 {
                let at = UVec2::new(at as u32 % CARD.x, at as u32 / CARD.x);
                (low, high) = (low.min(at), high.max(at + 1));
            }
        }
        let whole = CARD.as_vec2();
        let (low, high) = if low.cmplt(high).all() {
            (low.as_vec2(), high.as_vec2())
        } else {
            (Vec2::ZERO, whole)
        };
        // A little air around it, and never past the edge of the card.
        let share = ((high - low) * 1.08 / whole).max_element().min(1.0);
        let half = whole * share / 2.0;
        let center = low.midpoint(high).clamp(half, whole - half);
        crops.push(Rect::from_center_half_size(center, half));
    }
    crops
}

/// Picture of a ship on its own, as large as it goes.
pub fn close_up(f: &Style, class: ShipClass, width: f32) -> (ImageNode, Node) {
    let size = CARD.as_vec2();
    (
        ImageNode {
            image: f.ship(class),
            rect: Some(f.crop(class)),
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The card of a class, drawn at three times its size and shrunk.
    fn draw_card(class: ShipClass) -> Vec<u8> {
        let metre = CARD.x as f32 * 3.0 * 0.94 * share(class) / spec(class).length as f32;
        // Ships are seen at an angle, which shortens them.
        let scale = Scale::Metres(metre * 1.22);
        let mut card = portrait(class, &assemble(class), FRONT, CARD * 3, scale).bytes(3);
        // Fewer shades than an eye can tell apart, and a file almost half the size.
        for pixel in card.as_chunks_mut::<4>().0 {
            let [r, g, b, cover] = pixel;
            *cover = (*cover >> 4) * 17;
            for channel in [r, g, b] {
                *channel = if *cover == 0 { 0 } else { *channel & 0xFC };
            }
        }
        card
    }

    fn draw_cards() -> Vec<Vec<u8>> {
        let classes = ShipClass::EVERY;
        let mut cards = Vec::new();
        for some in classes.chunks(8) {
            std::thread::scope(|scope| {
                let jobs: Vec<_> = some
                    .iter()
                    .map(|class| scope.spawn(move || draw_card(*class)))
                    .collect();
                cards.extend(jobs.into_iter().map(|job| job.join().expect("drawn")));
            });
        }
        cards
    }

    /// Draws the cards again: `cargo test --lib pack_portraits -- --ignored`, whenever a hull
    /// or a weapon changes shape.
    #[test]
    #[ignore = "writes assets/portraits.png"]
    fn pack_portraits() {
        let size = UVec2::new(CARD.x, CARD.y * ShipClass::EVERY.len() as u32);
        let sheet = picture(size, draw_cards().concat())
            .try_into_dynamic()
            .expect("picture");
        sheet.save("assets/portraits.png").expect("saved");
    }

    #[test]
    fn a_close_up_never_cuts_the_ship() {
        let cards = cards();
        for ((card, crop), class) in cards.iter().zip(crops(&cards)).zip(ShipClass::EVERY) {
            let shape = crop.size() / CARD.as_vec2();
            assert!((shape.x - shape.y).abs() < 1e-3, "{class:?} is stretched");
            let texels = card.data.as_deref().expect("texels").as_chunks::<4>().0;
            for (at, texel) in texels.iter().enumerate() {
                let at = UVec2::new(at as u32 % CARD.x, at as u32 / CARD.x).as_vec2() + 0.5;
                assert!(
                    texel[3] == 0 || crop.contains(at),
                    "{class:?} is cut at {at}"
                );
            }
        }
    }

    #[test]
    fn shipped_cards_show_the_ships_as_they_are() {
        let shipped = cards();
        let mut old = Vec::new();
        for ((class, fresh), card) in ShipClass::EVERY.into_iter().zip(draw_cards()).zip(shipped) {
            let bytes = card.data.expect("data");
            let gap: u64 = fresh
                .iter()
                .zip(&bytes)
                .map(|(a, b)| u64::from(a.abs_diff(*b)))
                .sum();
            // A few pixels may round differently on another machine.
            if gap as f64 / fresh.len() as f64 > 0.25 {
                old.push(class);
            }
            let covered = |x: u32, y: u32| fresh[((y * CARD.x + x) * 4 + 3) as usize] > 0;
            let edge = (0..CARD.x).any(|x| covered(x, 0) || covered(x, CARD.y - 1))
                || (0..CARD.y).any(|y| covered(0, y) || covered(CARD.x - 1, y));
            assert!(!edge, "{class:?} is cut off");
        }
        assert!(old.is_empty(), "run pack_portraits, these changed: {old:?}");
    }

    /// The arsenal, the pictograms and the places on one sheet, `target/gallery/kit.png`:
    /// `cargo test --lib kit_sheet -- --ignored`.
    #[test]
    #[ignore = "draws pictures instead of checking anything"]
    fn kit_sheet() {
        use crate::view::{glyphs, vistas};
        const SHEET: UVec2 = UVec2::new(1960, 2920);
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
        let munitions = [gear.specials, gear.slugs, gear.belts]
            .into_iter()
            .flatten()
            .collect();
        let mut top = 0;
        for list in [gear.missiles, gear.rails, gear.cannons, munitions] {
            let rows = list.len().div_ceil(6);
            for (index, picture) in list.into_iter().enumerate() {
                place(picture, index % 6 * 325, top + index / 6 * 105, GEAR);
            }
            top += rows * 105 + 10;
        }
        for (index, glyph) in glyphs::Glyph::ALL.iter().enumerate() {
            let (x, y) = (index % 22 * 88 + 10, 2120 + index / 22 * 88);
            place(glyphs::draw(*glyph), x, y, UVec2::splat(64));
        }
        for (index, view) in vistas::views().into_iter().enumerate() {
            let (x, y) = (index % 5 * 390, 2500 + index / 5 * 200);
            place(view, x, y, UVec2::new(380, 190));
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
        use crate::sim::spec::{COMMON_RANKS, Faction};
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
            let classes: Vec<ShipClass> = match line.parse::<usize>().expect("line") {
                // Carriers and what they launch.
                5 => ShipClass::EVERY
                    .into_iter()
                    .filter(|class| class.faction() == faction)
                    .filter(|class| class.is_carrier() || class.is_craft())
                    .collect(),
                // What goes with a fleet, and what operations are about.
                6 => ShipClass::EVERY
                    .into_iter()
                    .filter(|class| class.faction() == faction)
                    .filter(|class| {
                        ShipClass::aides(faction).contains(class)
                            || class.is_civilian()
                            || class.is_fixed()
                    })
                    .collect(),
                // The giants, line after line.
                7 => ShipClass::of(faction)
                    .filter(|class| class.rank() > COMMON_RANKS)
                    .collect(),
                line => ShipClass::tree(faction)[line].into(),
            };
            let eyes = [FRONT, Vec3::new(-0.8, -0.35, 0.9)];
            let jobs: Vec<_> = classes
                .iter()
                .flat_map(|&class| {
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
