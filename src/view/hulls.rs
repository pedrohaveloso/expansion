//! Ship models. Each faction has its own construction logic; dimensions follow the module
//! layout in `sim::spec`, so what you see is what gets hit.

pub mod arsenal;
mod decks;
mod earth;
mod flush;
mod giants;
mod kit;
mod mooring;
mod saturn;
mod signature;
mod train;
pub mod trim;
mod venus;
mod yards;

use super::meshes::{Builder, Bvh, Paint, Ring, regular};
use super::noise::hash;
use crate::sim::math::Box3;
use crate::sim::spec::{Faction, HullVolume, ModuleKind, ShipClass, ShipSpec, spec};
use bevy::prelude::*;
use kit::Kit;
use mooring::moor;
use serde::{Deserialize, Serialize};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Skin {
    /// Painted armour plating.
    Hull,
    /// Bare machinery.
    Machinery,
    /// Lamps and windows.
    Glow,
}

impl Skin {
    pub const ALL: [Self; 3] = [Self::Hull, Self::Machinery, Self::Glow];
}

/// Meshes of one hull section; sections drift apart when the ship breaks up.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Section {
    pub hull: Builder,
    pub machinery: Builder,
    pub glow: Builder,
}

impl Section {
    fn new() -> Self {
        Self {
            hull: Builder::new(),
            machinery: Builder::new(),
            glow: Builder::new(),
        }
    }

    pub fn mesh(&self, skin: Skin) -> &Builder {
        match skin {
            Skin::Hull => &self.hull,
            Skin::Machinery => &self.machinery,
            Skin::Glow => &self.glow,
        }
    }

    fn at(&mut self, transform: Transform, build: impl FnOnce(&mut Self)) {
        let mut inner = Self::new();
        std::mem::swap(self, &mut inner);
        // Every builder shares the frame, so nest them one inside the other.
        let Self {
            hull,
            machinery,
            glow,
        } = &mut inner;
        hull.at(transform, |hull| {
            machinery.at(transform, |machinery| {
                glow.at(transform, |glow| {
                    let mut section = Self {
                        hull: std::mem::take(hull),
                        machinery: std::mem::take(machinery),
                        glow: std::mem::take(glow),
                    };
                    build(&mut section);
                    *hull = section.hull;
                    *machinery = section.machinery;
                    *glow = section.glow;
                });
            });
        });
        *self = inner;
    }
}

pub struct Flag {
    pub transform: Transform,
    pub size: Vec2,
}

pub struct ShipModel {
    /// Bow, middle, stern.
    pub sections: [Section; 3],
    pub flags: Vec<Flag>,
    /// Exit plane of each drive bell and its radius.
    pub nozzles: Vec<(Vec3, f32)>,
    pub surface: Arc<Bvh>,
}

struct Colors {
    main: Paint,
    second: Paint,
    accent: Paint,
    dark: Paint,
    metal: Paint,
}

/// What the hull of a ship is painted like: its class and the coat it wears.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Coat {
    pub class: ShipClass,
    pub paint: u8,
}

impl Coat {
    pub fn of(ship: &ShipSpec) -> Self {
        Self {
            class: ship.class,
            paint: ship.fit.paint,
        }
    }

    /// As it leaves the yard.
    pub fn plain(class: ShipClass) -> Self {
        Self { class, paint: 0 }
    }
}

/// Letters that read on the main colour of a coat.
pub fn lettering_paint(coat: Coat) -> Paint {
    let paint = coated(coat.class.faction(), coat.paint);
    let bright = paint.main.iter().sum::<f32>() / 3.0;
    if bright > 0.22 {
        scaled(paint.dark, 0.5)
    } else {
        [0.72, 0.71, 0.66]
    }
}

/// Main, second and accent colours of a coat, for a sample of it.
pub fn swatch(faction: Faction, paint: u8) -> [Paint; 3] {
    let paint = coated(faction, paint);
    [paint.main, paint.second, paint.accent]
}

/// Colours of a nation in one of its coats. The first is `colors`; the others keep its bare
/// metal and change everything that comes out of a can.
fn coated(faction: Faction, paint: u8) -> Colors {
    let plain = colors(faction);
    let [main, second, accent] = match (faction, paint) {
        // Winter patrol, night watch and dress parade.
        (Faction::Earth, 1) => [[0.80, 0.83, 0.85], [0.16, 0.40, 0.56], [0.82, 0.24, 0.05]],
        (Faction::Earth, 2) => [[0.075, 0.088, 0.11], [0.17, 0.20, 0.24], [0.62, 0.64, 0.66]],
        (Faction::Earth, 3) => [[0.055, 0.12, 0.27], [0.74, 0.75, 0.76], [0.80, 0.56, 0.12]],
        // Cloud deck, obsidian and the red of the Committee.
        (Faction::Venus, 1) => [[0.44, 0.44, 0.43], [0.20, 0.21, 0.23], [0.72, 0.62, 0.38]],
        (Faction::Venus, 2) => [
            [0.045, 0.040, 0.045],
            [0.13, 0.035, 0.05],
            [0.74, 0.48, 0.14],
        ],
        (Faction::Venus, 3) => [[0.40, 0.035, 0.04], [0.09, 0.02, 0.025], [0.78, 0.68, 0.50]],
        // Ring ice, rust and coal.
        (Faction::Saturn, 1) => [[0.60, 0.66, 0.63], [0.08, 0.34, 0.33], [0.42, 0.48, 0.47]],
        (Faction::Saturn, 2) => [[0.36, 0.11, 0.045], [0.24, 0.22, 0.20], [0.58, 0.36, 0.12]],
        (Faction::Saturn, 3) => [
            [0.085, 0.080, 0.075],
            [0.55, 0.40, 0.05],
            [0.20, 0.19, 0.18],
        ],
        _ => return plain,
    };
    Colors {
        main,
        second,
        accent,
        ..plain
    }
}

fn colors(faction: Faction) -> Colors {
    match faction {
        Faction::Earth => Colors {
            main: [0.66, 0.69, 0.73],
            second: [0.07, 0.13, 0.27],
            accent: [0.72, 0.46, 0.09],
            dark: [0.16, 0.18, 0.21],
            metal: [0.42, 0.44, 0.47],
        },
        Faction::Venus => Colors {
            main: [0.74, 0.66, 0.53],
            second: [0.26, 0.05, 0.07],
            accent: [0.80, 0.37, 0.06],
            dark: [0.10, 0.09, 0.10],
            metal: [0.46, 0.40, 0.33],
        },
        Faction::Saturn => Colors {
            main: [0.52, 0.34, 0.13],
            second: [0.09, 0.30, 0.29],
            accent: [0.62, 0.58, 0.50],
            dark: [0.14, 0.13, 0.12],
            metal: [0.36, 0.33, 0.30],
        },
    }
}

const LAMP_WARM: Paint = [5.0, 3.4, 1.7];
const LAMP_COLD: Paint = [2.6, 3.6, 5.0];
const LAMP_RED: Paint = [9.0, 0.5, 0.3];
const LAMP_GREEN: Paint = [0.4, 7.0, 1.6];

pub fn model(coat: Coat) -> ShipModel {
    let mut model = assemble_with(coat, true);
    if !flush::separate(&mut model.sections) {
        warn!("{:?} may flicker", coat.class);
    }
    for section in &mut model.sections {
        model.surface.bake_occlusion(&mut section.hull);
        model.surface.bake_occlusion(&mut section.machinery);
    }
    model
}

/// The same in a coat of paint, for whoever takes it apart.
pub fn assemble_painted(coat: Coat) -> ShipModel {
    assemble_with(coat, true)
}

/// Geometry only; `model` adds the slower occlusion pass.
pub fn assemble(class: ShipClass) -> ShipModel {
    assemble_with(Coat::plain(class), true)
}

