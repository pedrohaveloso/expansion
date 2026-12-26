//! Tracers, sparks, gas and explosions, batched into two meshes rebuilt every frame.

use super::camera::{MainCamera, Shake};
use super::game::{Game, Screen, step_battle};
use super::hulls::{pod_nozzles, pod_scale};
use super::noise::hash;
use super::ships::{Scars, ShipView, Shipyard, add_scar};
use super::world::{BEACON_LAYER, Palette, SpriteBatch};
use crate::sim::arms::{Method, Missile};
use crate::sim::damage::{Impact, Outcome, Weapon};
use crate::sim::ship::{Core, ModuleState, Ship};
use crate::sim::spec::{Faction, ModuleKind};
use crate::sim::{Event, Loss, ShipId};
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::math::DVec3;
use bevy::prelude::*;

const MAX_PARTICLES: usize = 9000;

#[derive(Clone, Copy)]
enum Look {
    Glow,
    Smoke,
    /// Stretched along its motion by this many seconds.
    Spark(f32),
}

struct Particle {
    pos: DVec3,
    vel: DVec3,
    age: f32,
    life: f32,
    size: [f32; 2],
    color: Vec3,
    look: Look,
}

/// Fading line left by a railgun slug, from the muzzle to wherever the slug got to.
struct Trail {
    round: u64,
    from: DVec3,
    head: DVec3,
    /// Velocity of the ship that fired; the line drifts along with it.
    vel: DVec3,
    age: f32,
}

/// Gas leaking from a hole in a hull.
struct Leak {
    ship: ShipId,
    point: DVec3,
    normal: DVec3,
    left: f32,
}

/// Explosion waiting its turn inside a wreck.
struct Fuse {
    ship: ShipId,
    /// From the ship's middle, world axes.
    place: DVec3,
    delay: f32,
    size: f32,
}

struct Flash {
    pos: DVec3,
    vel: DVec3,
    power: f32,
    age: f32,
}

#[derive(Resource, Default)]
pub struct Fx {
    particles: Vec<Particle>,
    trails: Vec<Trail>,
    leaks: Vec<Leak>,
    flashes: Vec<Flash>,
    fuses: Vec<Fuse>,
    dice: i32,
}

impl Fx {
    fn roll(&mut self) -> f32 {
        self.dice = self.dice.wrapping_add(1);
        hash(self.dice, self.dice >> 7, 9)
    }

    fn direction(&mut self) -> DVec3 {
        let z = self.roll() * 2.0 - 1.0;
        let angle = self.roll() * std::f32::consts::TAU;
        let ring = (1.0 - z * z).sqrt();
        Vec3::new(ring * angle.cos(), ring * angle.sin(), z).as_dvec3()
    }

    fn sparks(&mut self, pos: DVec3, vel: DVec3, dir: DVec3, count: usize, speed: f32, tint: Vec3) {
        for _ in 0..count {
            let spread = self.direction() * 0.75;
            let push = f64::from(speed * (0.25 + 0.75 * self.roll()));
            let life = 0.25 + 0.7 * self.roll();
            self.particles.push(Particle {
                pos,
                vel: vel + (dir + spread) * push,
                age: 0.0,
                life,
                size: [0.16, 0.05],
                color: tint,
                look: Look::Spark(0.05),
            });
        }
    }

    fn puff(&mut self, pos: DVec3, vel: DVec3, size: [f32; 2], life: f32, color: Vec3, look: Look) {
        self.particles.push(Particle {
            pos,
            vel,
            age: 0.0,
            life,
            size,
            color,
            look,
        });
    }

    /// A part being torn off a hull.
    pub fn burst(&mut self, pos: DVec3, vel: DVec3, size: f32) {
        self.explosion(pos, vel, size);
    }

    /// Smoke from where a part used to be, for a while.
    pub fn smoulder(&mut self, ship: ShipId, point: DVec3, normal: DVec3) {
        self.leaks.push(Leak {
            ship,
            point,
            normal,
            left: 14.0,
        });
        self.trim_leaks();
    }

    fn trim_leaks(&mut self) {
        if self.leaks.len() > 40 {
            self.leaks.remove(0);
        }
    }

    fn explosion(&mut self, pos: DVec3, vel: DVec3, size: f32) {
        let white = Vec3::new(1.0, 0.93, 0.8);
        self.puff(
            pos,
            vel,
            [size * 5.0, size * 0.6],
            0.22,
            white * 30.0,
            Look::Glow,
        );
        self.puff(
            pos,
            vel,
            [size * 1.4, size * 4.2],
            0.75,
            Vec3::new(1.0, 0.45, 0.16) * 3.2,
            Look::Glow,
        );
        for _ in 0..26 {
            // Vacuum: gas keeps expanding at constant speed and simply thins out.
            let push = self.direction() * f64::from(size * (1.5 + 5.0 * self.roll()));
            let life = 0.5 + 0.9 * self.roll();
            let hot = Vec3::new(1.0, 0.62, 0.36) * (0.35 + 0.8 * self.roll());
            self.puff(
                pos,
                vel + push,
                [size * 0.4, size * 1.5],
                life,
                hot,
                Look::Smoke,
            );
        }
        let count = (30.0 + size * 5.0).min(160.0) as usize;
        for _ in 0..count {
            let push = self.direction() * f64::from(size * (6.0 + 26.0 * self.roll()));
            let life = 0.5 + 1.6 * self.roll();
            self.particles.push(Particle {
                pos,
                vel: vel + push,
                age: 0.0,
                life,
                size: [0.1 + size * 0.02, 0.03],
                color: Vec3::new(1.0, 0.62, 0.28) * 7.0,
                look: Look::Spark(0.06),
            });
        }
        self.flashes.push(Flash {
            pos,
            vel,
            power: size,
            age: 0.0,
        });
    }
}

