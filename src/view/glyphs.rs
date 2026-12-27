//! Pictograms of the interface, drawn in code on a grid of 24 by 24 with one stroke weight.

use crate::campaign::{Refit, Stop};
use crate::sim::spec::{Branch, ModuleKind};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

const GRID: f32 = 24.0;
const PIXELS: usize = 96;
/// Half the width of a stroke, in grid units.
const HALF: f32 = 1.05;

enum Mark {
    /// Open or closed stroke through "x,y" points.
    Line(&'static str),
    /// Filled outline.
    Fill(&'static str),
    /// Takes out what was drawn before it.
    Cut(&'static str),
    Ring(f32, f32, f32),
    Dot(f32, f32, f32),
    /// Part of a circle, from one angle to another in degrees, clockwise from the right.
    Arc(f32, f32, f32, f32, f32),
}
use Mark::{Arc, Cut, Dot, Fill, Line, Ring};

macro_rules! glyphs {
    ($($name:ident = [$($mark:expr),+ $(,)?],)+) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Glyph { $($name,)+ }

        impl Glyph {
            pub const ALL: &'static [Self] = &[$(Self::$name,)+];

            fn marks(self) -> &'static [Mark] {
                match self { $(Self::$name => const { &[$($mark,)+] },)+ }
            }
        }
    };
}

glyphs! {
    // Moving around.
    Back = [Line("14,5 7,12 14,19"), Line("7,12 19,12")],
    Exit = [Line("11,4 4,4 4,20 11,20"), Line("9,12 20,12"), Line("15,7 20,12 15,17")],
    Check = [Line("4,13 10,18 20,6")],
    Lock = [Fill("5,11 19,11 19,21 5,21"), Arc(12.0, 11.0, 4.5, 180.0, 360.0), Cut("11,14 13,14 13,18 11,18")],
    Plus = [Line("12,5 12,19"), Line("5,12 19,12")],
    Minus = [Line("5,12 19,12")],
    Swap = [Line("4,8 19,8"), Line("15,4 19,8 15,12"), Line("20,16 5,16"), Line("9,12 5,16 9,20")],
    Copy = [Line("8,8 20,8 20,21 8,21 8,8"), Line("4,16 4,3 16,3")],
    // Frame of a ship nobody has made out yet.
    Contact = [Line("1.5,6 1.5,1.5 6,1.5"), Line("18,1.5 22.5,1.5 22.5,6"), Line("22.5,18 22.5,22.5 18,22.5"), Line("6,22.5 1.5,22.5 1.5,18"), Line("10.5,1.5 13.5,1.5"), Line("22.5,10.5 22.5,13.5"), Line("10.5,22.5 13.5,22.5"), Line("1.5,10.5 1.5,13.5")],
    // Frame of a ship we know.
    Bracket = [Line("1.2,7.5 1.2,1.2 7.5,1.2"), Line("16.5,1.2 22.8,1.2 22.8,7.5"), Line("22.8,16.5 22.8,22.8 16.5,22.8"), Line("7.5,22.8 1.2,22.8 1.2,16.5")],
    // Modes.
    Career = [Line("4,11 12,4 20,11"), Line("4,16 12,9 20,16"), Line("4,21 12,14 20,21")],
    Tree = [Fill("9,2 15,2 15,7 9,7"), Fill("2,17 8,17 8,22 2,22"), Fill("16,17 22,17 22,22 16,22"), Line("12,7 12,12"), Line("5,17 5,12 19,12 19,17")],
    Campaign = [Dot(4.0, 18.0, 2.6), Dot(11.0, 9.0, 2.6), Ring(19.0, 6.0, 2.8), Line("5.5,16 9.5,11"), Line("13.5,8.3 16,7.2"), Line("5,19 13,20 18,16")],
    Operations = [Ring(12.0, 12.0, 7.0), Line("12,1 12,8"), Line("12,16 12,23"), Line("1,12 8,12"), Line("16,12 23,12")],
    Survival = [Fill("12,2 21,6 20,14 12,22 4,14 3,6"), Cut("7,9.5 12,6 17,9.5 17,12 12,8.5 7,12"), Cut("7,14 12,10.5 17,14 17,16.5 12,13 7,16.5")],
    Custom = [Line("3,6 21,6"), Line("3,12 21,12"), Line("3,18 21,18"), Dot(8.0, 6.0, 2.8), Dot(16.0, 12.0, 2.8), Dot(10.0, 18.0, 2.8)],
    Online = [Dot(8.0, 7.0, 3.4), Dot(17.0, 8.0, 2.8), Fill("1.5,20 2.5,14.5 5,12.5 11,12.5 13.5,14.5 14.5,20"), Fill("16,20 15.2,14 16,12.8 20,12.8 22,14.5 22.7,20")],
    Training = [Ring(12.0, 12.0, 8.5), Dot(12.0, 12.0, 2.8), Line("12,12 12,3.5"), Line("12,12 4.6,16.2"), Line("12,12 19.4,16.2")],
    Settings = [Ring(12.0, 12.0, 6.0), Dot(12.0, 12.0, 1.8), Line("12,2 12,5"), Line("12,19 12,22"), Line("2,12 5,12"), Line("19,12 22,12"), Line("4.9,4.9 7,7"), Line("17,17 19.1,19.1"), Line("4.9,19.1 7,17"), Line("17,7 19.1,4.9")],
    // Lines of ships.
    Escort = [Line("12,2.5 20,5.5 19,14 12,21.5 5,14 4,5.5 12,2.5"), Fill("12,7 15.5,8.5 15,13 12,16.5 9,13 8.5,8.5")],
    Gunnery = [Fill("2,10 9,10 9,8 12,8 12,10.5 23,10.5 23,13.5 12,13.5 12,16 9,16 9,14 2,14"), Line("4,18 14,18")],
    Missiles = [Fill("7,3 9,7 9,16 11,20 3,20 5,16 5,7"), Fill("17,3 19,7 19,16 21,20 13,20 15,16 15,7")],
    Liner = [Fill("12,1 15.5,8 8.5,8"), Fill("5,8 8.5,15 1.5,15"), Fill("19,8 22.5,15 15.5,15"), Fill("12,14 15.5,21 8.5,21")],
    Assault = [Fill("12,2 22,13 17,13 12,7.5 7,13 2,13"), Fill("12,10.5 20,19.5 15.5,19.5 12,15.5 8.5,19.5 4,19.5")],
    Carrier = [Fill("1.5,13 22.5,13 19.5,19 4.5,19"), Fill("12,2 14,7 18.5,10 12,9 5.5,10 10,7")],
    // Weapons only some ships carry, and what flies from a hangar.
    Special = [Line("12,2 12,22"), Line("3.3,7 20.7,17"), Line("3.3,17 20.7,7"), Dot(12.0, 12.0, 3.4)],
    Hangar = [Line("2.5,20 2.5,9 12,3.5 21.5,9 21.5,20"), Fill("12,8 14,13 18,16 6,16 10,13"), Line("6,20 18,20")],
    Craft = [Fill("12,2 14.5,10 21.5,16.5 21.5,18.5 14,16.5 13.5,21 10.5,21 10,16.5 2.5,18.5 2.5,16.5 9.5,10")],
    Frangible = [Fill("2,9.5 9,9.5 11.5,12 9,14.5 2,14.5"), Dot(15.0, 7.0, 1.7), Dot(17.0, 12.0, 1.7), Dot(15.0, 17.0, 1.7), Dot(21.0, 9.0, 1.5), Dot(21.0, 15.0, 1.5)],
    // Operations and stops of the campaign.
    Crate = [Line("4,7 12,3 20,7 20,17 12,21 4,17 4,7"), Line("4,7 12,11 20,7"), Line("12,11 12,21")],
    Convoy = [Fill("1.5,9 8,9 8,16 1.5,16"), Fill("9.5,9 16,9 16,16 9.5,16"), Fill("17.5,9 20.5,9 23,12.5 20.5,16 17.5,16"), Line("3,20 21,20")],
    Station = [Ring(12.0, 12.0, 8.5), Fill("9,9 15,9 15,15 9,15"), Line("12,3.5 12,9"), Line("12,15 12,20.5"), Line("3.5,12 9,12"), Line("15,12 20.5,12")],
    Escape = [Line("3,21 14,10"), Line("8,4 20,4 20,16"), Line("14,10 20,4"), Line("3,12 3,21 12,21")],
    Clock = [Ring(12.0, 12.0, 8.8), Line("12,6.5 12,12 16,14.5")],
    Rock = [Fill("8,3 16,2.5 21.5,8 21,16 14.5,21.5 6.5,20 2.5,13 4,7"), Cut("9,7 12,6.5 13,9 10.5,11 8,9.5"), Cut("14,13 17.5,12.5 17.5,16 14.5,17")],
    Flags = [Line("4,3 4,21"), Fill("4,3 11,5.5 4,8.5"), Line("11,7 11,21"), Fill("11,7 18,9.5 11,12.5"), Line("18,11 18,21"), Fill("18,11 23,13 18,15.5")],
    Giant = [Fill("1.5,10 6,6 18,6 22.5,10 22.5,14 18,18 6,18 1.5,14"), Cut("6,11 10,11 10,13 6,13"), Cut("14,11 18,11 18,13 14,13"), Line("9,3 15,3")],
    Lifebuoy = [Ring(12.0, 12.0, 9.0), Ring(12.0, 12.0, 4.0), Line("5.6,5.6 9.2,9.2"), Line("14.8,14.8 18.4,18.4"), Line("5.6,18.4 9.2,14.8"), Line("14.8,9.2 18.4,5.6")],
    Anchor = [Ring(12.0, 5.0, 2.3), Line("12,7.5 12,21"), Line("8,11 16,11"), Arc(12.0, 12.5, 8.5, 10.0, 170.0)],
    Signal = [Dot(12.0, 18.0, 2.4), Arc(12.0, 18.0, 7.0, 215.0, 325.0), Arc(12.0, 18.0, 12.5, 222.0, 318.0)],
    Gate = [Line("3,3 3,21"), Line("21,3 21,21"), Fill("3,8 21,8 21,14 3,14"), Cut("7,8 10,8 7,14 4,14"), Cut("13,8 16,8 13,14 10,14"), Cut("19,8 21,8 21,9 19,14 16,14")],
    // Work on the ship.
    Armor = [Line("5,3 19,3 19,14 12,21 5,14 5,3"), Line("12,3 12,20"), Line("5,10 19,10")],
    Reload = [Arc(12.0, 12.0, 8.0, 300.0, 580.0), Fill("12.5,1 18.5,4.8 12.5,8.6")],
    Thrusters = [Fill("12,1.5 16,7 8,7"), Fill("12,22.5 16,17 8,17"), Fill("1.5,12 7,8 7,16"), Fill("22.5,12 17,8 17,16"), Dot(12.0, 12.0, 2.2)],
    Drive = [Fill("7,2 17,2 15,7 19,12 5,12 9,7"), Fill("8,14 16,14 12,23")],
    Wrench = [Line("5,19 14,10"), Arc(16.5, 7.5, 4.2, 0.0, 270.0), Dot(5.0, 19.0, 2.2)],
    // Inside the ship.
    Bridge = [Fill("3,8 21,8 18,16 6,16"), Cut("6.5,10 11,10 11,13 7.5,13"), Cut("13,10 17.5,10 16.5,13 13,13"), Line("8,20 16,20")],
    Quarters = [Fill("12,21 3,12 3,7 6,4 9.5,4 12,7 14.5,4 18,4 21,7 21,12")],
    Reactor = [Dot(12.0, 12.0, 2.6), Fill("8,4.5 16,4.5 14,8.5 10,8.5"), Fill("4,17.2 7.5,18.6 9.3,15 7.2,12.3 3,11.5"), Fill("20,17.2 16.5,18.6 14.7,15 16.8,12.3 21,11.5")],
    Tank = [Fill("8,3 16,3 19,7 19,17 16,21 8,21 5,17 5,7"), Cut("8,8 16,8 16,10 8,10"), Cut("8,14 16,14 16,16 8,16")],
    Sensors = [Arc(9.0, 9.0, 8.0, 45.0, 225.0), Line("14.7,14.7 3.3,3.3"), Line("9,9 17,5"), Dot(18.0, 4.5, 2.0), Line("8,17 6,22 13,22")],
    Tube = [Line("4,3 4,21 20,21 20,3"), Fill("12,3 15,8 15,17 9,17 9,8")],
    Turret = [Fill("5,13 19,13 21,20 3,20"), Line("9,13 9,3"), Line("15,13 15,3"), Line("12,13 12,6")],
    Railgun = [Line("2,9 22,9"), Line("2,15 22,15"), Fill("4,6 7,6 7,18 4,18"), Fill("10,6 13,6 13,18 10,18"), Dot(18.0, 12.0, 1.6)],
    Radiator = [Fill("3,4 6,4 6,20 3,20"), Fill("8,4 11,4 11,20 8,20"), Fill("13,4 16,4 16,20 13,20"), Fill("18,4 21,4 21,20 18,20")],
    Decoy = [Dot(12.0, 12.0, 2.8), Line("12,1.5 12,6"), Line("12,18 12,22.5"), Line("1.5,12 6,12"), Line("18,12 22.5,12"), Line("5.5,5.5 7.5,7.5"), Line("16.5,16.5 18.5,18.5"), Line("5.5,18.5 7.5,16.5"), Line("16.5,7.5 18.5,5.5")],
    Cabin = [Ring(12.0, 12.0, 9.0), Fill("6,9 9,7 15,7 18,9 18,13 15,15.5 9,15.5 6,13")],
    // Readings.
    Power = [Fill("13.5,1.5 5,13.5 11,13.5 9.5,22.5 19,9.5 12.5,9.5")],
    Jammer = [Dot(12.0, 12.0, 2.6), Arc(12.0, 12.0, 6.5, 300.0, 420.0), Arc(12.0, 12.0, 6.5, 120.0, 240.0), Arc(12.0, 12.0, 10.6, 305.0, 415.0), Arc(12.0, 12.0, 10.6, 125.0, 235.0)],
    Tender = [Line("4,21 4,3 20,3"), Line("4,9 10,3"), Line("16,3 16,9"), Fill("11,10 21,10 21,20 11,20"), Cut("15,12 17,12 17,18 15,18"), Cut("13,14 19,14 19,16 13,16")],
    Interceptor = [Fill("12,1.5 14.5,6 14.5,15 18.5,20.5 5.5,20.5 9.5,15 9.5,6")],
    Phantom = [Line("12,2 14.5,10 21.5,17 14,16.5 12,21 10,16.5 2.5,17 9.5,10 12,2"), Dot(12.0, 13.0, 1.8)],
    Crew = [Dot(12.0, 6.5, 4.2), Fill("3.5,21.5 5,15 8.5,12.5 15.5,12.5 19,15 20.5,21.5")],
    Heat = [Dot(12.0, 18.0, 4.0), Fill("10,3 14,3 14,18 10,18"), Line("17,5 20,5"), Line("17,9 20,9"), Line("17,13 20,13")],
    Fuel = [Fill("12,2 18.5,12 18.5,16 15.5,20.5 12,21.5 8.5,20.5 5.5,16 5.5,12"), Cut("8,14 10,14 11.5,18 9.5,17.5")],
    Strain = [Line("5,3 19,3"), Fill("10,5 14,5 14,13 19,13 12,21 5,13 10,13")],
    Pressure = [Arc(12.0, 14.0, 9.0, 160.0, 380.0), Line("12,14 17,8"), Dot(12.0, 14.0, 2.2)],
    Speed = [Line("4,5 11,12 4,19"), Line("13,5 20,12 13,19")],
    Range = [Line("2,12 22,12"), Line("6,8 2,12 6,16"), Line("18,8 22,12 18,16")],
    Pierce = [Fill("14,3 18,3 18,21 14,21"), Line("1,12 23,12"), Line("19,8.5 23,12 19,15.5")],
    Ammo = [Fill("3,9 5,4 7,9 7,20 3,20"), Fill("10,9 12,4 14,9 14,20 10,20"), Fill("17,9 19,4 21,9 21,20 17,20")],
    Length = [Line("3,6 3,18"), Line("21,6 21,18"), Line("3,12 21,12")],
    Research = [Line("9,3 15,3"), Line("10,3 10,10 4,20 20,20 14,10 14,3"), Fill("7.5,15 16.5,15 20,20.5 4,20.5")],
    Trophy = [Fill("6,3 18,3 17,11 14,14 14,18 17,21 7,21 10,18 10,14 7,11"), Line("6,5 2.5,5 3.5,10 7,10"), Line("18,5 21.5,5 20.5,10 17,10")],
    Hunter = [Line("1.5,12 7,6 17,6 22.5,12 17,18 7,18 1.5,12"), Dot(12.0, 12.0, 3.2)],
    Fire = [Fill("12,1.5 18,9 19.5,15 16,21 12,22.5 8,21 4.5,15 7,10 9,12"), Cut("12,13 14.5,17 12,20 9.5,17")],
    Skull = [Fill("4,10 6,4.5 12,2 18,4.5 20,10 19,15 16,16.5 16,21 8,21 8,16.5 5,15"), Cut("7,9 10.5,9 10.5,12.5 7,12.5"), Cut("13.5,9 17,9 17,12.5 13.5,12.5")],
    Home = [Fill("12,2 23,12 19,12 19,21 14,21 14,15 10,15 10,21 5,21 5,12 1,12")],
    Follow = [Fill("12,2 17,9 7,9"), Fill("5,12 9,18 1,18"), Fill("19,12 23,18 15,18")],
}

fn points(path: &str) -> Vec<Vec2> {
    path.split(' ')
        .filter_map(|pair| {
            let (x, y) = pair.split_once(',')?;
            Some(Vec2::new(x.parse().ok()?, y.parse().ok()?))
        })
        .collect()
}

fn to_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let along = b - a;
    let t = ((p - a).dot(along) / along.length_squared().max(1e-6)).clamp(0.0, 1.0);
    p.distance(a + along * t)
}

