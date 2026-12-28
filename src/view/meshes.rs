//! Procedural hard-surface modelling: chamfered boxes, lofts, lathes, trusses, plus baked
//! ambient occlusion and ray casts against the finished geometry.

use super::textures::TILE_METRES;
use bevy::asset::RenderAssetUsages;
use bevy::math::Affine3A;
use bevy::mesh::{Indices, MeshAttributeCompressionFlags, MeshCompressionArgs, PrimitiveTopology};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

pub type Paint = [f32; 3];

/// Largest cell on flat faces, metres. Vertex occlusion needs the resolution.
const CELL: f32 = 2.6;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Builder {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub tangents: Vec<Vec4>,
    pub uvs: Vec<Vec2>,
    pub colors: Vec<Vec3>,
    pub indices: Vec<u32>,
    /// Only matters while it is being drawn.
    #[serde(skip)]
    frame: Affine3A,
}

/// Vertex taken out of a mesh, so surfaces can be cut and moved.
#[derive(Debug, Clone, Copy)]
pub struct Corner {
    pub position: Vec3,
    normal: Vec3,
    tangent: Vec4,
    pub uv: Vec2,
    pub color: Vec3,
}

impl Corner {
    pub fn halfway(&self, other: &Self) -> Self {
        Self {
            position: self.position.midpoint(other.position),
            normal: (self.normal + other.normal).normalize_or(self.normal),
            tangent: self.tangent,
            uv: self.uv.midpoint(other.uv),
            color: self.color.midpoint(other.color),
        }
    }

    /// Exact identity, for welding vertices that were cut out separately.
    pub fn key(&self) -> [u32; 6] {
        let ([x, y, z], [a, b, c]) = (self.position.to_array(), self.normal.to_array());
        [x, y, z, a, b, c].map(f32::to_bits)
    }

    /// The same vertex pushed off its surface.
    pub fn raised(mut self, by: f32) -> Self {
        self.position += self.normal * by;
        self
    }
}

/// Cross-section of a loft, counter-clockwise seen from the stern (+Z).
#[derive(Debug, Clone)]
pub struct Ring {
    pub z: f32,
    pub points: Vec<Vec2>,
}

pub fn regular(z: f32, sides: usize, radius: f32) -> Ring {
    let step = std::f32::consts::TAU / sides as f32;
    let points = (0..sides)
        .map(|side| Vec2::from_angle((side as f32 + 0.5) * step) * radius)
        .collect();
    Ring { z, points }
}

impl Builder {
    pub fn new() -> Self {
        Self {
            frame: Affine3A::IDENTITY,
            ..default()
        }
    }

    /// Runs `build` with positions expressed in the space of `transform`.
    pub fn at(&mut self, transform: Transform, build: impl FnOnce(&mut Self)) {
        let outer = self.frame;
        self.frame = outer * transform.compute_affine();
        build(self);
        self.frame = outer;
    }

    fn vertex(
        &mut self,
        position: Vec3,
        normal: Vec3,
        tangent: Vec3,
        uv: Vec2,
        paint: Paint,
    ) -> u32 {
        let normal = self.frame.transform_vector3(normal).normalize_or(Vec3::Y);
        let tangent = self.frame.transform_vector3(tangent).normalize_or(Vec3::X);
        self.positions.push(self.frame.transform_point3(position));
        self.normals.push(normal);
        self.tangents.push(tangent.extend(1.0));
        self.uvs.push(uv);
        self.colors.push(Vec3::from_array(paint));
        (self.positions.len() - 1) as u32
    }

