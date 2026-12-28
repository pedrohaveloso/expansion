//! Parts drawn one over the other often end with two faces in the same plane. The graphics
//! card cannot tell which is in front, and they flicker. The smaller one is raised a little.

use super::{Section, Skin};
use crate::view::meshes::Bvh;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use std::collections::BTreeSet;

/// Faces closer than this are in the same plane as far as the card knows, metres.
const SAME: f32 = 0.002;
/// How far the smaller one is raised, metres.
const LIFT: f32 = 0.006;
/// Smaller triangles than this are not worth looking at, square metres.
const LEAST: f32 = 0.002;

/// Triangles that share corners, which move as one.
struct Patch {
    mesh: usize,
    vertices: Vec<usize>,
    area: f32,
}

struct Face {
    corners: [Vec3; 3],
    patch: usize,
}

fn root(parents: &mut [usize], mut at: usize) -> usize {
    while parents[at] != at {
        parents[at] = parents[parents[at]];
        at = parents[at];
    }
    at
}

fn split(sections: &[Section; 3]) -> (Vec<Patch>, Vec<Face>) {
    let (mut patches, mut faces) = (Vec::<Patch>::new(), Vec::new());
    let meshes = sections
        .iter()
        .flat_map(|s| Skin::ALL.map(|skin| s.mesh(skin)));
    for (number, mesh) in meshes.enumerate() {
        let mut parents: Vec<usize> = (0..mesh.positions.len()).collect();
        for [a, b, c] in mesh.indices.as_chunks::<3>().0 {
            let first = root(&mut parents, *a as usize);
            for other in [b, c] {
                let other = root(&mut parents, *other as usize);
                parents[other] = first;
            }
        }
        let mut known: HashMap<usize, usize> = HashMap::default();
        for vertex in 0..parents.len() {
            let patch = *known.entry(root(&mut parents, vertex)).or_insert_with(|| {
                patches.push(Patch {
                    mesh: number,
                    vertices: Vec::new(),
                    area: 0.0,
                });
                patches.len() - 1
            });
            patches[patch].vertices.push(vertex);
        }
        for index in 0..mesh.triangles() {
            let corners = mesh.triangle(index);
            let [a, b, c] = corners;
            let patch = known[&root(&mut parents, mesh.indices[index * 3] as usize)];
            patches[patch].area += (b - a).cross(c - a).length() / 2.0;
            faces.push(Face { corners, patch });
        }
    }
    (patches, faces)
}

/// Pairs of patches with a face in the same plane, one over the other and looking the same way.
fn clashes(sections: &[Section; 3], faces: &[Face]) -> BTreeSet<[usize; 2]> {
    let bits = |corners: &[Vec3; 3]| corners.map(|corner| corner.to_array().map(f32::to_bits));
    let mut known: HashMap<_, Vec<usize>> = HashMap::default();
    for face in faces {
        known
            .entry(bits(&face.corners))
            .or_default()
            .push(face.patch);
    }
    let meshes = sections.iter();
    let bvh = Bvh::build(meshes.flat_map(|s| Skin::ALL.map(|skin| s.mesh(skin))));
    let mut found = BTreeSet::new();
    for face in faces {
        let [a, b, c] = face.corners;
        let cross = (b - a).cross(c - a);
        if cross.length() / 2.0 < LEAST {
            continue;
        }
        let normal = cross.normalize();
        let middle = (a + b + c) / 3.0;
        for point in [
            middle,
            a.lerp(middle, 0.4),
            b.lerp(middle, 0.4),
            c.lerp(middle, 0.4),
        ] {
            for other in bvh.around(point, SAME) {
                let [d, e, f] = other;
                let own = (e - d).cross(f - d);
                let clash = (point - d).dot(normal).abs() < SAME
                    && own.normalize_or_zero().dot(normal) > 0.9999
                    && [(d, e), (e, f), (f, d)]
                        .iter()
                        .all(|(from, to)| (to - from).cross(point - from).dot(own) > 0.0);
                if clash {
                    let others = known[&bits(&other)].iter().copied();
                    let others = others.filter(|patch| *patch != face.patch);
                    found.extend(others.map(|o| [o.min(face.patch), o.max(face.patch)]));
                }
            }
        }
    }
    found
}