/// Signed distance to a polygon, negative inside.
fn to_shape(p: Vec2, shape: &[Vec2]) -> f32 {
    let mut inside = false;
    let mut nearest = f32::INFINITY;
    for (index, &a) in shape.iter().enumerate() {
        let b = shape[(index + 1) % shape.len()];
        nearest = nearest.min(to_segment(p, a, b));
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
    }
    if inside { -nearest } else { nearest }
}

/// A mark with its path already read.
enum Drawn {
    Stroke(Vec<Vec2>),
    Fill(Vec<Vec2>),
    Cut(Vec<Vec2>),
    Dot(Vec2, f32),
}

impl Drawn {
    fn from(mark: &Mark) -> Self {
        let arc = |x: f32, y: f32, radius: f32, from: f32, to: f32| {
            let steps = 40;
            let point = |step| {
                let turn = from + (to - from) * step as f32 / steps as f32;
                Vec2::new(x, y) + Vec2::from_angle(turn.to_radians()) * radius
            };
            Self::Stroke((0..=steps).map(point).collect())
        };
        match *mark {
            Line(path) => Self::Stroke(points(path)),
            Fill(path) => Self::Fill(points(path)),
            Cut(path) => Self::Cut(points(path)),
            Ring(x, y, radius) => arc(x, y, radius, 0.0, 360.0),
            Dot(x, y, radius) => Self::Dot(Vec2::new(x, y), radius),
            Arc(x, y, radius, from, to) => arc(x, y, radius, from, to),
        }
    }