    /// Flat quad, counter-clockwise from outside, split into cells and planar mapped.
    pub fn quad(&mut self, corners: [Vec3; 4], paint: Paint) {
        let [a, b, c, d] = corners;
        let normal = (b - a).cross(d - a) + (d - c).cross(b - c);
        let Some(normal) = normal.try_normalize() else {
            return;
        };
        // Texture x runs along the hull so plating strakes follow the direction of thrust.
        let axis = if normal.z.abs() > 0.92 {
            Vec3::X
        } else {
            Vec3::Z
        };
        let tangent = (axis - normal * axis.dot(normal)).normalize_or(Vec3::X);
        let bitangent = normal.cross(tangent);
        let columns = cells((b - a).length().max((c - d).length()));
        let rows = cells((d - a).length().max((c - b).length()));
        let first = self.positions.len() as u32;
        for row in 0..=rows {
            let v = row as f32 / rows as f32;
            for column in 0..=columns {
                let u = column as f32 / columns as f32;
                let position = a.lerp(b, u).lerp(d.lerp(c, u), v);
                let uv = Vec2::new(position.dot(tangent), position.dot(bitangent)) / TILE_METRES;
                self.vertex(position, normal, tangent, uv, paint);
            }
        }
        self.grid(first, columns, rows);
    }

    fn grid(&mut self, first: u32, columns: u32, rows: u32) {
        let stride = columns + 1;
        for row in 0..rows {
            for column in 0..columns {
                let at = first + row * stride + column;
                self.indices.extend([
                    at,
                    at + 1,
                    at + stride + 1,
                    at,
                    at + stride + 1,
                    at + stride,
                ]);
            }
        }
    }

    /// Convex polygon as a fan around its centroid.
    pub fn polygon(&mut self, points: &[Vec3], paint: Paint) {
        let center = points.iter().sum::<Vec3>() / points.len() as f32;
        for (index, &point) in points.iter().enumerate() {
            let next = points[(index + 1) % points.len()];
            let normal = (point - center).cross(next - center).normalize_or(Vec3::Z);
            let axis = if normal.z.abs() > 0.92 {
                Vec3::X
            } else {
                Vec3::Z
            };
            let tangent = (axis - normal * axis.dot(normal)).normalize_or(Vec3::X);
            let bitangent = normal.cross(tangent);
            let corners = [center, point, next].map(|p| {
                let uv = Vec2::new(p.dot(tangent), p.dot(bitangent)) / TILE_METRES;
                self.vertex(p, normal, tangent, uv, paint)
            });
            self.indices.extend(corners);
        }
    }

