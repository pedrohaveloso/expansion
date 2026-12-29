//! Deck plan of a ship. It is a diagram and not a shadow of the model: parts that share a
//! stretch of the hull share its height, and what is bolted outside sits along it, so no
//! part ever covers another.

use super::glyphs::of_module;
use super::ui::{BAD, FOE, HARM, INK, Style, TEXT, WARN};
use crate::sim::damage::{Impact, Outcome};
use crate::sim::ship::{ModuleState, Ship};
use crate::sim::spec::{ModuleKind, ShipSpec};
use bevy::math::DVec3;
use bevy::prelude::*;

/// Where a part is on the sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seat {
    Inside,
    /// On a track beside the hull, above it or below.
    Outside {
        above: bool,
    },
    /// Radiators, past everything else.
    Fin,
}

#[derive(Debug, Clone, Copy)]
pub struct Piece {
    pub module: usize,
    pub kind: ModuleKind,
    pub area: Rect,
    pub seat: Seat,
}

pub struct Layout {
    pub sheet: Vec2,
    pub pieces: Vec<Piece>,
    /// Stretches of the hull, from the stern to the bow.
    hull: Vec<Stretch>,
    chip: f32,
    /// Largest half beam, metres.
    beam: f32,
    flipped: bool,
}

#[derive(Debug, Clone, Copy)]
struct Stretch {
    /// Metres along the ship, from the stern.
    from: f32,
    to: f32,
    area: Rect,
}

/// A part, seen from the side it is on.
#[derive(Clone, Copy)]
struct Part {
    module: usize,
    kind: ModuleKind,
    from: f32,
    to: f32,
    /// How far to starboard or up it is, whichever is more.
    side: f32,
    half: f32,
}

impl Part {
    fn middle(&self) -> f32 {
        f32::midpoint(self.from, self.to)
    }

    /// Share of the height it asks for among its neighbours.
    fn weight(&self) -> f32 {
        (self.half / 2.0).sqrt().clamp(0.75, 1.8)
    }
}

fn lateral(point: DVec3) -> f32 {
    let point = point.as_vec3();
    if point.x.abs() >= point.y.abs() - 1e-6 {
        point.x
    } else {
        point.y
    }
}