    fn distance(&self, p: Vec2) -> f32 {
        match self {
            Self::Stroke(path) => {
                path.windows(2)
                    .map(|pair| to_segment(p, pair[0], pair[1]))
                    .fold(f32::INFINITY, f32::min)
                    - HALF
            }
            Self::Fill(shape) | Self::Cut(shape) => to_shape(p, shape),
            Self::Dot(center, radius) => p.distance(*center) - radius,
        }
    }
}

/// White pictogram on nothing, tinted by whoever shows it.
pub fn draw(glyph: Glyph) -> Image {
    let marks: Vec<Drawn> = glyph.marks().iter().map(Drawn::from).collect();
    let scale = PIXELS as f32 / GRID;
    let mut data = Vec::with_capacity(PIXELS * PIXELS * 4);
    for y in 0..PIXELS {
        for x in 0..PIXELS {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / scale;
            let mut cover = 0.0f32;
            for mark in &marks {
                let ink = (0.5 - mark.distance(p) * scale).clamp(0.0, 1.0);
                cover = match mark {
                    Drawn::Cut(_) => cover.min(1.0 - ink),
                    _ => cover.max(ink),
                };
            }
            data.extend([255, 255, 255, (cover * 255.0) as u8]);
        }
    }
    super::textures::with_mips(data, PIXELS, PIXELS, TextureFormat::Rgba8UnormSrgb)
}