    /// Box with chamfered edges.
    pub fn block(&mut self, center: Vec3, half: Vec3, chamfer: f32, paint: Paint) {
        let c = chamfer.min(half.min_element() * 0.9);
        let inner = half - Vec3::splat(c);
        for axis in 0..3 {
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            for sign in [-1.0f32, 1.0] {
                let corner = |su: f32, sv: f32| {
                    let mut p = Vec3::ZERO;
                    p[axis] = half[axis] * sign;
                    p[u] = inner[u] * su;
                    p[v] = inner[v] * sv;
                    center + p
                };
                let mut face = [
                    corner(-1.0, -1.0),
                    corner(1.0, -1.0),
                    corner(1.0, 1.0),
                    corner(-1.0, 1.0),
                ];
                if sign < 0.0 {
                    face.reverse();
                }
                self.quad(face, paint);
            }
            // Chamfers parallel to this axis.
            for (su, sv) in [(1.0f32, 1.0f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
                let point = |along: f32, on_u: bool| {
                    let mut p = Vec3::ZERO;
                    p[axis] = inner[axis] * along;
                    p[u] = if on_u { half[u] } else { inner[u] } * su;
                    p[v] = if on_u { inner[v] } else { half[v] } * sv;
                    center + p
                };
                let mut face = [
                    point(-1.0, true),
                    point(-1.0, false),
                    point(1.0, false),
                    point(1.0, true),
                ];
                if su * sv < 0.0 {
                    face.reverse();
                }
                self.quad(face, paint);
            }
        }
        for sx in [-1.0f32, 1.0] {
            for sy in [-1.0f32, 1.0] {
                for sz in [-1.0f32, 1.0] {
                    let sign = Vec3::new(sx, sy, sz);
                    let mut corner = [
                        center + Vec3::new(half.x, inner.y, inner.z) * sign,
                        center + Vec3::new(inner.x, half.y, inner.z) * sign,
                        center + Vec3::new(inner.x, inner.y, half.z) * sign,
                    ];
                    if sx * sy * sz < 0.0 {
                        corner.reverse();
                    }
                    self.polygon(&corner, paint);
                }
            }
        }
    }

    /// Skins consecutive cross-sections with flat facets and closes both ends.
    pub fn loft(&mut self, rings: &[Ring], paint: impl Fn(usize, usize) -> Paint) {
        for (segment, pair) in rings.windows(2).enumerate() {
            let sides = pair[0].points.len();
            for side in 0..sides {
                let next = (side + 1) % sides;
                let corners = [
                    pair[0].points[side].extend(pair[0].z),
                    pair[0].points[next].extend(pair[0].z),
                    pair[1].points[next].extend(pair[1].z),
                    pair[1].points[side].extend(pair[1].z),
                ];
                self.quad(corners, paint(segment, side));
            }
        }
        if let (Some(front), Some(back)) = (rings.first(), rings.last()) {
            let mut cap: Vec<Vec3> = front.points.iter().map(|p| p.extend(front.z)).collect();
            cap.reverse();
            self.polygon(&cap, paint(0, 0));
            let cap: Vec<Vec3> = back.points.iter().map(|p| p.extend(back.z)).collect();
            self.polygon(&cap, paint(rings.len() - 2, 0));
        }
    }

    /// The same surface listed the way a gun is read, from the breech (+Z) to the muzzle and
    /// back into the bore.
    pub fn barrel(&mut self, profile: &[(f32, f32)], sides: u32, paint: impl Fn(usize) -> Paint) {
        let turned: Vec<_> = profile.iter().rev().copied().collect();
        let last = profile.len() - 2;
        self.lathe(&turned, sides, |segment| paint(last - segment));
    }

    /// Surface of revolution around Z. `profile` holds (z, radius) with the outside on the
    /// left when walking from first to last; reverse it to see the inside of a nozzle.
    pub fn lathe(&mut self, profile: &[(f32, f32)], sides: u32, paint: impl Fn(usize) -> Paint) {
        let slope = |segment: usize| {
            let (z0, r0) = profile[segment];
            let (z1, r1) = profile[segment + 1];
            Vec2::new(z1 - z0, r0 - r1).normalize_or(Vec2::X)
        };
        let last = profile.len() - 2;
        let widest = profile
            .iter()
            .fold(0.0f32, |widest, point| widest.max(point.1));
        let wraps = (widest * std::f32::consts::TAU / TILE_METRES * 2.0).ceil() / 2.0;
        // Texture follows the surface, not the axis, or domes would smear.
        let mut arc = profile[0].0;
        for segment in 0..=last {
            let (from, to) = (profile[segment], profile[segment + 1]);
            let next_arc = arc + (to.0 - from.0).hypot(to.1 - from.1);
            let own = slope(segment);
            // Smooth across gentle bends only, so rims and steps stay crisp.
            let blend = |other: Vec2| {
                if own.dot(other) > 0.8 {
                    (own + other).normalize()
                } else {
                    own
                }
            };
            let start = if segment > 0 {
                blend(slope(segment - 1))
            } else {
                own
            };
            let end = if segment < last {
                blend(slope(segment + 1))
            } else {
                own
            };
            let first = self.positions.len() as u32;
            let paint = paint(segment);
            for ((z, radius), normal, at) in [(from, start, arc), (to, end, next_arc)] {
                for side in 0..=sides {
                    let turn = side as f32 / sides as f32;
                    let dir = Vec2::from_angle(turn * std::f32::consts::TAU);
                    let outward = (dir * normal.x).extend(normal.y);
                    let uv = Vec2::new(at / TILE_METRES, turn * wraps);
                    let along = Vec3::new(-dir.x * normal.y, -dir.y * normal.y, normal.x);
                    self.vertex((dir * radius).extend(z), outward, along, uv, paint);
                }
            }
            self.grid(first, sides, 1);
            arc = next_arc;
        }
    }

    /// Straight pipe between two points.
    pub fn pipe(&mut self, from: Vec3, to: Vec3, radius: f32, sides: u32, paint: Paint) {
        let length = from.distance(to);
        if length < 1e-3 {
            return;
        }
        let turn = Quat::from_rotation_arc(Vec3::Z, (to - from) / length);
        self.at(Transform::from_translation(from).with_rotation(turn), |b| {
            b.lathe(
                &[(0.0, 0.0), (0.0, radius), (length, radius), (length, 0.0)],
                sides,
                |_| paint,
            );
        });
    }

    pub fn sphere(&mut self, center: Vec3, radius: f32, rows: u32, paint: impl Fn(usize) -> Paint) {
        let profile: Vec<(f32, f32)> = (0..=rows)
            .map(|row| {
                let angle = row as f32 / rows as f32 * std::f32::consts::PI;
                (-angle.cos() * radius, angle.sin() * radius)
            })
            .collect();
        self.at(Transform::from_translation(center), |b| {
            b.lathe(&profile, rows * 2, paint);
        });
    }

    /// Square lattice girder along Z.
    pub fn truss(&mut self, z: [f32; 2], half: f32, bay: f32, radius: f32, paint: Paint) {
        let bays = ((z[1] - z[0]) / bay).round().max(1.0) as usize;
        let step = (z[1] - z[0]) / bays as f32;
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(x, y)| Vec2::new(x, y) * half);
        for (index, corner) in corners.iter().enumerate() {
            self.pipe(
                corner.extend(z[0]),
                corner.extend(z[1]),
                radius * 1.4,
                8,
                paint,
            );
            let next = corners[(index + 1) % 4];
            for bay in 0..=bays {
                let at = z[0] + bay as f32 * step;
                self.pipe(corner.extend(at), next.extend(at), radius, 6, paint);
                if bay < bays {
                    let (a, b) = if (bay + index) % 2 == 0 {
                        (*corner, next)
                    } else {
                        (next, *corner)
                    };
                    self.pipe(a.extend(at), b.extend(at + step), radius * 0.8, 6, paint);
                }
            }
        }
    }