impl Layout {
    /// `chip` is the side of a part bolted outside, in pixels.
    pub fn of(spec: &ShipSpec, sheet: Vec2, chip: f32) -> Self {
        let parts: Vec<Part> = spec
            .modules
            .iter()
            .enumerate()
            .map(|(module, spec)| {
                let (center, half) = (spec.shape.center.as_vec3(), spec.shape.half.as_vec3());
                Part {
                    module,
                    kind: spec.kind,
                    from: -(center.z + half.z),
                    to: -(center.z - half.z),
                    side: lateral(spec.shape.center),
                    half: half.x.max(half.y),
                }
            })
            .collect();
        let outside = |part: &Part| part.kind.is_external() && part.kind != ModuleKind::Drive;
        let (outer, mut inner): (Vec<Part>, Vec<Part>) = parts.into_iter().partition(outside);
        inner.sort_by(|a, b| a.from.total_cmp(&b.from).then(b.to.total_cmp(&a.to)));
        let volumes: Vec<[f32; 3]> = spec
            .hull
            .iter()
            .map(|volume| {
                let (center, half) = (volume.shape.center.as_vec3(), volume.shape.half.as_vec3());
                let wide = (center.x.abs() + half.x).max(center.y.abs() + half.y);
                [-(center.z + half.z), -(center.z - half.z), wide]
            })
            .collect();
        let spans = volumes.iter().map(|[from, to, _]| (*from, *to));
        let (mut low, mut high) = (f32::INFINITY, f32::NEG_INFINITY);
        for (from, to) in spans.chain(inner.iter().map(|part| (part.from, part.to))) {
            (low, high) = (low.min(from), high.max(to));
        }
        let scale = (sheet.x - 2.0) / (high - low);
        let along = |metres: f32| 1.0 + (metres - low) * scale;
        let beam = |at: f32| {
            let here = volumes
                .iter()
                .filter(|[from, to, _]| at > from - 0.01 && at < to + 0.01);
            here.map(|[.., wide]| *wide).fold(0.0, f32::max)
        };

        let mut groups: Vec<(Vec<Part>, f32, f32)> = Vec::new();
        for part in inner {
            let slack = (0.35 * (part.to - part.from)).min(0.9);
            match groups.last_mut() {
                Some((parts, _, end)) if part.from < *end - slack => {
                    parts.push(part);
                    *end = end.max(part.to);
                }
                _ => groups.push((vec![part], part.from, part.to)),
            }
        }
        // Neighbouring stretches meet at a bulkhead.
        let mut ends: Vec<(f32, f32)> = groups
            .iter()
            .map(|(_, from, to)| (along(*from), along(*to)))
            .collect();
        for next in 1..ends.len() {
            let gap = ends[next].0 - ends[next - 1].1;
            if gap < chip * 0.8 {
                let middle = f32::midpoint(ends[next - 1].1, ends[next].0);
                (ends[next - 1].1, ends[next].0) = (middle, middle);
            }
        }
        relieve(&mut ends, sheet.x, chip * 0.6);
        let widest = groups
            .iter()
            .map(|(_, from, to)| beam(f32::midpoint(*from, *to)))
            .fold(0.1, f32::max);
        let gap = (chip * 0.14).max(2.0);
        let fin = (chip * 0.34).max(4.0);
        let fins = outer.iter().any(|part| part.kind == ModuleKind::Radiator);
        let reserve = chip + gap * 2.0 + if fins { fin + gap } else { 0.0 };
        let band = sheet.y - 2.0 * reserve;

        let mut pieces = Vec::new();
        let mut hull = Vec::new();
        for ((mut parts, from, to), (left, right)) in groups.into_iter().zip(ends) {
            parts.sort_by(|a, b| b.side.total_cmp(&a.side).then(a.from.total_cmp(&b.from)));
            let rows = rows_of(parts);
            let own = (beam(f32::midpoint(from, to)) / widest).clamp(0.42, 1.0);
            let tall = (band * (0.45 + 0.55 * own))
                .max(rows.len() as f32 * chip * 0.95)
                .min(band);
            let above = (sheet.y - tall) / 2.0;
            let area = Rect::new(left, above, right, above + tall);
            let need: f32 = rows.iter().map(|row| tallest(row)).sum();
            let mut top = area.min.y;
            // A ship with many launchers has rows that would otherwise be too thin to see.
            let least = (tall / rows.len() as f32).min(THINNEST);
            let rest = tall - least * rows.len() as f32;
            for row in rows {
                let height = least + tallest(&row) / need * rest;
                fill(&mut pieces, &row, (from, to), area, (top, height), chip);
                top += height;
            }
            hull.push(Stretch { from, to, area });
        }
        let mut layout = Self {
            sheet,
            pieces,
            hull,
            chip,
            beam: widest,
            flipped: false,
        };
        layout.bolt_on(&outer, along, gap, fin);
        layout
    }

    /// The same ship with the bow to the left.
    pub fn flip(mut self) -> Self {
        let wide = self.sheet.x;
        let turn = |area: &mut Rect| {
            (area.min.x, area.max.x) = (wide - area.max.x, wide - area.min.x);
        };
        self.pieces
            .iter_mut()
            .for_each(|piece| turn(&mut piece.area));
        self.hull
            .iter_mut()
            .for_each(|stretch| turn(&mut stretch.area));
        self.flipped = !self.flipped;
        self
    }

    /// Everything outside the hull, pushed along until nothing touches.
    fn bolt_on(&mut self, outer: &[Part], along: impl Fn(f32) -> f32, gap: f32, fin: f32) {
        let (sheet, chip) = (self.sheet, self.chip);
        for above in [true, false] {
            let mut list: Vec<&Part> = outer
                .iter()
                .filter(|part| (part.side > 0.01) == above)
                .collect();
            list.sort_by(|a, b| a.middle().total_cmp(&b.middle()));
            let (fins, chips): (Vec<&Part>, Vec<&Part>) = list
                .into_iter()
                .partition(|part| part.kind == ModuleKind::Radiator);
            let step = (chip + gap).min(sheet.x / chips.len().max(1) as f32);
            let mut spots: Vec<f32> = chips
                .iter()
                .map(|part| along(part.middle()) - chip / 2.0)
                .collect();
            for index in 0..spots.len() {
                let least = if index == 0 {
                    0.0
                } else {
                    spots[index - 1] + step
                };
                spots[index] = spots[index].max(least);
            }
            for index in (0..spots.len()).rev() {
                let most = spots.get(index + 1).map_or(sheet.x, |next| *next) - step;
                spots[index] = spots[index].min(most);
            }
            for (part, left) in chips.iter().zip(spots) {
                let wide = chip.min(step - 1.0);
                let top = self.shoulder(left, left + wide);
                let area = Rect::new(left, top - gap - chip, left + wide, top - gap);
                self.pieces.push(Piece {
                    module: part.module,
                    kind: part.kind,
                    area: if above { area } else { self.mirrored(area) },
                    seat: Seat::Outside { above },
                });
            }
            let mut end = -gap;
            let each = (sheet.x / fins.len().max(1) as f32 - gap).min(chip);
            for (index, part) in fins.iter().enumerate() {
                let later = (fins.len() - index) as f32 * (each + gap) - gap;
                let left = along(part.from).max(end + gap).min(sheet.x - later);
                let last = sheet.x - later + each;
                let right = along(part.to).max(left + each).min(last);
                end = right;
                let area = Rect::new(left, 1.0, right, 1.0 + fin);
                self.pieces.push(Piece {
                    module: part.module,
                    kind: part.kind,
                    area: if above { area } else { self.mirrored(area) },
                    seat: Seat::Fin,
                });
            }
        }
    }