/// The same with or without the arms that hold loose parts.
fn assemble_with(coat: Coat, moored: bool) -> ShipModel {
    let class = coat.class;
    let ship = spec(class);
    let paint = coated(ship.faction, coat.paint);
    let mut kit = Kit::new(ship, &paint);
    match class {
        ShipClass::Dover => earth::dover(&mut kit),
        ShipClass::Celebes => giants::earth::celebes(&mut kit),
        ShipClass::Okhotsk => giants::earth::okhotsk(&mut kit),
        ShipClass::Beaufort => giants::earth::beaufort(&mut kit),
        ShipClass::Laptev => giants::earth::laptev(&mut kit),
        ShipClass::Arafura => giants::earth::arafura(&mut kit),
        ShipClass::Mirovia => giants::earth::mirovia(&mut kit),
        ShipClass::Levantine => giants::earth::levantine(&mut kit),
        ShipClass::Panthalassa => giants::earth::panthalassa(&mut kit),
        ShipClass::Amundsen => giants::earth::amundsen(&mut kit),
        ShipClass::Rheic => giants::earth::rheic(&mut kit),
        ShipClass::Biscay => giants::earth::biscay(&mut kit),
        ShipClass::Asteria => giants::venus::asteria(&mut kit),
        ShipClass::Penthesilea => giants::venus::penthesilea(&mut kit),
        ShipClass::Devana => giants::venus::devana(&mut kit),
        ShipClass::Parvati => giants::venus::parvati(&mut kit),
        ShipClass::Louhi => giants::venus::louhi(&mut kit),
        ShipClass::Tahmina => giants::venus::tahmina(&mut kit),
        ShipClass::Lachesis => giants::venus::lachesis(&mut kit),
        ShipClass::Atropos => giants::venus::atropos(&mut kit),
        ShipClass::Ulfrun => giants::venus::ulfrun(&mut kit),
        ShipClass::Nemesis => giants::venus::nemesis(&mut kit),
        ShipClass::Moira => giants::venus::moira(&mut kit),
        ShipClass::Aegaeon => giants::saturn::aegaeon(&mut kit),
        ShipClass::Eggther => giants::saturn::eggther(&mut kit),
        ShipClass::Geirrod => giants::saturn::geirrod(&mut kit),
        ShipClass::Thiazzi => giants::saturn::thiazzi(&mut kit),
        ShipClass::Beli => giants::saturn::beli(&mut kit),
        ShipClass::Mundilfari => giants::saturn::mundilfari(&mut kit),
        ShipClass::Bebhionn => giants::saturn::bebhionn(&mut kit),
        ShipClass::Alvaldi => giants::saturn::alvaldi(&mut kit),
        ShipClass::Gridr => giants::saturn::gridr(&mut kit),
        ShipClass::Skrymir => giants::saturn::skrymir(&mut kit),
        ShipClass::Jarnsaxa => giants::saturn::jarnsaxa(&mut kit),
        ShipClass::Skagerrak => earth::skagerrak(&mut kit),
        ShipClass::Cook => earth::cook(&mut kit),
        ShipClass::Malacca => earth::malacca(&mut kit),
        ShipClass::Sunda => earth::sunda(&mut kit),
        ShipClass::Tasman => earth::tasman(&mut kit),
        ShipClass::Bass => earth::bass(&mut kit),
        ShipClass::Torres => earth::torres(&mut kit),
        ShipClass::Drake => earth::drake(&mut kit),
        ShipClass::Marmara => earth::marmara(&mut kit),
        ShipClass::Caspian => earth::caspian(&mut kit),
        ShipClass::Austral => earth::austral(&mut kit),
        ShipClass::Palk => earth::palk(&mut kit),
        ShipClass::Corinth => earth::corinth(&mut kit),
        ShipClass::Bahama => earth::bahama(&mut kit),
        ShipClass::Andaman => earth::andaman(&mut kit),
        ShipClass::Coral => earth::coral(&mut kit),
        ShipClass::Sargasso => earth::sargasso(&mut kit),
        ShipClass::Pacific => earth::pacific(&mut kit),
        ShipClass::Baltic => earth::baltic(&mut kit),
        ShipClass::Aegean => earth::aegean(&mut kit),
        ShipClass::Ionian => earth::ionian(&mut kit),
        ShipClass::Caribbean => earth::caribbean(&mut kit),
        ShipClass::Arctic => earth::arctic(&mut kit),
        ShipClass::Kiel => earth::kiel(&mut kit),
        ShipClass::Dardanelles => earth::dardanelles(&mut kit),
        ShipClass::Suez => earth::suez(&mut kit),
        ShipClass::Panama => earth::panama(&mut kit),
        ShipClass::Bengal => earth::bengal(&mut kit),
        ShipClass::Weddell => earth::weddell(&mut kit),
        ShipClass::Ross => earth::ross(&mut kit),
        ShipClass::Barents => earth::barents(&mut kit),
        ShipClass::Dali => venus::dali(&mut kit),
        ShipClass::Leda => venus::leda(&mut kit),
        ShipClass::Ushas => venus::ushas(&mut kit),
        ShipClass::Aino => venus::aino(&mut kit),
        ShipClass::Niobe => venus::niobe(&mut kit),
        ShipClass::Atalanta => venus::atalanta(&mut kit),
        ShipClass::Rusalka => venus::rusalka(&mut kit),
        ShipClass::Nokomis => venus::nokomis(&mut kit),
        ShipClass::Diana => venus::diana(&mut kit),
        ShipClass::Latona => venus::latona(&mut kit),
        ShipClass::Sekhmet => venus::sekhmet(&mut kit),
        ShipClass::Aphrodite => venus::aphrodite(&mut kit),
        ShipClass::Kali => venus::kali(&mut kit),
        ShipClass::Innini => venus::innini(&mut kit),
        ShipClass::Hecate => venus::hecate(&mut kit),
        ShipClass::Lavinia => venus::lavinia(&mut kit),
        ShipClass::Sedna => venus::sedna(&mut kit),
        ShipClass::Fortuna => venus::fortuna(&mut kit),
        ShipClass::Tellus => venus::tellus(&mut kit),
        ShipClass::Lada => venus::lada(&mut kit),
        ShipClass::Eistla => venus::eistla(&mut kit),
        ShipClass::Thetis => venus::thetis(&mut kit),
        ShipClass::Guinevere => venus::guinevere(&mut kit),
        ShipClass::Ovda => venus::ovda(&mut kit),
        ShipClass::Gula => venus::gula(&mut kit),
        ShipClass::Maat => venus::maat(&mut kit),
        ShipClass::Anat => venus::anat(&mut kit),
        ShipClass::Hathor => venus::hathor(&mut kit),
        ShipClass::Ozza => venus::ozza(&mut kit),
        ShipClass::Theia => venus::theia(&mut kit),
        ShipClass::Nike => venus::nike(&mut kit),
        ShipClass::Atla => venus::atla(&mut kit),
        ShipClass::Atlas => saturn::atlas(&mut kit),
        ShipClass::Telesto => saturn::telesto(&mut kit),
        ShipClass::Helene => saturn::helene(&mut kit),
        ShipClass::Polydeuces => saturn::polydeuces(&mut kit),
        ShipClass::Calypso => saturn::calypso(&mut kit),
        ShipClass::Janus => saturn::janus(&mut kit),
        ShipClass::Epimetheus => saturn::epimetheus(&mut kit),
        ShipClass::Methone => saturn::methone(&mut kit),
        ShipClass::Anthe => saturn::anthe(&mut kit),
        ShipClass::Pallene => saturn::pallene(&mut kit),
        ShipClass::Narvi => saturn::narvi(&mut kit),
        ShipClass::Kiviuq => saturn::kiviuq(&mut kit),
        ShipClass::Skathi => saturn::skathi(&mut kit),
        ShipClass::Fornjot => saturn::fornjot(&mut kit),
        ShipClass::Paaliaq => saturn::paaliaq(&mut kit),
        ShipClass::Tarvos => saturn::tarvos(&mut kit),
        ShipClass::Ymir => saturn::ymir(&mut kit),
        ShipClass::Fenrir => saturn::fenrir(&mut kit),
        ShipClass::Pandora => saturn::pandora(&mut kit),
        ShipClass::Albiorix => saturn::albiorix(&mut kit),
        ShipClass::Siarnaq => saturn::siarnaq(&mut kit),
        ShipClass::Erriapus => saturn::erriapus(&mut kit),
        ShipClass::Dione => saturn::dione(&mut kit),
        ShipClass::Ijiraq => saturn::ijiraq(&mut kit),
        ShipClass::Surtur => saturn::surtur(&mut kit),
        ShipClass::Loge => saturn::loge(&mut kit),
        ShipClass::Hati => saturn::hati(&mut kit),
        ShipClass::Skoll => saturn::skoll(&mut kit),
        ShipClass::Bestla => saturn::bestla(&mut kit),
        ShipClass::Bergelmir => saturn::bergelmir(&mut kit),
        ShipClass::Thrymr => saturn::thrymr(&mut kit),
        ShipClass::Aegir => saturn::aegir(&mut kit),
        ShipClass::Labrador => decks::labrador(&mut kit),
        ShipClass::Mediterranean => decks::mediterranean(&mut kit),
        ShipClass::Juno => decks::juno(&mut kit),
        ShipClass::Vesta => decks::vesta(&mut kit),
        ShipClass::Farbauti => decks::farbauti(&mut kit),
        ShipClass::Hyrrokkin => decks::hyrrokkin(&mut kit),
        ShipClass::Tyrrhenian => train::tyrrhenian(&mut kit),
        ShipClass::Hudson => train::hudson(&mut kit),
        ShipClass::Metis => train::metis(&mut kit),
        ShipClass::Hestia => train::hestia(&mut kit),
        ShipClass::Tarqeq => train::tarqeq(&mut kit),
        ShipClass::Suttung => train::suttung(&mut kit),
        ShipClass::Tanker => train::tanker(&mut kit),
        ShipClass::Liner => train::liner(&mut kit),
        ShipClass::Station => train::station(&mut kit),
        ShipClass::Petrel => decks::petrel(&mut kit),
        ShipClass::Harpy => decks::harpy(&mut kit),
        ShipClass::Tick => decks::tick(&mut kit),
        ShipClass::Swallow => decks::swallow(&mut kit),
        ShipClass::Sylph => decks::sylph(&mut kit),
        ShipClass::Hornet => decks::hornet(&mut kit),
        ShipClass::Albatross => decks::albatross(&mut kit),
        ShipClass::Erinys => decks::erinys(&mut kit),
        ShipClass::Beetle => decks::beetle(&mut kit),
        _ => return finish((class, moored), ship, &paint, classic(class, ship, &paint)),
    }
    let mut sections = [Section::new(), Section::new(), Section::new()];
    let flags = kit.done(&mut sections);
    finish((class, moored), ship, &paint, (sections, flags))
}

/// Classes drawn before the yards shared their tools.
fn classic(class: ShipClass, ship: &ShipSpec, paint: &Colors) -> ([Section; 3], Vec<Flag>) {
    let mut sections = [Section::new(), Section::new(), Section::new()];
    let flags = match class {
        ShipClass::Gibraltar | ShipClass::Adriatic | ShipClass::Atlantic => {
            earth(ship, paint, &mut sections)
        }
        ShipClass::Bosporus => bosporus(paint, &mut sections),
        ShipClass::Akna => akna(ship, paint, &mut sections),
        ShipClass::Artemis | ShipClass::Danu => venus(ship, paint, &mut sections),
        ShipClass::Ishtar => ishtar(ship, paint, &mut sections),
        ShipClass::Bering => yards::bering(ship, paint, &mut sections),
        ShipClass::Magellan => yards::magellan(ship, paint, &mut sections),
        ShipClass::Hormuz => yards::hormuz(ship, paint, &mut sections),
        ShipClass::Indian => yards::indian(ship, paint, &mut sections),
        ShipClass::Sif => yards::sif(ship, paint, &mut sections),
        ShipClass::Freyja => yards::freyja(ship, paint, &mut sections),
        ShipClass::Themis => yards::themis(ship, paint, &mut sections),
        ShipClass::Lakshmi => yards::lakshmi(ship, paint, &mut sections),
        ShipClass::Mimas => yards::mimas(ship, paint, &mut sections),
        ShipClass::Enceladus => yards::enceladus(ship, paint, &mut sections),
        _ => saturn(ship, paint, &mut sections),
    };
    if ship.faction == Faction::Saturn && class != ShipClass::Mimas {
        let mut kit = Kit::new(ship, paint);
        kit.s = std::mem::take(&mut sections[1]);
        kit.radiator_roots();
        kit.done(&mut sections);
    }
    (sections, flags)
}

/// Bells, turrets' seats and the other parts every ship has.
fn finish(
    (class, moored): (ShipClass, bool),
    ship: &ShipSpec,
    paint: &Colors,
    hull: ([Section; 3], Vec<Flag>),
) -> ShipModel {
    let (mut sections, flags) = hull;
    let mut nozzles = Vec::new();
    for module in ship.modules_of(ModuleKind::Drive) {
        let shape = ship.modules[module].shape;
        let (center, half) = (shape.center.as_vec3(), shape.half.as_vec3());
        // Bells reach a little into the hull so no gap shows around the throat.
        let (start, end) = (center.z - half.z * 1.15, center.z + half.z);
        let mouth = half.x * 1.08;
        sections[2].at(Transform::from_xyz(center.x, center.y, 0.0), |s| {
            drive_bell(s, start, end, mouth * 0.42, mouth, paint);
        });
        nozzles.push((center.truncate().extend(end), mouth));
        // Thrust frame between the hull and the bell, long enough for either to be short.
        sections[2]
            .machinery
            .at(Transform::from_xyz(center.x, center.y, 0.0), |b| {
                let r = half.x;
                b.lathe(
                    &[
                        (start - half.z * 1.1, r * 0.4),
                        (start - half.z * 0.9, r * 0.74),
                        (start + half.z * 0.12, r * 0.74),
                        (start + half.z * 0.26, r * 0.52),
                        (start + half.z * 0.26, 0.0),
                    ],
                    28,
                    |segment| {
                        if segment == 1 {
                            paint.dark
                        } else {
                            paint.metal
                        }
                    },
                );
            });
    }
    gangways(ship, paint, &mut sections[1]);
    barbettes(ship, paint, &mut sections[1]);
    fittings(ship, paint, &mut sections);
    let third = ship.length as f32 / 6.0;
    if moored {
        moor(class, &mut sections, paint, [-third, third]);
    }
    let surface = Arc::new(surface(&sections));
    ShipModel {
        sections,
        flags,
        nozzles,
        surface,
    }
}

/// What shots and shadows meet.
pub fn surface(sections: &[Section; 3]) -> Bvh {
    let solid = sections.iter();
    Bvh::build(solid.flat_map(|section| [&section.hull, &section.machinery]))
}

#[cfg(test)]
/// Radiators, which are drawn apart because they fold and glow.
fn panels(ship: &ShipSpec) -> Vec<Box3> {
    ship.modules_of(ModuleKind::Radiator)
        .map(|index| ship.modules[index].shape)
        .collect()
}

/// Pressurised tubes between the parts of a hull that stand apart, with a collar on each end.
fn gangways(ship: &ShipSpec, paint: &Colors, section: &mut Section) {
    for tube in ship.passages.tubes() {
        // Where a missile has to come out, the way through is behind the launcher, unseen.
        let bulk = Box3::new(tube.center, tube.half + 1.0);
        if ship
            .tubes
            .iter()
            .any(|mount| bulk.intersect(mount.position, mount.axis).is_some())
        {
            continue;
        }
        let (center, half) = (tube.center.as_vec3(), tube.half.as_vec3());
        let along = if half.x >= half.y && half.x >= half.z {
            Vec3::X
        } else if half.y >= half.z {
            Vec3::Y
        } else {
            Vec3::Z
        };
        section
            .hull
            .block(center, half, 0.3, scaled(paint.main, 0.82));
        let collar = half * (Vec3::ONE - along) * 1.16 + along * 0.3;
        for end in [-0.72f32, 0.0, 0.72] {
            let at = center + along * half * end;
            section.machinery.block(at, collar, 0.1, paint.dark);
        }
    }
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn scaled(paint: Paint, factor: f32) -> Paint {
    paint.map(|channel| channel * factor)
}

/// Transform whose local +Z points along `normal`, for parts that sit on a surface.
fn on_surface(position: Vec3, normal: Vec3) -> Transform {
    Transform::from_translation(position).with_rotation(Quat::from_rotation_arc(Vec3::Z, normal))
}

/// Repeatable random numbers for detailing.
struct Dice(u32, i32);

impl Dice {
    fn roll(&mut self) -> f32 {
        self.1 += 1;
        hash(self.1, self.1 >> 3, self.0)
    }

    fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.roll()
    }
}