#[derive(Component)]
enum Batch {
    Blend,
    Add,
    /// Additive, seen by the main camera only.
    Beacon,
}

#[derive(Component)]
struct FlashLight(usize);

pub struct FxPlugin;

impl Plugin for FxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Fx>()
            .add_systems(Startup, spawn_batches)
            .add_systems(OnEnter(Screen::Battle), clear)
            .add_systems(OnExit(Screen::Battle), clear)
            .add_systems(
                Update,
                (react, simulate)
                    .chain()
                    .after(step_battle)
                    .run_if(in_state(Screen::Battle)),
            )
            .add_systems(PostUpdate, draw.before(TransformSystems::Propagate));
    }
}

fn spawn_batches(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, palette: Res<Palette>) {
    for kind in [Batch::Blend, Batch::Add, Batch::Beacon] {
        let mut batch = SpriteBatch::default();
        batch.quad(Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, Vec4::ZERO, 0);
        let (material, layer) = match kind {
            Batch::Blend => (&palette.sprites_blend, 0),
            Batch::Add => (&palette.sprites_add, 0),
            Batch::Beacon => (&palette.sprites_add, BEACON_LAYER),
        };
        commands.spawn((
            kind,
            RenderLayers::layer(layer),
            Mesh3d(meshes.add(batch.into_mesh(RenderAssetUsages::default()))),
            MeshMaterial3d(material.clone()),
            Transform::default(),
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
    for slot in 0..3 {
        commands.spawn((
            FlashLight(slot),
            PointLight {
                intensity: 0.0,
                range: 900.0,
                color: Color::srgb(1.0, 0.8, 0.55),
                ..default()
            },
            Transform::default(),
        ));
    }
}

fn clear(mut fx: ResMut<Fx>) {
    *fx = Fx::default();
}

/// Away from the middle of the field; rocks have no better idea of "out" to offer here.
fn fx_up(pos: &DVec3) -> DVec3 {
    pos.normalize_or(DVec3::Y)
}

/// Turns simulation events into effects.
fn react(
    mut commands: Commands,
    game: Res<Game>,
    yard: Res<Shipyard>,
    palette: Res<Palette>,
    mut fx: ResMut<Fx>,
    mut scars: ResMut<Scars>,
    mut shake: ResMut<Shake>,
    views: Query<(Entity, &ShipView)>,
) {
    let fx = &mut *fx;
    for event in &game.events {
        match event {
            Event::RailFired { ship, gun, round } => {
                let shooter = game.battle.ship(*ship);
                let mount = shooter.spec.railguns[*gun];
                let aim = shooter.railguns[*gun].aim;
                let muzzle = game.on_screen(shooter.to_world(mount.muzzle(aim)), shooter.vel);
                fx.trails.push(Trail {
                    round: *round,
                    from: muzzle,
                    head: muzzle,
                    vel: shooter.vel,
                    age: 0.0,
                });
                let dir = shooter.rot * aim;
                let blue = Vec3::new(0.5, 0.75, 1.0);
                fx.puff(
                    muzzle,
                    shooter.vel,
                    [16.0, 3.0],
                    0.16,
                    blue * 18.0,
                    Look::Glow,
                );
                fx.sparks(muzzle, shooter.vel, dir, 22, 260.0, blue * 8.0);
                if *ship == game.watched().id {
                    shake.add(0.35);
                }
            }
            Event::TorpedoLaunched { ship, .. } => {
                let shooter = game.battle.ship(*ship);
                if let Some(torpedo) = game.battle.torpedoes.last() {
                    for _ in 0..8 {
                        let push = fx.direction() * 9.0 - torpedo.nose * 6.0;
                        let gas = Vec3::splat(0.5);
                        fx.puff(
                            torpedo.pos,
                            shooter.vel + push,
                            [0.6, 5.0],
                            1.1,
                            gas,
                            Look::Smoke,
                        );
                    }
                }
            }
            Event::SpecialFired { ship, gun } => {
                let shooter = game.battle.ship(*ship);
                let Some(weapon) = shooter.spec.arms.special else {
                    continue;
                };
                let mount = shooter.spec.specials[*gun];
                let aim = shooter.gadgets[*gun].aim;
                let muzzle = mount.position + mount.axis * 0.9 * mount.scale + aim * mount.reach;
                let muzzle = game.on_screen(shooter.to_world(muzzle), shooter.vel);
                let dir = shooter.rot * aim;
                let fire = Vec3::new(1.0, 0.68, 0.34);
                match weapon.spec().method {
                    Method::Howitzer => {
                        fx.puff(
                            muzzle,
                            shooter.vel,
                            [11.0, 3.0],
                            0.14,
                            fire * 16.0,
                            Look::Glow,
                        );
                        fx.sparks(muzzle, shooter.vel, dir, 12, 130.0, fire * 6.0);
                        for _ in 0..5 {
                            let push = dir * 45.0 + fx.direction() * 12.0;
                            let smoke = Vec3::splat(0.42);
                            fx.puff(
                                muzzle,
                                shooter.vel + push,
                                [1.0, 9.0],
                                0.9,
                                smoke,
                                Look::Smoke,
                            );
                        }
                        if *ship == game.watched().id {
                            shake.add(0.5);
                        }
                    }
                    Method::Rockets => {
                        fx.puff(
                            muzzle,
                            shooter.vel,
                            [3.4, 1.0],
                            0.12,
                            fire * 9.0,
                            Look::Glow,
                        );
                        let push = shooter.vel - dir * 30.0;
                        let smoke = Vec3::new(0.62, 0.60, 0.58);
                        fx.puff(muzzle, push, [0.6, 5.0], 0.8, smoke, Look::Smoke);
                        if *ship == game.watched().id {
                            shake.add(0.08);
                        }
                    }
                    Method::Mines(_) => {
                        let gas = Vec3::splat(0.5);
                        fx.puff(
                            muzzle,
                            shooter.vel + dir * 12.0,
                            [0.6, 4.0],
                            0.9,
                            gas,
                            Look::Smoke,
                        );
                    }
                    Method::Laser => {}
                }
            }
            Event::CraftLaunched { craft, .. } => {
                let ship = game.battle.ship(*craft);
                for _ in 0..7 {
                    let push = fx.direction() * 9.0 - ship.forward() * 8.0;
                    let steam = Vec3::splat(0.55);
                    fx.puff(
                        ship.pos,
                        ship.vel + push,
                        [0.8, 6.0],
                        1.2,
                        steam,
                        Look::Smoke,
                    );
                }
            }
            Event::TorpedoKilled { pos, vel } => {
                fx.explosion(game.on_screen(*pos, *vel), *vel, 7.0);
            }
            Event::Detonation { pos, vel } => {
                fx.explosion(*pos, *vel * 0.2 + game.watched().vel * 0.8, 20.0);
                let distance = pos.distance(game.watched().pos) as f32;
                shake.add((260.0 / distance.max(60.0)).min(2.2));
            }
            Event::Impact { ship, impact, .. } => {
                let view = views.iter().find(|(_, view)| view.0 == *ship);
                let entity = view.map(|(entity, _)| (*ship, entity));
                show_impact(
                    &mut commands,
                    &game,
                    (&yard, &palette),
                    fx,
                    &mut scars,
                    *ship,
                    entity,
                    impact,
                );
                if *ship == game.watched().id {
                    shake.add(match impact.weapon {
                        Weapon::Laser => 0.0,
                        Weapon::Pdc | Weapon::Fragment => 0.05,
                        Weapon::Rocket => 0.35,
                        Weapon::Shell => 0.7,
                        Weapon::Slug => 1.3,
                        Weapon::Torpedo => 1.8,
                    });
                }
            }
            Event::ShipDestroyed { ship, cause } => {
                let lost = game.battle.ship(*ship);
                let size = lost.spec.length as f32;
                let heart = lost.part_position(Some(cause.part()));
                let at = game.on_screen(heart, lost.vel);
                let force = if *cause == Loss::Collision { 0.35 } else { 1.0 };
                fx.explosion(at, lost.vel, size * force);
                // Whatever else was under pressure goes over the next seconds.
                for _ in 0..(size / 9.0).clamp(5.0, 18.0) as usize {
                    let along = f64::from(fx.roll() - 0.5) * lost.spec.length * 0.8;
                    let spread = fx.direction() * lost.spec.length * 0.05;
                    let place = lost.forward() * along + spread;
                    let delay = 0.15 + 3.2 * fx.roll().powi(2);
                    let blast = size * (0.05 + 0.16 * fx.roll());
                    fx.fuses.push(Fuse {
                        ship: *ship,
                        place,
                        delay,
                        size: blast,
                    });
                }
                shake.add(1.6 * force);
            }
            Event::CoreEjected { ship } => {
                let lost = game.battle.ship(*ship);
                let stern = lost.to_world(DVec3::Z * lost.spec.length * 0.35);
                let drift = lost.vel - lost.forward() * 40.0;
                fx.puff(
                    stern,
                    drift,
                    [12.0, 26.0],
                    4.0,
                    Vec3::new(0.5, 0.8, 1.0) * 5.0,
                    Look::Glow,
                );
            }
            Event::RockHit { pos, weapon } => {
                let (count, speed, size) = match weapon {
                    Weapon::Slug => (60, 260.0, 26.0),
                    Weapon::Shell | Weapon::Rocket => (24, 150.0, 12.0),
                    Weapon::Pdc | Weapon::Torpedo | Weapon::Fragment | Weapon::Laser => {
                        (2, 60.0, 3.0)
                    }
                };
                let still = DVec3::ZERO;
                fx.sparks(
                    *pos,
                    still,
                    fx_up(pos),
                    count,
                    speed,
                    Vec3::new(1.0, 0.72, 0.42) * 5.0,
                );
                let dust = Vec3::new(0.52, 0.47, 0.42);
                fx.puff(
                    *pos,
                    still,
                    [size * 0.4, size * 2.0],
                    2.6,
                    dust,
                    Look::Smoke,
                );
            }
            Event::Collision { ship, speed } => {
                let hull = game.battle.ship(*ship);
                let at = game.on_screen(hull.pos, hull.vel);
                for _ in 0..12 {
                    let offset = fx.direction() * hull.spec.length * 0.2;
                    let push = fx.direction() * 20.0;
                    let dust = Vec3::new(0.62, 0.58, 0.54);
                    fx.puff(
                        at + offset,
                        hull.vel + push,
                        [3.0, 16.0],
                        2.4,
                        dust,
                        Look::Smoke,
                    );
                }
                if *ship == game.watched().id {
                    shake.add((*speed as f32 / 40.0).clamp(0.4, 2.6));
                }
            }
            Event::CraftLanded { .. }
            | Event::Defeated { .. }
            | Event::Reinforcements { .. }
            | Event::Wave { .. }
            | Event::DecoyDropped { .. }
            | Event::ModuleDamaged { .. }
            | Event::ModuleRepaired { .. }
            | Event::CrewHurt { .. }
            | Event::HelmRelieved { .. }
            | Event::FireStarted { .. }
            | Event::CoreBreaching { .. } => {}
        }
    }
}

fn show_impact(
    commands: &mut Commands,
    game: &Game,
    (yard, palette): (&Shipyard, &Palette),
    fx: &mut Fx,
    scars: &mut Scars,
    id: ShipId,
    entity: Option<(ShipId, Entity)>,
    impact: &Impact,
) {
    let ship = game.battle.ship(id);
    let Some(entry) = yard.classes.get(&ship.spec.class) else {
        return;
    };
    let dir = impact.dir.as_vec3();
    // Hit volumes are boxes; find the visible plate behind or in front of the contact.
    let surface = |point: DVec3, dir: Vec3| {
        let origin = point.as_vec3() - dir * 14.0;
        entry
            .surface
            .cast(origin, dir, 40.0)
            .map(|(distance, normal)| (origin + dir * distance, normal))
    };
    let (count, speed, size) = match impact.weapon {
        Weapon::Pdc => (4, 90.0, 0.42),
        Weapon::Fragment => (3, 60.0, 0.35),
        Weapon::Laser => (2, 40.0, 0.7),
        Weapon::Rocket => (26, 220.0, 1.6),
        Weapon::Shell => (40, 260.0, 2.4),
        Weapon::Slug => (70, 420.0, 1.9),
        Weapon::Torpedo => (90, 320.0, 5.5),
    };
    let hot = Vec3::new(1.0, 0.7, 0.36) * 9.0;
    let (point, normal) =
        surface(impact.entry, dir).unwrap_or((impact.entry.as_vec3(), impact.normal.as_vec3()));
    let world = game.on_screen(ship.to_world(point.as_dvec3()), ship.vel);
    let out = ship.rot * normal.as_dvec3();
    let bounce = if impact.outcome == Outcome::Ricochet {
        out + ship.rot * impact.dir
    } else {
        out
    };
    fx.sparks(world, ship.vel, bounce, count, speed, hot);
    fx.puff(
        world,
        ship.vel,
        [size * 3.0, size],
        0.12,
        hot * 2.0,
        Look::Glow,
    );
    if matches!(impact.weapon, Weapon::Rocket | Weapon::Shell) {
        fx.explosion(world, ship.vel, size * 1.6);
    }
    if let Some(entity) = entity {
        add_scar(commands, yard, palette, scars, entity, point, normal, size);
    }
    if let Some(exit) = impact.exit {
        let (point, normal) = surface(exit, -dir).unwrap_or((exit.as_vec3(), impact.dir.as_vec3()));
        let world = game.on_screen(ship.to_world(point.as_dvec3()), ship.vel);
        let out = ship.rot * impact.dir;
        fx.sparks(world, ship.vel, out, count * 2, speed * 1.3, hot);
        if let Some(entity) = entity {
            add_scar(
                commands,
                yard,
                palette,
                scars,
                entity,
                point,
                normal,
                size * 1.35,
            );
        }
        if !matches!(impact.weapon, Weapon::Pdc | Weapon::Laser) {
            fx.leaks.push(Leak {
                ship: id,
                point: point.as_dvec3(),
                normal: impact.dir,
                left: 5.0,
            });
        }
    }
    if matches!(impact.weapon, Weapon::Slug | Weapon::Torpedo) && impact.outcome != Outcome::Stopped
    {
        fx.leaks.push(Leak {
            ship: id,
            point: point.as_dvec3(),
            normal: normal.as_dvec3(),
            left: 7.0,
        });
    }
    fx.trim_leaks();
}

fn simulate(game: Res<Game>, mut fx: ResMut<Fx>) {
    if game.paused {
        return;
    }
    let fx = &mut *fx;
    let dt = game.frame_time;
    let step = f64::from(dt);
    fx.particles.retain_mut(|p| {
        p.age += dt;
        p.pos += p.vel * step;
        p.age < p.life
    });
    fx.trails.retain_mut(|t| {
        t.age += dt;
        t.from += t.vel * step;
        t.head += t.vel * step;
        t.age < 1.1
    });
    fx.flashes.retain_mut(|f| {
        f.age += dt;
        f.pos += f.vel * step;
        f.age < 0.5
    });

    let mut due = Vec::new();
    fx.fuses.retain_mut(|fuse| {
        fuse.delay -= dt;
        if fuse.delay <= 0.0 {
            due.push((fuse.ship, fuse.place, fuse.size));
        }
        fuse.delay > 0.0
    });
    for (ship, place, size) in due {
        let ship = game.battle.ship(ship);
        fx.explosion(game.position(ship) + place, ship.vel, size);
    }

    let leaks = std::mem::take(&mut fx.leaks);
    for mut leak in leaks {
        leak.left -= dt;
        if leak.left <= 0.0 {
            continue;
        }
        let ship = game.battle.ship(leak.ship);
        if fx.roll() < dt * 40.0 {
            let push = ship.rot * leak.normal * f64::from(14.0 + 16.0 * fx.roll());
            let scatter = fx.direction() * 3.0;
            let strength = (leak.left / 7.0).min(1.0);
            let gas = Vec3::new(0.80, 0.86, 0.94) * 0.85 * strength;
            let pos = game.on_screen(ship.to_world(leak.point), ship.vel);
            fx.puff(
                pos,
                ship.vel + push + scatter,
                [0.4, 5.5],
                1.5,
                gas,
                Look::Smoke,
            );
        }
        fx.leaks.push(leak);
    }
    for ship in game.battle.ships.iter().filter(|ship| ship.is_present()) {
        // Fires glow through the holes; a failing core arcs along the stern.
        if let Core::Breaching(_) = ship.core
            && !ship.destroyed
            && fx.roll() < dt * 30.0
        {
            let offset = fx.direction() * ship.spec.length * 0.09;
            let pos = ship.to_world(DVec3::Z * ship.spec.length * 0.32 + offset);
            fx.sparks(
                pos,
                ship.vel,
                offset.normalize(),
                6,
                60.0,
                Vec3::new(0.5, 0.8, 1.0) * 9.0,
            );
        }
        // What is about to give out sparks now and then.
        if !ship.destroyed && fx.roll() < dt * 5.0 {
            let pick = (fx.roll() * ship.modules.len() as f32) as usize;
            let part = ship.modules.get(pick);
            if part.is_some_and(|m| m.kind.is_external() && m.state() == ModuleState::Critical) {
                let place = ship.spec.modules[pick].shape.center;
                let out = place.with_z(0.0).normalize_or(DVec3::Y);
                let pos = ship.to_world(place + out * 1.5);
                let hot = Vec3::new(1.0, 0.72, 0.35) * 8.0;
                fx.sparks(pos, ship.vel, ship.rot * out, 7, 30.0, hot);
            }
        }
        let burning = ship.modules.iter().any(|m| m.fire > 0.05);
        if ship.destroyed && fx.roll() < dt * 6.0 {
            let pos = ship.to_world(fx.direction() * ship.spec.length * 0.2);
            let ember = Vec3::new(1.0, 0.42, 0.14) * 1.6;
            fx.puff(pos, ship.vel, [2.0, 9.0], 1.4, ember, Look::Smoke);
        } else if burning && fx.roll() < dt * 10.0 {
            let pos = ship.to_world(fx.direction() * ship.spec.length * 0.08);
            fx.puff(
                pos,
                ship.vel,
                [1.0, 4.0],
                0.8,
                Vec3::new(1.0, 0.5, 0.2) * 1.4,
                Look::Glow,
            );
        }
    }
    for trail in &mut fx.trails {
        let slug = game.battle.rounds.iter().find(|r| r.id == trail.round);
        if let Some(slug) = slug {
            trail.head = game.blend(slug.prev_pos, slug.pos);
            trail.age = trail.age.min(0.15);
        }
    }
    for round in &game.battle.rounds {
        // Rockets burn for the first second of their flight.
        if round.weapon == Weapon::Rocket && round.age < 1.0 && fx.roll() < dt * 30.0 {
            let smoke = Vec3::new(0.60, 0.58, 0.56);
            let owner = game.battle.ship(round.owner).vel;
            let drift = owner.lerp(round.vel, 0.25);
            fx.puff(
                game.on_screen(round.pos, round.vel),
                drift,
                [0.7, 3.4],
                0.8,
                smoke,
                Look::Smoke,
            );
        }
    }
    for torpedo in game.battle.torpedoes.iter().filter(|t| t.is_burning()) {
        if fx.roll() < dt * 26.0 {
            let back = game.on_screen(torpedo.pos, torpedo.vel) - torpedo.nose * 4.0;
            let drift = torpedo.vel - torpedo.nose * 160.0;
            fx.puff(
                back,
                drift,
                [1.4, 6.0],
                1.0,
                Vec3::new(0.62, 0.70, 0.86),
                Look::Smoke,
            );
        }
    }
    let excess = fx.particles.len().saturating_sub(MAX_PARTICLES);
    fx.particles.drain(..excess);
}

fn closest_on_segment(a: Vec3, b: Vec3, point: Vec3) -> Vec3 {
    let along = b - a;
    let t = (point - a).dot(along) / along.length_squared().max(1e-6);
    a + along * t.clamp(0.0, 1.0)
}

struct Jet {
    /// Ship space.
    nozzle: Vec3,
    /// Way the gas leaves, ship space.
    dir: Vec3,
    /// 0..=1
    force: f32,
    size: f32,
}

/// Nozzles that must be firing for the ship to be turning and sliding the way it is.
fn thruster_jets(ship: &Ship) -> Vec<Jet> {
    const LEAST: f32 = 0.06;
    let mut jets = Vec::new();
    let slide = if ship.can_steer() {
        ship.controls.strafe.as_vec3()
    } else {
        Vec3::ZERO
    };
    let torque = ship.torque.as_vec3();
    if ship.destroyed || slide.length() + torque.length() < LEAST {
        return jets;
    }
    let size = pod_scale(&ship.spec);
    for module in ship.spec.modules_of(ModuleKind::Thrusters) {
        let health = ship.modules[module].output() as f32;
        if health <= 0.0 {
            continue;
        }
        let pod = ship.spec.modules[module].shape.center.as_vec3();
        for (dir, reach) in pod_nozzles(pod.x.signum()) {
            // Gas one way, push the other.
            let push = -dir;
            let turning = pod.cross(push).normalize_or_zero().dot(torque);
            let force = (slide.dot(push) + turning).clamp(0.0, 1.0) * health;
            if force > LEAST {
                jets.push(Jet {
                    nozzle: pod + dir * (reach + 0.42) * size,
                    dir,
                    force,
                    size,
                });
            }
        }
    }
    jets
}

fn tracer_color(faction: Faction) -> Vec3 {
    match faction {
        Faction::Earth => Vec3::new(1.0, 0.74, 0.30),
        Faction::Venus => Vec3::new(1.0, 0.36, 0.26),
        Faction::Saturn => Vec3::new(0.52, 1.0, 0.42),
    }
}

fn laser_color(faction: Faction) -> Vec3 {
    match faction {
        Faction::Earth => Vec3::new(0.35, 0.72, 1.0),
        Faction::Venus => Vec3::new(0.86, 0.42, 1.0),
        Faction::Saturn => Vec3::new(0.40, 1.0, 0.80),
    }
}

fn draw(
    game: Option<Res<Game>>,
    screen: Res<State<Screen>>,
    fx: Res<Fx>,
    camera: Single<(&Transform, &Projection), With<MainCamera>>,
    batches: Query<(&Batch, &Mesh3d)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut lights: Query<(&FlashLight, &mut PointLight, &mut Transform), Without<MainCamera>>,
) {
    let (view, projection) = *camera;
    let eye = view.translation;
    let zoom = match projection {
        Projection::Perspective(lens) => (lens.fov * 0.5).tan(),
        Projection::Orthographic(_) | Projection::Custom(_) => 0.5,
    };
    // World size of roughly one screen pixel, per metre of distance.
    let pixel = zoom * 2.0 / 1080.0;
    let mut add = SpriteBatch::default();
    let mut blend = SpriteBatch::default();
    let mut beacon = SpriteBatch::default();
    let still = Vec4::ZERO;
    add.quad(Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, still, 0);
    blend.quad(Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, still, 1);
    beacon.quad(Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, still, 0);

    // The last battle outlives its screen; its lights should not.
    if let Some(game) = game.filter(|_| *screen.get() == Screen::Battle) {
        let facing = |at: Vec3| {
            let to_eye = (eye - at).normalize_or(Vec3::Z);
            let side = view.up().cross(to_eye).normalize_or(Vec3::X);
            (side, to_eye.cross(side))
        };
        let ahead = view.forward();
        let mark = game.target.map(|id| game.place(game.battle.ship(id).pos));
        let mut line = |a: Vec3, b: Vec3, width: f32, color: Vec3| {
            if ahead.dot(a - eye) < 0.0 && ahead.dot(b - eye) < 0.0 {
                return;
            }
            // Each end faces the camera on its own: long trails pass close by one of them.
            let side = |at: Vec3| (b - a).cross(eye - at).normalize_or_zero();
            let sides = [side(a), side(b)];
            let least = [a, b].map(|at| at.distance(eye) * pixel * 0.85);
            // Thinner than a pixel, only its beacon is seen, except through the telescope.
            let seen = least[0].min(least[1]) < width;
            if seen || mark.is_some_and(|mark| mark.distance_squared(b) < 4.0e6) {
                add.ribbon([a, b], sides.map(|side| side * width), color.extend(1.0));
            }
            if least[0].max(least[1]) > width {
                let sides = [
                    sides[0] * least[0].max(width),
                    sides[1] * least[1].max(width),
                ];
                beacon.ribbon([a, b], sides, color.extend(1.0));
            }
        };
        let my_velocity = game.watched().vel;
        for round in &game.battle.rounds {
            let owner = game.battle.ship(round.owner);
            let head = game.place(game.blend(round.prev_pos, round.pos));
            let motion = (round.vel - my_velocity).as_vec3();
            // A streak cannot be longer than the distance flown, or it would stick out behind the gun.
            let flown = round.age as f32;
            match round.weapon {
                Weapon::Slug => line(
                    head - motion * flown.min(0.012),
                    head,
                    0.5,
                    Vec3::new(0.7, 0.88, 1.0) * 22.0,
                ),
                Weapon::Shell => {
                    let tint = Vec3::new(1.0, 0.58, 0.22) * 14.0;
                    line(head - motion * flown.min(0.010), head, 0.42, tint);
                }
                Weapon::Rocket => {
                    let glow = if round.age < 1.0 { 12.0 } else { 2.5 };
                    let tint = Vec3::new(1.0, 0.70, 0.40) * glow;
                    line(head - motion * flown.min(0.008), head, 0.24, tint);
                }
                Weapon::Pdc | Weapon::Torpedo | Weapon::Fragment | Weapon::Laser => {
                    let fade = (round.life as f32 * 1.6).min(1.0);
                    let tint = tracer_color(owner.spec.faction) * 6.5 * fade;
                    line(head - motion * flown.min(0.013), head, 0.13, tint);
                }
            }
        }
        for beam in &game.battle.beams {
            // Nobody sees a laser cross empty space; what shows is dust and vapour around
            // the ship, and the spot it burns. The faint line is there for the crew.
            let from = game.place(game.on_screen(beam.from, beam.drift[0]));
            let to = game.place(game.on_screen(beam.to, beam.drift[1]));
            let tint = laser_color(game.battle.ship(beam.ship).spec.faction);
            let near = from + (to - from).normalize_or_zero() * from.distance(to).min(260.0);
            line(from, near, 0.16, tint * 2.6);
            line(near, to, 0.05, tint * 0.8);
            line(to - Vec3::Y * 0.01, to + Vec3::Y * 0.01, 1.8, tint * 22.0);
        }
        for trail in &fx.trails {
            let fade = (1.0 - trail.age / 1.1).powi(3);
            let tint = Vec3::new(0.30, 0.52, 1.0) * 1.5 * fade;
            let (from, head) = (game.place(trail.from), game.place(trail.head));
            // Pieces are finer near the camera, where a long quad would warp.
            let nearest = closest_on_segment(from, head, eye);
            let width = 0.25 + trail.age * 0.7;
            for end in [from, head] {
                let (mut at, reach) = (nearest, end.distance(nearest));
                let mut step = 40.0;
                while reach > 1.0 && at.distance(nearest) < reach - 0.5 {
                    let next = nearest
                        + (end - nearest) / reach * (at.distance(nearest) + step).min(reach);
                    line(at, next, width, tint);
                    at = next;
                    step *= 2.2;
                }
            }
        }
        for particle in &fx.particles {
            let t = particle.age / particle.life;
            let at = game.place(particle.pos);
            let size = particle.size[0] + (particle.size[1] - particle.size[0]) * t;
            let fade = (1.0 - t).powi(2);
            if let Look::Spark(stretch) = particle.look {
                let motion = (particle.vel - my_velocity).as_vec3() * stretch;
                line(at - motion, at, size, particle.color * fade);
            }
        }
        for particle in &fx.particles {
            let t = particle.age / particle.life;
            let at = game.place(particle.pos);
            let size = particle.size[0] + (particle.size[1] - particle.size[0]) * t;
            let fade = (1.0 - t).powi(2);
            let (side, up) = facing(at);
            match particle.look {
                Look::Glow => {
                    add.quad(
                        at,
                        side * size,
                        up * size,
                        (particle.color * fade).extend(1.0),
                        0,
                    );
                }
                Look::Smoke => {
                    let color = particle.color.extend(fade * 0.55);
                    blend.quad(at, side * size, up * size, color, 1);
                }
                Look::Spark(_) => {}
            }
        }
        let mut lamp = |at: Vec3, size: f32, least_pixels: f32, color: Vec3| {
            let (side, up) = facing(at);
            let least = at.distance(eye) * pixel * least_pixels;
            add.quad(at, side * size, up * size, color.extend(1.0), 0);
            if least > size {
                beacon.quad(at, side * least, up * least, color.extend(1.0), 0);
            }
        };
        for torpedo in &game.battle.torpedoes {
            if torpedo.is_burning() {
                let at = game.place(game.blend(torpedo.prev_pos, torpedo.pos));
                let tail = at - torpedo.nose.as_vec3() * 3.2;
                let hot = Vec3::new(1.0, 0.66, 0.38);
                lamp(tail, 2.6, 5.0, hot * 9.0);
                lamp(tail, 10.0, 14.0, hot * 0.7);
            }
        }
        for beam in &game.battle.beams {
            let at = game.place(game.on_screen(beam.to, beam.drift[1]));
            let tint = laser_color(game.battle.ship(beam.ship).spec.faction);
            lamp(at, 2.4, 5.0, tint * 12.0);
        }
        for mine in game.battle.torpedoes.iter().filter(|t| t.is_waiting()) {
            // Ours blink for us; theirs are dark until they jump.
            let ours = mine.team == game.watched().team && mine.model != Missile::Caravela;
            if ours && (game.battle.time * 0.8 + mine.id as f64 * 0.37).fract() < 0.12 {
                let at = game.place(game.blend(mine.prev_pos, mine.pos));
                lamp(at, 1.0, 3.0, Vec3::new(0.3, 1.0, 0.6) * 6.0);
            }
        }
        for decoy in &game.battle.decoys {
            let at = game.place(game.blend(decoy.prev_pos, decoy.pos));
            let fade = (1.0 - decoy.age as f32 / 10.0).max(0.0);
            lamp(at, 3.0, 6.0, Vec3::new(1.0, 0.9, 0.7) * 14.0 * fade);
        }
        for ship in game.battle.ships.iter().filter(|ship| ship.is_present()) {
            let transform = game.ship_transform(ship);
            for drive in ship.spec.modules_of(ModuleKind::Drive) {
                let burn = (ship.burn * ship.modules[drive].output()) as f32;
                if burn <= 0.004 {
                    continue;
                }
                let shape = ship.spec.modules[drive].shape;
                let exit = shape.center + DVec3::Z * shape.half.z * 1.15;
                let at = transform.transform_point(exit.as_vec3());
                let size = shape.half.x as f32 * 2.5;
                let hot = Vec3::new(0.62, 0.80, 1.0);
                lamp(
                    at,
                    size * (0.5 + 0.5 * burn),
                    5.0 + 7.0 * burn,
                    hot * (1.5 + 3.0 * burn),
                );
                let haze = Vec3::new(0.34, 0.55, 1.0) * 0.05 * (0.4 + burn);
                lamp(at, size * 2.2, 0.0, haze);
            }
            for jet in thruster_jets(ship) {
                let at = transform.transform_point(jet.nozzle);
                let dir = transform.rotation * jet.dir;
                let flicker = 0.8 + 0.4 * hash(fx.dice.wrapping_add(jet.nozzle.z as i32), 3, 8);
                let gas = Vec3::new(0.72, 0.86, 1.0) * jet.force * flicker;
                // Overlapping puffs that widen and thin out read as a cone of cold gas.
                let reach = jet.size * 8.5 * (0.45 + 0.55 * jet.force);
                for puff in 0..14 {
                    let t = puff as f32 / 13.0;
                    let light = 3.2 * (1.0 - t).powi(3) + 0.03;
                    lamp(
                        at + dir * reach * t * t,
                        jet.size * (0.42 + 1.9 * t * t),
                        0.0,
                        gas * light,
                    );
                }
            }
        }
        for (light, mut point, mut transform) in &mut lights {
            let flash = fx.flashes.iter().rev().nth(light.0);
            point.intensity = flash.map_or(0.0, |f| {
                (1.0 - f.age / 0.5).powi(3) * f.power * f.power * 1.5e6
            });
            if let Some(flash) = flash {
                transform.translation = game.place(flash.pos);
            }
        }
        dust(&game, view, &mut add);
    }
    for (batch, handle) in &batches {
        if let Some(mut mesh) = meshes.get_mut(&handle.0) {
            let sprites = std::mem::take(match batch {
                Batch::Blend => &mut blend,
                Batch::Add => &mut add,
                Batch::Beacon => &mut beacon,
            });
            sprites.write(&mut mesh);
        }
    }
}

/// Faint motes at rest in the battle's frame. Space has no such thing at this density, but
/// without it a drifting ship looks parked.
fn dust(game: &Game, view: &Transform, add: &mut SpriteBatch) {
    const CELL: f64 = 420.0;
    let velocity = game.watched().vel;
    let speed = velocity.length() as f32;
    if speed < 5.0 {
        return;
    }
    let along = (velocity / f64::from(speed)).as_vec3();
    for index in 0..150 {
        let roll = |salt| f64::from(hash(index, salt, 5)) * CELL;
        let home = DVec3::new(roll(1), roll(2), roll(3));
        let wrapped = home - game.origin;
        let local = DVec3::new(
            wrapped.x.rem_euclid(CELL),
            wrapped.y.rem_euclid(CELL),
            wrapped.z.rem_euclid(CELL),
        ) - DVec3::splat(CELL * 0.5);
        let at = local.as_vec3() + view.translation * 0.5;
        let far = local.length() as f32 / (CELL as f32 * 0.5);
        let light = (1.0 - far).max(0.0) * 0.10 * (speed / 200.0).min(1.0);
        let reach = along * (speed * 0.006).clamp(0.1, 14.0);
        let side = reach.cross(view.translation - at).normalize_or_zero() * 0.05;
        add.quad(at, reach, side, Vec3::splat(light).extend(1.0), 2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::spec::{ShipClass, spec};
    use std::sync::Arc;

    fn ship(class: ShipClass) -> Ship {
        Ship::new(
            ShipId(0),
            Arc::new(spec(class).clone()),
            "Teste".into(),
            0,
            DVec3::ZERO,
        )
    }

    #[test]
    fn a_resting_ship_vents_nothing() {
        assert!(thruster_jets(&ship(ShipClass::Danu)).is_empty());
    }

    #[test]
    fn jets_push_the_way_the_ship_moves() {
        for class in ShipClass::ALL {
            let mut ship = ship(class);
            for axis in [DVec3::X, DVec3::Y, DVec3::Z] {
                for sign in [1.0, -1.0] {
                    ship.torque = DVec3::ZERO;
                    ship.controls.strafe = axis * sign;
                    let jets = thruster_jets(&ship);
                    let thrust: Vec3 = jets.iter().map(|jet| -jet.dir * jet.force).sum();
                    assert!(
                        thrust.dot((axis * sign).as_vec3()) > 0.5,
                        "{class:?} slides {axis}"
                    );

                    ship.controls.strafe = DVec3::ZERO;
                    ship.torque = axis * sign;
                    let jets = thruster_jets(&ship);
                    let torque: Vec3 = jets
                        .iter()
                        .map(|jet| jet.nozzle.cross(-jet.dir * jet.force))
                        .sum();
                    assert!(
                        torque.dot((axis * sign).as_vec3()) > 0.5,
                        "{class:?} turns {axis}"
                    );
                }
            }
        }
    }

    #[test]
    fn broken_thrusters_stay_silent() {
        let mut ship = ship(ShipClass::Gibraltar);
        ship.torque = DVec3::Y;
        for module in &mut ship.modules {
            if module.kind == ModuleKind::Thrusters {
                module.integrity = 0.0;
            }
        }
        assert!(thruster_jets(&ship).is_empty());
    }
}