    fn mirrored(&self, area: Rect) -> Rect {
        let tall = self.sheet.y;
        Rect::new(area.min.x, tall - area.max.y, area.max.x, tall - area.min.y)
    }

    /// Upper edge of the hull at a point of the sheet, straight from one stretch to the next.
    fn edge(&self, x: f32) -> f32 {
        let mut hull: Vec<Rect> = self.hull.iter().map(|stretch| stretch.area).collect();
        hull.sort_by(|a, b| a.min.x.total_cmp(&b.min.x));
        let at = hull.iter().position(|area| x <= area.max.x);
        let at = at.unwrap_or(hull.len().saturating_sub(1));
        let Some(here) = hull.get(at) else {
            return self.sheet.y / 2.0;
        };
        match at.checked_sub(1).map(|last| hull[last]) {
            Some(last) if x < here.min.x => {
                let share = (x - last.max.x) / (here.min.x - last.max.x).max(1e-3);
                last.min.y + (here.min.y - last.min.y) * share
            }
            _ => here.min.y,
        }
    }

    /// Highest point of the hull between two others.
    fn shoulder(&self, left: f32, right: f32) -> f32 {
        let line = (0..=6).map(|step| self.edge(left + (right - left) * step as f32 / 6.0));
        let under = self
            .hull
            .iter()
            .filter(|stretch| stretch.area.max.x > left && stretch.area.min.x < right)
            .map(|stretch| stretch.area.min.y);
        line.chain(under).fold(self.sheet.y, f32::min)
    }

    /// Where a point of the ship falls on the sheet, seen across `up`.
    fn spot(&self, point: DVec3, up: DVec3) -> Vec2 {
        let along = -point.z as f32;
        let (from, to) = self.around(along);
        let share = ((along - from.0) / (to.0 - from.0).max(1e-3)).clamp(-0.2, 1.2);
        let x = from.1 + (to.1 - from.1) * share;
        let half = self.sheet.y / 2.0 - self.edge(x);
        let aside = (point.dot(up) as f32 / self.beam).clamp(-1.0, 1.0);
        Vec2::new(x, self.sheet.y / 2.0 - aside * half)
    }

    /// The point of the outline a shot came in by: a bulkhead at the ends of the ship, and
    /// anywhere else the side it is on.
    fn skin(&self, point: Vec2) -> Vec2 {
        let ends = self.hull.iter().map(|stretch| stretch.area);
        let (left, right) = ends.fold((f32::MAX, 0.0f32), |(left, right), area| {
            (left.min(area.min.x), right.max(area.max.x))
        });
        if point.x < left + self.chip * 0.5 || point.x > right - self.chip * 0.5 {
            return point;
        }
        let edge = self.edge(point.x);
        let y = if point.y < self.sheet.y / 2.0 {
            edge
        } else {
            self.sheet.y - edge
        };
        Vec2::new(point.x, y)
    }

    /// Metres and pixels of the two bulkheads around a point along the ship.
    fn around(&self, along: f32) -> ((f32, f32), (f32, f32)) {
        let ends = |stretch: &Stretch| {
            if self.flipped {
                (stretch.area.max.x, stretch.area.min.x)
            } else {
                (stretch.area.min.x, stretch.area.max.x)
            }
        };
        let at = self.hull.iter().position(|stretch| along <= stretch.to);
        let at = at.unwrap_or(self.hull.len().saturating_sub(1));
        let Some(here) = self.hull.get(at) else {
            return ((0.0, 0.0), (1.0, self.sheet.x));
        };
        let (left, right) = ends(here);
        match at.checked_sub(1).map(|last| &self.hull[last]) {
            Some(last) if along < here.from => ((last.to, ends(last).1), (here.from, left)),
            _ => ((here.from, left), (here.to, right)),
        }
    }

