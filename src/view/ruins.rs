//! What is left of a part once it is lost: a burnt stump on the hull, and the rest of it
//! tumbling away. Nothing exists before something breaks, so a whole ship costs nothing.

use super::fx::Fx;
use super::game::{Game, Screen, step_battle};
use super::meshes::Builder;
use super::noise::hash;
use super::ships::{
    Parts, RailView, Scars, ShipView, Shipyard, Whole, add_scar, special_transform,
    turret_transform,
};
use super::world::{Palette, faction_index};
use crate::sim::ship::Ship;
use crate::sim::spec::{ModuleKind, Mount};
use crate::sim::{ShipId, math::Box3};
use bevy::math::DVec3;
use bevy::prelude::*;
use std::collections::{HashMap, VecDeque};
use std::f32::consts::TAU;

/// Loose pieces on the field at once, and seconds each one lasts.
const MOST_LOOSE: usize = 60;
const LOOSE: f32 = 16.0;
const SOOT: [f32; 3] = [0.035, 0.032, 0.03];
const BARE: [f32; 3] = [0.16, 0.14, 0.13];

/// Shapes shared by every ruin, one unit in radius.
#[derive(Resource)]
struct Shapes {
    /// Ring a turret stood on, with bent plates and cut cables.
    stump: Handle<Mesh>,
    /// Sleeve of torn petals around the bell of an engine, one unit long.
    bell: Handle<Mesh>,
    petal: Handle<Mesh>,
}

/// Parts already in ruins, and what stands in their place.
#[derive(Resource, Default)]
struct Ruins(HashMap<(ShipId, usize), Option<Entity>>);

/// Colours a gun had before it burnt.
#[derive(Component)]
struct Unburnt(Handle<StandardMaterial>);

/// A piece torn off, on its own from now on.
#[derive(Component)]
struct Loose {
    /// Where it was torn off, when, and how it lay.
    pos: DVec3,
    born: f64,
    turn: Quat,
    vel: DVec3,
    axis: Vec3,
    rate: f32,
    scale: Vec3,
}

#[derive(Resource, Default)]
struct Drifting(VecDeque<Entity>);

pub struct RuinsPlugin;

impl Plugin for RuinsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Ruins>()
            .init_resource::<Drifting>()
            .add_systems(Startup, forge)
            .add_systems(OnEnter(Screen::Battle), clear)
            .add_systems(
                Update,
                (ruin, char_guns, tumble)
                    .chain()
                    .after(step_battle)
                    .run_if(in_state(Screen::Battle)),
            );
    }
}

fn clear(mut ruins: ResMut<Ruins>, mut drifting: ResMut<Drifting>) {
    ruins.0.clear();
    drifting.0.clear();
}

fn stump() -> Builder {
    let mut b = Builder::new();
    for tooth in 0..11 {
        let roll = |n| hash(tooth, n, 71);
        let turn = Quat::from_rotation_z(tooth as f32 / 11.0 * TAU);
        let height = 0.12 + 0.5 * roll(1) * roll(2);
        let lean = Quat::from_rotation_y((roll(3) - 0.35) * 0.9);
        let foot = Transform::from_rotation(turn) * Transform::from_xyz(0.86, 0.0, 0.0);
        b.at(foot * Transform::from_rotation(lean), |b| {
            let half = Vec3::new(0.05, 0.25, height);
            b.block(
                Vec3::Z * height * 0.6,
                half,
                0.02,
                if tooth % 3 == 0 { BARE } else { SOOT },
            );
        });
    }
    b.block(Vec3::Z * 0.04, Vec3::new(0.8, 0.8, 0.1), 0.05, SOOT);
    for cable in 0..4 {
        let roll = |n| hash(cable, n, 72) - 0.5;
        let foot = Vec3::new(roll(1), roll(2), 0.1);
        let bend = foot + Vec3::new(roll(3) * 0.6, roll(4) * 0.6, 0.45);
        b.pipe(foot, bend, 0.05, 5, BARE);
        b.pipe(
            bend,
            bend + Vec3::new(roll(5), roll(6), 0.12),
            0.04,
            5,
            SOOT,
        );
    }
    b
}