/// Boxes, ducts and tanks scattered over a rectangle that faces local +Z.
fn greebles(
    s: &mut Section,
    size: Vec2,
    height: f32,
    count: usize,
    paint: &Colors,
    dice: &mut Dice,
) {
    for _ in 0..count {
        let half = Vec2::new(
            dice.range(0.05, 0.2) * size.x,
            dice.range(0.05, 0.2) * size.y,
        );
        let x = dice.range(-1.0, 1.0) * (size.x * 0.5 - half.x);
        let y = dice.range(-1.0, 1.0) * (size.y * 0.5 - half.y);
        let rise = dice.range(0.25, 1.0) * height;
        let shade = dice.range(0.6, 1.2);
        match dice.roll() {
            r if r < 0.5 => {
                let half = half.extend(rise * 0.5);
                s.machinery.block(
                    v(x, y, rise * 0.5),
                    half,
                    rise * 0.18,
                    scaled(paint.metal, shade),
                );
            }
            r if r < 0.72 => {
                let half = half.extend(rise * 0.35);
                s.hull.block(
                    v(x, y, rise * 0.35),
                    half,
                    rise * 0.12,
                    scaled(paint.main, shade),
                );
            }
            r if r < 0.88 => {
                let (from, to) = (
                    v(x - half.x * 2.0, y, rise * 0.4),
                    v(x + half.x * 2.0, y, rise * 0.4),
                );
                s.machinery
                    .pipe(from, to, rise * 0.3, 10, scaled(paint.metal, shade));
            }
            _ => {
                let radius = half.min_element().min(height * 1.4);
                s.machinery.at(Transform::from_xyz(x, y, 0.0), |b| {
                    b.lathe(
                        &[
                            (0.0, radius),
                            (rise * 0.7, radius),
                            (rise, radius * 0.6),
                            (rise, 0.0),
                        ],
                        14,
                        |_| scaled(paint.metal, shade),
                    );
                });
            }
        }
    }
}

/// Row of lit ports on a face that looks along local +Z, spread over local X.
fn windows(s: &mut Section, count: usize, pitch: f32, size: Vec2, lamp: Paint, dice: &mut Dice) {
    for index in 0..count {
        let x = (index as f32 - (count - 1) as f32 / 2.0) * pitch;
        s.machinery.block(
            v(x, 0.0, 0.0),
            v(size.x * 0.5 + 0.09, size.y * 0.5 + 0.09, 0.07),
            0.05,
            [0.1; 3],
        );
        if dice.roll() < 0.78 {
            let (w, h) = (size.x * 0.5, size.y * 0.5);
            let z = 0.075;
            s.glow.quad(
                [
                    v(x - w, -h, z),
                    v(x + w, -h, z),
                    v(x + w, h, z),
                    v(x - w, h, z),
                ],
                scaled(lamp, dice.range(0.35, 1.0)),
            );
        }
    }
}

/// Magnetic nozzle: a ribbed bell held by a cage. Ends at `z1`.
fn drive_bell(s: &mut Section, z0: f32, z1: f32, throat: f32, mouth: f32, paint: &Colors) {
    let length = z1 - z0;
    let curve = |t: f32| throat + (mouth - throat) * t.powf(0.6);
    let steps = 12;
    let mut outside = Vec::new();
    for step in 0..=steps {
        let t = step as f32 / steps as f32;
        outside.push((z0 + length * t, curve(t)));
    }
    let inside: Vec<_> = outside.iter().rev().map(|&(z, r)| (z, r * 0.94)).collect();
    s.machinery.lathe(&outside, 40, |segment| {
        scaled(paint.metal, 0.75 + 0.25 * (segment % 2) as f32)
    });
    s.machinery.lathe(&inside, 40, |_| [0.09, 0.08, 0.08]);
    let rim = [(z1, mouth), (z1, mouth * 0.94)];
    s.machinery.lathe(&rim, 40, |_| paint.metal);
    for coil in 0..5 {
        let t = 0.12 + coil as f32 * 0.2;
        let (z, radius) = (z0 + length * t, curve(t));
        let h = length * 0.035;
        s.machinery.lathe(
            &[
                (z - h, radius),
                (z - h, radius * 1.1),
                (z + h, radius * 1.1),
                (z + h, radius),
            ],
            40,
            |_| scaled(paint.accent, 0.55),
        );
    }
    for strut in 0..8 {
        let dir = Vec2::from_angle(strut as f32 * FRAC_PI_4);
        let points = [(0.0, 1.55), (0.45, 1.25), (0.92, 1.1)]
            .map(|(t, k)| (dir * curve(t) * k).extend(z0 + length * t));
        s.machinery
            .pipe(points[0], points[1], throat * 0.055, 8, paint.dark);
        s.machinery
            .pipe(points[1], points[2], throat * 0.055, 8, paint.dark);
    }
    // Throat, seen glowing when the drive is idle but hot.
    s.glow.lathe(
        &[
            (z0 + length * 0.08, throat * 1.05),
            (z0 + length * 0.05, 0.0),
        ],
        24,
        |_| [0.05, 0.09, 0.2],
    );
}

fn rcs_pod(s: &mut Section, position: Vec3, side: f32, size: f32, paint: &Colors) {
    s.at(
        Transform::from_translation(position).with_scale(Vec3::splat(size)),
        |s| {
            s.hull
                .block(Vec3::ZERO, v(0.55, 0.62, 0.9), 0.16, paint.second);
            s.machinery
                .block(v(-side * 0.5, 0.0, 0.0), v(0.3, 0.4, 0.6), 0.1, paint.metal);
            for (dir, reach) in pod_nozzles(side) {
                s.machinery.at(on_surface(dir * reach, dir), |b| {
                    b.lathe(&[(0.0, 0.13), (0.42, 0.3)], 14, |_| paint.metal);
                    b.lathe(&[(0.42, 0.27), (0.02, 0.1), (0.02, 0.0)], 14, |_| [0.05; 3]);
                });
            }
        },
    );
}

fn antenna(s: &mut Section, base: Vec3, height: f32, dish: f32, paint: &Colors) {
    let top = base + Vec3::Y * height;
    s.machinery.pipe(base, top, height * 0.035, 8, paint.metal);
    for (x, z, k) in [(0.12, 0.05, 1.3), (-0.09, 0.1, 1.05), (0.02, -0.14, 1.45)] {
        let foot = base + v(x, 0.0, z) * height;
        s.machinery.pipe(
            foot,
            foot + Vec3::Y * height * k,
            height * 0.012,
            6,
            paint.accent,
        );
    }
    let turn = Quat::from_rotation_x(-0.5) * Quat::from_rotation_arc(Vec3::Z, Vec3::NEG_Z);
    s.hull
        .at(Transform::from_translation(top).with_rotation(turn), |b| {
            let bowl: Vec<_> = (0..=6)
                .map(|i| {
                    let t = i as f32 / 6.0;
                    (dish * 0.45 * t * t, dish * t)
                })
                .collect();
            let back: Vec<_> = bowl.iter().map(|&(z, r)| (z - 0.05, r)).collect();
            b.lathe(&back, 28, |_| paint.main);
            let front: Vec<_> = bowl.iter().rev().copied().collect();
            b.lathe(&front, 28, |_| scaled(paint.main, 0.8));
            b.pipe(Vec3::ZERO, Vec3::Z * dish * 0.7, dish * 0.04, 8, paint.dark);
        });
}

fn nav_lamp(s: &mut Section, position: Vec3, lamp: Paint) {
    s.machinery
        .block(position, Vec3::splat(0.16), 0.04, [0.08; 3]);
    s.glow.sphere(
        position + position.normalize_or(Vec3::Y) * 0.16,
        0.12,
        6,
        |_| lamp,
    );
}

/// Torpedo door: dark ring with a recessed hatch, facing local +Z.
/// Everything seen from outside stands proud of the seat, which is often flush with a plate:
/// two faces in one plane flicker.
fn tube_mouth(s: &mut Section, radius: f32, paint: &Colors) {
    const RIM: f32 = 0.34;
    const FLOOR: f32 = 0.05;
    s.machinery.lathe(
        &[
            (-0.4, radius * 1.5),
            (RIM - 0.1, radius * 1.5),
            (RIM, radius * 1.35),
            (RIM, radius),
        ],
        28,
        |_| paint.metal,
    );
    s.machinery
        .lathe(&[(RIM, radius), (FLOOR, radius), (FLOOR, 0.0)], 28, |_| {
            [0.035; 3]
        });
    s.hull.at(Transform::from_xyz(0.0, 0.0, FLOOR + 0.02), |b| {
        b.lathe(
            &[(0.0, radius * 0.8), (0.08, radius * 0.7), (0.08, 0.0)],
            20,
            |_| paint.accent,
        );
    });
}

/// Size of thruster pods and launch tubes relative to a 66 m ship.
pub fn pod_scale(ship: &ShipSpec) -> f32 {
    (ship.length as f32 / 66.0).sqrt().clamp(0.75, 1.9)
}

/// Directions a thruster pod's nozzles face, and how far each sits from the pod's centre.
pub fn pod_nozzles(side: f32) -> [(Vec3, f32); 5] {
    [
        (Vec3::X * side, 0.55),
        (Vec3::Y, 0.55),
        (Vec3::NEG_Y, 0.55),
        (Vec3::Z, 0.9),
        (Vec3::NEG_Z, 0.9),
    ]
}

/// Drums that carry the turrets, from the deck below up to the ring they turn on.
fn barbettes(ship: &ShipSpec, paint: &Colors, s: &mut Section) {
    for mount in ship.railguns.iter().filter(|mount| mount.is_turret()) {
        let (pivot, up, scale) = (
            mount.position,
            mount.position.y.signum(),
            mount.scale as f32,
        );
        let deck = ship
            .hull
            .iter()
            .filter(|volume| {
                let offset = (pivot - volume.shape.center).abs();
                offset.x <= volume.shape.half.x && offset.z <= volume.shape.half.z
            })
            .map(|volume| volume.shape.center.y * up + volume.shape.half.y)
            .filter(|top| *top <= pivot.y * up)
            .fold(f64::NEG_INFINITY, f64::max);
        if !deck.is_finite() {
            continue;
        }
        let height = (pivot.y * up - deck) as f32 - 1.8 * scale;
        let base = pivot.as_vec3().with_y((deck * up) as f32);
        let r = 2.9 * scale;
        s.machinery.at(on_surface(base, Vec3::Y * up as f32), |b| {
            b.lathe(
                &[
                    (-1.6 * scale, r * 1.12),
                    (0.3 * scale, r * 1.12),
                    (0.5 * scale, r),
                    (height.max(0.5 * scale), r),
                    (height.max(0.5 * scale), 0.0),
                ],
                28,
                |segment| {
                    if segment == 2 {
                        paint.dark
                    } else {
                        paint.metal
                    }
                },
            );
        });
    }
}

