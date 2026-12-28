//! What is written on a hull: the name of the ship, its number and one mark for each enemy it
//! took out of action. The letters are drawn into a small picture, which is laid over the
//! plating beside the flag and follows its shape.

use super::hulls::Coat;
use super::meshes::Bvh;
use super::ships::{LIFT, stamp};
use super::textures;
use crate::sim::spec::ShipSpec;
use ab_glyph::{Font, FontRef, GlyphId, PxScale, ScaleFont};
use bevy::asset::RenderAssetUsages;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

/// Pixels of the picture. Hulls are seen from the side, so it is long and low.
const SIZE: UVec2 = UVec2::new(1024, 128);
/// Most marks that fit under the name; whoever has more gets a number.
const MOST_MARKS: u32 = 12;
/// Share of the picture that has to land on plating for the letters to be read.
const LEAST_COVER: f32 = 0.72;

/// Three digits that belong to a name.
fn number(name: &str) -> u32 {
    let sum = name.bytes().fold(7u32, |sum, byte| {
        sum.wrapping_mul(31).wrapping_add(u32::from(byte))
    });
    sum % 899 + 101
}

/// What is painted on a ship. The captain written in brackets in a room is not part of it.
fn words(name: &str) -> String {
    let plain = name.split(" (").next().unwrap_or(name);
    format!("{} {}", plain.to_uppercase(), number(plain))
}

/// Width to height of the inked part, and the picture itself: white where there is paint.
pub struct Lettering {
    pub image: Image,
    /// Share of the width that is used.
    pub wide: f32,
}

pub fn lettering(name: &str, kills: u32, ink: [f32; 3]) -> Option<Lettering> {
    let bytes: &'static [u8] =
        include_bytes!("../../assets/fonts/IBMPlexSansCondensed-SemiBold.ttf");
    let font = FontRef::try_from_slice(bytes).ok()?;
    let marks = kills.min(MOST_MARKS);
    let tall = if marks > 0 { 84.0 } else { 118.0 };
    let scaled = font.as_scaled(PxScale::from(tall));
    let mut cover = vec![0.0f32; (SIZE.x * SIZE.y) as usize];
    let mut dot = |x: i32, y: i32, share: f32| {
        if (0..SIZE.x as i32).contains(&x) && (0..SIZE.y as i32).contains(&y) {
            let at = (y as u32 * SIZE.x + x as u32) as usize;
            cover[at] = cover[at].max(share);
        }
    };
    let text = words(name);
    let breadth = {
        let mut last: Option<GlyphId> = None;
        text.chars()
            .map(|letter| {
                let glyph = scaled.glyph_id(letter);
                let gap = last.map_or(0.0, |last| scaled.kern(last, glyph));
                last = Some(glyph);
                gap + scaled.h_advance(glyph) + 3.0
            })
            .sum::<f32>()
    };
    // A long name is squeezed instead of cut.
    let squeeze = ((SIZE.x as f32 - 12.0) / breadth).min(1.0);
    let scale = PxScale {
        x: tall * squeeze,
        y: tall,
    };
    let scaled = font.as_scaled(scale);
    let mut pen = 6.0;
    let mut last: Option<GlyphId> = None;
    for letter in text.chars() {
        let glyph = scaled.glyph_id(letter);
        pen += last.map_or(0.0, |last| scaled.kern(last, glyph));
        last = Some(glyph);
        let place = ab_glyph::point(pen, scaled.ascent() + 2.0);
        if let Some(outline) = font.outline_glyph(glyph.with_scale_and_position(scale, place)) {
            let corner = outline.px_bounds().min;
            outline.draw(|x, y, share| {
                dot(
                    corner.x as i32 + x as i32,
                    corner.y as i32 + y as i32,
                    share,
                );
            });
        }
        pen += scaled.h_advance(glyph) + 3.0 * squeeze;
    }
    for mark in 0..marks {
        // A falling silhouette: a triangle with its point down.
        let left = 10 + mark as i32 * 34;
        for y in 0..26 {
            let half = 13 - y / 2;
            for x in -half..=half {
                dot(left + 13 + x, 98 + y, 1.0);
            }
        }
        pen = pen.max((left + 34) as f32);
    }
    let shade = ink.map(|channel| (channel.powf(1.0 / 2.2).clamp(0.0, 1.0) * 255.0) as u8);
    let mut data = Vec::with_capacity(cover.len() * 4);
    for share in cover {
        // Worn paint: never quite opaque.
        data.extend([
            shade[0],
            shade[1],
            shade[2],
            (share.clamp(0.0, 1.0) * 228.0) as u8,
        ]);
    }
    let image = textures::with_mips(
        data,
        SIZE.x as usize,
        SIZE.y as usize,
        TextureFormat::Rgba8UnormSrgb,
    );
    Some(Lettering {
        image,
        wide: (pen / SIZE.x as f32).clamp(0.1, 1.0),
    })
}