fn bell() -> Builder {
    let mut b = Builder::new();
    for petal in 0..14 {
        let roll = |n| hash(petal, n, 73);
        if roll(1) < 0.2 {
            continue;
        }
        let turn = Quat::from_rotation_z(petal as f32 / 14.0 * TAU);
        let long = 0.55 + 0.6 * roll(2);
        // Blown outwards from the inside, more at the mouth than at the throat.
        let lean = Quat::from_rotation_y(0.1 + 0.4 * roll(3) * roll(3));
        let foot = Transform::from_rotation(turn) * Transform::from_xyz(0.86, 0.0, 0.0);
        b.at(foot * Transform::from_rotation(lean), |b| {
            let tone = if petal % 4 == 0 { BARE } else { SOOT };
            b.block(
                Vec3::Z * long * 0.5,
                Vec3::new(0.05, 0.2, long * 0.5),
                0.02,
                tone,
            );
        });
    }
    // The throat is choked with what fell into it.
    b.block(Vec3::Z * 0.25, Vec3::new(0.62, 0.62, 0.16), 0.2, SOOT);
    for rod in 0..5 {
        let roll = |n| hash(rod, n, 74) - 0.5;
        let foot = Vec3::new(roll(1), roll(2), 0.3);
        b.pipe(foot, foot + Vec3::new(roll(3), roll(4), 0.6), 0.04, 5, BARE);
    }
    b
}

fn forge(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    let mut petal = Builder::new();
    petal.block(Vec3::ZERO, Vec3::new(0.06, 0.3, 0.7), 0.02, BARE);
    petal.block(
        Vec3::new(0.14, 0.1, 0.4),
        Vec3::new(0.05, 0.2, 0.3),
        0.02,
        SOOT,
    );
    commands.insert_resource(Shapes {
        stump: meshes.add(stump().into_mesh()),
        bell: meshes.add(bell().into_mesh()),
        petal: meshes.add(petal.into_mesh()),
    });
}

/// How a lost part looks: what stays, in ship space, and what flies off.
struct Break {
    stays: Option<(Handle<Mesh>, Transform)>,
    leaves: Option<(Parts, Transform)>,
}

fn stump_of(mount: &Mount, radius: f32) -> Transform {
    let axis = mount.axis.as_vec3();
    Transform::from_translation(mount.position.as_vec3())
        .with_rotation(Quat::from_rotation_arc(Vec3::Z, axis))
        .with_scale(Vec3::splat(radius))
}

fn break_part(yard: &Shipyard, shapes: &Shapes, ship: &Ship, module: usize) -> Break {
    let spec = &ship.spec;
    let shape = spec.modules[module].shape;
    let of = |mounts: &[Mount]| mounts.iter().position(|mount| mount.module == module);
    let nothing = Break {
        stays: None,
        leaves: None,
    };
    match spec.modules[module].kind {
        ModuleKind::Pdc => of(&spec.pdcs).map_or(nothing, |gun| {
            let (mount, aim) = (spec.pdcs[gun], ship.pdcs[gun].aim.as_vec3());
            let (at, axis) = (mount.position.as_vec3(), mount.axis.as_vec3());
            Break {
                stays: Some((shapes.stump.clone(), stump_of(&mount, 1.25))),
                leaves: Some((
                    yard.cannon(spec.arms.cannon),
                    turret_transform(at, axis, aim),
                )),
            }
        }),
        ModuleKind::Special => {
            let found = of(&spec.specials).zip(spec.arms.special);
            found.map_or(nothing, |(gun, special)| {
                let mount = spec.specials[gun];
                let aim = ship.gadgets[gun].aim.as_vec3();
                Break {
                    stays: Some((
                        shapes.stump.clone(),
                        stump_of(&mount, 1.8 * mount.scale as f32),
                    )),
                    leaves: Some((
                        yard.special(special),
                        special_transform(&mount, special, aim),
                    )),
                }
            })
        }
        ModuleKind::Drive => {
            let (center, half) = (shape.center.as_vec3(), shape.half.as_vec3());
            // From halfway down the bell to a little past its mouth.
            let foot = center - Vec3::Z * half.z * 0.1;
            let radius = half.x * 1.22;
            Break {
                stays: Some((
                    shapes.bell.clone(),
                    Transform::from_translation(foot).with_scale(Vec3::new(
                        radius,
                        radius,
                        half.z * 1.25,
                    )),
                )),
                leaves: Some((
                    [Some(shapes.petal.clone()), None, None],
                    Transform::from_translation(center + Vec3::Z * half.z)
                        .with_scale(Vec3::splat(half.x)),
                )),
            }
        }
        ModuleKind::Radiator => yard.radiator(spec.class, module).map_or(nothing, |mesh| {
            let (at, half) = (shape.center.as_vec3(), shape.half.as_vec3());
            // A strip of the panel holds on to its boom; the rest is gone.
            let out = at.truncate().extend(0.0).normalize_or(Vec3::Y);
            let across = if half.x > half.y { Vec3::X } else { Vec3::Y };
            let width = half.dot(across);
            let squeeze = |share: f32| Vec3::ONE - across * (1.0 - share);
            Break {
                stays: Some((
                    mesh.clone(),
                    Transform::from_translation(at - out * width * 0.76).with_scale(squeeze(0.24)),
                )),
                leaves: Some((
                    [Some(mesh), None, None],
                    Transform::from_translation(at + out * width * 0.24).with_scale(squeeze(0.6)),
                )),
            }
        }),
        // The crew can mend a railgun, so it stays where it is: burnt, with its barrel down.
        ModuleKind::Railgun
        | ModuleKind::Bridge
        | ModuleKind::Engineering
        | ModuleKind::Quarters
        | ModuleKind::Reactor
        | ModuleKind::Tank
        | ModuleKind::Magazine
        | ModuleKind::Sensors
        | ModuleKind::Thrusters
        | ModuleKind::Tube
        | ModuleKind::Hangar => nothing,
    }
}