    /// One vertex with everything it carries.
    pub fn corner(&self, index: u32) -> Corner {
        let at = index as usize;
        Corner {
            position: self.positions[at],
            normal: self.normals[at],
            tangent: self.tangents[at],
            uv: self.uvs[at],
            color: self.colors[at],
        }
    }

    pub fn push_corner(&mut self, corner: Corner) -> u32 {
        self.positions.push(corner.position);
        self.normals.push(corner.normal);
        self.tangents.push(corner.tangent);
        self.uvs.push(corner.uv);
        self.colors.push(corner.color);
        (self.positions.len() - 1) as u32
    }

    pub fn triangle(&self, index: usize) -> [Vec3; 3] {
        [0, 1, 2].map(|corner| self.positions[self.indices[index * 3 + corner] as usize])
    }

    /// Adds a rough copy of other meshes: whatever falls in the same cell becomes one point.
    /// Good enough for something that covers a few dozen pixels.
    pub fn approximate<'a>(&mut self, meshes: impl IntoIterator<Item = &'a Self>, cell: f32) {
        use std::collections::{HashMap, HashSet};
        let mut points: HashMap<IVec3, (Vec3, Vec3, f32)> = HashMap::new();
        let mut faces: Vec<[IVec3; 3]> = Vec::new();
        let mut known: HashSet<[[i32; 3]; 3]> = HashSet::new();
        for mesh in meshes {
            for face in mesh.indices.as_chunks::<3>().0 {
                let keys = face.map(|index| {
                    let at = mesh.positions[index as usize];
                    let key = (at / cell).floor().as_ivec3();
                    let point = points.entry(key).or_default();
                    point.0 += at;
                    point.1 += mesh.colors[index as usize];
                    point.2 += 1.0;
                    key
                });
                let [a, b, c] = keys;
                let mut sorted = keys.map(|key| key.to_array());
                sorted.sort_unstable();
                if a != b && b != c && c != a && known.insert(sorted) {
                    faces.push(keys);
                }
            }
        }
        for face in faces {
            let corners = face.map(|key| {
                let (at, color, count) = points[&key];
                (at / count, color / count)
            });
            let [a, b, c] = corners.map(|corner| corner.0);
            let Some(normal) = (b - a).cross(c - a).try_normalize() else {
                continue;
            };
            let tangent = normal.any_orthonormal_vector().extend(1.0);
            for (position, color) in corners {
                self.indices.push(self.positions.len() as u32);
                self.positions.push(position);
                self.normals.push(normal);
                self.tangents.push(tangent);
                self.uvs.push(Vec2::ZERO);
                self.colors.push(color);
            }
        }
    }

    /// Adds another mesh, moved into place.
    pub fn append(&mut self, other: &Self, seat: Transform) {
        let (first, place) = (self.positions.len() as u32, seat.compute_affine());
        let turned = |v: Vec3| place.transform_vector3(v).normalize_or_zero();
        self.positions
            .extend(other.positions.iter().map(|p| place.transform_point3(*p)));
        self.normals
            .extend(other.normals.iter().map(|n| turned(*n)));
        self.tangents
            .extend(other.tangents.iter().map(|t| turned(t.xyz()).extend(t.w)));
        self.uvs.extend(&other.uvs);
        self.colors.extend(&other.colors);
        self.indices
            .extend(other.indices.iter().map(|index| first + index));
    }

    /// Copy without details smaller than `cell`: vertices that share a cell meet at their
    /// middle, and faces left with no area go away. What remains keeps its shading and texture.
    pub fn simplified(&self, cell: f32) -> Self {
        use std::collections::{HashMap, HashSet};
        let key = |index: u32| (self.positions[index as usize] / cell).floor().as_ivec3();
        let mut points: HashMap<IVec3, (Vec3, f32)> = HashMap::new();
        for (index, position) in self.positions.iter().enumerate() {
            let point = points.entry(key(index as u32)).or_default();
            *point = (point.0 + *position, point.1 + 1.0);
        }
        let mut simple = Self::new();
        let mut known: HashSet<[[i32; 3]; 3]> = HashSet::new();
        let mut moved: HashMap<u32, u32> = HashMap::new();
        for face in self.indices.as_chunks::<3>().0 {
            let mut keys = face.map(|index| key(index).to_array());
            if keys[0] == keys[1] || keys[1] == keys[2] || keys[2] == keys[0] {
                continue;
            }
            // Starting from the same corner, equal faces that look the same way are equal.
            let start = (0..3).min_by_key(|at| keys[*at]).unwrap_or(0);
            keys.rotate_left(start);
            if !known.insert(keys) {
                continue;
            }
            for index in face {
                let place = *moved.entry(*index).or_insert_with(|| {
                    let (sum, count) = points[&key(*index)];
                    simple.push_corner(Corner {
                        position: sum / count,
                        ..self.corner(*index)
                    })
                });
                simple.indices.push(place);
            }
        }
        simple
    }

    pub fn triangles(&self) -> usize {
        self.indices.len() / 3
    }

    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    pub fn into_mesh(self) -> Mesh {
        let colors: Vec<[f32; 4]> = self.colors.iter().map(|c| [c.x, c.y, c.z, 1.0]).collect();
        // A vertex takes 28 bytes instead of 64: that is what lets whole fleets fit on a 2 GB
        // card. Positions stay as they are, because ships vanish from the screen without them.
        let mut packing = MeshCompressionArgs::regular();
        packing
            .compress_attributes
            .remove(MeshAttributeCompressionFlags::COMPRESS_POSITION);
        // Lamps are brighter than white, which eight bits cannot hold.
        if self.colors.iter().any(|color| color.max_element() > 1.0) {
            packing.quantize_attributes = Cow::default();
        }
        let mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, self.tangents)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U32(self.indices));
        mesh.compressed_mesh(&packing)
            .unwrap_or_else(|(mesh, _)| mesh)
    }
}

