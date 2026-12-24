//! Tracers, sparks, gas and explosions, batched into two meshes rebuilt every frame.

use super::camera::{MainCamera, Shake};
use super::game::{Game, Screen, step_battle};
use super::noise::hash;
use super::ships::{Scars, ShipView, Shipyard, add_scar};
use super::world::{BEACON_LAYER, Palette, SpriteBatch};
use crate::sim::damage::{Impact, Outcome, Weapon};
use crate::sim::ship::Core;
use crate::sim::spec::Faction;
use crate::sim::{Event, ShipId};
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

/// Fading line left by a railgun slug.
struct Trail {
    from: DVec3,
    to: DVec3,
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
            let life = 0.8 + 1.4 * self.roll();
            let hot = Vec3::new(1.0, 0.55, 0.26) * (0.35 + 0.8 * self.roll());
            self.puff(
                pos,
                vel + push,
                [size * 0.4, size * 2.2],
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
            Event::RailFired { ship, gun } => {
                let shooter = game.battle.ship(*ship);
                let mount = shooter.spec.railguns[*gun];
                let aim = shooter.railguns[*gun].aim;
                let muzzle = shooter.to_world(mount.position + aim * 13.0);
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
                if *ship == game.player {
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
            Event::TorpedoKilled { pos, vel } => fx.explosion(*pos, *vel, 7.0),
            Event::Detonation { pos, vel } => {
                fx.explosion(*pos, *vel * 0.2 + game.me().vel * 0.8, 20.0);
                let distance = pos.distance(game.me().pos) as f32;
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
                if *ship == game.player {
                    shake.add(match impact.weapon {
                        Weapon::Pdc | Weapon::Fragment => 0.05,
                        Weapon::Slug => 1.3,
                        Weapon::Torpedo => 1.8,
                    });
                }
            }
            Event::ShipDestroyed { ship, .. } => {
                let lost = game.battle.ship(*ship);
                let size = lost.spec.length as f32;
                fx.explosion(lost.pos, lost.vel, size * 1.1);
                for _ in 0..7 {
                    let offset = fx.direction() * f64::from(size * 0.35);
                    fx.explosion(lost.pos + offset, lost.vel + offset * 0.4, size * 0.3);
                }
                shake.add(1.2);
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
            Event::DecoyDropped { .. }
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
        Weapon::Slug => (70, 420.0, 1.9),
        Weapon::Torpedo => (90, 320.0, 5.5),
    };
    let hot = Vec3::new(1.0, 0.7, 0.36) * 9.0;
    let (point, normal) =
        surface(impact.entry, dir).unwrap_or((impact.entry.as_vec3(), impact.normal.as_vec3()));
    let world = ship.to_world(point.as_dvec3());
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
    if let Some(entity) = entity {
        add_scar(commands, yard, palette, scars, entity, point, normal, size);
    }
    if let Some(exit) = impact.exit {
        let (point, normal) = surface(exit, -dir).unwrap_or((exit.as_vec3(), impact.dir.as_vec3()));
        let world = ship.to_world(point.as_dvec3());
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
        if impact.weapon != Weapon::Pdc {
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
    if fx.leaks.len() > 40 {
        fx.leaks.remove(0);
    }
}

fn simulate(time: Res<Time>, game: Res<Game>, mut fx: ResMut<Fx>) {
    if game.paused {
        return;
    }
    let fx = &mut *fx;
    let dt = time.delta_secs();
    let step = f64::from(dt);
    fx.particles.retain_mut(|p| {
        p.age += dt;
        p.pos += p.vel * step;
        p.age < p.life
    });
    fx.trails.retain_mut(|t| {
        t.age += dt;
        t.from += t.vel * step;
        t.to += t.vel * step;
        t.age < 1.1
    });
    fx.flashes.retain_mut(|f| {
        f.age += dt;
        f.pos += f.vel * step;
        f.age < 0.5
    });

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
            let pos = ship.to_world(leak.point);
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
    for ship in &game.battle.ships {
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
    for round in &game.battle.rounds {
        if round.weapon == Weapon::Slug {
            let owner = game.battle.ship(round.owner);
            fx.trails.push(Trail {
                from: round.prev_pos,
                to: round.pos,
                vel: owner.vel,
                age: 0.0,
            });
        }
    }
    for torpedo in game.battle.torpedoes.iter().filter(|t| t.is_burning()) {
        if fx.roll() < dt * 26.0 {
            let back = torpedo.pos - torpedo.nose * 4.0;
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

fn tracer_color(faction: Faction) -> Vec3 {
    match faction {
        Faction::Meridian => Vec3::new(1.0, 0.74, 0.30),
        Faction::Vesper => Vec3::new(1.0, 0.36, 0.26),
        Faction::Rings => Vec3::new(0.52, 1.0, 0.42),
    }
}

fn draw(
    game: Option<Res<Game>>,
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

    if let Some(game) = game {
        let facing = |at: Vec3| {
            let to_eye = (eye - at).normalize_or(Vec3::Z);
            let side = view.up().cross(to_eye).normalize_or(Vec3::X);
            (side, to_eye.cross(side))
        };
        let mut line = |a: Vec3, b: Vec3, width: f32, color: Vec3| {
            let middle = a.midpoint(b);
            let along = (b - a) * 0.5;
            let side = along.cross(eye - middle).normalize_or_zero();
            let far = middle.distance(eye);
            let least = far * pixel * 0.85;
            add.quad(middle, along, side * width, color.extend(1.0), 2);
            if least > width {
                beacon.quad(middle, along, side * least, color.extend(1.0), 2);
            }
        };
        let my_velocity = game.me().vel;
        for round in &game.battle.rounds {
            let owner = game.battle.ship(round.owner);
            let head = game.place(game.blend(round.prev_pos, round.pos));
            let motion = (round.vel - my_velocity).as_vec3();
            match round.weapon {
                Weapon::Slug => line(
                    head - motion * 0.012,
                    head,
                    0.5,
                    Vec3::new(0.7, 0.88, 1.0) * 22.0,
                ),
                Weapon::Pdc | Weapon::Torpedo | Weapon::Fragment => {
                    let fade = (round.life as f32 * 1.6).min(1.0);
                    let tint = tracer_color(owner.spec.faction) * 6.5 * fade;
                    line(head - motion * 0.011, head, 0.11, tint);
                }
            }
        }
        for trail in &fx.trails {
            let fade = (1.0 - trail.age / 1.1).powi(3);
            let tint = Vec3::new(0.30, 0.52, 1.0) * 1.5 * fade;
            line(
                game.place(trail.from),
                game.place(trail.to),
                0.25 + trail.age * 0.7,
                tint,
            );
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
        for decoy in &game.battle.decoys {
            let at = game.place(game.blend(decoy.prev_pos, decoy.pos));
            let fade = (1.0 - decoy.age as f32 / 10.0).max(0.0);
            lamp(at, 3.0, 6.0, Vec3::new(1.0, 0.9, 0.7) * 14.0 * fade);
        }
        for ship in &game.battle.ships {
            let stern = DVec3::Z * ship.spec.length * 0.53;
            let transform = game.ship_transform(ship);
            let at = transform.transform_point(stern.as_vec3());
            let burn = ship.burn as f32;
            if burn > 0.004 {
                let size = ship.spec.length as f32 * 0.16;
                let hot = Vec3::new(0.62, 0.80, 1.0);
                lamp(
                    at,
                    size * (0.5 + 0.5 * burn),
                    5.0 + 7.0 * burn,
                    hot * (1.5 + 3.0 * burn),
                );
                lamp(
                    at,
                    size * 2.2,
                    0.0,
                    Vec3::new(0.34, 0.55, 1.0) * 0.05 * (0.4 + burn),
                );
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
    let velocity = game.me().vel;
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