/// Leaves no two faces of a model in the same plane, one over the other. Says whether it could.
pub(super) fn separate(sections: &mut [Section; 3]) -> bool {
    /// What is raised may land in the plane of a third face. Four times were enough for every ship.
    const ROUNDS: usize = 8;
    for _ in 0..ROUNDS {
        let (patches, faces) = split(sections);
        let found = clashes(sections, &faces);
        if found.is_empty() {
            return true;
        }
        raise(sections, &patches, found);
    }
    false
}

fn raise(sections: &mut [Section; 3], patches: &[Patch], clashes: BTreeSet<[usize; 2]>) {
    let mut over: HashMap<usize, Vec<usize>> = HashMap::default();
    for [a, b] in clashes {
        let (small, large) = if patches[a].area < patches[b].area {
            (a, b)
        } else {
            (b, a)
        };
        over.entry(small).or_default().push(large);
    }
    let mut order: Vec<usize> = over.keys().copied().collect();
    order.sort_by(|a, b| patches[*b].area.total_cmp(&patches[*a].area).then(b.cmp(a)));
    let mut levels: HashMap<usize, u8> = HashMap::default();
    for patch in order {
        let below = over[&patch]
            .iter()
            .filter_map(|large| levels.get(large))
            .max();
        let level = below.copied().unwrap_or_default() + 1;
        levels.insert(patch, level);
        let Patch { mesh, vertices, .. } = &patches[patch];
        let section = &mut sections[mesh / 3];
        let mesh = match Skin::ALL[mesh % 3] {
            Skin::Hull => &mut section.hull,
            Skin::Machinery => &mut section.machinery,
            Skin::Glow => &mut section.glow,
        };
        for vertex in vertices {
            mesh.positions[*vertex] += mesh.normals[*vertex] * LIFT * f32::from(level);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::spec::ShipClass;
    use crate::view::hulls::assemble;

    fn count(sections: &[Section; 3]) -> usize {
        clashes(sections, &split(sections).1).len()
    }

    #[test]
    fn the_smaller_of_two_faces_in_one_plane_is_raised() {
        let mut sections: [Section; 3] = default();
        let white = [1.0; 3];
        sections[1].hull.block(Vec3::ZERO, Vec3::ONE, 0.1, white);
        // Its top is level with the top of the first.
        sections[1]
            .machinery
            .block(Vec3::Y * 0.5, Vec3::splat(0.5), 0.05, white);
        assert_eq!(count(&sections), 1);
        let before = sections.clone();
        assert!(separate(&mut sections));
        assert_eq!(count(&sections), 0);
        assert_eq!(before[1].hull.positions, sections[1].hull.positions);
        let top = |s: &[Section; 3]| {
            let points = s[1].machinery.positions.iter();
            points.fold(0.0f32, |top, point| top.max(point.y))
        };
        assert!((top(&sections) - top(&before) - LIFT).abs() < 1e-5);
    }

    #[test]
    fn no_ship_flickers() {
        let next = std::sync::atomic::AtomicUsize::new(0);
        let threads = std::thread::available_parallelism().map_or(4, usize::from);
        let left: Vec<ShipClass> = std::thread::scope(|scope| {
            let look = || {
                let mut left = Vec::new();
                loop {
                    let at = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(class) = ShipClass::EVERY.into_iter().nth(at) else {
                        return left;
                    };
                    let mut sections = assemble(class).sections;
                    if !separate(&mut sections) {
                        left.push(class);
                    }
                }
            };
            let jobs: Vec<_> = (0..threads).map(|_| scope.spawn(look)).collect();
            jobs.into_iter()
                .flat_map(|job| job.join().expect("looked"))
                .collect()
        });
        assert!(left.is_empty(), "{left:?}");
    }
}