pub fn of_branch(branch: Branch) -> Glyph {
    match branch {
        Branch::Escort => Glyph::Escort,
        Branch::Gunnery => Glyph::Gunnery,
        Branch::Missiles => Glyph::Missiles,
        Branch::Line => Glyph::Liner,
        Branch::Assault => Glyph::Assault,
        Branch::Carrier => Glyph::Carrier,
        Branch::Watch => Glyph::Jammer,
        Branch::Support => Glyph::Tender,
    }
}

/// In the order of `OPERATIONS`.
pub const OPERATIONS: [Glyph; 12] = [
    Glyph::Crate,
    Glyph::Convoy,
    Glyph::Station,
    Glyph::Escape,
    Glyph::Clock,
    Glyph::Rock,
    Glyph::Flags,
    Glyph::Giant,
    Glyph::Fuel,
    Glyph::Quarters,
    Glyph::Hangar,
    Glyph::Reactor,
];

/// In the order of `LESSONS`.
pub const LESSONS: [Glyph; 5] = [
    Glyph::Training,
    Glyph::Railgun,
    Glyph::Missiles,
    Glyph::Wrench,
    Glyph::Follow,
];

pub fn of_stop(stop: Stop) -> Glyph {
    match stop {
        Stop::Patrol => Glyph::Operations,
        Stop::Prize => Glyph::Crate,
        Stop::Rescue => Glyph::Lifebuoy,
        Stop::Port => Glyph::Anchor,
        Stop::Signal => Glyph::Signal,
        Stop::Gate => Glyph::Gate,
    }
}

