//! Keeps models in one piece. Hulls are drawn part by part, and a pod or a turret can end up
//! a metre away from the plating. Whatever touches nothing gets an arm to the nearest hull. The search runs only in tests,
//! and `pack_moorings` writes down what it finds.

use super::{Colors, Section};
#[cfg(test)]
use crate::sim::math::Box3;
use crate::sim::spec::ShipClass;
use bevy::prelude::*;

#[cfg(test)]
/// Size of a cell, metres. Cells are joined with every neighbour, which bridges the seams
/// between plates.
const CELL: f32 = 0.45;
#[cfg(test)]
const EMPTY: u32 = 0;
#[cfg(test)]
const SOLID: u32 = 1;
#[cfg(test)]
/// Pieces are numbered from here on.
const FIRST: u32 = 2;

#[cfg(test)]
/// A part of a model that touches nothing else.
#[derive(Debug, Clone, Copy)]
pub struct Loose {
    /// How many cells it covers.
    pub size: usize,
    /// Closest points of the piece and of the rest of the ship.
    pub from: Vec3,
    pub to: Vec3,
}

#[cfg(test)]
/// Which cells around a ship have something in them.
struct Grid {
    low: Vec3,
    size: IVec3,
    cells: Vec<u32>,
}

#[cfg(test)]
impl Grid {
    fn new(sections: &[Section; 3], panels: &[Box3]) -> Self {
        let (mut low, mut high) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        let solid = || {
            sections
                .iter()
                .flat_map(|part| [&part.hull, &part.machinery])
        };
        for point in solid().flat_map(|mesh| &mesh.positions) {
            (low, high) = (low.min(*point), high.max(*point));
        }
        for panel in panels {
            let (at, half) = (panel.center.as_vec3(), panel.half.as_vec3());
            (low, high) = (low.min(at - half), high.max(at + half));
        }
        let low = low - CELL * 2.0;
        let size = ((high - low) / CELL).ceil().as_ivec3() + 3;
        let mut grid = Self {
            low,
            size,
            cells: vec![EMPTY; (size.x * size.y * size.z) as usize],
        };
        for mesh in solid() {
            for index in 0..mesh.triangles() {
                grid.fill(mesh.triangle(index));
            }
        }
        for panel in panels {
            let (at, half) = (panel.center.as_vec3(), panel.half.as_vec3());
            let across = if half.x > half.y { Vec3::X } else { Vec3::Y };
            let (across, along) = (across * half, Vec3::Z * half.z);
            let corner = |s: f32, t: f32| at + across * s + along * t;
            grid.fill([corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0)]);
            grid.fill([corner(-1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0)]);
        }
        grid
    }

    fn slot(&self, cell: IVec3) -> usize {
        ((cell.z * self.size.y + cell.y) * self.size.x + cell.x) as usize
    }

    fn holds(&self, cell: IVec3) -> bool {
        cell.cmpge(IVec3::ZERO).all() && cell.cmplt(self.size).all()
    }

    fn middle(&self, cell: IVec3) -> Vec3 {
        (cell.as_vec3() + 0.5) * CELL + self.low
    }

    fn fill(&mut self, [a, b, c]: [Vec3; 3]) {
        let steps = |edge: Vec3| (edge.length() / (CELL * 0.7)).ceil().max(1.0) as u32;
        let (across, along) = (steps(c - b), steps(b - a).max(steps(c - a)));
        for i in 0..=along {
            let t = i as f32 / along as f32;
            for j in 0..=across {
                let side = (b - a).lerp(c - a, j as f32 / across as f32);
                let slot = self.slot(((a + side * t - self.low) / CELL).as_ivec3());
                self.cells[slot] = SOLID;
            }
        }
    }

    /// Numbers every piece and lists its cells, the largest first.
    fn pieces(&mut self) -> Vec<Vec<IVec3>> {
        let mut pieces: Vec<Vec<IVec3>> = Vec::new();
        for start in 0..self.cells.len() {
            if self.cells[start] != SOLID {
                continue;
            }
            let number = FIRST + pieces.len() as u32;
            let at = start as i32;
            let row = at / self.size.x;
            let mut piece = vec![IVec3::new(
                at % self.size.x,
                row % self.size.y,
                row / self.size.y,
            )];
            self.cells[start] = number;
            let mut next = 0;
            while let Some(cell) = piece.get(next).copied() {
                next += 1;
                for beside in neighbours(cell) {
                    let slot = self.slot(beside);
                    if self.cells[slot] == SOLID {
                        self.cells[slot] = number;
                        piece.push(beside);
                    }
                }
            }
            pieces.push(piece);
        }
        pieces.sort_by_key(|piece| std::cmp::Reverse(piece.len()));
        pieces
    }

    /// Closest cell of another piece, looking outwards from every cell of this one.
    fn nearest(&self, piece: &[IVec3]) -> Option<(IVec3, IVec3)> {
        let own = self.cells[self.slot(piece[0])];
        for reach in 2..40 {
            let mut best: Option<(i32, IVec3, IVec3)> = None;
            for cell in piece {
                for step in shell(reach) {
                    let there = *cell + step;
                    let gap = step.length_squared();
                    if self.holds(there)
                        && !matches!(self.cells[self.slot(there)], EMPTY | SOLID)
                        && self.cells[self.slot(there)] != own
                        && best.is_none_or(|(least, ..)| gap < least)
                    {
                        best = Some((gap, *cell, there));
                    }
                }
            }
            if let Some((_, from, to)) = best {
                return Some((from, to));
            }
        }
        None
    }
}