/// Parts every ship has, placed from its spec.
fn fittings(ship: &ShipSpec, paint: &Colors, sections: &mut [Section; 3]) {
    let big = pod_scale(ship);
    let bounds = [-ship.length as f32 / 6.0, ship.length as f32 / 6.0];
    let pick = |z: f32| usize::from(z > bounds[0]) + usize::from(z > bounds[1]);
    for mount in &ship.pdcs {
        let position = mount.position.as_vec3();
        let place = on_surface(position, mount.axis.as_vec3());
        sections[pick(position.z)].at(place, |s| {
            s.hull.lathe(
                &[(-0.9, 1.9), (0.1, 1.75), (0.3, 1.45), (0.3, 0.0)],
                12,
                |segment| if segment == 0 { paint.main } else { paint.dark },
            );
            s.machinery
                .lathe(&[(0.3, 1.25), (0.55, 1.2), (0.55, 0.0)], 24, |_| {
                    paint.metal
                });
        });
    }
    for mount in ship.specials.iter().filter(|mount| mount.scale > 0.6) {
        // Pedestal from the ring down to the plating, and a little into it.
        let scale = mount.scale as f32;
        let position = mount.position.as_vec3();
        let place = on_surface(position, mount.axis.as_vec3());
        let hull = (0..40)
            .map(|step| f64::from(step) * 0.2)
            .find(|depth| {
                let at = mount.position - mount.axis * *depth;
                ship.hull.iter().any(|volume| {
                    let offset = (at - volume.shape.center).abs();
                    offset.cmple(volume.shape.half).all()
                })
            })
            .unwrap_or(1.0) as f32;
        let r = 1.5 * scale;
        sections[pick(position.z)].at(place, |s| {
            s.machinery.lathe(
                &[
                    (-hull - 1.0, r * 1.3),
                    (-hull + 0.2, r * 1.3),
                    (-hull + 0.4, r),
                    (0.1 * scale, r),
                    (0.35 * scale, r * 0.8),
                    (0.35 * scale, 0.0),
                ],
                24,
                |segment| match segment {
                    2 => paint.dark,
                    0 | 1 => paint.accent,
                    _ => paint.metal,
                },
            );
        });
    }
    for mount in &ship.tubes {
        let position = mount.position.as_vec3();
        let place = on_surface(position, mount.axis.as_vec3());
        let radius = 0.62 * big.min(1.35);
        sections[pick(position.z)].at(place, |s| {
            tube_mouth(s, radius, paint);
            // Casing back into the hull, for mouths that hang below it.
            s.machinery.pipe(
                Vec3::NEG_Z * 0.2,
                Vec3::NEG_Z * radius * 7.0,
                radius * 1.3,
                16,
                paint.dark,
            );
        });
    }
    for module in &ship.modules {
        let center = module.shape.center.as_vec3();
        let section = pick(center.z);
        if module.kind == ModuleKind::Thrusters {
            rcs_pod(
                &mut sections[section],
                center,
                center.x.signum(),
                big,
                paint,
            );
        } else if module.kind == ModuleKind::Sensors && module.shape.half.y > module.shape.half.x {
            let half = module.shape.half.as_vec3();
            let base = center - Vec3::Y * half.y;
            antenna(
                &mut sections[section],
                base,
                half.y * 1.5,
                half.y * 0.8,
                paint,
            );
        }
    }
}

fn side_flags(x: f32, y: f32, z: f32, width: f32) -> [Flag; 2] {
    [1.0f32, -1.0].map(|side| Flag {
        transform: Transform::from_xyz(side * x, y, z)
            .with_rotation(Quat::from_rotation_y(side * FRAC_PI_2)),
        size: Vec2::new(width, width / 1.5),
    })
}

/// Earth yards build outward from a spine: a spaced bow shield, an octagonal crew
/// section, four long tanks in a frame, and the reactor drum.
fn earth(ship: &ShipSpec, paint: &Colors, [bow, middle, stern]: &mut [Section; 3]) -> Vec<Flag> {
    let hull: Vec<_> = ship.hull.iter().map(|volume| volume.shape).collect();
    let (shield, neck, cluster, drum) = (hull[0], hull[1], hull[2], hull[3]);
    let ends = |shape: Box3| {
        let (c, h) = (shape.center.z as f32, shape.half.z as f32);
        (c - h, c + h)
    };
    let k = shield.half.x as f32 / 8.5;
    let octagon = 1.0 / (PI / 8.0).cos();
    let mut dice = Dice(ship.class.serial() + 5, 0);

    // Two spaced plates: the outer one breaks up incoming fragments.
    let (z0, z1) = ends(shield);
    let r = shield.half.x as f32 * octagon;
    let plate = z0 + (z1 - z0) * 0.42;
    bow.hull.loft(
        &[
            regular(z0, 8, r * 0.86),
            regular(z0 + 0.45 * k, 8, r),
            regular(plate, 8, r),
        ],
        |_, side| {
            if side % 4 == 1 {
                paint.accent
            } else {
                paint.second
            }
        },
    );
    let gap = plate + 0.5 * k;
    bow.machinery.loft(
        &[regular(plate, 8, r * 0.8), regular(gap, 8, r * 0.8)],
        |_, _| paint.dark,
    );
    bow.hull.loft(
        &[
            regular(gap, 8, r * 0.96),
            regular(z1 - 0.4 * k, 8, r * 0.96),
            regular(z1, 8, r * 0.8),
        ],
        |_, _| paint.main,
    );
    for side in 0..8 {
        // Triangular gussets carry the shield loads into the neck.
        let turn = Quat::from_rotation_z(side as f32 * FRAC_PI_4);
        bow.at(Transform::from_rotation(turn), |s| {
            let inner = neck.half.x as f32 * 0.98;
            let foot = z1 + 7.5 * k;
            let half = 0.24 * k;
            let profile = [v(inner, 0.0, z1), v(r * 0.84, 0.0, z1), v(inner, 0.0, foot)];
            for (side, order) in [(half, [0, 2, 1]), (-half, [0, 1, 2])] {
                s.hull.polygon(
                    &order.map(|i: usize| profile[i] + Vec3::Y * side),
                    paint.main,
                );
            }
            let edge = |p: Vec3, y: f32| p + Vec3::Y * y;
            s.hull.quad(
                [
                    edge(profile[1], -half),
                    edge(profile[1], half),
                    edge(profile[2], half),
                    edge(profile[2], -half),
                ],
                paint.accent,
            );
        });
    }

    // Crew section: octagonal drum with collars, windows and equipment bays.
    let (n0, n1) = ends(neck);
    let nr = neck.half.x as f32 * octagon;
    let split = n0 + (n1 - n0) * 0.55;
    let neck_paint = |segment: usize, side: usize| match segment {
        1 if side % 2 == 1 => paint.main,
        1 => scaled(paint.main, 0.82),
        _ => paint.second,
    };
    bow.hull.loft(
        &[
            regular(n0 - 0.5, 8, nr * 0.93),
            regular(n0 + 2.0 * k, 8, nr),
            regular(split, 8, nr),
        ],
        neck_paint,
    );
    middle.hull.loft(
        &[
            regular(split, 8, nr),
            regular(split + 0.8 * k, 8, nr * 0.95),
            regular(n1 - 1.2 * k, 8, nr * 0.95),
            regular(n1 + 1.5, 8, nr * 0.8),
        ],
        neck_paint,
    );
    for z in [n0 + 3.2 * k, split - 0.6 * k] {
        bow.machinery.loft(
            &[regular(z, 8, nr * 1.05), regular(z + 0.7 * k, 8, nr * 1.05)],
            |_, _| paint.metal,
        );
    }
    for side in 0..8 {
        let angle = side as f32 * FRAC_PI_4;
        let out = Vec2::from_angle(angle).extend(0.0);
        let apothem = neck.half.x as f32;
        let turn = Quat::from_mat3(&Mat3::from_cols(Vec3::Z, out.cross(Vec3::Z), out));
        let place = |z: f32, lift: f32| {
            Transform::from_translation(out * (apothem + lift) + Vec3::Z * z).with_rotation(turn)
        };
        let bay = split - n0 - 6.0 * k;
        if side % 2 == 1 {
            bow.at(place(n0 + 4.6 * k + bay * 0.5, 0.0), |s| {
                greebles(s, Vec2::new(bay, nr * 0.6), 0.7 * k, 9, paint, &mut dice);
            });
            middle.at(place(split + (n1 - split) * 0.55, -nr * 0.04), |s| {
                windows(s, 6, 1.0, Vec2::new(0.55, 0.3), LAMP_WARM, &mut dice);
            });
        } else {
            for row in [-0.9f32, 0.9] {
                middle.at(place(split + (n1 - split) * 0.5, -nr * 0.04), |s| {
                    s.at(Transform::from_xyz(0.0, row * k.sqrt(), 0.0), |s| {
                        windows(s, 5, 1.1, Vec2::new(0.5, 0.28), LAMP_WARM, &mut dice);
                    });
                });
            }
        }
    }

    // Tank cluster in an open frame around the spine.
    let (c0, c1) = ends(cluster);
    let spine = cluster.half.x as f32 * 0.42;
    middle.machinery.loft(
        &[regular(c0 - 1.0, 8, spine), regular(c1 + 0.5, 8, spine)],
        |_, _| paint.metal,
    );
    for module in ship.modules.iter().filter(|m| m.kind == ModuleKind::Tank) {
        let center = module.shape.center.as_vec3();
        let half = module.shape.half.as_vec3();
        let radius = half.x * 1.3;
        let body = half.z;
        middle.at(Transform::from_translation(center), |s| {
            let mut profile = Vec::new();
            for step in 0..=7 {
                let angle = step as f32 / 7.0 * FRAC_PI_2;
                profile.push((-body - radius * 0.55 * angle.cos(), radius * angle.sin()));
            }
            for step in 1..=5 {
                profile.push((-body + body * 2.0 * step as f32 / 5.0, radius));
            }
            for step in 1..=7 {
                let angle = step as f32 / 7.0 * FRAC_PI_2;
                profile.push((body + radius * 0.55 * angle.sin(), radius * angle.cos()));
            }
            s.hull.lathe(&profile, 32, |segment| match segment {
                8 => paint.second,
                10 => paint.accent,
                _ => paint.main,
            });
            for band in 0..4 {
                let z = -body + body * 2.0 * (band as f32 + 0.5) / 4.0;
                s.machinery.lathe(
                    &[
                        (z - 0.16 * k, radius),
                        (z - 0.16 * k, radius * 1.045),
                        (z + 0.16 * k, radius * 1.045),
                        (z + 0.16 * k, radius),
                    ],
                    32,
                    |_| paint.dark,
                );
                // Struts back to the spine.
                let inward = -center.truncate().normalize().extend(0.0);
                let reach = center.truncate().length() - spine * 0.8;
                s.machinery.pipe(
                    Vec3::Z * z,
                    Vec3::Z * z + inward * reach,
                    0.3 * k,
                    8,
                    paint.metal,
                );
            }
            // Feed line along the outer flank.
            let out = Vec2::from_angle(center.y.atan2(center.x) + 0.5).extend(0.0) * radius * 1.05;
            s.machinery.pipe(
                out - Vec3::Z * body,
                out + Vec3::Z * body,
                0.17 * k,
                8,
                paint.accent,
            );
        });
    }
    for z in [c0 + 0.5 * k, f32::midpoint(c0, c1), c1 - 0.5 * k] {
        for side in 0..4 {
            let turn = Quat::from_rotation_z(side as f32 * FRAC_PI_2);
            middle.at(Transform::from_rotation(turn), |s| {
                let reach = cluster.half.x as f32 * 0.98;
                s.hull.block(
                    v(reach, 0.0, z),
                    v(0.45 * k, reach * 0.36, 0.55 * k),
                    0.12 * k,
                    paint.second,
                );
                s.machinery.block(
                    v(reach * 0.65, 0.0, z),
                    v(reach * 0.36, 0.3 * k, 0.3 * k),
                    0.08,
                    paint.metal,
                );
            });
        }
    }

    // Reactor drum and drive.
    let (d0, d1) = ends(drum);
    let dr = drum.half.x as f32 * octagon;
    stern.hull.loft(
        &[
            regular(d0 - 1.2 * k, 8, dr * 0.82),
            regular(d0 + 0.6 * k, 8, dr),
            regular(d1 - 1.6 * k, 8, dr),
            regular(d1 + 0.6 * k, 8, dr * 0.74),
        ],
        |segment, side| match segment {
            1 if side % 2 == 0 => paint.main,
            1 => paint.second,
            _ => paint.dark,
        },
    );
    for side in 0..8 {
        let out = Vec2::from_angle(side as f32 * FRAC_PI_4).extend(0.0);
        let turn = Quat::from_mat3(&Mat3::from_cols(Vec3::Z, out.cross(Vec3::Z), out));
        let place =
            Transform::from_translation(out * drum.half.x as f32 + Vec3::Z * f32::midpoint(d0, d1))
                .with_rotation(turn);
        stern.at(place, |s| {
            let size = Vec2::new((d1 - d0) * 0.6, dr * 0.55);
            greebles(s, size, 0.6 * k, 8, paint, &mut dice);
        });
    }
    for (x, lamp) in [(1.0, LAMP_GREEN), (-1.0, LAMP_RED)] {
        nav_lamp(bow, v(x * r * 0.93, 0.0, z1 - 1.0 * k), lamp);
        nav_lamp(stern, v(x * dr * 0.94, 0.0, d1 - 2.0 * k), lamp);
    }
    let keel = &ship.railguns[0];
    if !keel.is_turret() {
        // Keel gun muzzle emerging through the shield.
        let muzzle = keel.position.as_vec3();
        bow.machinery.block(
            muzzle + Vec3::Z * 0.6,
            v(0.75, 0.75, 1.0),
            0.15,
            paint.metal,
        );
        bow.machinery
            .block(muzzle - Vec3::Z * 0.45, v(0.3, 0.3, 0.1), 0.02, [0.02; 3]);
    }
    let apothem = neck.half.x as f32 * 0.955;
    side_flags(apothem + 0.16, -nr * 0.02, n1 - 3.6 * k, 2.6 * k).into()
}