pub fn of_refit(refit: Refit) -> Glyph {
    match refit {
        Refit::Armor => Glyph::Armor,
        Refit::Loader => Glyph::Reload,
        Refit::Thrusters => Glyph::Thrusters,
        Refit::Magazine => Glyph::Ammo,
        Refit::Drive => Glyph::Drive,
        Refit::Workshop => Glyph::Wrench,
    }
}

pub fn of_module(kind: ModuleKind) -> Glyph {
    match kind {
        ModuleKind::Bridge => Glyph::Bridge,
        ModuleKind::Engineering => Glyph::Wrench,
        ModuleKind::Quarters => Glyph::Quarters,
        ModuleKind::Reactor => Glyph::Reactor,
        ModuleKind::Drive => Glyph::Drive,
        ModuleKind::Tank => Glyph::Tank,
        ModuleKind::Magazine => Glyph::Ammo,
        ModuleKind::Sensors => Glyph::Sensors,
        ModuleKind::Thrusters => Glyph::Thrusters,
        ModuleKind::Radiator => Glyph::Radiator,
        ModuleKind::Pdc => Glyph::Turret,
        ModuleKind::Railgun => Glyph::Railgun,
        ModuleKind::Tube => Glyph::Tube,
        ModuleKind::Special => Glyph::Special,
        ModuleKind::Hangar => Glyph::Hangar,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_path_is_readable_and_inside_the_grid() {
        for glyph in Glyph::ALL {
            for mark in glyph.marks() {
                let (Line(path) | Fill(path) | Cut(path)) = mark else {
                    continue;
                };
                let read = points(path);
                assert_eq!(read.len(), path.split(' ').count(), "{glyph:?}");
                assert!(read.len() >= 2, "{glyph:?}");
                assert!(
                    read.iter()
                        .all(|p| p.cmpge(Vec2::ZERO).all() && p.cmple(Vec2::splat(GRID)).all()),
                    "{glyph:?}"
                );
            }
        }
    }
}