/// Outside of a part, seen from the keel: where its burn mark goes.
fn outside(shape: &Box3) -> (DVec3, DVec3) {
    let out = shape.center.with_z(0.0).try_normalize();
    let out = out.unwrap_or(DVec3::Y);
    (shape.center + out * shape.half.dot(out.abs()), out)
}

fn ruin(
    mut commands: Commands,
    game: Res<Game>,
    (yard, palette, shapes): (Res<Shipyard>, Res<Palette>, Res<Shapes>),
    mut ruins: ResMut<Ruins>,
    mut drifting: ResMut<Drifting>,
    mut scars: ResMut<Scars>,
    mut fx: ResMut<Fx>,
    views: Query<(Entity, &ShipView)>,
) {
    // What was lost before the battle leaves its stump, but no fireworks.
    let fresh = game.battle.time > 0.5;
    for (entity, view) in &views {
        let ship = game.battle.ship(view.0);
        for (index, module) in ship.modules.iter().enumerate() {
            let key = (ship.id, index);
            let lost = module.integrity <= 0.0
                && (module.kind.is_external() || module.kind == ModuleKind::Railgun);
            if !lost {
                // Hangar crews put craft back together.
                if let Some(Some(stump)) = ruins.0.remove(&key) {
                    commands.entity(stump).despawn();
                }
                continue;
            }
            if ship.destroyed || ruins.0.contains_key(&key) {
                continue;
            }
            let Break { stays, leaves } = break_part(&yard, &shapes, ship, index);
            let hull = &palette.wreck_hull[faction_index(ship.spec.faction)];
            let stump = stays.map(|(mesh, seat)| {
                commands
                    .spawn((
                        Whole(ship.id),
                        Mesh3d(mesh),
                        MeshMaterial3d(palette.wreck_machinery.clone()),
                        seat,
                        ChildOf(entity),
                    ))
                    .id()
            });
            ruins.0.insert(key, stump);
            let shape = &ship.spec.modules[index].shape;
            let size = shape.half.max_element().clamp(1.2, 7.0) as f32;
            let (place, out) = outside(shape);
            let who = (ship.id, entity);
            let (from, normal) = (place.as_vec3(), out.as_vec3());
            // The mark goes on the plate under the part.
            let plate = yard.classes.get(&ship.spec.class).and_then(|entry| {
                let start = from + normal * 6.0;
                let hit = entry.surface.cast(start, -normal, 30.0);
                hit.map(|(distance, normal)| (start - normal * distance, normal))
            });
            let (mark, face) = plate.unwrap_or((from, normal));
            add_scar(
                &mut commands,
                &yard,
                &palette,
                &mut scars,
                who,
                mark,
                face,
                size * 1.3,
            );
            if !fresh || ship.is_docked() {
                continue;
            }
            let world = ship.to_world(place);
            let away = ship.rot * out;
            fx.burst(world, ship.vel, size * 0.9);
            fx.smoulder(ship.id, place, out);
            let Some((parts, seat)) = leaves else {
                continue;
            };
            let roll = |n| hash(index as i32, n, ship.id.0 as u32 * 31 + 5) * 2.0 - 1.0;
            let push = away * f64::from(5.0 + 5.0 * roll(1).abs())
                + DVec3::new(roll(2).into(), roll(3).into(), roll(4).into()) * 3.0;
            let origin = ship.to_world(seat.translation.as_dvec3());
            let piece = commands
                .spawn((
                    Loose {
                        pos: origin,
                        born: game.battle.time,
                        turn: ship.rot.as_quat() * seat.rotation,
                        vel: ship.vel + push,
                        axis: Vec3::new(roll(5), roll(6), roll(7)).normalize_or(Vec3::X),
                        rate: 0.6 + 1.8 * roll(8).abs(),
                        scale: seat.scale,
                    },
                    Transform::from_translation(game.place(origin))
                        .with_rotation(ship.rot.as_quat() * seat.rotation)
                        .with_scale(seat.scale),
                    Visibility::default(),
                    DespawnOnExit(Screen::Battle),
                ))
                .with_children(|piece| {
                    for (mesh, material) in parts.iter().zip([hull, &palette.wreck_machinery]) {
                        if let Some(mesh) = mesh {
                            piece.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone())));
                        }
                    }
                })
                .id();
            drifting.0.push_back(piece);
        }
    }
}