fn cells(length: f32) -> u32 {
    (length / CELL).ceil().clamp(1.0, 64.0) as u32
}

/// Bounding volume hierarchy over triangles, for occlusion baking and impact placement.
#[derive(Debug, Clone, Default)]
pub struct Bvh {
    nodes: Vec<Node>,
    triangles: Vec<[Vec3; 3]>,
}

#[derive(Debug, Clone)]
struct Node {
    min: Vec3,
    max: Vec3,
    /// First triangle, or index of the right child when `count` is zero.
    start: usize,
    count: usize,
}

impl Bvh {
    pub fn build<'a>(meshes: impl IntoIterator<Item = &'a Builder>) -> Self {
        let mut triangles = Vec::new();
        for mesh in meshes {
            triangles.extend((0..mesh.triangles()).map(|index| mesh.triangle(index)));
        }
        let mut bvh = Self {
            nodes: Vec::new(),
            triangles,
        };
        if !bvh.triangles.is_empty() {
            bvh.subdivide(0, bvh.triangles.len());
        }
        bvh
    }

    fn subdivide(&mut self, start: usize, end: usize) {
        let (mut min, mut max) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        for corner in self.triangles[start..end].iter().flatten() {
            min = min.min(*corner);
            max = max.max(*corner);
        }
        let index = self.nodes.len();
        self.nodes.push(Node {
            min,
            max,
            start,
            count: end - start,
        });
        if end - start <= 4 {
            return;
        }
        let size = max - min;
        let axis = if size.x > size.y && size.x > size.z {
            0
        } else if size.y > size.z {
            1
        } else {
            2
        };
        let middle = usize::midpoint(start, end);
        self.triangles[start..end].select_nth_unstable_by(middle - start, |a, b| {
            let center = |t: &[Vec3; 3]| t[0][axis] + t[1][axis] + t[2][axis];
            center(a).total_cmp(&center(b))
        });
        self.subdivide(start, middle);
        let right = self.nodes.len();
        self.subdivide(middle, end);
        self.nodes[index].start = right;
        self.nodes[index].count = 0;
    }

    /// Nearest hit within `reach`: distance and geometric normal facing the ray.
    pub fn cast(&self, origin: Vec3, dir: Vec3, reach: f32) -> Option<(f32, Vec3)> {
        // Median splits keep the tree far shallower than this.
        const DEPTH: usize = 64;
        let inverse = dir.recip();
        let entry = |index: usize| {
            let node = &self.nodes[index];
            let (a, b) = ((node.min - origin) * inverse, (node.max - origin) * inverse);
            let enter = a.min(b).max_element().max(0.0);
            let exit = a.max(b).min_element();
            // Written so that an undefined bound, from a ray lying in the plane of a face,
            // counts as a hit.
            if exit < enter { f32::INFINITY } else { enter }
        };
        if self.nodes.is_empty() {
            return None;
        }
        let mut stack = [(0usize, 0.0f32); DEPTH];
        stack[0] = (0, entry(0));
        let mut pending = 1;
        let mut limit = reach;
        let mut best: Option<usize> = None;
        while pending > 0 {
            pending -= 1;
            let (index, enter) = stack[pending];
            if enter > limit {
                continue;
            }
            let node = &self.nodes[index];
            if node.count > 0 {
                let leaf = &self.triangles[node.start..node.start + node.count];
                for (offset, triangle) in leaf.iter().enumerate() {
                    if let Some(distance) = hit_triangle(triangle, origin, dir)
                        && distance < limit
                    {
                        limit = distance;
                        best = Some(node.start + offset);
                    }
                }
                continue;
            }
            // The nearer child goes on top, so its hits prune the other one.
            let (left, right) = (index + 1, node.start);
            let (to_left, to_right) = (entry(left), entry(right));
            let order = if to_left < to_right {
                [(right, to_right), (left, to_left)]
            } else {
                [(left, to_left), (right, to_right)]
            };
            for child in order {
                if child.1 < limit {
                    stack[pending] = child;
                    pending += 1;
                }
            }
        }
        best.map(|triangle| {
            let [a, b, c] = self.triangles[triangle];
            let normal = (b - a).cross(c - a).normalize_or(-dir);
            (
                limit,
                if normal.dot(dir) > 0.0 {
                    -normal
                } else {
                    normal
                },
            )
        })
    }

    /// Triangles that may come within `radius` of a point.
    pub fn around(&self, point: Vec3, radius: f32) -> Vec<[Vec3; 3]> {
        let mut found = Vec::new();
        let mut pending = Vec::new();
        if !self.nodes.is_empty() {
            pending.push(0);
        }
        while let Some(index) = pending.pop() {
            let node = &self.nodes[index];
            let closest = point.clamp(node.min, node.max);
            if closest.distance_squared(point) > radius * radius {
                continue;
            }
            if node.count > 0 {
                found.extend(&self.triangles[node.start..node.start + node.count]);
            } else {
                pending.extend([index + 1, node.start]);
            }
        }
        found
    }

    /// Darkens vertex colours by how much of the sky each vertex sees.
    pub fn bake_occlusion(&self, mesh: &mut Builder) {
        const RAYS: usize = 28;
        const REACH: f32 = 14.0;
        let threads = std::thread::available_parallelism().map_or(4, usize::from);
        let chunk = mesh.positions.len().div_ceil(threads).max(1);
        let (positions, normals) = (&mesh.positions, &mesh.normals);
        std::thread::scope(|scope| {
            for (part, colors) in mesh.colors.chunks_mut(chunk).enumerate() {
                scope.spawn(move || {
                    for (offset, color) in colors.iter_mut().enumerate() {
                        let index = part * chunk + offset;
                        let (normal, origin) = (normals[index], positions[index]);
                        let side = normal.any_orthonormal_vector();
                        let up = normal.cross(side);
                        let mut open = 0.0;
                        for ray in 0..RAYS {
                            // Cosine-weighted golden spiral over the hemisphere.
                            let radius = ((ray as f32 + 0.5) / RAYS as f32).sqrt();
                            let angle = ray as f32 * 2.399_963;
                            let height = (1.0 - radius * radius).max(0.0).sqrt();
                            let dir = side * (radius * angle.cos())
                                + up * (radius * angle.sin())
                                + normal * height;
                            let hit = self.cast(origin + normal * 0.04, dir, REACH);
                            open += hit.map_or(1.0, |(d, _)| (d / REACH).sqrt() * 0.8);
                        }
                        *color *= 0.22 + 0.78 * (open / RAYS as f32).powf(1.15);
                    }
                });
            }
        });
    }
}