/// Hexagonal section with sharp chines on the beam, as wide as `w` and as tall as `h`.
fn blade(z: f32, w: f32, h: f32) -> Ring {
    let points = [
        (1.0, 0.0),
        (0.42, 1.0),
        (-0.42, 1.0),
        (-1.0, 0.0),
        (-0.42, -1.0),
        (0.42, -1.0),
    ]
    .map(|(x, y)| Vec2::new(x * w, y * h))
    .into();
    Ring { z, points }
}

/// Venus yards shape hulls like blades, a habit from building in a thick atmosphere:
/// chined facets, layered shoulder plates and a split keel gun.
fn venus(ship: &ShipSpec, paint: &Colors, [bow, middle, stern]: &mut [Section; 3]) -> Vec<Flag> {
    let k =
        ship.modules[0].shape.half.x as f32 / 2.8 * if ship.length > 100.0 { 1.187 } else { 1.0 };
    let mut dice = Dice(ship.class.serial() + 31, 0);
    let skin = |segment: usize, side: usize| match side {
        // Upper facets ivory, lower ones wine, with an amber band.
        _ if segment % 4 == 2 => paint.accent,
        0..=2 => paint.main,
        _ => paint.second,
    };
    bow.hull.loft(
        &[
            blade(-29.0 * k, 0.9 * k, 0.55 * k),
            blade(-24.0 * k, 2.1 * k, 1.35 * k),
            blade(-14.0 * k, 3.1 * k, 2.2 * k),
            blade(-13.4 * k, 3.1 * k, 2.2 * k),
            blade(-9.0 * k, 3.7 * k, 2.7 * k),
        ],
        skin,
    );
    middle.hull.loft(
        &[
            blade(-9.0 * k, 3.7 * k, 2.7 * k),
            blade(-1.0 * k, 5.0 * k, 3.3 * k),
            blade(6.0 * k, 5.6 * k, 3.6 * k),
        ],
        skin,
    );
    stern.hull.loft(
        &[
            blade(6.0 * k, 5.6 * k, 3.6 * k),
            blade(12.0 * k, 7.0 * k, 4.5 * k),
            blade(18.5 * k, 7.0 * k, 4.5 * k),
            blade(19.3 * k, 6.8 * k, 4.4 * k),
            blade(22.6 * k, 4.6 * k, 3.6 * k),
        ],
        skin,
    );

    // Layered shoulder plates stand off the hull along the chines.
    for side in [1.0f32, -1.0] {
        let plate = |section: &mut Section, z: [f32; 2], x: [f32; 2], tone: Paint| {
            for up in [1.0f32, -1.0] {
                let ring = |z: f32, x: f32, scale: f32| {
                    let thick = 0.32 * k * scale;
                    let (outer, inner) = (
                        Vec2::new(x, 0.1 * k),
                        Vec2::new(x * 0.62, x * 0.33 + 0.55 * k),
                    );
                    let lift = Vec2::new(0.45, 0.9) * thick;
                    let mut points = [outer, outer + lift, inner + lift, inner]
                        .map(|p| Vec2::new(p.x * side, p.y * up));
                    if side * up < 0.0 {
                        points.reverse();
                    }
                    Ring {
                        z,
                        points: points.into(),
                    }
                };
                section.hull.loft(
                    &[
                        ring(z[0] * k, x[0] * k, 0.3),
                        ring((z[0] + 0.8) * k, (x[0] + 0.12) * k, 1.0),
                        ring((z[1] - 0.5) * k, x[1] * k, 1.0),
                        ring(z[1] * k, x[1] * k * 0.99, 0.4),
                    ],
                    |segment, _| if segment == 2 { paint.accent } else { tone },
                );
            }
        };
        plate(bow, [-21.0, -12.0], [2.9, 3.7], paint.main);
        plate(middle, [-10.6, 0.4], [4.0, 5.4], scaled(paint.main, 0.92));
        plate(middle, [1.4, 7.4], [5.5, 6.2], paint.main);
        plate(stern, [10.2, 20.6], [7.3, 7.5], scaled(paint.main, 0.92));
        nav_lamp(
            stern,
            v(side * 7.75 * k, 0.0, 20.0 * k),
            if side > 0.0 { LAMP_GREEN } else { LAMP_RED },
        );
        for z in [-6.5f32, 3.4] {
            // Lit gallery under each shoulder plate.
            let place = Transform::from_xyz(
                side * 4.55 * k * (1.0 + (z + 6.5) * 0.018),
                -0.62 * k,
                z * k,
            )
            .with_rotation(Quat::from_rotation_y(side * FRAC_PI_2) * Quat::from_rotation_x(0.55));
            middle.at(place, |s| {
                windows(
                    s,
                    7,
                    0.75 * k.sqrt(),
                    Vec2::new(0.42, 0.2) * k.sqrt(),
                    LAMP_COLD,
                    &mut dice,
                );
            });
        }
    }

    keel_gun(bow, ship.railguns[0].position.as_vec3(), 17.0 * k, k, paint);

    // Dorsal and ventral machinery trenches.
    for (up, z, length) in [(1.0f32, -4.0, 8.0), (-1.0, 1.0, 9.0), (1.0, 5.0, 5.0)] {
        let height = if z > 3.0 { 3.55 } else { 3.05 };
        let section = &mut *middle;
        let turn = Quat::from_mat3(&Mat3::from_cols(Vec3::Z, Vec3::X * up, Vec3::Y * up));
        section.at(
            Transform::from_xyz(0.0, up * height * k, z * k).with_rotation(turn),
            |s| {
                greebles(
                    s,
                    Vec2::new(length * k, 3.0 * k),
                    0.65 * k,
                    16,
                    paint,
                    &mut dice,
                );
            },
        );
    }
    // Radiator roots.
    for up in [1.0f32, -1.0] {
        stern.hull.block(
            v(0.0, up * 4.7 * k, 13.0 * k),
            v(0.85 * k, 0.6 * k, 6.8 * k),
            0.3 * k,
            paint.second,
        );
        let turn = Quat::from_mat3(&Mat3::from_cols(Vec3::Z, Vec3::X * up, Vec3::Y * up));
        for x in [2.0f32, -2.0] {
            stern.at(
                Transform::from_xyz(x * k, up * 4.42 * k, 15.0 * k).with_rotation(turn),
                |s| {
                    greebles(s, Vec2::new(6.5 * k, 1.6 * k), 0.5 * k, 8, paint, &mut dice);
                },
            );
        }
    }

    stern.machinery.lathe(
        &[(21.8 * k, 3.4 * k), (23.4 * k, 3.1 * k), (23.4 * k, 0.0)],
        32,
        |_| paint.dark,
    );
    [1.0f32, -1.0]
        .map(|side| Flag {
            transform: Transform::from_xyz(side * 0.45 * k + side * 0.43, 4.75 * k, 13.0 * k)
                .with_rotation(Quat::from_rotation_y(side * FRAC_PI_2)),
            size: Vec2::new(1.65, 1.1) * k * 0.9,
        })
        .into()
}