    /// Straight line a shot drew on the sheet: from outside the ship to the last thing it
    /// touched, or out the other side.
    pub fn path(&self, impact: &Impact) -> (Vec2, Vec2) {
        let dir = impact.dir;
        let up = if dir.x.abs() >= dir.y.abs() {
            DVec3::X
        } else {
            DVec3::Y
        };
        let entry = self.skin(self.spot(impact.entry, up));
        let last = impact
            .modules
            .iter()
            .filter_map(|(module, _)| self.pieces.iter().find(|piece| piece.module == *module))
            .map(|piece| piece.area.center())
            .max_by(|a, b| a.distance(entry).total_cmp(&b.distance(entry)));
        let across = if self.flipped { 1.0 } else { -1.0 };
        let way = Vec2::new(dir.z as f32 * across, -dir.dot(up) as f32).normalize_or(Vec2::X);
        let end = match (impact.outcome, impact.exit) {
            (Outcome::Ricochet | Outcome::Stopped, _) => entry,
            (_, Some(exit)) if last.is_none() => self.spot(exit, up) + way * self.chip,
            _ => last.unwrap_or_else(|| self.spot(impact.path_end, up)),
        };
        let way = (end - entry).try_normalize().unwrap_or(way);
        let start = entry - way * self.chip * 2.2;
        let end = if impact.outcome == Outcome::ThroughAndThrough {
            end + way * self.chip * 2.2
        } else {
            end
        };
        let inside = |point: Vec2| point.clamp(Vec2::ZERO, self.sheet);
        (inside(start), inside(end))
    }
}

/// Height that every row of parts gets, in pixels.
const THINNEST: f32 = 3.2;

/// Parts that overlap along the ship go to different rows, like meetings on a calendar.
fn rows_of(parts: Vec<Part>) -> Vec<Vec<Part>> {
    let mut rows: Vec<Vec<Part>> = Vec::new();
    for part in parts {
        let slack = 0.35 * (part.to - part.from).min(2.0);
        let free = rows.iter_mut().find(|row| {
            (row[0].side - part.side).abs() < 2.2
                && row
                    .iter()
                    .all(|other| other.to <= part.from + slack || other.from >= part.to - slack)
        });
        match free {
            Some(row) => row.push(part),
            None => rows.push(vec![part]),
        }
    }
    let side = |row: &[Part]| row.iter().map(|part| part.side).sum::<f32>() / row.len() as f32;
    rows.sort_by(|a, b| side(b).total_cmp(&side(a)));
    for row in &mut rows {
        row.sort_by(|a, b| a.from.total_cmp(&b.from));
    }
    rows
}

fn tallest(row: &[Part]) -> f32 {
    row.iter().map(Part::weight).fold(0.0, f32::max)
}

/// Lays one row across a stretch. Neighbours meet halfway, and the ones at the ends reach the
/// bulkhead when what is left over is too small to mean anything.
fn fill(
    pieces: &mut Vec<Piece>,
    row: &[Part],
    (from, to): (f32, f32),
    area: Rect,
    (top, height): (f32, f32),
    chip: f32,
) {
    let scale = area.width() / (to - from).max(1e-3);
    let mut ends: Vec<(f32, f32)> = row
        .iter()
        .map(|part| {
            let x = |metres: f32| area.min.x + (metres - from) * scale;
            (x(part.from), x(part.to))
        })
        .collect();
    for next in 1..ends.len() {
        let middle = f32::midpoint(ends[next - 1].1, ends[next].0);
        (ends[next - 1].1, ends[next].0) = (middle, middle);
    }
    if let Some(first) = ends.first_mut()
        && first.0 - area.min.x < chip * 1.1
    {
        first.0 = area.min.x;
    }
    if let Some(last) = ends.last_mut()
        && area.max.x - last.1 < chip * 1.1
    {
        last.1 = area.max.x;
    }
    widen(&mut ends, area, chip * 0.6);
    for (part, (left, right)) in row.iter().zip(ends) {
        pieces.push(Piece {
            module: part.module,
            kind: part.kind,
            area: Rect::new(left, top, right, top + height),
            seat: Seat::Inside,
        });
    }
}

/// Pushes the neighbours of a stretch too short to be seen, bow side first.
fn relieve(ends: &mut [(f32, f32)], wide: f32, least: f32) {
    for at in 0..ends.len() {
        let next = ends.get(at + 1).copied();
        let room = next.map_or(wide - 1.0, |(left, right)| left.max(right - least));
        let grown = (ends[at].0 + least).min(room).max(ends[at].1);
        ends[at].1 = grown;
        if let Some(next) = ends.get_mut(at + 1) {
            next.0 = next.0.max(grown);
        }
        let last = at.checked_sub(1).map(|last| ends[last]);
        let room = last.map_or(1.0, |(left, right)| right.min(left + least));
        let grown = (ends[at].1 - least).max(room).min(ends[at].0);
        ends[at].0 = grown;
        if let Some(last) = at.checked_sub(1).map(|last| &mut ends[last]) {
            last.1 = last.1.min(grown);
        }
    }
}