#[cfg(test)]
fn neighbours(cell: IVec3) -> impl Iterator<Item = IVec3> {
    (0..27).map(move |step| cell + IVec3::new(step % 3 - 1, step / 3 % 3 - 1, step / 9 - 1))
}

#[cfg(test)]
/// Steps to every cell at one distance, measured along the longest axis.
fn shell(reach: i32) -> impl Iterator<Item = IVec3> {
    let side = -reach..=reach;
    side.clone().flat_map(move |x| {
        let side = side.clone();
        side.clone().flat_map(move |y| {
            let edge = x.abs() == reach || y.abs() == reach;
            side.clone()
                .filter(move |z| edge || z.abs() == reach)
                .map(move |z| IVec3::new(x, y, z))
        })
    })
}

#[cfg(test)]
/// Everything that touches nothing.
pub fn adrift(sections: &[Section; 3], panels: &[Box3]) -> Vec<Loose> {
    let mut grid = Grid::new(sections, panels);
    let pieces = grid.pieces();
    let mut loose = Vec::new();
    for piece in pieces.iter().skip(1) {
        if let Some((from, to)) = grid.nearest(piece) {
            loose.push(Loose {
                size: piece.len(),
                from: grid.middle(from),
                to: grid.middle(to),
            });
        }
    }
    loose
}

/// An arm from a loose piece to the hull.
#[derive(Debug, Clone, Copy)]
struct Arm {
    from: Vec3,
    to: Vec3,
    radius: f32,
}

impl Arm {
    fn weld(&self, sections: &mut [Section; 3], paint: &Colors, bounds: [f32; 2]) {
        let way = (self.to - self.from).normalize_or(Vec3::Y);
        let section = usize::from(self.from.z > bounds[0]) + usize::from(self.from.z > bounds[1]);
        let b = &mut sections[section].machinery;
        b.pipe(self.from, self.to, self.radius, 8, paint.dark);
        b.pipe(
            self.to - way * 0.5,
            self.to,
            self.radius * 1.5,
            8,
            paint.metal,
        );
    }
}

/// Arms of every class, one to a line: class, both ends and radius. Looking for loose pieces
/// takes longer than drawing the ship, so it was done beforehand.
static ARMS: &str = include_str!("../../../assets/moorings.txt");

fn parse(line: &str) -> Option<(&str, Arm)> {
    let (class, numbers) = line.split_once(' ')?;
    let mut numbers = numbers.split(' ').map(str::parse::<f32>);
    let mut next = || numbers.next()?.ok();
    let arm = Arm {
        from: Vec3::new(next()?, next()?, next()?),
        to: Vec3::new(next()?, next()?, next()?),
        radius: next()?,
    };
    Some((class, arm))
}

/// Ties down what would float.
pub(super) fn moor(
    class: ShipClass,
    sections: &mut [Section; 3],
    paint: &Colors,
    bounds: [f32; 2],
) {
    let name = format!("{class:?}");
    for (owner, arm) in ARMS.lines().filter_map(parse) {
        if owner == name {
            arm.weld(sections, paint, bounds);
        }
    }
}

/// Finds the arms a hull needs. Two loose pieces may be each other's closest, so it looks
/// again until nothing is left.
#[cfg(test)]
pub(super) fn plan(
    class: ShipClass,
    sections: &mut [Section; 3],
    panels: &[Box3],
    paint: &Colors,
    bounds: [f32; 2],
) -> Vec<String> {
    let mut lines = Vec::new();
    for _ in 0..4 {
        for piece in adrift(sections, panels) {
            let way = (piece.to - piece.from).normalize_or(Vec3::Y);
            let arm = Arm {
                from: piece.from - way * 0.5,
                to: piece.to + way * 0.5,
                radius: ((piece.size as f32).sqrt() * 0.022).clamp(0.1, 0.7),
            };
            arm.weld(sections, paint, bounds);
            let ends = [arm.from, arm.to].map(|p| format!("{:.2} {:.2} {:.2}", p.x, p.y, p.z));
            lines.push(format!(
                "{class:?} {} {} {:.2}",
                ends[0], ends[1], arm.radius
            ));
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_arm_on_file_can_be_read() {
        for line in ARMS.lines() {
            let (class, arm) = parse(line).expect("class and seven numbers");
            assert!(
                ShipClass::EVERY
                    .iter()
                    .any(|known| format!("{known:?}") == class)
            );
            assert!(
                arm.from.distance(arm.to) < 9.0 && arm.radius > 0.0,
                "{line}"
            );
        }
    }
}