/// Saturn crews never throw anything away: lattice spine, spherical tanks in cages,
/// mismatched panels, cargo racks turned into launchers.
fn saturn(ship: &ShipSpec, paint: &Colors, [bow, middle, stern]: &mut [Section; 3]) -> Vec<Flag> {
    // The brawler's cabin hides behind an oversized slab, so it cannot set the scale.
    let k = if ship.class == ShipClass::Mimas {
        1.5
    } else {
        ship.hull[0].shape.half.x as f32 / 5.0
    };
    let mut dice = Dice(ship.class.serial() + 71, 0);
    let patch = |dice: &mut Dice| match dice.roll() {
        r if r < 0.42 => scaled(paint.main, dice.range(0.75, 1.15)),
        r if r < 0.66 => scaled(paint.second, dice.range(0.8, 1.3)),
        r if r < 0.86 => scaled(paint.accent, dice.range(0.7, 1.05)),
        _ => paint.dark,
    };

    // Crew block, clad in salvaged plates.
    let cabin = ship.hull[0].shape;
    let (center, half) = (cabin.center.as_vec3(), cabin.half.as_vec3());
    bow.hull
        .block(center, half * 0.97, 1.3 * k, scaled(paint.main, 0.9));
    for axis in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y] {
        let along = if axis.x == 0.0 { half.x } else { half.y };
        let turn = Quat::from_mat3(&Mat3::from_cols(Vec3::Z, axis.cross(Vec3::Z), axis));
        let place =
            Transform::from_translation(center + axis * axis.dot(half * axis.abs()).abs() * 0.97)
                .with_rotation(turn);
        bow.at(place, |s| {
            let columns = 5;
            for column in 0..columns {
                for row in [-1.0f32, 1.0] {
                    if dice.roll() < 0.24 {
                        continue;
                    }
                    let width = half.z * 1.7 / columns as f32;
                    let x = (column as f32 - (columns - 1) as f32 / 2.0) * width;
                    let thick = dice.range(0.1, 0.32) * k;
                    s.hull.block(
                        v(x, row * along * 0.36, thick * 0.5),
                        v(width * 0.47, along * 0.32, thick),
                        0.08 * k,
                        patch(&mut dice),
                    );
                }
            }
            greebles(
                s,
                Vec2::new(half.z * 1.5, along * 1.3),
                0.85 * k,
                7,
                paint,
                &mut dice,
            );
        });
    }
    let front = Transform::from_translation(center - Vec3::Z * half.z * 0.97)
        .with_rotation(Quat::from_rotation_y(PI));
    bow.at(front, |s| {
        s.at(Transform::from_xyz(0.0, half.y * 0.32, 0.05), |s| {
            windows(
                s,
                7,
                0.95 * k.sqrt(),
                Vec2::new(0.7, 0.42) * k.sqrt(),
                LAMP_WARM,
                &mut dice,
            );
        });
        s.hull.block(
            v(0.0, -half.y * 0.35, 0.1),
            v(half.x * 0.62, half.y * 0.25, 0.4),
            0.12,
            paint.dark,
        );
        greebles(
            s,
            Vec2::new(half.x * 1.5, half.y * 0.6),
            0.6 * k,
            8,
            paint,
            &mut dice,
        );
    });
    // Docking ring on the dorsal side.
    bow.at(
        on_surface(center + v(-half.x * 0.4, half.y, half.z * 0.45), Vec3::Y),
        |s| {
            s.machinery.lathe(
                &[
                    (0.0, 1.35 * k),
                    (0.8 * k, 1.35 * k),
                    (0.8 * k, 0.95 * k),
                    (0.4 * k, 0.95 * k),
                    (0.4 * k, 0.0),
                ],
                24,
                |segment| if segment > 2 { paint.dark } else { paint.metal },
            );
        },
    );

    // Lattice spine with a service pipe bundle.
    let spine = ship.hull[1].shape;
    let (s0, s1) = (
        (spine.center.z - spine.half.z) as f32 - 0.5,
        (spine.center.z + spine.half.z) as f32 + 0.5,
    );
    let girder = spine.half.x as f32;
    middle.machinery.truss(
        [s0, s1],
        girder,
        2.6 * k,
        0.17 * k,
        scaled(paint.accent, 0.8),
    );
    for (index, angle) in [0.4f32, 1.7, 2.6, 4.1, 5.3].into_iter().enumerate() {
        let at = Vec2::from_angle(angle) * girder * 0.5;
        let tone = [
            paint.metal,
            paint.accent,
            paint.second,
            paint.metal,
            paint.dark,
        ][index];
        middle
            .machinery
            .pipe(at.extend(s0), at.extend(s1), 0.24 * k, 10, tone);
    }

    // Spherical tanks held by hoops.
    for (index, module) in ship
        .modules
        .iter()
        .filter(|m| m.kind == ModuleKind::Tank)
        .enumerate()
    {
        let center = module.shape.center.as_vec3();
        let radius = module.shape.half.x as f32 * 1.04;
        let tone = [
            paint.accent,
            paint.main,
            paint.second,
            scaled(paint.main, 0.8),
        ][index % 4];
        middle.hull.sphere(center, radius, 22, |row| {
            if row == 7 || row == 14 {
                paint.dark
            } else {
                tone
            }
        });
        for hoop in 0..3 {
            let turn =
                Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x(hoop as f32 * PI / 3.0);
            middle.machinery.at(
                Transform::from_translation(center).with_rotation(turn),
                |b| {
                    let (w, r) = (0.2 * k, radius * 1.03);
                    b.lathe(
                        &[(-w, r * 0.98), (-w, r), (w, r), (w, r * 0.98)],
                        40,
                        |_| paint.metal,
                    );
                },
            );
        }
        let inward = -center.truncate().normalize_or(Vec2::Y).extend(0.0);
        let reach = center.truncate().length() - girder * 0.7;
        for offset in [-0.45f32, 0.0, 0.45] {
            let from = center + Vec3::Z * offset * radius;
            let to = center + inward * reach + Vec3::Z * offset * radius * 1.8;
            middle.machinery.pipe(from, to, 0.22 * k, 8, paint.metal);
        }
    }

    // Cargo racks, now magazines.
    // Hull volumes: cabin, spine, racks, engine, then anything else.
    let engine_index = ship
        .hull
        .iter()
        .skip(2)
        .position(|v| v.shape.center.x == 0.0 && v.shape.center.z > 0.0)
        .map_or(ship.hull.len() - 1, |index| index + 2);
    for volume in &ship.hull[2..engine_index] {
        let (center, half) = (volume.shape.center.as_vec3(), volume.shape.half.as_vec3());
        let boxes = 3;
        for slot in 0..boxes {
            let length = half.z * 2.0 / boxes as f32;
            let z = center.z - half.z + length * (slot as f32 + 0.5);
            middle.hull.block(
                v(center.x, center.y, z),
                v(half.x * 0.95, half.y * 0.95, length * 0.46),
                0.35 * k,
                patch(&mut dice),
            );
            // Corrugation.
            for rib in 0..6 {
                let at = z + (rib as f32 / 5.0 - 0.5) * length * 0.78;
                middle.hull.block(
                    v(center.x, center.y, at),
                    v(half.x * 0.985, half.y * 0.985, length * 0.03),
                    0.05,
                    scaled(paint.main, 0.7),
                );
            }
        }
        for (x, y) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
            let at = center + v(x * half.x, y * half.y, 0.0);
            let reach = Vec3::Z * half.z * 1.04;
            middle
                .machinery
                .pipe(at - reach, at + reach, 0.24 * k, 8, paint.metal);
        }
        for z in [-0.75f32, 0.0, 0.75] {
            let from = v(0.0, 0.0, center.z + z * half.z);
            let to = v(center.x, center.y, center.z + z * half.z);
            middle.machinery.pipe(from, to, 0.36 * k, 8, paint.metal);
        }
        let face = center + v(center.x.signum() * half.x * 0.99, 0.0, half.z * 0.35);
        let turn = Quat::from_mat3(&Mat3::from_cols(
            Vec3::Z,
            Vec3::Y * center.x.signum(),
            Vec3::X * center.x.signum(),
        ));
        let turn = if turn.is_finite() {
            turn.normalize()
        } else {
            Quat::IDENTITY
        };
        middle.at(Transform::from_translation(face).with_rotation(turn), |s| {
            greebles(
                s,
                Vec2::new(half.z, half.y * 1.2),
                0.5 * k,
                7,
                paint,
                &mut dice,
            );
        });
    }

    // Engine block: a cube of machinery with plates where someone found time to fit them.
    let engine = ship.hull[engine_index].shape;
    let (center, half) = (engine.center.as_vec3(), engine.half.as_vec3());
    stern
        .machinery
        .block(center, half * 0.94, 0.9 * k, paint.metal);
    for axis in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y] {
        let turn = Quat::from_mat3(&Mat3::from_cols(Vec3::Z, axis.cross(Vec3::Z), axis));
        let place = Transform::from_translation(center + axis * half.x * 0.94).with_rotation(turn);
        stern.at(place, |s| {
            for corner in 0..4 {
                if dice.roll() < 0.3 {
                    continue;
                }
                let (x, y) = ([-1.0f32, 1.0][corner % 2], [-1.0f32, 1.0][corner / 2]);
                s.hull.block(
                    v(x * half.z * 0.45, y * half.x * 0.42, 0.15 * k),
                    v(half.z * 0.4, half.x * 0.36, 0.24 * k),
                    0.1 * k,
                    patch(&mut dice),
                );
            }
            greebles(
                s,
                Vec2::new(half.z * 1.7, half.x * 1.6),
                0.9 * k,
                14,
                paint,
                &mut dice,
            );
        });
    }
    habitat(
        ship,
        // Four galleries; what follows are the tunnels between them.
        ship.hull[engine_index + 1..]
            .chunks(4)
            .next()
            .unwrap_or(&[]),
        middle,
        paint,
        &mut dice,
    );

    if let Some(keel) = ship.railguns.first().filter(|mount| !mount.is_turret()) {
        // Salvaged railgun clamped under the port side.
        let place = Transform::from_translation(keel.position.as_vec3()).with_scale(Vec3::splat(k));
        let (muzzle, length) = (Vec3::ZERO, 15.0);
        bow.at(place, |bow| {
            for y in [0.32f32, -0.32] {
                bow.machinery.block(
                    muzzle + v(0.0, y, length * 0.5),
                    v(0.26, 0.12, length * 0.5),
                    0.04,
                    paint.metal,
                );
            }
            for clamp in 0..6 {
                let z = 1.0 + clamp as f32 * 2.6;
                bow.machinery.block(
                    muzzle + v(0.0, 0.0, z),
                    v(0.46, 0.58, 0.25),
                    0.08,
                    paint.dark,
                );
                if clamp > 1 {
                    bow.machinery.pipe(
                        muzzle + v(0.0, 0.4, z),
                        muzzle + v(0.8, 1.7, z),
                        0.16,
                        8,
                        paint.accent,
                    );
                }
            }
            bow.hull.block(
                muzzle + v(0.0, 0.0, 14.0),
                v(0.8, 0.85, 1.8),
                0.2,
                paint.second,
            );
        });
    }
    nav_lamp(
        bow,
        v(cabin.half.x as f32 * 1.02, 2.0 * k, center.z.min(-20.0 * k)),
        LAMP_GREEN,
    );
    nav_lamp(
        bow,
        v(
            -cabin.half.x as f32 * 1.02,
            2.0 * k,
            center.z.min(-20.0 * k),
        ),
        LAMP_RED,
    );
    let side = cabin.half.x as f32;
    side_flags(
        side + 0.36 * k,
        cabin.center.y as f32 + cabin.half.y as f32 * 0.1,
        cabin.center.z as f32 + cabin.half.z as f32 * 0.55,
        2.7 * k,
    )
    .into()
}

/// Split keel gun: two rails with bracing. `muzzle` is where the slug leaves.
fn keel_gun(s: &mut Section, muzzle: Vec3, length: f32, k: f32, paint: &Colors) {
    for y in [0.42 * k, -0.42 * k] {
        s.machinery.block(
            muzzle + v(0.0, y, length * 0.5),
            v(0.34 * k, 0.15 * k, length * 0.5),
            0.05 * k,
            paint.metal,
        );
    }
    let braces = (length / (1.9 * k)).max(2.0) as usize;
    for brace in 0..braces {
        let at = muzzle + Vec3::Z * k * (1.2 + brace as f32 * 1.9);
        let tone = if brace % 3 == 0 {
            paint.accent
        } else {
            paint.dark
        };
        s.machinery
            .block(at, v(0.52, 0.72, 0.24) * k, 0.08 * k, tone);
        if brace > 1 {
            s.machinery.block(
                at + Vec3::Y * 0.95 * k,
                v(0.22, 0.6, 0.16) * k,
                0.05 * k,
                paint.metal,
            );
        }
    }
}

/// Frame that maps local X to the hull's length and local Z to the outward normal.
fn facing_out(position: Vec3, out: Vec3) -> Transform {
    let turn = Quat::from_mat3(&Mat3::from_cols(Vec3::Z, out.cross(Vec3::Z), out));
    Transform::from_translation(position).with_rotation(turn)
}

/// Octagon stretched to different half widths, for booms and decks.
fn oval(z: f32, x: f32, y: f32) -> Ring {
    let mut ring = regular(z, 8, 1.0 / (PI / 8.0).cos());
    for point in &mut ring.points {
        *point *= Vec2::new(x, y);
    }
    ring
}

/// Earth gunboat: twin booms, each complete with shield, tank and drive, joined by a
/// low gun deck.
fn bosporus(paint: &Colors, [bow, middle, stern]: &mut [Section; 3]) -> Vec<Flag> {
    let mut dice = Dice(17, 0);
    let (x, y) = (5.4f32, 6.0f32);
    for side in [1.0f32, -1.0] {
        let place = Transform::from_xyz(side * 13.5, 0.0, 0.0);
        bow.at(place, |s| {
            // Two spaced plates ahead of the boom.
            s.hull.loft(
                &[
                    oval(-42.6, x * 0.92, y * 0.92),
                    oval(-42.0, x * 1.22, y * 1.22),
                    oval(-41.0, x * 1.22, y * 1.22),
                ],
                |_, facet| {
                    if facet % 4 == 1 {
                        paint.accent
                    } else {
                        paint.second
                    }
                },
            );
            s.hull.loft(
                &[
                    oval(-40.2, x * 1.16, y * 1.16),
                    oval(-39.4, x * 1.16, y * 1.16),
                ],
                |_, _| paint.main,
            );
            s.hull.loft(
                &[
                    oval(-41.5, x * 0.8, y * 0.8),
                    oval(-37.0, x, y),
                    oval(-30.0, x, y),
                    oval(-29.2, x * 0.94, y * 0.94),
                    oval(-15.0, x * 0.94, y * 0.94),
                ],
                |segment, facet| match segment {
                    1 => paint.second,
                    _ if facet % 2 == 0 => paint.main,
                    _ => scaled(paint.main, 0.84),
                },
            );
        });
        middle.at(place, |s| {
            s.hull.loft(
                &[
                    oval(-15.0, x * 0.94, y * 0.94),
                    oval(-14.0, x, y),
                    oval(-3.0, x, y),
                ],
                |segment, _| {
                    if segment == 0 {
                        paint.accent
                    } else {
                        paint.main
                    }
                },
            );
            // Exposed tank between the two armoured ends of the boom.
            s.hull.lathe(
                &[(-3.0, 4.2), (-1.5, 4.9), (15.0, 4.9), (17.0, 4.2)],
                36,
                |segment| {
                    if segment == 1 {
                        scaled(paint.main, 0.9)
                    } else {
                        paint.second
                    }
                },
            );
            for band in 0..5 {
                let z = 0.0 + band as f32 * 3.6;
                s.machinery.lathe(
                    &[(z, 4.9), (z, 5.25), (z + 0.6, 5.25), (z + 0.6, 4.9)],
                    36,
                    |_| paint.dark,
                );
            }
            for angle in [0.6f32, 2.4, 3.9, 5.5] {
                let at = Vec2::from_angle(angle) * 5.5;
                s.machinery
                    .pipe(at.extend(-4.0), at.extend(18.0), 0.32, 8, paint.metal);
            }
        });
        stern.at(place, |s| {
            s.hull.loft(
                &[
                    oval(16.0, x * 0.9, y * 0.9),
                    oval(18.0, x, y),
                    oval(31.0, x, y),
                    oval(34.6, x * 0.8, y * 0.72),
                ],
                |segment, facet| match segment {
                    0 => paint.accent,
                    1 if facet % 2 == 1 => paint.second,
                    1 => paint.main,
                    _ => paint.dark,
                },
            );
        });
        for (section, z, length) in [(&mut *bow, -23.0, 11.0), (&mut *stern, 24.5, 10.0)] {
            for out in [Vec3::X * side, Vec3::Y] {
                let lift = if out.y > 0.0 { y } else { x };
                section.at(
                    facing_out(v(side * 13.5, 0.0, z) + out * lift * 0.94, out),
                    |s| {
                        greebles(s, Vec2::new(length, 4.4), 0.7, 10, paint, &mut dice);
                    },
                );
            }
        }
        bow.at(
            facing_out(v(side * (13.5 + x * 0.94), 0.0, -31.5), Vec3::X * side),
            |s| {
                windows(s, 6, 0.95, Vec2::new(0.55, 0.3), LAMP_WARM, &mut dice);
            },
        );
        nav_lamp(
            bow,
            v(side * 20.2, 0.0, -41.0),
            if side > 0.0 { LAMP_GREEN } else { LAMP_RED },
        );
    }

    // Gun deck and cross beams.
    let deck = |segment: usize, facet: usize| match segment {
        1 => paint.accent,
        _ if facet % 4 == 1 => paint.second,
        _ => paint.main,
    };
    bow.hull.loft(
        &[
            oval(-28.0, 3.6, 2.2),
            oval(-22.0, 6.0, 4.4),
            oval(-15.0, 6.0, 4.4),
        ],
        |_, facet| deck(0, facet),
    );
    middle.hull.loft(
        &[
            oval(-15.0, 6.0, 4.4),
            oval(-14.0, 6.3, 4.6),
            oval(12.0, 6.3, 4.6),
            oval(20.0, 4.0, 2.6),
        ],
        |segment, facet| deck(segment + 2, facet),
    );
    let beam = |s: &mut Section, z: f32| {
        for y in [2.0f32, -2.0] {
            s.hull
                .block(v(0.0, y, z), v(10.5, 0.9, 1.7), 0.35, paint.second);
        }
        s.machinery
            .block(v(0.0, 0.0, z), v(10.0, 1.2, 0.9), 0.2, paint.metal);
    };
    beam(bow, -20.0);
    beam(middle, -9.0);
    beam(middle, 8.0);
    stern
        .machinery
        .block(v(0.0, 0.0, 28.0), v(9.0, 0.7, 1.0), 0.2, paint.metal);
    for (up, z) in [(1.0f32, 5.0), (-1.0, -12.0)] {
        middle.at(facing_out(v(0.0, up * 4.4, z), Vec3::Y * up), |s| {
            greebles(s, Vec2::new(9.0, 7.0), 0.7, 14, paint, &mut dice);
        });
    }
    side_flags(13.5 + x + 0.18, 0.0, -9.0, 5.4).into()
}