/// Gives the narrowest parts of a row enough width to be seen, taken from the others.
fn widen(ends: &mut [(f32, f32)], area: Rect, least: f32) {
    let (Some(first), Some(last)) = (ends.first(), ends.last()) else {
        return;
    };
    if ends.iter().all(|(left, right)| right - left >= least) {
        return;
    }
    let least = least.min(area.width() / ends.len() as f32);
    let wanted = least * ends.len() as f32;
    let (mut start, mut stop) = (first.0, last.1);
    if stop - start < wanted {
        start = f32::midpoint(start, stop) - wanted / 2.0;
        start = start.clamp(area.min.x, area.max.x - wanted);
        stop = start + wanted;
    }
    let spare: f32 = ends.iter().map(|(a, b)| (b - a - least).max(0.0)).sum();
    let share = (stop - start - wanted) / spare.max(1e-3);
    let mut at = start;
    for (left, right) in ends {
        let wide = least + (*right - *left - least).max(0.0) * share;
        (*left, *right) = (at, at + wide);
        at += wide;
    }
}

/// How one part looks right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Look {
    pub state: ModuleState,
    pub fire: bool,
    /// Outlined in white: aimed at, or first on the list of the engineers.
    pub picked: bool,
}

impl Look {
    const WHOLE: Self = Self {
        state: ModuleState::Working,
        fire: false,
        picked: false,
    };
}

/// A plan on screen. Whoever spawned it says how each part looks, and `paint` does the rest.
#[derive(Component, PartialEq)]
pub struct Looks(pub Vec<Look>);

impl Looks {
    pub fn of(ship: &Ship, picked: impl Fn(usize) -> bool) -> Self {
        let looks = ship.modules.iter().enumerate().map(|(index, module)| Look {
            state: if ship.destroyed {
                ModuleState::Destroyed
            } else {
                module.state()
            },
            fire: module.fire > 0.0,
            picked: picked(index),
        });
        Self(looks.collect())
    }

    pub fn whole(spec: &ShipSpec) -> Self {
        Self(vec![Look::WHOLE; spec.modules.len()])
    }
}

/// Box of a part, with the plan it belongs to.
#[derive(Component)]
pub struct PartBox {
    plan: Entity,
    pub module: usize,
    outside: bool,
}

/// Anything on a part that has to be read against its fill.
#[derive(Component)]
pub struct PartInk {
    plan: Entity,
    module: usize,
}

/// Cross over a part that is gone.
#[derive(Component)]
pub struct PartCross {
    plan: Entity,
    module: usize,
}

/// Fill, edge and ink of a part in a given state.
fn tones(state: ModuleState, outside: bool) -> [Color; 3] {
    match state {
        ModuleState::Working if outside => [
            TEXT.with_alpha(0.03),
            TEXT.with_alpha(0.12),
            TEXT.with_alpha(0.66),
        ],
        ModuleState::Working => [
            TEXT.with_alpha(0.045),
            TEXT.with_alpha(0.2),
            TEXT.with_alpha(0.66),
        ],
        ModuleState::Damaged => [WARN, WARN.lighter(0.12), INK],
        ModuleState::Critical => [HARM, FOE, TEXT],
        ModuleState::Destroyed => [HARM.with_alpha(0.14), HARM, BAD],
    }
}

/// Straight line between two points of the parent.
pub fn stroke(from: Vec2, to: Vec2, thick: f32, color: Color) -> impl Bundle {
    let (node, turn) = beam(from, to, thick);
    (node, turn, BackgroundColor(color), Pickable::IGNORE)
}

pub fn beam(from: Vec2, to: Vec2, thick: f32) -> (Node, UiTransform) {
    let (middle, length) = (from.midpoint(to), from.distance(to));
    (
        Node {
            position_type: PositionType::Absolute,
            left: px(middle.x - length / 2.0),
            top: px(middle.y - thick / 2.0),
            width: px(length),
            height: px(thick),
            ..default()
        },
        UiTransform::from_rotation(Rot2::radians((to - from).to_angle())),
    )
}