/// Blackens railguns that are out of action, and paints them again once they are mended.
fn char_guns(
    mut commands: Commands,
    game: Res<Game>,
    palette: Res<Palette>,
    guns: Query<(&RailView, &Children)>,
    mut skins: Query<(&mut MeshMaterial3d<StandardMaterial>, Option<&Unburnt>)>,
) {
    for (gun, parts) in &guns {
        let ship = game.battle.ship(gun.ship);
        let module = ship.spec.railguns[gun.gun].module;
        let lost = ship.modules[module].integrity <= 0.0;
        for part in parts.iter() {
            let Ok((mut skin, before)) = skins.get_mut(part) else {
                continue;
            };
            match (lost, before) {
                (true, None) => {
                    commands.entity(part).insert(Unburnt(skin.0.clone()));
                    skin.0 = palette.wreck_machinery.clone();
                }
                (false, Some(before)) => {
                    skin.0 = before.0.clone();
                    commands.entity(part).remove::<Unburnt>();
                }
                (true, Some(_)) | (false, None) => {}
            }
        }
    }
}

fn tumble(
    mut commands: Commands,
    game: Res<Game>,
    mut drifting: ResMut<Drifting>,
    mut pieces: Query<(&Loose, &mut Transform)>,
) {
    let now = game.moment();
    while drifting.0.len() > MOST_LOOSE {
        if let Some(oldest) = drifting.0.pop_front() {
            commands.entity(oldest).despawn();
        }
    }
    drifting.0.retain(|entity| {
        let Ok((loose, mut transform)) = pieces.get_mut(*entity) else {
            // Spawned this very frame, or gone already.
            return true;
        };
        // Worked out from the start every time. Adding up frames would drift against the ships,
        // which move between fixed steps, and the piece would shake.
        let age = now - loose.born;
        // The last second it shrinks away, far off by then.
        let left = (LOOSE - age as f32).clamp(0.0, 1.0);
        transform.translation = game.place(loose.pos + loose.vel * age);
        transform.rotation =
            Quat::from_axis_angle(loose.axis, loose.rate * age as f32) * loose.turn;
        if left < 1.0 {
            transform.scale = loose.scale * left;
        }
        if left <= 0.0 {
            commands.entity(*entity).despawn();
        }
        left > 0.0
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::spec::{ShipClass, spec};

    #[test]
    fn ruins_are_light_and_fit_where_the_part_was() {
        for (name, mesh) in [("stump", stump()), ("bell", bell())] {
            assert!(
                (50..1_500).contains(&mesh.triangles()),
                "{name}: {}",
                mesh.triangles()
            );
            for point in &mesh.positions {
                assert!(
                    point.truncate().length() < 1.9,
                    "{name} sticks out at {point}"
                );
                assert!(
                    (-0.4..1.6).contains(&point.z),
                    "{name} sticks out at {point}"
                );
            }
        }
    }

    #[test]
    fn burn_marks_land_outside_the_part() {
        for class in ShipClass::EVERY {
            for module in &spec(class).modules {
                let (place, out) = outside(&module.shape);
                assert!(out.is_normalized() && place.is_finite(), "{class:?}");
                let inside = (place - module.shape.center).abs() - module.shape.half;
                assert!(inside.max_element() > -1e-6, "{class:?} {:?}", module.kind);
            }
        }
    }
}