fn hit_triangle(triangle: &[Vec3; 3], origin: Vec3, dir: Vec3) -> Option<f32> {
    let (edge1, edge2) = (triangle[1] - triangle[0], triangle[2] - triangle[0]);
    let p = dir.cross(edge2);
    let det = edge1.dot(p);
    if det.abs() < 1e-9 {
        return None;
    }
    let to = origin - triangle[0];
    let u = to.dot(p) / det;
    let q = to.cross(edge1);
    let v = dir.dot(q) / det;
    let distance = edge2.dot(q) / det;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && distance > 1e-4).then_some(distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: Paint = [1.0; 3];

    /// Closed shapes must have every face pointing away from their centre.
    fn assert_outward(builder: &Builder, center: Vec3) {
        for index in 0..builder.triangles() {
            let [a, b, c] = builder.triangle(index);
            let normal = (b - a).cross(c - a);
            if normal.length() < 1e-5 {
                continue;
            }
            assert!(
                normal.dot(a - center) > -1e-3,
                "triangle {index} faces inward"
            );
            let shading = builder.normals[builder.indices[index * 3] as usize];
            assert!(
                shading.dot(normal) > 0.0,
                "triangle {index} shaded backwards"
            );
        }
    }

    #[test]
    fn a_barrel_read_from_the_breech_faces_outward() {
        let mut builder = Builder::default();
        let profile = [(1.0, 0.0), (1.0, 0.5), (-1.0, 0.5), (-1.0, 0.0)];
        builder.barrel(&profile, 12, |_| WHITE);
        assert_outward(&builder, Vec3::ZERO);
    }

    #[test]
    fn packed_meshes_are_small_and_keep_their_positions() {
        let mut b = Builder::new();
        b.block(Vec3::ZERO, Vec3::splat(3.0), 0.2, [0.5; 3]);
        let mesh = b.into_mesh();
        assert_eq!(mesh.get_vertex_size(), 28);
        // Packed positions leave every hull invisible on screen.
        let positions = mesh.attribute(Mesh::ATTRIBUTE_POSITION).expect("positions");
        assert!(positions.as_float3().is_some());
    }

    #[test]
    fn closed_shapes_face_outward() {
        let mut b = Builder::new();
        b.block(Vec3::ZERO, Vec3::new(3.0, 1.0, 5.0), 0.3, WHITE);
        assert_outward(&b, Vec3::ZERO);
        let mut b = Builder::new();
        b.sphere(Vec3::ZERO, 2.0, 12, |_| WHITE);
        assert_outward(&b, Vec3::ZERO);
        let mut b = Builder::new();
        b.loft(&[regular(-2.0, 8, 1.0), regular(2.0, 8, 1.5)], |_, _| WHITE);
        assert_outward(&b, Vec3::ZERO);
        let mut b = Builder::new();
        b.pipe(Vec3::NEG_X, Vec3::X, 0.4, 8, WHITE);
        assert_outward(&b, Vec3::ZERO);
    }

    #[test]
    fn bvh_agrees_with_brute_force() {
        let mut b = Builder::new();
        b.sphere(Vec3::new(1.0, 2.0, 3.0), 2.0, 14, |_| WHITE);
        b.block(Vec3::new(-4.0, 0.0, 0.0), Vec3::ONE, 0.2, WHITE);
        let bvh = Bvh::build([&b]);
        for step in 0..200 {
            let angle = step as f32 * 0.37;
            let origin = Vec3::new(
                angle.cos() * 12.0,
                (angle * 0.7).sin() * 4.0,
                angle.sin() * 12.0,
            );
            let dir = (Vec3::new(-1.0, 1.0, 1.0) - origin).normalize();
            let brute = (0..b.triangles())
                .filter_map(|t| hit_triangle(&b.triangle(t), origin, dir))
                .min_by(f32::total_cmp);
            let fast = bvh.cast(origin, dir, 100.0).map(|(d, _)| d);
            match (brute, fast) {
                (Some(a), Some(b)) => assert!((a - b).abs() < 1e-3),
                (None, None) => {}
                other => assert!(other.0 == other.1, "{other:?}"),
            }
        }
    }

    #[test]
    fn occlusion_darkens_corners() {
        let mut floor = Builder::new();
        let s = 10.0;
        floor.quad(
            [
                Vec3::new(-s, 0.0, s),
                Vec3::new(s, 0.0, s),
                Vec3::new(s, 0.0, -s),
                Vec3::new(-s, 0.0, -s),
            ],
            WHITE,
        );
        let mut wall = Builder::new();
        wall.block(
            Vec3::new(0.0, 5.0, 0.0),
            Vec3::new(1.0, 5.0, 10.0),
            0.1,
            WHITE,
        );
        let bvh = Bvh::build([&floor, &wall]);
        bvh.bake_occlusion(&mut floor);
        let shade = |x: f32| {
            let near = |p: &Vec3| (p.x - x).abs() + p.z.abs();
            let index = (0..floor.positions.len())
                .min_by(|&a, &b| near(&floor.positions[a]).total_cmp(&near(&floor.positions[b])))
                .expect("vertex");
            floor.colors[index].x
        };
        assert!(shade(1.5) < shade(9.5) - 0.1);
    }
}