/// Draws a ship. `dress` may add to the box of each part, under its pictogram.
pub fn spawn(
    parent: &mut ChildSpawnerCommands,
    f: &Style,
    layout: &Layout,
    looks: Looks,
    largest: f32,
    mut dress: impl FnMut(&mut EntityCommands, Entity, &Piece),
) -> Entity {
    let mut page = parent.spawn((
        looks,
        Node {
            width: px(layout.sheet.x),
            height: px(layout.sheet.y),
            flex_shrink: 0.0,
            ..default()
        },
    ));
    let plan = page.id();
    page.with_children(|page| {
        for stretch in &layout.hull {
            page.spawn((place(stretch.area), BackgroundColor(TEXT.with_alpha(0.018))));
        }
        for piece in &layout.pieces {
            spawn_part(page, f, plan, layout, piece, largest, &mut dress);
        }
        let thick = if layout.chip > 24.0 { 2.2 } else { 1.5 };
        for (from, to) in outline(layout) {
            page.spawn(stroke(from, to, thick, TEXT.with_alpha(0.75)));
        }
    });
    plan
}

fn place(area: Rect) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(area.min.x),
        top: px(area.min.y),
        width: px(area.width()),
        height: px(area.height()),
        ..default()
    }
}

fn spawn_part(
    page: &mut ChildSpawnerCommands,
    f: &Style,
    plan: Entity,
    layout: &Layout,
    piece: &Piece,
    largest: f32,
    dress: &mut impl FnMut(&mut EntityCommands, Entity, &Piece),
) {
    let Piece {
        module, area, seat, ..
    } = *piece;
    let outside = seat != Seat::Inside;
    if let Seat::Outside { above } = seat {
        // The bracket that holds it to the hull.
        let x = area.center().x;
        let root = layout.shoulder(area.min.x, area.max.x);
        let (from, to) = if above {
            (area.max.y, root)
        } else {
            (layout.sheet.y - root, area.min.y)
        };
        page.spawn(stroke(
            Vec2::new(x, from),
            Vec2::new(x, to),
            1.0,
            TEXT.with_alpha(0.5),
        ));
    }
    let shown = if outside { area } else { area.inflate(-1.0) };
    let mut part = page.spawn((
        PartBox {
            plan,
            module,
            outside,
        },
        Node {
            border: UiRect::all(px(if largest > 24.0 { 1.5 } else { 1.0 })),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            overflow: Overflow::clip(),
            ..place(shown)
        },
        BorderColor::all(TEXT.with_alpha(0.3)),
        BackgroundColor(Color::NONE),
    ));
    let size = shown.size().min_element().min(largest / 0.72) * 0.72;
    part.with_children(|part| {
        let inner = Vec2::new(shown.width(), shown.height());
        for (from, to) in [
            (Vec2::ZERO, inner),
            (Vec2::new(0.0, inner.y), Vec2::new(inner.x, 0.0)),
        ] {
            part.spawn((
                stroke(from, to, 1.2, HARM),
                PartCross { plan, module },
                Visibility::Hidden,
            ));
        }
        if seat != Seat::Fin {
            part.spawn((
                f.glyph(of_module(piece.kind), size, TEXT),
                PartInk { plan, module },
                Pickable::IGNORE,
            ));
        }
    });
    dress(&mut part, plan, piece);
}

impl PartInk {
    pub fn on(plan: Entity, module: usize) -> Self {
        Self { plan, module }
    }
}

/// Line around the hull, with the corners taken off.
fn outline(layout: &Layout) -> Vec<(Vec2, Vec2)> {
    let bevel = (layout.chip * 0.3).min(8.0);
    let mut hull: Vec<Rect> = layout.hull.iter().map(|stretch| stretch.area).collect();
    hull.sort_by(|a, b| a.min.x.total_cmp(&b.min.x));
    let mut top: Vec<Vec2> = Vec::new();
    for (index, area) in hull.iter().enumerate() {
        // Only the corners that stick out are cut.
        let cut = |other: Option<&Rect>| match other {
            Some(other) if other.min.y <= area.min.y => 0.0,
            _ => bevel.min(area.width() / 3.0),
        };
        let last = cut(index.checked_sub(1).and_then(|last| hull.get(last)));
        let next = cut(hull.get(index + 1));
        top.extend([
            Vec2::new(area.min.x, area.min.y + last),
            Vec2::new(area.min.x + last, area.min.y),
            Vec2::new(area.max.x - next, area.min.y),
            Vec2::new(area.max.x, area.min.y + next),
        ]);
    }
    let under = |point: &Vec2| Vec2::new(point.x, layout.sheet.y - point.y);
    let mut points = top.clone();
    points.extend(top.iter().rev().map(under));
    if let Some(first) = points.first().copied() {
        points.push(first);
    }
    let lines = points.windows(2).map(|pair| (pair[0], pair[1]));
    lines.filter(|(a, b)| a.distance(*b) > 0.3).collect()
}