/// Venus interceptor: a blade with swept strakes and the gun slung underneath.
fn akna(ship: &ShipSpec, paint: &Colors, [bow, middle, stern]: &mut [Section; 3]) -> Vec<Flag> {
    let mut dice = Dice(41, 0);
    let skin = |segment: usize, side: usize| match side {
        _ if segment == 1 => paint.accent,
        0..=2 => paint.main,
        _ => paint.second,
    };
    bow.hull.loft(
        &[
            blade(-17.6, 0.35, 0.2),
            blade(-12.0, 1.35, 0.9),
            blade(-11.4, 1.4, 0.95),
            blade(-6.0, 2.1, 1.5),
        ],
        skin,
    );
    middle.hull.loft(
        &[
            blade(-6.0, 2.1, 1.5),
            blade(2.0, 3.2, 1.9),
            blade(6.0, 4.4, 2.0),
        ],
        |s, side| skin(s * 2, side),
    );
    stern.hull.loft(
        &[
            blade(6.0, 4.4, 2.0),
            blade(11.4, 4.6, 2.0),
            blade(12.2, 4.4, 1.9),
            blade(13.4, 3.0, 1.7),
        ],
        skin,
    );
    for side in [1.0f32, -1.0] {
        // Swept strake from the cockpit to the radiator root.
        for up in [0.16f32, -0.16] {
            let mut outline = [
                v(side * 2.0, up, -8.0),
                v(side * 5.2, up * 0.6, 7.0),
                v(side * 5.2, up * 0.6, 11.8),
                v(side * 2.0, up, 11.8),
            ];
            if side * up > 0.0 {
                outline.reverse();
            }
            middle
                .hull
                .quad(outline, if up > 0.0 { paint.main } else { paint.second });
        }
        stern.hull.block(
            v(side * 4.8, 0.0, 7.6),
            v(0.5, 0.45, 4.6),
            0.18,
            paint.accent,
        );
        middle.at(
            facing_out(
                v(side * 1.4, 1.62, 1.6),
                v(side * 0.35, 1.0, 0.0).normalize(),
            ),
            |s| {
                greebles(s, Vec2::new(4.6, 1.1), 0.24, 7, paint, &mut dice);
            },
        );
        nav_lamp(
            stern,
            v(side * 5.4, 0.0, 11.6),
            if side > 0.0 { LAMP_GREEN } else { LAMP_RED },
        );
    }
    bow.at(facing_out(v(0.0, 1.28, -7.4), Vec3::Y), |s| {
        windows(s, 3, 0.62, Vec2::new(0.46, 0.8), LAMP_COLD, &mut dice);
    });
    keel_gun(bow, ship.railguns[0].position.as_vec3(), 12.5, 0.62, paint);
    // Twin fins carry the colours.
    for side in [1.0f32, -1.0] {
        stern.hull.at(
            Transform::from_xyz(side * 2.6, 1.8, 9.8)
                .with_rotation(Quat::from_rotation_z(-side * 0.38)),
            |b| b.block(v(0.0, 1.5, 0.0), v(0.11, 1.7, 1.5), 0.08, paint.second),
        );
    }
    [1.0f32, -1.0]
        .map(|side| {
            let lean = Quat::from_rotation_z(-side * 0.38);
            Flag {
                transform: Transform::from_translation(
                    v(side * 2.6, 1.8, 9.8) + lean * v(side * 0.13, 1.8, 0.0),
                )
                .with_rotation(lean * Quat::from_rotation_y(side * FRAC_PI_2)),
                size: Vec2::new(2.1, 1.4),
            }
        })
        .into()
}

/// Venus battlecruiser: a long centre blade with an armed outrigger on each side.
fn ishtar(ship: &ShipSpec, paint: &Colors, [bow, middle, stern]: &mut [Section; 3]) -> Vec<Flag> {
    let mut dice = Dice(59, 0);
    let skin = |segment: usize, side: usize| match side {
        _ if segment % 3 == 1 => paint.accent,
        0..=2 => paint.main,
        _ => paint.second,
    };
    bow.hull.loft(
        &[
            blade(-86.0, 1.6, 1.0),
            blade(-66.0, 5.6, 3.8),
            blade(-65.0, 5.8, 3.9),
            blade(-32.0, 8.4, 5.8),
        ],
        skin,
    );
    middle.hull.loft(
        &[
            blade(-32.0, 8.4, 5.8),
            blade(-31.0, 8.6, 6.0),
            blade(0.0, 11.0, 7.6),
            blade(31.0, 14.0, 9.2),
        ],
        |segment, side| skin(segment + 1, side),
    );
    stern.hull.loft(
        &[
            blade(31.0, 14.0, 9.2),
            blade(32.2, 14.6, 9.6),
            blade(58.0, 14.6, 9.6),
            blade(72.0, 9.6, 8.0),
        ],
        |segment, side| skin(segment + 1, side),
    );
    for side in [1.0f32, -1.0] {
        let place = Transform::from_xyz(side * 30.0, 0.0, 0.0);
        bow.at(place, |s| {
            s.hull.loft(
                &[blade(-52.0, 0.8, 0.7), blade(-32.0, 4.4, 3.4)],
                |_, facet| skin(0, facet),
            );
            keel_gun(
                s,
                v(0.0, ship.railguns[0].position.y as f32, -62.0),
                34.0,
                1.5,
                paint,
            );
        });
        middle.at(place, |s| {
            s.hull.loft(
                &[
                    blade(-32.0, 4.4, 3.4),
                    blade(-31.0, 4.6, 3.6),
                    blade(4.0, 6.0, 4.9),
                    blade(31.0, 6.0, 4.9),
                ],
                |segment, facet| skin(segment + 1, facet),
            );
            for (up, z) in [(1.0f32, -14.0f32), (-1.0, 4.0), (1.0, 20.0)] {
                s.at(facing_out(v(0.0, up * 4.4, z), Vec3::Y * up), |s| {
                    greebles(s, Vec2::new(13.0, 4.0), 0.9, 12, paint, &mut dice);
                });
            }
            let face = Quat::from_rotation_y(side * FRAC_PI_2) * Quat::from_rotation_x(0.75);
            s.at(
                Transform::from_xyz(side * 4.6, -2.5, 12.0).with_rotation(face),
                |s| {
                    windows(s, 12, 1.5, Vec2::new(0.8, 0.4), LAMP_COLD, &mut dice);
                },
            );
        });
        stern.at(place, |s| {
            s.hull.loft(
                &[
                    blade(31.0, 6.0, 4.9),
                    blade(32.0, 6.2, 5.0),
                    blade(52.0, 6.2, 5.0),
                    blade(58.0, 4.6, 4.2),
                ],
                |segment, facet| skin(segment + 1, facet),
            );
        });
        // Pylons: swept arms with ducting along the trailing edge.
        for (section, z, reach) in [(&mut *middle, -8.0f32, 2.6f32), (&mut *stern, 42.0, 3.4)] {
            let (inner, outer) = (side * 9.0, side * 27.0);
            let half = 0.9;
            section.hull.block(
                v(f32::midpoint(inner, outer), 0.0, z),
                v((outer - inner).abs() * 0.5, half, reach),
                0.4,
                paint.second,
            );
            for y in [1.0f32, -1.0] {
                section.machinery.pipe(
                    v(inner, y * 0.7, z + reach + 0.3),
                    v(outer, y * 0.7, z + reach + 0.3),
                    0.42,
                    10,
                    paint.metal,
                );
                section.hull.block(
                    v(side * 18.0, y * 1.0, z),
                    v(4.0, 0.25, reach * 0.8),
                    0.1,
                    paint.accent,
                );
            }
        }
        nav_lamp(
            middle,
            v(side * 36.4, 0.0, 10.0),
            if side > 0.0 { LAMP_GREEN } else { LAMP_RED },
        );
    }
    for up in [1.0f32, -1.0] {
        stern.hull.block(
            v(0.0, up * 10.0, 38.0),
            v(1.8, 1.3, 21.0),
            0.6,
            paint.second,
        );
        for (section, z, length, lift) in [
            (&mut *middle, -8.0f32, 13.0f32, 6.9f32),
            (&mut *stern, 52.0, 14.0, 9.3),
        ] {
            for x in [4.0f32, -4.0] {
                section.at(facing_out(v(x, up * lift, z), Vec3::Y * up), |s| {
                    greebles(s, Vec2::new(length, 4.6), 1.1, 13, paint, &mut dice);
                });
            }
        }
    }
    [1.0f32, -1.0]
        .map(|side| Flag {
            transform: Transform::from_xyz(side * 1.95, 10.2, 30.0)
                .with_rotation(Quat::from_rotation_y(side * FRAC_PI_2)),
            size: Vec2::new(3.4, 2.27),
        })
        .into()
}

/// Crew ring of a Saturn station: four long galleries joined at the corners, with spokes
/// running back to the spine. `volumes` are its hit boxes; empty means there is no ring.
fn habitat(
    ship: &ShipSpec,
    volumes: &[HullVolume],
    s: &mut Section,
    paint: &Colors,
    dice: &mut Dice,
) {
    let mut corners = Vec::new();
    for volume in volumes {
        let (center, half) = (volume.shape.center.as_vec3(), volume.shape.half.as_vec3());
        let out = center.truncate().normalize_or(Vec2::Y).extend(0.0);
        let along = Vec3::Z.cross(out);
        let reach = along.dot(half * along.abs()).abs();
        let bays = 6;
        for bay in 0..bays {
            let at = center + along * reach * ((bay as f32 + 0.5) / bays as f32 * 2.0 - 1.0);
            let size = along.abs() * reach / bays as f32 * 0.94
                + out.abs() * half.dot(out.abs()) * 0.96
                + Vec3::Z * half.z * 0.96;
            let tone =
                [paint.main, paint.accent, paint.main, paint.second][(bay + corners.len()) % 4];
            s.hull
                .block(at, size, 0.7, scaled(tone, dice.range(0.8, 1.1)));
        }
        let turn = Quat::from_mat3(&Mat3::from_cols(along, out.cross(along), out));
        let face = Transform::from_translation(center + out * half.dot(out.abs()) * 0.97)
            .with_rotation(turn);
        s.at(face, |s| {
            for row in [-1.6f32, 1.6] {
                s.at(Transform::from_xyz(0.0, row, 0.0), |s| {
                    windows(s, 14, reach * 0.13, Vec2::new(1.0, 0.6), LAMP_WARM, dice);
                });
            }
        });
        s.machinery
            .pipe(center * v(0.12, 0.12, 1.0), center, 1.5, 14, paint.metal);
        for step in 1..5 {
            let at = center * v(0.2 * step as f32, 0.2 * step as f32, 1.0);
            s.machinery.at(on_surface(at, out), |b| {
                b.lathe(
                    &[(-0.4, 1.5), (-0.4, 1.95), (0.4, 1.95), (0.4, 1.5)],
                    14,
                    |_| paint.accent,
                );
            });
        }
        corners.push([center + along * reach, center - along * reach]);
    }
    // Corner tunnels: each gallery end meets the closest end of another gallery.
    for (index, ends) in corners.iter().enumerate() {
        for end in ends {
            let near = corners
                .iter()
                .enumerate()
                .filter(|(other, _)| *other > index)
                .flat_map(|(_, ends)| ends)
                .min_by(|a, b| {
                    a.distance_squared(*end)
                        .total_cmp(&b.distance_squared(*end))
                });
            if let Some(near) = near
                && near.distance(*end) < ship.length as f32 * 0.12
            {
                s.hull.pipe(*end, *near, 2.6, 12, scaled(paint.main, 0.85));
            }
        }
    }
}