/// The picture laid on the hull beside each flag, forward or aft of it, wherever the plating
/// has room. Nothing when no side has any.
pub fn lay(ship: &ShipSpec, surface: &Bvh, flags: &[(Transform, Vec2)], wide: f32) -> Option<Mesh> {
    let mut pieces = Vec::new();
    for (flag, size) in flags {
        let normal = flag.rotation * Vec3::Z;
        let (along, up) = (flag.rotation * Vec3::X, flag.rotation * Vec3::Y);
        let aspect = SIZE.x as f32 / SIZE.y as f32 * wide;
        let best = [1.5f32, 1.15, 0.85, 0.6, 0.4]
            .into_iter()
            .flat_map(|share| [1.0f32, -1.0].map(|way| (share, way)))
            .find_map(|(share, way)| {
                let half = Vec2::new(size.y * share * aspect, size.y * share) * 0.5;
                let gap = size.x * 0.5 + half.x + size.y * 0.18;
                let center = flag.translation + along * gap * way;
                let patch = stamp(surface, center, [along, up, normal], half, LIFT);
                let area: f32 = patch.iter().map(spread).sum();
                let room = ship.length as f32 * 0.5 - center.z.abs() > half.x * 0.6;
                (room && area / 4.0 > LEAST_COVER).then_some(patch)
            });
        pieces.extend(best.into_iter().flatten());
    }
    if pieces.is_empty() {
        return None;
    }
    let (mut positions, mut normals, mut uvs) = (Vec::new(), Vec::new(), Vec::new());
    for corners in pieces {
        let [a, b, c] = corners.map(|corner| corner.0);
        let face = (b - a).cross(c - a).normalize_or(Vec3::Y);
        for (position, place) in corners {
            positions.push(position);
            normals.push(face);
            uvs.push(Vec2::new((place.x * 0.5 + 0.5) * wide, 0.5 - place.y * 0.5));
        }
    }
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    Some(mesh)
}

/// Area a triangle takes on the stamp, whose sides go from -1 to 1.
fn spread(corners: &[(Vec3, Vec2); 3]) -> f32 {
    let [a, b, c] = corners.map(|corner| corner.1);
    (b - a).perp_dot(c - a).abs() / 2.0
}

/// Paint of the letters on a hull: whatever reads best on its main colour.
pub fn ink(coat: Coat) -> [f32; 3] {
    super::hulls::lettering_paint(coat)
}

#[cfg(test)]
mod tests {
    use super::super::hulls::assemble;
    use super::*;
    use crate::sim::spec::{ShipClass, spec};

    #[test]
    fn names_fit_and_marks_take_their_own_line() {
        let inked = |letters: &Lettering, rows: std::ops::Range<u32>| {
            let data = letters.image.data.as_ref().expect("pixels");
            let row = |y: u32| (y * SIZE.x * 4) as usize..((y + 1) * SIZE.x * 4) as usize;
            rows.flat_map(|y| data[row(y)].chunks(4).map(|texel| u32::from(texel[3] > 40)))
                .sum::<u32>()
        };
        let plain = lettering("NCT Resoluta", 0, [0.0; 3]).expect("letters");
        let crowned = lettering("NCT Resoluta", 5, [0.0; 3]).expect("letters");
        assert!(inked(&plain, 0..128) > 4_000);
        assert!(plain.wide < 0.95);
        assert!(inked(&crowned, 100..126) > 1_200, "five marks");
        let long = lettering("NCT Perseverança Inabalável do Atlântico", 0, [0.0; 3]);
        assert!((0.9..=1.0).contains(&long.expect("letters").wide));
        assert!(lettering("", 99, [1.0; 3]).is_some());
    }

    #[test]
    fn a_captain_is_not_painted_on_the_hull() {
        assert_eq!(words("NCT Audaz (Ana)"), words("NCT Audaz"));
        assert_ne!(number("NCT Audaz"), number("NCT Defensora"));
        assert!((101..=999).contains(&number("x")));
    }

    #[test]
    fn most_hulls_have_room_for_a_name() {
        let mut bare = Vec::new();
        let classes: Vec<ShipClass> = ShipClass::ALL.into_iter().step_by(4).collect();
        for &class in &classes {
            let model = assemble(class);
            let flags: Vec<_> = model.flags.iter().map(|f| (f.transform, f.size)).collect();
            if lay(spec(class), &model.surface, &flags, 0.7).is_none() {
                bare.push(class);
            }
        }
        assert!(bare.len() * 4 <= classes.len(), "{bare:?}");
    }
}