pub fn paint(
    time: Res<Time>,
    plans: Query<Ref<Looks>>,
    mut boxes: Query<(Ref<PartBox>, &mut BackgroundColor, &mut BorderColor)>,
    mut pictures: Query<(Ref<PartInk>, &mut ImageNode)>,
    mut words: Query<(Ref<PartInk>, &mut TextColor)>,
    mut crosses: Query<(Ref<PartCross>, &mut Visibility)>,
) {
    let blink = (time.elapsed_secs() * 9.0).sin() * 0.5 + 0.5;
    let look = |plan: Entity, module: usize, fresh: bool| {
        let looks = plans.get(plan).ok()?;
        let look = *looks.0.get(module)?;
        (fresh || looks.is_changed() || look.fire).then_some(look)
    };
    for (part, mut fill, mut edge) in &mut boxes {
        let Some(look) = look(part.plan, part.module, part.is_added()) else {
            continue;
        };
        let [mut paint, mut rim, _] = tones(look.state, part.outside);
        if look.fire {
            paint = Color::srgb(1.0, 0.45, 0.1).with_alpha(0.45 + 0.5 * blink);
        }
        if look.picked {
            rim = Color::WHITE;
        }
        fill.set_if_neq(BackgroundColor(paint));
        edge.set_if_neq(BorderColor::all(rim));
    }
    for (ink, mut image) in &mut pictures {
        if let Some(look) = look(ink.plan, ink.module, ink.is_added()) {
            let [.., tint] = tones(look.state, false);
            if image.color != tint {
                image.color = tint;
            }
        }
    }
    for (ink, mut color) in &mut words {
        if let Some(look) = look(ink.plan, ink.module, ink.is_added()) {
            let [.., tint] = tones(look.state, false);
            color.set_if_neq(TextColor(tint));
        }
    }
    for (cross, mut visibility) in &mut crosses {
        if let Some(look) = look(cross.plan, cross.module, cross.is_added()) {
            visibility.set_if_neq(if look.state == ModuleState::Destroyed {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
}

/// Path of a shot over a plan, growing as it goes in.
#[derive(Component)]
pub struct Trace {
    from: Vec2,
    to: Vec2,
    thick: f32,
    /// Seconds since it started; below zero while it waits for the leg before it.
    age: f32,
    /// Stays until something else replaces it.
    kept: bool,
}

/// Seconds a leg takes to grow, and how long the path stays.
const GROW: f32 = 0.22;
const STAY: f32 = 3.2;

/// Draws a hit over a plan, in the place of the one before it.
pub fn trace(
    commands: &mut Commands,
    traces: &Query<(Entity, &ChildOf), With<Trace>>,
    plan: Entity,
    layout: &Layout,
    impact: &Impact,
    kept: bool,
) {
    for (entity, parent) in traces {
        if parent.parent() == plan {
            commands.entity(entity).despawn();
        }
    }
    let (from, to) = layout.path(impact);
    let mut legs = vec![(from, to)];
    if impact.outcome == Outcome::Ricochet {
        // It went off the plate the way a ball would.
        let way = to - from;
        let off = Vec2::new(way.x, -way.y) * 0.7;
        legs.push((to, (to + off).clamp(Vec2::ZERO, layout.sheet)));
    }
    let thick = if layout.chip > 24.0 { 4.0 } else { 2.4 };
    commands.entity(plan).with_children(|page| {
        for (index, (from, to)) in legs.into_iter().enumerate() {
            page.spawn((
                Trace {
                    from,
                    to,
                    thick,
                    age: -(index as f32) * GROW,
                    kept,
                },
                beam(from, from, thick),
                ZIndex(2),
                BackgroundColor(Color::NONE),
                Pickable::IGNORE,
            ));
        }
    });
}

pub fn grow_traces(
    mut commands: Commands,
    time: Res<Time>,
    game: Option<Res<super::game::Game>>,
    mut traces: Query<(
        Entity,
        &mut Trace,
        &mut Node,
        &mut UiTransform,
        &mut BackgroundColor,
    )>,
) {
    if game.is_some_and(|game| game.paused && !game.reported) {
        return;
    }
    for (entity, mut trace, mut node, mut turn, mut fill) in &mut traces {
        trace.age += time.delta_secs();
        if trace.age > STAY && !trace.kept {
            commands.entity(entity).despawn();
            continue;
        }
        let share = (trace.age / GROW).clamp(0.01, 1.0);
        (*node, *turn) = beam(trace.from, trace.from.lerp(trace.to, share), trace.thick);
        let light = if trace.age < 0.0 {
            0.0
        } else if trace.kept {
            1.0
        } else {
            ((STAY - trace.age) * 1.5).clamp(0.0, 1.0)
        };
        fill.set_if_neq(BackgroundColor(Color::WHITE.with_alpha(light)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::damage::Weapon;
    use crate::sim::spec::{ShipClass, spec};

    /// Every size a plan is drawn at.
    const SHEETS: [(Vec2, f32); 4] = [
        (Vec2::new(1440.0, 520.0), 44.0),
        (Vec2::new(1280.0, 400.0), 40.0),
        (Vec2::new(304.0, 120.0), 14.0),
        (Vec2::new(242.0, 120.0), 13.0),
    ];

    #[test]
    fn no_part_covers_another_on_any_ship() {
        for class in ShipClass::EVERY {
            for (sheet, chip) in SHEETS {
                for layout in [
                    Layout::of(spec(class), sheet, chip),
                    Layout::of(spec(class), sheet, chip).flip(),
                ] {
                    assert_eq!(layout.pieces.len(), spec(class).modules.len());
                    let whole = Rect::from_corners(Vec2::ZERO, sheet).inflate(0.6);
                    for (index, one) in layout.pieces.iter().enumerate() {
                        let area = one.area;
                        assert!(
                            whole.contains(area.min) && whole.contains(area.max),
                            "{class:?}: {:?} leaves the sheet at {area:?}",
                            one.kind
                        );
                        assert!(area.size().min_element() > 3.0, "{class:?}: {one:?}");
                        for other in &layout.pieces[index + 1..] {
                            let shared = area.intersect(other.area).size();
                            assert!(
                                shared.min_element() < 0.6,
                                "{class:?} at {sheet}: {:?} and {:?} share {shared}",
                                one.kind,
                                other.kind
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn turning_a_ship_around_changes_nothing_else() {
        for class in [ShipClass::Gibraltar, ShipClass::Tasman, ShipClass::Atla] {
            let sheet = Vec2::new(242.0, 120.0);
            let plain = Layout::of(spec(class), sheet, 13.0);
            let turned = Layout::of(spec(class), sheet, 13.0).flip();
            for step in 0..=24 {
                let x = sheet.x * step as f32 / 24.0;
                let gap = (plain.edge(x) - turned.edge(sheet.x - x)).abs();
                // On a bulkhead either side of it is right.
                let near = |stretch: &Stretch| {
                    (stretch.area.min.x - x).abs() < 0.1 || (stretch.area.max.x - x).abs() < 0.1
                };
                assert!(gap < 0.1 || plain.hull.iter().any(near), "{class:?} at {x}");
            }
        }
    }

    fn impact(entry: DVec3, dir: DVec3, modules: Vec<(usize, ModuleState)>) -> Impact {
        Impact {
            weapon: Weapon::Slug,
            outcome: Outcome::Penetrated,
            entry,
            normal: -dir,
            dir,
            exit: None,
            path_end: entry + dir * 5.0,
            spall: Vec::new(),
            modules,
            fatal: None,
            crew: Vec::new(),
        }
    }

    #[test]
    fn a_shot_is_drawn_from_the_side_it_came_from() {
        let ship = spec(ShipClass::Gibraltar);
        let bow = DVec3::new(0.0, 0.0, -ship.length / 2.0);
        for flipped in [false, true] {
            let mut layout = Layout::of(ship, Vec2::new(304.0, 120.0), 14.0);
            if flipped {
                layout = layout.flip();
            }
            let (from, to) = layout.path(&impact(bow, DVec3::Z, Vec::new()));
            assert_eq!(from.x < to.x, flipped, "from the bow: {from} to {to}");
            let (from, to) = layout.path(&impact(DVec3::Y * 4.0, DVec3::NEG_Y, Vec::new()));
            assert!(from.y < to.y, "from above: {from} to {to}");
        }
    }

    #[test]
    fn a_shot_ends_on_the_last_part_it_broke() {
        let ship = spec(ShipClass::Gibraltar);
        let layout = Layout::of(ship, Vec2::new(304.0, 120.0), 14.0);
        let bow = DVec3::new(0.0, 0.0, -ship.length / 2.0);
        let hit = impact(bow, DVec3::Z, vec![(1, ModuleState::Critical)]);
        let part = layout.pieces.iter().find(|piece| piece.module == 1);
        let (_, end) = layout.path(&hit);
        assert_eq!(Some(end), part.map(|piece| piece.area.center()));
    }
}
