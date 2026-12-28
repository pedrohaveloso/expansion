//! Where the shots that hit us came from: glowing bands around the crosshair, each with a
//! picture of what the hit did. Turning the view towards one brings whoever fired to the middle
//! of the screen.

use super::camera::MainCamera;
use super::chart::Chart;
use super::damage::Board;
use super::game::{Game, Screen, step_battle};
use super::glyphs::{Glyph, of_module};
use super::ui::{BAD, Style, TEXT, WARN};
use crate::sim::damage::{Impact, Outcome, Weapon};
use crate::sim::ship::{ModuleState, Ship};
use crate::sim::spec::ModuleKind;
use crate::sim::{Event, ShipId};
use bevy::asset::embedded_asset;
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

/// Arcs at the same time; the weakest gives way.
const MOST: usize = 8;
/// Seconds an arc lasts after the last hit from there.
const LASTS: f32 = 3.0;
/// Between the crosshair and the top of our ship, which nothing covers.
const RADIUS: f32 = 124.0;
const SIDE: f32 = 340.0;
/// Picture in the disc of a band.
const PICTURE: f32 = 22.0;
/// Discs closer than this become one.
const APART: f32 = 44.0;
/// Below this it is still a stray round and not worth a sign.
const FAINT: f32 = 0.24;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default)]
struct Bearings {
    #[uniform(0)]
    drawn: Drawn,
}

#[derive(ShaderType, Debug, Clone, Copy, Default, PartialEq)]
struct Drawn {
    arcs: [Vec4; MOST],
    inks: [Vec4; MOST],
    frame: Vec4,
}

impl UiMaterial for Bearings {
    fn fragment_shader() -> ShaderRef {
        "embedded://expansion/view/bearing.wesl".into()
    }
}

/// Hits from one place, added up.
#[derive(Debug, Clone, Copy)]
struct Blow {
    by: ShipId,
    /// Way it came from, for what turns on its way here. Of a gun, whoever fired it says more.
    way: Option<DVec3>,
    /// 0 to 1: how much it hurt.
    force: f32,
    pierced: bool,
    /// The worst it did.
    deed: Deed,
    age: f32,
}

impl Blow {
    /// How much it still matters.
    fn weight(&self) -> f32 {
        self.force * (1.0 - self.age / LASTS)
    }
}

/// What a hit did, from the least to the worst.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Deed {
    Stopped,
    Entered,
    Hurt,
    Broke(ModuleKind, f32),
}

impl Deed {
    fn of(ship: &Ship, impact: &Impact) -> Self {
        let mut worst = None;
        for (module, state) in &impact.modules {
            let harm = match state {
                ModuleState::Working => continue,
                ModuleState::Damaged => 1.0,
                ModuleState::Critical => 2.0,
                ModuleState::Destroyed => 3.0,
            };
            if worst.is_none_or(|(_, before)| harm > before) {
                worst = Some((ship.spec.modules[*module].kind, harm));
            }
        }
        match worst {
            Some((kind, harm)) => Self::Broke(kind, harm),
            None if !impact.crew.is_empty() => Self::Hurt,
            None if impact.outcome.pierced() => Self::Entered,
            None => Self::Stopped,
        }
    }

    fn weight(self) -> f32 {
        match self {
            Self::Stopped => 0.0,
            Self::Entered => 1.0,
            Self::Hurt => 2.0,
            Self::Broke(_, harm) => 2.0 + harm,
        }
    }

    fn glyph(self) -> Glyph {
        match self {
            Self::Stopped => Glyph::Armor,
            Self::Entered => Glyph::Pierce,
            Self::Hurt => Glyph::Crew,
            Self::Broke(kind, _) => of_module(kind),
        }
    }
}

/// What has hit us lately.
#[derive(Resource, Default)]
struct Blows(Vec<Blow>);

#[derive(Component)]
struct Dial;

/// Picture of what a hit did, one for each band there may be.
#[derive(Component)]
struct Picture(usize);