/// Radiator panel in its own space: spans ±`half`, ribs along the longer in-plane axis.
pub fn radiator(half: Vec3) -> Builder {
    let mut b = Builder::new();
    let thin = usize::from(half.x >= half.y);
    let wide = 1 - thin;
    let ribs = 9;
    for rib in 0..ribs {
        let mut center = Vec3::ZERO;
        let step = half[wide] * 2.0 / ribs as f32;
        center[wide] = -half[wide] + step * (rib as f32 + 0.5);
        let mut size = half;
        size[wide] = step * 0.43;
        size[thin] = 0.07;
        b.block(center, size, 0.03, [1.0; 3]);
    }
    for z in [-0.92f32, -0.46, 0.0, 0.46, 0.92] {
        let mut size = half;
        size.z = half.z * 0.022;
        size[thin] = 0.13;
        b.block(Vec3::Z * z * half.z, size, 0.04, [0.45; 3]);
    }
    b
}

fn bake(section: &mut Section) {
    let bvh = Bvh::build([&section.hull, &section.machinery]);
    bvh.bake_occlusion(&mut section.hull);
    bvh.bake_occlusion(&mut section.machinery);
}

impl Builder {
    /// Short cylinder standing on the Y axis, used as a turret ring.
    fn lathe_y(&mut self, bottom: f32, top: f32, radius: f32, paint: Paint) {
        self.pipe(Vec3::Y * bottom, Vec3::Y * top, radius, 28, paint);
    }
}

#[cfg(test)]
mod tests {
    use super::mooring::adrift;
    use super::*;
    use crate::sim::spec::COMMON_RANKS;

    /// Weapons that stand too high or too deep in the plating, for every class.
    #[test]
    #[ignore = "prints a report"]
    #[expect(clippy::print_stdout, reason = "the report is the point")]
    fn seating_report() {
        for class in ShipClass::EVERY {
            let model = assemble(class);
            let ship = spec(class);
            let gap = |from: Vec3, down: Vec3| {
                model
                    .surface
                    .cast(from, down, 40.0)
                    .map_or(f32::INFINITY, |(at, _)| at)
            };
            for (index, mount) in ship.pdcs.iter().enumerate() {
                let axis = mount.axis.as_vec3();
                let gap = gap(mount.position.as_vec3() + axis * 1.5, -axis) - 1.5;
                if gap.abs() > 0.9 {
                    println!("{class:?} pdc {index} at {:?}: {gap:.1}", mount.position);
                }
            }
            for (index, mount) in ship
                .railguns
                .iter()
                .enumerate()
                .filter(|(_, m)| m.is_turret())
            {
                let up = Vec3::Y * mount.position.y.signum() as f32;
                let scale = mount.scale as f32;
                let gap = gap(mount.position.as_vec3() + up * 1.0, -up) - 1.0 - 2.1 * scale;
                if gap.abs() > 1.2 {
                    println!("{class:?} turret {index} at {:?}: {gap:.1}", mount.position);
                }
            }
            for (index, mount) in ship.tubes.iter().enumerate() {
                let out = mount.axis.as_vec3();
                let gap = gap(mount.position.as_vec3() + out * 3.0, -out) - 3.0;
                if gap.abs() > 2.5 {
                    println!("{class:?} tube {index} at {:?}: {gap:.1}", mount.position);
                }
            }
        }
    }

    /// Run it after changing a model: `cargo test --lib pack_moorings -- --ignored`.
    #[test]
    #[ignore = "writes assets/moorings.txt"]
    fn pack_moorings() {
        let jobs: Vec<_> = ShipClass::EVERY
            .into_iter()
            .map(|class| {
                std::thread::spawn(move || {
                    let ship = spec(class);
                    let third = ship.length as f32 / 6.0;
                    let mut sections = assemble_with(Coat::plain(class), false).sections;
                    let paint = colors(ship.faction);
                    let bounds = [-third, third];
                    mooring::plan(class, &mut sections, &panels(ship), &paint, bounds)
                })
            })
            .collect();
        let mut file = String::new();
        for job in jobs {
            for line in job.join().expect("drawn") {
                file.push_str(&line);
                file.push('\n');
            }
        }
        std::fs::write("assets/moorings.txt", file).expect("written");
    }

    #[test]
    fn nothing_floats_beside_a_ship() {
        let threads = std::thread::available_parallelism().map_or(4, usize::from);
        let mut found: Vec<String> = std::thread::scope(|scope| {
            let jobs: Vec<_> = (0..threads)
                .map(|turn| {
                    scope.spawn(move || {
                        let mut lines = Vec::new();
                        for class in ShipClass::EVERY.into_iter().skip(turn).step_by(threads) {
                            let model = assemble(class);
                            for piece in adrift(&model.sections, &panels(spec(class))) {
                                let gap = piece.from.distance(piece.to);
                                lines.push(format!(
                                    "{class:?}: {} cells at {:.1}, {gap:.1} m away",
                                    piece.size, piece.from
                                ));
                            }
                        }
                        lines
                    })
                })
                .collect();
            jobs.into_iter()
                .flat_map(|job| job.join().expect("drawn"))
                .collect()
        });
        found.sort();
        assert!(
            found.is_empty(),
            "run pack_moorings, {} loose:\n{}",
            found.len(),
            found.join("\n")
        );
    }

    #[test]
    fn every_model_is_sound_and_matches_its_hit_volume() {
        for class in ShipClass::EVERY {
            let model = assemble(class);
            let ship = spec(class);
            let mut triangles = 0;
            for section in &model.sections {
                for skin in Skin::ALL {
                    let mesh = section.mesh(skin);
                    triangles += mesh.triangles();
                    assert!(
                        mesh.positions.iter().all(|p| p.is_finite()),
                        "{class:?} {skin:?}"
                    );
                    assert!(
                        mesh.normals.iter().all(|n| n.is_normalized()),
                        "{class:?} {skin:?}"
                    );
                }
            }
            let range = match class.rank() {
                _ if class.is_craft() => 1_500..160_000,
                // Twice the length asks for more of the same small parts.
                rank if rank > COMMON_RANKS => 4_000..340_000,
                _ => 4_000..160_000,
            };
            assert!(range.contains(&triangles), "{class:?}: {triangles}");
            // The visible hull must exist where shots are resolved.
            for volume in &ship.hull {
                let center = volume.shape.center.as_vec3();
                // Lattices are mostly holes, so look in several places.
                let half = volume.shape.half.as_vec3();
                let seen = (0..25).any(|step| {
                    let aside = v((step % 5) as f32 - 1.9, 0.0, (step / 5) as f32 - 1.9) * 0.3;
                    let from = center + aside * half + Vec3::Y * 100.0;
                    model.surface.cast(from, Vec3::NEG_Y, 200.0).is_some()
                });
                assert!(seen, "{class:?}: nothing to see at {center}");
            }
            for mount in &ship.pdcs {
                let position = mount.position.as_vec3();
                let away = position + mount.axis.as_vec3() * 6.0;
                let hit = model.surface.cast(away, -mount.axis.as_vec3(), 9.0);
                assert!(hit.is_some(), "{class:?} turret floats at {position}");
            }
        }
    }

    /// Direction in ship space from the bow, turned `side` radians and raised `up`.
    fn towards(side: f64, up: f64) -> bevy::math::DVec3 {
        bevy::math::DVec3::new(side.sin() * up.cos(), up.sin(), -side.cos() * up.cos())
    }

    #[test]
    fn no_gun_shoots_through_its_own_ship() {
        let mut wrong = Vec::new();
        for class in ShipClass::EVERY {
            let (ship, model) = (spec(class), assemble(class));
            let mounts = ship
                .railguns
                .iter()
                .map(|mount| ("railgun", mount))
                .chain(ship.pdcs.iter().map(|mount| ("canhão", mount)))
                .chain(ship.specials.iter().map(|mount| ("especial", mount)));
            for (index, (kind, mount)) in mounts.enumerate() {
                let (mut open, mut bad) = (0, 0);
                for step in 0..24 * 13 {
                    let side = f64::from(step % 24) / 24.0 * std::f64::consts::TAU;
                    let up = (f64::from(step / 24) / 12.0 - 0.5) * 3.0;
                    let dir = towards(side, up);
                    let fires = crate::sim::ordnance::within_arc(mount, dir)
                        && !ship.is_in_the_way(mount, dir);
                    if !fires {
                        continue;
                    }
                    open += 1;
                    // From the end of the barrel, outwards.
                    let from = mount.position
                        + dir * mount.reach.max(3.0)
                        + mount.axis
                            * match kind {
                                "canhão" => 1.6,
                                "especial" => 0.95 * mount.scale,
                                _ => 0.0,
                            };
                    let hit = model.surface.cast(from.as_vec3(), dir.as_vec3(), 400.0);
                    bad += usize::from(hit.is_some());
                }
                // A tracer may graze an antenna; a slug may not touch anything.
                let tolerance = if kind == "railgun" { 25 } else { 8 };
                if bad * tolerance > open {
                    wrong.push(format!(
                        "{class:?} {kind} {index} at {}: {bad} of {open}",
                        mount.position
                    ));
                }
                let enough = if kind == "canhão" {
                    60
                } else if kind == "especial" {
                    let fixed = mount.scale < 0.6;
                    if fixed { 1 } else { 50 }
                } else if mount.is_turret() {
                    70
                } else {
                    1
                };
                if open < enough {
                    wrong.push(format!(
                        "{class:?} {kind} {index} at {}: only {open} open",
                        mount.position
                    ));
                }
            }
            // Weapons meant for other ships have to bear on the one ahead.
            if let Some(special) = ship.arms.special
                && matches!(
                    special.spec().method,
                    crate::sim::arms::Method::Howitzer
                        | crate::sim::arms::Method::Rockets
                        | crate::sim::arms::Method::Coilgun
                )
            {
                let ahead = bevy::math::DVec3::NEG_Z;
                let clear = ship.specials.iter().filter(|mount| {
                    crate::sim::ordnance::within_arc(mount, ahead)
                        && !ship.is_in_the_way(mount, ahead)
                });
                if clear.count() * 2 < ship.specials.len() {
                    wrong.push(format!("{class:?}: special weapons masked by the bow"));
                }
            }
            // Some after turrets are masked by the bridge, as at sea, but never most of them.
            let turrets = ship.railguns.iter().filter(|mount| mount.is_turret());
            let masked = turrets
                .clone()
                .filter(|mount| ship.is_in_the_way(mount, bevy::math::DVec3::NEG_Z))
                .count();
            let bow_gun = ship.railguns.iter().any(|mount| !mount.is_turret());
            if masked * 2 > turrets.count() && !bow_gun {
                wrong.push(format!("{class:?}: {masked} turrets cannot fire ahead"));
            }
            for mount in &ship.tubes {
                let from = mount.position + mount.axis * 1.0;
                let hit = model
                    .surface
                    .cast(from.as_vec3(), mount.axis.as_vec3(), 300.0);
                if let Some((at, _)) = hit {
                    wrong.push(format!(
                        "{class:?} tube at {} hits the hull after {at:.1} m",
                        mount.position
                    ));
                }
            }
        }
        assert!(
            wrong.is_empty(),
            "{} problems:\n{}",
            wrong.len(),
            wrong.join("\n")
        );
    }
}