pub struct BearingPlugin;

impl Plugin for BearingPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "bearing.wesl");
        app.add_plugins(UiMaterialPlugin::<Bearings>::default())
            .init_resource::<Blows>()
            .add_systems(OnEnter(Screen::Battle), spawn)
            .add_systems(
                Update,
                (listen, draw)
                    .chain()
                    .after(step_battle)
                    .after(super::camera::follow)
                    .run_if(in_state(Screen::Battle)),
            );
    }
}

fn spawn(
    mut commands: Commands,
    mut blows: ResMut<Blows>,
    mut materials: ResMut<Assets<Bearings>>,
    style: Res<Style>,
) {
    blows.0.clear();
    let mut dial = commands.spawn((
        Dial,
        DespawnOnExit(Screen::Battle),
        Pickable::IGNORE,
        Visibility::Hidden,
        Node {
            position_type: PositionType::Absolute,
            left: percent(50),
            top: percent(50),
            width: px(SIDE),
            height: px(SIDE),
            margin: UiRect {
                left: px(-SIDE / 2.0),
                top: px(-SIDE / 2.0),
                ..default()
            },
            ..default()
        },
        MaterialNode(materials.add(Bearings::default())),
    ));
    dial.with_children(|dial| {
        for index in 0..MOST {
            dial.spawn((
                Picture(index),
                Visibility::Hidden,
                style.glyph(Glyph::Armor, PICTURE, TEXT),
            ))
            .insert(Node {
                position_type: PositionType::Absolute,
                width: px(PICTURE),
                height: px(PICTURE),
                ..default()
            });
        }
    });
}

/// How much a hit adds to its arc.
fn force(impact: &Impact) -> f32 {
    let broke = impact
        .modules
        .iter()
        .any(|(_, state)| *state != ModuleState::Working);
    match impact.weapon {
        // One round is nothing; a burst is.
        Weapon::Pdc | Weapon::Laser => 0.05,
        Weapon::Fragment => 0.2,
        Weapon::Slug | Weapon::Torpedo | Weapon::Shell | Weapon::Rocket | Weapon::Coil => {
            match impact.outcome {
                _ if broke || !impact.crew.is_empty() => 1.0,
                Outcome::Penetrated | Outcome::ThroughAndThrough => 0.65,
                Outcome::Ricochet | Outcome::Stopped => 0.35,
            }
        }
    }
}

impl Blows {
    /// Adds a hit to the arc of whoever dealt it. `way` points out of our ship, in the world.
    fn add(&mut self, by: ShipId, impact: &Impact, deed: Deed, way: DVec3) {
        /// Missiles this close in angle make one arc.
        const TOGETHER: f64 = 0.5;
        let guided = matches!(impact.weapon, Weapon::Torpedo | Weapon::Fragment);
        let way = guided.then_some(way);
        let force = force(impact);
        let pierced = impact.outcome.pierced();
        let same = self.0.iter_mut().find(|blow| match (blow.way, way) {
            (Some(old), Some(new)) => old.angle_between(new) < TOGETHER,
            (None, None) => blow.by == by,
            _ => false,
        });
        if let Some(blow) = same {
            blow.force = (blow.force + force).min(1.0);
            blow.pierced |= pierced;
            if deed.weight() >= blow.deed.weight() {
                blow.deed = deed;
            }
            blow.age = 0.0;
            return;
        }
        self.0.push(Blow {
            by,
            way,
            force,
            pierced,
            deed,
            age: 0.0,
        });
        if self.0.len() > MOST {
            let least = (0..self.0.len())
                .min_by(|a, b| self.0[*a].weight().total_cmp(&self.0[*b].weight()));
            if let Some(least) = least {
                self.0.swap_remove(least);
            }
        }
    }
}

fn listen(time: Res<Time>, game: Res<Game>, mut blows: ResMut<Blows>) {
    if !game.paused {
        for blow in &mut blows.0 {
            blow.age += time.delta_secs();
        }
        blows.0.retain(|blow| blow.age < LASTS);
    }
    for event in &game.events {
        if let Event::Impact { ship, by, impact } = event
            && *ship == game.player
            && *by != game.player
        {
            let me = game.battle.ship(*ship);
            blows.add(*by, impact, Deed::of(me, impact), me.rot * -impact.dir);
        }
    }
}

/// Angle on the screen, clockwise from the top, that leads to something, and how far from the
/// middle of the view it is.
fn turn(view: Quat, way: Vec3) -> Option<(f32, f32)> {
    let seen = view.inverse() * way.try_normalize()?;
    Some((seen.x.atan2(seen.y), seen.angle_between(Vec3::NEG_Z)))
}

fn draw(
    game: Res<Game>,
    blows: Res<Blows>,
    style: Res<Style>,
    (chart, board): (Res<Chart>, Res<Board>),
    camera: Single<(&Transform, &Projection), With<MainCamera>>,
    dial: Single<(&MaterialNode<Bearings>, &mut Visibility), (With<Dial>, Without<Picture>)>,
    mut pictures: Query<(&Picture, &mut Node, &mut ImageNode, &mut Visibility)>,
    mut materials: ResMut<Assets<Bearings>>,
) {
    let (eye, lens) = *camera;
    let (material, mut visibility) = dial.into_inner();
    let fov = match lens {
        Projection::Perspective(lens) => lens.fov,
        _ => 1.0,
    };
    let mut drawn = Drawn {
        frame: Vec4::new(SIDE, RADIUS, 0.0, 0.0),
        ..default()
    };
    let hidden = chart.open || board.open || game.reported || game.is_out();
    let mut count = 0;
    let mut shown: [Option<(Vec2, Glyph, f32)>; MOST] = [None; MOST];
    let mut blows: Vec<&Blow> = blows.0.iter().filter(|blow| blow.force > FAINT).collect();
    blows.sort_by(|a, b| b.weight().total_cmp(&a.weight()));
    for blow in blows.into_iter().filter(|_| !hidden) {
        let way = blow.way.map_or_else(
            || game.place(game.position(game.battle.ship(blow.by))) - eye.translation,
            DVec3::as_vec3,
        );
        let Some((angle, off)) = turn(eye.rotation, way) else {
            continue;
        };
        // Two discs in the same place cannot be read: the one that matters more stays.
        let place = Vec2::new(angle.sin(), -angle.cos()) * RADIUS;
        let taken = |spot: &Option<(Vec2, Glyph, f32)>| {
            spot.is_some_and(|(other, ..)| other.distance(place) < APART)
        };
        if shown.iter().any(taken) {
            continue;
        }
        // Already in the middle of the view: the arc did its work.
        let away = ((off / fov - 0.07) / 0.07).clamp(0.0, 1.0);
        let fresh = 1.0 - (blow.age / LASTS).powi(2);
        let ink = if blow.pierced { BAD } else { WARN };
        drawn.arcs[count] = Vec4::new(
            angle,
            0.42 + 0.22 * blow.force,
            6.0 + 6.0 * blow.force,
            away * fresh * (0.62 + 0.33 * blow.force),
        );
        drawn.inks[count] = ink.to_linear().to_vec4().with_w(16.0 + 4.0 * blow.force);
        shown[count] = Some((place, blow.deed.glyph(), away * fresh));
        count += 1;
    }
    for (picture, mut node, mut image, mut visibility) in &mut pictures {
        let Some((place, glyph, light)) = shown[picture.0] else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let corner = place + (SIDE - PICTURE) / 2.0;
        (node.left, node.top) = (px(corner.x), px(corner.y));
        image.image = style.glyph_image(glyph);
        image.color = TEXT.with_alpha(light);
    }
    visibility.set_if_neq(if count > 0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if count > 0
        && let Some(mut sheet) = materials.get_mut(&material.0)
    {
        sheet.drawn = drawn;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::{FRAC_PI_2, PI};

    fn impact(weapon: Weapon, outcome: Outcome) -> Impact {
        Impact {
            weapon,
            outcome,
            entry: DVec3::ZERO,
            normal: DVec3::Y,
            dir: DVec3::X,
            exit: None,
            path_end: DVec3::ZERO,
            spall: Vec::new(),
            modules: Vec::new(),
            crew: Vec::new(),
            fatal: None,
        }
    }

    #[test]
    fn an_arc_points_to_where_the_view_has_to_turn() {
        // Looking along +X with the top of the screen towards +Y: +Z is on the right.
        let view = Transform::default().looking_to(Vec3::X, Vec3::Y).rotation;
        let angle = |way: Vec3| turn(view, way).map(|(angle, _)| angle);
        let near = |found: Option<f32>, wanted: f32| {
            assert!(
                found.is_some_and(|found| (found - wanted).abs() < 1e-3),
                "{found:?}"
            );
        };
        near(angle(Vec3::Y), 0.0);
        near(angle(Vec3::Z), FRAC_PI_2);
        near(angle(Vec3::NEG_Z), -FRAC_PI_2);
        near(angle(Vec3::NEG_Y).map(f32::abs), PI);
        // Behind and to the right is still a turn to the right.
        near(angle(Vec3::new(-1.0, 0.0, 0.4)), FRAC_PI_2);
        let off = turn(view, Vec3::X).map(|(_, off)| off);
        assert!(
            off.is_some_and(|off| off < 1e-3),
            "in the middle of the view"
        );
        assert!(turn(view, Vec3::ZERO).is_none());
    }

    /// The whole way from a hit to what is drawn, with the enemy to the right of the view.
    fn seen(look: Vec3) -> (Visibility, Drawn) {
        use crate::view::game::{Mode, Setup};
        let battle = Setup::default().battle(3);
        let mut game = Game::new(battle, Mode::Custom, ShipId(0), false);
        let me = game.me().pos;
        for at in [0, 1] {
            let ship = &mut game.battle.ships[at];
            ship.pos = me + DVec3::Z * 8_000.0 * at as f64;
            ship.prev_pos = ship.pos;
        }
        game.origin = me;
        let mut hit = impact(Weapon::Slug, Outcome::Penetrated);
        hit.modules = vec![(0, ModuleState::Critical)];
        game.events = vec![Event::Impact {
            ship: ShipId(0),
            by: ShipId(1),
            impact: Box::new(hit),
        }];
        let mut world = World::new();
        world.insert_resource(game);
        world.init_resource::<Time>();
        world.init_resource::<Blows>();
        world.insert_resource(Chart::default());
        world.insert_resource(Board::default());
        world.init_resource::<Assets<Bearings>>();
        world.insert_resource(Style::bare());
        world.spawn((
            MainCamera,
            Transform::from_xyz(0.0, 30.0, -90.0).looking_to(look, Vec3::Y),
            Projection::Perspective(PerspectiveProjection::default()),
        ));
        for system in [
            world.register_system(spawn),
            world.register_system(listen),
            world.register_system(draw),
        ] {
            world.run_system(system).expect("runs");
        }
        let (sheet, visibility) = world
            .query_filtered::<(&MaterialNode<Bearings>, &Visibility), With<Dial>>()
            .single(&world)
            .map(|(sheet, visibility)| (sheet.0.clone(), *visibility))
            .expect("the dial");
        let sheets = world.resource::<Assets<Bearings>>();
        (visibility, sheets.get(&sheet).expect("its sheet").drawn)
    }

    #[test]
    fn a_hit_from_the_side_is_drawn_and_one_from_ahead_is_not() {
        let (visibility, drawn) = seen(Vec3::X);
        assert_eq!(visibility, Visibility::Inherited);
        let arc = drawn.arcs[0];
        assert!((arc.x - FRAC_PI_2).abs() < 0.1, "to the right: {arc}");
        assert!(arc.w > 0.9 && arc.z > 11.0, "{arc}");
        let (_, drawn) = seen(Vec3::Z);
        assert!(drawn.arcs[0].w <= 0.0, "already in sight");
    }

    #[test]
    fn a_blow_matters_less_as_it_ages() {
        let mut blows = Blows::default();
        let slug = impact(Weapon::Slug, Outcome::Penetrated);
        blows.add(ShipId(1), &slug, Deed::Entered, DVec3::X);
        let fresh = blows.0[0].weight();
        blows.0[0].age = LASTS * 0.5;
        assert!((blows.0[0].weight() - fresh / 2.0).abs() < 1e-4);
    }

    #[test]
    fn hits_from_one_enemy_add_up_to_one_arc() {
        let mut blows = Blows::default();
        let light = impact(Weapon::Pdc, Outcome::Stopped);
        blows.add(ShipId(1), &light, Deed::Stopped, DVec3::X);
        assert!(blows.0[0].force < FAINT, "one round makes no sign");
        for _ in 0..6 {
            blows.add(ShipId(1), &light, Deed::Stopped, DVec3::X);
        }
        assert!(blows.0.len() == 1 && blows.0[0].force > FAINT);
        let bounced = impact(Weapon::Slug, Outcome::Ricochet);
        blows.add(ShipId(2), &bounced, Deed::Stopped, DVec3::X);
        let mut broke = impact(Weapon::Slug, Outcome::Penetrated);
        broke.modules = vec![(0, ModuleState::Critical)];
        blows.add(ShipId(3), &broke, Deed::Stopped, DVec3::X);
        assert_eq!(blows.0.len(), 3);
        assert!(blows.0[2].force > blows.0[1].force && blows.0[2].pierced);
    }

    #[test]
    fn the_picture_is_of_the_worst_a_shooter_did() {
        let mut blows = Blows::default();
        let slug = impact(Weapon::Slug, Outcome::Penetrated);
        let radiator = Deed::Broke(ModuleKind::Radiator, 1.0);
        let reactor = Deed::Broke(ModuleKind::Reactor, 3.0);
        for deed in [Deed::Entered, radiator, reactor, Deed::Hurt, radiator] {
            blows.add(ShipId(1), &slug, deed, DVec3::X);
        }
        assert_eq!(blows.0[0].deed, reactor);
        let battle = crate::view::game::Setup::default().battle(3);
        let ship = battle.ship(ShipId(0));
        assert_eq!(Deed::of(ship, &slug), Deed::Entered);
        let bounced = impact(Weapon::Slug, Outcome::Ricochet);
        assert_eq!(Deed::of(ship, &bounced), Deed::Stopped);
        let mut broke = slug;
        broke.modules = vec![
            (0, ModuleState::Working),
            (1, ModuleState::Damaged),
            (2, ModuleState::Destroyed),
        ];
        let worst = ship.spec.modules[2].kind;
        assert_eq!(Deed::of(ship, &broke), Deed::Broke(worst, 3.0));
    }

    #[test]
    fn missiles_count_by_the_side_they_came_from() {
        let mut blows = Blows::default();
        let hit = impact(Weapon::Torpedo, Outcome::Penetrated);
        // The same launcher, from two sides, and another one beside the first.
        blows.add(ShipId(1), &hit, Deed::Stopped, DVec3::X);
        blows.add(ShipId(1), &hit, Deed::Stopped, DVec3::NEG_X);
        blows.add(ShipId(2), &hit, Deed::Stopped, DVec3::new(1.0, 0.1, 0.0));
        assert_eq!(blows.0.len(), 2);
        for index in 0..20 {
            let slug = impact(Weapon::Slug, Outcome::Penetrated);
            blows.add(ShipId(index + 5), &slug, Deed::Stopped, DVec3::X);
        }
        assert_eq!(blows.0.len(), MOST);
    }
}
