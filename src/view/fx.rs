//! Tracers, sparks, gas and explosions, written as sprites every frame.

use super::camera::{MainCamera, Shake};
use super::game::{Game, Screen, step_battle};
use super::hulls::{pod_nozzles, pod_scale};
use super::noise::hash;
use super::settings::Settings;
use super::ships::{Scars, Shipyard, Wrecks};
use super::sprites::{Batches, Kind, Page, Sheet, Spot, SpriteMaterial};
use super::world::Palette;
use super::wrecks::{Piece, REMAINS};
use crate::sim::arms::{Method, Missile};
use crate::sim::damage::{Impact, Outcome, Weapon};
use crate::sim::ship::{Core, ModuleState, Ship};
use crate::sim::spec::{Faction, ModuleKind};
use crate::sim::{Event, Loss, ShipId};
use bevy::math::DVec3;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::storage::ShaderBuffer;

const MAX_PARTICLES: usize = 9000;

#[derive(Clone, Copy)]
enum Look {
    /// Light thrown forward by a railgun, stretched along its motion by this many seconds.
    Streak(f32),
    /// The same for molten metal, white hot at first and cooling down.
    Ember(f32),
    /// Drawn by the shader, with the number that makes it different from the others.
    Spot(Spot, f32),
    /// Splinter that tumbles this fast and catches the sun now and then.
    Glint(f32),
}

/// Colour of metal as it cools, from white at 0 to nothing at 1.
fn cooling(age: f32) -> Vec3 {
    let heat = (1.0 - age).max(0.0);
    let ramp = |from: f32, to: f32| ((heat - from) / (to - from)).clamp(0.0, 1.0);
    let tint = Vec3::new(
        ramp(0.0, 0.45),
        ramp(0.18, 0.95) * 0.8,
        ramp(0.5, 1.15) * 0.7,
    );
    tint * (0.15 + 13.0 * heat.powi(3))
}

/// Light of something white hot.
const HOT: Vec3 = Vec3::new(1.0, 0.90, 0.78);
/// The arc of a railgun.
const ARC: Vec3 = Vec3::new(0.5, 0.75, 1.0);
/// Gas let out on purpose: steam, propellant, air.
const STEAM: Vec3 = Vec3::new(0.52, 0.55, 0.60);
const SOOT: Vec3 = Vec3::new(0.30, 0.27, 0.25);
const DUST: Vec3 = Vec3::new(0.44, 0.40, 0.36);

struct Particle {
    pos: DVec3,
    vel: DVec3,
    age: f32,
    life: f32,
    size: [f32; 2],
    color: Vec3,
    /// How much of what lies behind it hides.
    veil: f32,
    look: Look,
}

/// Fading line left by a railgun slug, from the muzzle to wherever the slug got to.
struct Trail {
    round: u64,
    ship: ShipId,
    /// Where the muzzle was, from the middle of the ship.
    muzzle: DVec3,
    head: DVec3,
    /// Velocity of the ship when it fired, to go on with once the slug is gone.
    vel: DVec3,
    age: f32,
}

/// Seconds a railgun shot leaves a line behind it.
const TRAIL: f32 = 1.1;

impl Trail {
    /// Where the line starts now. It leaves with the gun, however hard the ship is
    /// accelerating, and then chases the slug.
    fn base(&self, ship: DVec3) -> DVec3 {
        let gone = f64::from(self.age / TRAIL).clamp(0.0, 1.0);
        (ship + self.muzzle).lerp(self.head, gone * gone)
    }

    /// How bright the end of it is.
    fn light(&self) -> f32 {
        (1.0 - self.age / TRAIL).clamp(0.0, 1.0).powi(2)
    }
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
    /// Where the picture is taken from. What is far away is made of fewer pieces.
    eye: DVec3,
    /// Share of the pieces left out, by choice of whoever plays.
    thrift: f32,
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

    fn spot(&mut self, kind: Spot, pos: DVec3, vel: DVec3, size: [f32; 2], life: f32, color: Vec4) {
        let seed = self.roll();
        self.particles.push(Particle {
            pos,
            vel,
            age: 0.0,
            life,
            size,
            color: color.truncate(),
            veil: color.w,
            look: Look::Spot(kind, seed),
        });
    }

    fn flash(&mut self, pos: DVec3, vel: DVec3, size: f32, life: f32, light: Vec3) {
        let sizes = [size, size * 0.65];
        self.spot(Spot::Flash, pos, vel, sizes, life, light.extend(0.0));
    }

    /// Gas in sunlight, which spreads and comes apart. `veil` is how thick it is.
    fn gas(&mut self, pos: DVec3, vel: DVec3, size: [f32; 2], life: f32, tint: Vec3, veil: f32) {
        self.spot(Spot::Gas, pos, vel, size, life, tint.extend(veil));
    }

    fn fire(&mut self, pos: DVec3, vel: DVec3, size: [f32; 2], life: f32) {
        self.spot(Spot::Fire, pos, vel, size, life, (HOT * 1.1).extend(0.9));
    }

    /// Share of the pieces worth showing for something of this size.
    fn detail(&self, pos: DVec3, size: f32) -> f32 {
        (size * 45.0 / self.eye.distance(pos) as f32).clamp(0.12, 1.0) * (1.0 - self.thrift)
    }

    /// Drops of molten metal: a few fly very fast and most of them do not.
    fn embers(&mut self, pos: DVec3, vel: DVec3, throw: Throw) {
        for _ in 0..throw.count {
            let haste = self.roll().powi(3) * 0.92 + 0.08;
            // The faster ones keep closer to the axis.
            let spread = self.direction() * throw.cone * f64::from(1.15 - 0.6 * haste);
            let way = (throw.dir + spread).normalize_or(throw.dir);
            let life = throw.life * (0.35 + 0.65 * self.roll());
            let width = 0.05 + 0.10 * self.roll().powi(2);
            self.particles.push(Particle {
                pos,
                vel: vel + way * f64::from(throw.speed * haste),
                age: 0.0,
                life,
                size: [width, width * 0.5],
                color: Vec3::ONE,
                veil: 0.0,
                look: Look::Ember(0.014),
            });
        }
    }

    /// Plasma pushed out of a railgun along with the slug.
    fn streaks(&mut self, pos: DVec3, vel: DVec3, dir: DVec3) {
        for _ in 0..26 {
            let haste = self.roll().powi(2);
            let way = (dir + self.direction() * 0.22 * f64::from(1.2 - haste)).normalize_or(dir);
            let life = 0.12 + 0.35 * self.roll();
            self.particles.push(Particle {
                pos,
                vel: vel + way * f64::from(90.0 + 420.0 * haste),
                age: 0.0,
                life,
                size: [0.11, 0.03],
                color: ARC * 9.0,
                veil: 0.0,
                look: Look::Streak(0.02),
            });
        }
    }

    fn splinters(&mut self, pos: DVec3, vel: DVec3, count: usize, size: f32) {
        for _ in 0..count {
            let push = self.direction() * f64::from(size * (1.0 + 9.0 * self.roll().powi(2)));
            let life = 2.5 + 3.0 * self.roll();
            let (scale, spin) = (self.roll(), 6.0 + 22.0 * self.roll());
            self.particles.push(Particle {
                pos,
                vel: vel + push,
                age: 0.0,
                life,
                size: [0.10 + 0.22 * scale; 2],
                color: Vec3::new(1.0, 0.96, 0.9),
                veil: 0.0,
                look: Look::Glint(spin),
            });
        }
    }

    /// A part being torn off a hull.
    pub fn burst(&mut self, pos: DVec3, vel: DVec3, size: f32) {
        self.explosion(pos, vel, size * 0.6);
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

    /// Something going off in the open: a glare, a thin shell of gas and splinters. Nothing
    /// burns, because there is nothing there to burn.
    fn burst_in_vacuum(&mut self, pos: DVec3, vel: DVec3, size: f32) {
        let detail = self.detail(pos, size);
        self.flashes.push(Flash {
            pos,
            vel,
            power: size,
            age: 0.0,
        });
        self.flash(pos, vel, size * 8.0, 0.20, HOT * 42.0);
        let gas = Vec3::new(0.86, 0.88, 0.92) * 1.5;
        let sizes = [size * 0.6, size * 8.5];
        self.spot(Spot::Shell, pos, vel, sizes, 1.1, gas.extend(0.0));
        let around = Throw {
            count: (90.0 * detail) as usize,
            speed: size * 23.0,
            life: 2.0,
            ..Throw::AROUND
        };
        self.embers(pos, vel, around);
        self.splinters(pos, vel, (24.0 * detail) as usize, size);
    }

    /// The same against a hull or inside one, where propellant, powder and air feed a flame
    /// for as long as they last, which is not long.
    fn explosion(&mut self, pos: DVec3, vel: DVec3, size: f32) {
        self.burst_in_vacuum(pos, vel, size);
        let around = Throw {
            count: (60.0 * self.detail(pos, size)) as usize,
            speed: size * 14.0,
            life: 2.6,
            ..Throw::AROUND
        };
        self.embers(pos, vel, around);
        for index in 0..4 {
            let (away, scale) = if index == 0 {
                (0.0, 1.25)
            } else {
                (1.9, 0.60 + 0.45 * self.roll())
            };
            let push = self.direction() * f64::from(size * away);
            let life = 0.45 + 0.35 * self.roll();
            let sizes = [size * scale * 0.7, size * scale * 2.0];
            self.fire(pos + push * 0.2, vel + push, sizes, life);
        }
        for _ in 0..3 {
            let push = self.direction() * f64::from(size * (1.0 + 1.5 * self.roll()));
            let life = 1.5 + 1.2 * self.roll();
            self.gas(
                pos + push * 0.3,
                vel + push,
                [size * 0.9, size * 2.7],
                life,
                SOOT,
                0.30,
            );
        }
    }
}

/// How drops of metal leave a place.
#[derive(Clone, Copy)]
struct Throw {
    dir: DVec3,
    /// How far from `dir` they stray: under 1 is a cone, and a lot more is everywhere.
    cone: f64,
    count: usize,
    /// Of the fastest one, m/s.
    speed: f32,
    /// Of the one that glows the longest, seconds.
    life: f32,
}

impl Throw {
    const AROUND: Self = Self {
        dir: DVec3::Y,
        cone: 60.0,
        count: 0,
        speed: 0.0,
        life: 1.0,
    };

    fn towards(dir: DVec3, count: usize, speed: f32) -> Self {
        Self {
            dir: dir.normalize_or(DVec3::Y),
            cone: 0.75,
            count,
            speed,
            life: 1.1,
        }
    }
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

fn spawn_batches(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SpriteMaterial>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    palette: Res<Palette>,
) {
    commands.insert_resource(Batches::new(
        [&palette.sprites, &palette.noise],
        MAX_PARTICLES,
        &mut meshes,
        &mut materials,
        &mut buffers,
    ));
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
    game: Res<Game>,
    yard: Res<Shipyard>,
    mut fx: ResMut<Fx>,
    mut scars: ResMut<Scars>,
    mut shake: ResMut<Shake>,
    time: Res<Time>,
    settings: Res<Settings>,
) {
    let clock = time.elapsed_secs_wrapped();
    let fx = &mut *fx;
    fx.thrift = 1.0 - settings.effects_share();
    fx.eye = game.origin;
    for event in &game.events {
        match event {
            Event::RailFired { ship, gun, round } => {
                let shooter = game.battle.ship(*ship);
                let mount = shooter.spec.railguns[*gun];
                let aim = shooter.railguns[*gun].aim;
                let muzzle = game.on_screen(shooter.to_world(mount.muzzle(aim)), shooter.vel);
                fx.trails.push(Trail {
                    round: *round,
                    ship: *ship,
                    muzzle: muzzle - game.position(shooter),
                    head: muzzle,
                    vel: shooter.vel,
                    age: 0.0,
                });
                let dir = shooter.rot * aim;
                fx.flash(muzzle, shooter.vel, 26.0, 0.14, ARC * 34.0);
                fx.streaks(muzzle, shooter.vel, dir);
                fx.gas(
                    muzzle,
                    shooter.vel + dir * 26.0,
                    [1.2, 7.0],
                    0.7,
                    ARC * 0.5,
                    0.16,
                );
                if *ship == game.watched().id {
                    shake.add(0.35);
                }
            }
            Event::TorpedoLaunched { ship, .. } => {
                let shooter = game.battle.ship(*ship);
                if let Some(torpedo) = game.battle.torpedoes.last() {
                    // Pushed out cold: its own engine only lights up further away.
                    for _ in 0..5 {
                        let push = fx.direction() * 7.0 - torpedo.nose * 8.0;
                        fx.gas(
                            torpedo.pos,
                            shooter.vel + push,
                            [0.9, 7.5],
                            1.4,
                            STEAM,
                            0.30,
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
                match weapon.spec().method {
                    Method::Howitzer => {
                        fx.flash(muzzle, shooter.vel, 22.0, 0.14, HOT * 32.0);
                        fx.fire(muzzle, shooter.vel + dir * 40.0, [1.2, 5.0], 0.22);
                        fx.embers(muzzle, shooter.vel, Throw::towards(dir, 22, 190.0));
                        for _ in 0..3 {
                            let push = dir * 45.0 + fx.direction() * 12.0;
                            fx.gas(muzzle, shooter.vel + push, [1.4, 12.0], 1.2, SOOT, 0.34);
                        }
                        if *ship == game.watched().id {
                            shake.add(0.5);
                        }
                    }
                    Method::Coilgun => {
                        // Magnets, no powder: a ring of light and the frost it shakes loose.
                        fx.flash(muzzle, shooter.vel, 14.0, 0.10, ARC * 30.0);
                        let ring = (Vec3::new(0.45, 0.7, 1.0) * 1.2).extend(0.0);
                        fx.spot(Spot::Shell, muzzle, shooter.vel, [1.0, 11.0], 0.35, ring);
                        let push = shooter.vel + dir * 14.0;
                        fx.gas(muzzle, push, [0.8, 5.0], 0.8, STEAM, 0.22);
                        if *ship == game.watched().id {
                            shake.add(0.6);
                        }
                    }
                    Method::Rockets => {
                        fx.flash(muzzle, shooter.vel, 8.0, 0.12, HOT * 20.0);
                        let push = shooter.vel - dir * 30.0;
                        fx.gas(muzzle, push, [0.9, 7.0], 1.1, SOOT * 1.3, 0.34);
                        if *ship == game.watched().id {
                            shake.add(0.08);
                        }
                    }
                    Method::Mines(_) => {
                        let push = shooter.vel + dir * 12.0;
                        fx.gas(muzzle, push, [0.9, 6.0], 1.2, STEAM, 0.30);
                    }
                    Method::Laser | Method::Jammer => {}
                }
            }
            Event::CraftLaunched { craft, .. } => {
                let ship = game.battle.ship(*craft);
                for _ in 0..4 {
                    let push = fx.direction() * 9.0 - ship.forward() * 8.0;
                    fx.gas(ship.pos, ship.vel + push, [1.2, 9.0], 1.5, STEAM, 0.30);
                }
            }
            Event::TorpedoKilled { pos, vel } => {
                fx.burst_in_vacuum(game.on_screen(*pos, *vel), *vel, 6.0);
            }
            Event::Detonation { pos, vel } => {
                let hull = game.battle.ships.iter().filter(|ship| ship.is_present());
                let struck = hull
                    .filter(|ship| ship.pos.distance(*pos) < ship.spec.radius + 15.0)
                    .map(|ship| ship.vel)
                    .next();
                match struck {
                    Some(hull) => fx.explosion(*pos, *vel * 0.06 + hull * 0.94, 13.0),
                    None => fx.burst_in_vacuum(*pos, *vel, 16.0),
                }
                let distance = pos.distance(game.watched().pos) as f32;
                shake.add((260.0 / distance.max(60.0)).min(2.2));
            }
            Event::Impact { ship, impact, .. } => {
                show_impact(&game, &yard, fx, &mut scars, clock, *ship, impact);
                if *ship == game.watched().id {
                    shake.add(match impact.weapon {
                        Weapon::Laser => 0.0,
                        Weapon::Pdc | Weapon::Fragment => 0.05,
                        Weapon::Rocket => 0.35,
                        Weapon::Shell => 0.7,
                        Weapon::Slug | Weapon::Coil => 1.3,
                        Weapon::Torpedo => 1.8,
                    });
                }
            }
            Event::Lance { pos, vel, dir } => {
                // For a moment it is brighter than the Sun, and then there is a spear of plasma.
                fx.flash(*pos, *vel, 620.0, 0.9, HOT * 70.0);
                fx.flash(*pos, *vel, 2_600.0, 0.22, Vec3::ONE * 26.0);
                let shell = (Vec3::new(0.55, 0.75, 1.0) * 2.0).extend(0.0);
                fx.spot(Spot::Shell, *pos, *vel, [20.0, 900.0], 2.4, shell);
                fx.embers(*pos, *vel, Throw::towards(*dir, 120, 5_200.0));
                for step in 0..26 {
                    let along = f64::from(step) * 170.0;
                    let push = *vel + *dir * 1_400.0;
                    let wide = 20.0 + step as f32 * 7.0;
                    fx.gas(
                        *pos + *dir * along,
                        push,
                        [wide, wide * 2.4],
                        1.3,
                        ARC * 0.9,
                        0.28,
                    );
                }
                shake.add(1.2);
            }
            Event::ShipDestroyed { ship, cause } => {
                let lost = game.battle.ship(*ship);
                let size = lost.spec.length as f32;
                let heart = lost.part_position(Some(cause.part()));
                let at = game.on_screen(heart, lost.vel);
                let force = match cause {
                    Loss::Collision => 0.35,
                    Loss::Reactor | Loss::Magazine => 1.0,
                    Loss::Cargo => 3.0,
                };
                fx.explosion(at, lost.vel, size * 0.20 * force);
                // Whatever else was under pressure goes over the next seconds.
                for _ in 0..(size / 9.0).clamp(5.0, 18.0) as usize {
                    let along = f64::from(fx.roll() - 0.5) * lost.spec.length * 0.8;
                    let spread = fx.direction() * lost.spec.length * 0.05;
                    let place = lost.forward() * along + spread;
                    let delay = 0.15 + 3.2 * fx.roll().powi(2);
                    let blast = size * (0.03 + 0.08 * fx.roll());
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
                fx.flash(stern, drift, 90.0, 0.5, ARC * 30.0);
                let plasma = (Vec3::new(0.5, 0.8, 1.0) * 1.6).extend(0.0);
                fx.spot(Spot::Shell, stern, drift, [6.0, 60.0], 2.6, plasma);
            }
            Event::RockHit { pos, weapon } => {
                let (count, speed, size) = match weapon {
                    Weapon::Slug | Weapon::Coil => (70, 360.0, 26.0),
                    Weapon::Shell | Weapon::Rocket => (24, 200.0, 12.0),
                    Weapon::Pdc | Weapon::Torpedo | Weapon::Fragment | Weapon::Laser => {
                        (3, 80.0, 3.0)
                    }
                };
                let still = DVec3::ZERO;
                fx.embers(*pos, still, Throw::towards(fx_up(pos), count, speed));
                fx.flash(*pos, still, size, 0.10, HOT * 14.0);
                fx.gas(*pos, still, [size * 0.4, size * 2.4], 3.0, DUST, 0.45);
            }
            Event::Collision { ship, speed } => {
                let hull = game.battle.ship(*ship);
                let at = game.on_screen(hull.pos, hull.vel);
                for _ in 0..12 {
                    let offset = fx.direction() * hull.spec.length * 0.2;
                    let push = hull.vel + fx.direction() * 20.0;
                    fx.gas(at + offset, push, [4.0, 20.0], 2.8, DUST, 0.36);
                    let way = fx.direction();
                    fx.embers(at + offset, hull.vel, Throw::towards(way, 8, 120.0));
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
            | Event::InterceptorLaunched { .. }
            | Event::ModuleDamaged { .. }
            | Event::ModuleRepaired { .. }
            | Event::CrewHurt { .. }
            | Event::OfficerHurt { .. }
            | Event::HelmRelieved { .. }
            | Event::FireStarted { .. }
            | Event::CoreBreaching { .. } => {}
        }
    }
}

fn show_impact(
    game: &Game,
    yard: &Shipyard,
    fx: &mut Fx,
    scars: &mut Scars,
    clock: f32,
    id: ShipId,
    impact: &Impact,
) {
    let ship = game.battle.ship(id);
    let Some(entry) = yard.hull(&ship.spec) else {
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
        Weapon::Pdc => (6, 130.0, 0.55),
        Weapon::Fragment => (4, 90.0, 0.35),
        Weapon::Laser => (3, 60.0, 0.7),
        Weapon::Rocket => (34, 260.0, 1.6),
        Weapon::Shell => (60, 330.0, 2.4),
        Weapon::Slug | Weapon::Coil => (120, 560.0, 1.9),
        Weapon::Torpedo => (130, 420.0, 5.5),
    };
    let (point, normal) =
        surface(impact.entry, dir).unwrap_or((impact.entry.as_vec3(), impact.normal.as_vec3()));
    let world = game.on_screen(ship.to_world(point.as_dvec3()), ship.vel);
    let out = ship.rot * normal.as_dvec3();
    let bounce = if impact.outcome == Outcome::Ricochet {
        out + ship.rot * impact.dir
    } else {
        out
    };
    let count = (count as f32 * fx.detail(world, size * 4.0)).ceil() as usize;
    fx.embers(world, ship.vel, Throw::towards(bounce, count, speed));
    fx.flash(world, ship.vel, size * 7.0, 0.12, HOT * 26.0);
    match impact.weapon {
        // The warhead itself shows up as a detonation.
        Weapon::Pdc | Weapon::Fragment | Weapon::Laser | Weapon::Torpedo => {}
        Weapon::Rocket | Weapon::Shell => fx.explosion(world, ship.vel, size * 1.3),
        Weapon::Slug | Weapon::Coil => {
            // Armour turned to vapour, thrown back the way the slug came.
            let back = ship.vel + out * 38.0;
            fx.fire(world, back, [size * 0.8, size * 4.2], 0.30);
            fx.gas(world, back, [size * 0.8, size * 5.5], 1.3, SOOT, 0.30);
        }
    }
    scars.burn(&entry.surface, id, point, normal, size);
    // What is strong enough opens the plate instead of only burning it.
    let tear = match impact.weapon {
        _ if impact.outcome == Outcome::Ricochet => 0.0,
        Weapon::Slug => 1.7,
        Weapon::Coil => 2.1,
        Weapon::Rocket => 1.3,
        Weapon::Torpedo => 3.4,
        Weapon::Shell | Weapon::Pdc | Weapon::Fragment | Weapon::Laser => 0.0,
    };
    // Small hulls would be all hole.
    let tear = f32::min(tear, ship.spec.length as f32 * 0.022);
    if tear > 0.3 {
        scars.pierce(&entry.surface, id, (point, normal), tear, clock);
    }
    if let Some(exit) = impact.exit {
        let (point, normal) = surface(exit, -dir).unwrap_or((exit.as_vec3(), impact.dir.as_vec3()));
        let world = game.on_screen(ship.to_world(point.as_dvec3()), ship.vel);
        let out = ship.rot * impact.dir;
        let throw = Throw {
            cone: 0.45,
            ..Throw::towards(out, count * 2, speed * 1.3)
        };
        fx.embers(world, ship.vel, throw);
        scars.burn(&entry.surface, id, point, normal, size * 1.35);
        if tear > 0.3 {
            scars.pierce(&entry.surface, id, (point, normal), tear * 1.4, clock);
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

/// A piece of a wreck: where it is and how fast it leaves, in the world.
fn shard(
    game: &Game,
    pieces: &Query<(&Piece, &Transform), With<Children>>,
    ship: &Ship,
    pick: impl Fn(&Piece) -> f32,
) -> Option<(DVec3, DVec3)> {
    let own = pieces.iter().filter(|(piece, _)| piece.ship == ship.id);
    let (piece, place) = own.min_by(|a, b| pick(a.0).total_cmp(&pick(b.0)))?;
    let at = game.position(ship) + ship.rot * place.translation.as_dvec3();
    Some((at, ship.vel + ship.rot * piece.velocity.as_dvec3()))
}

fn simulate(
    game: Res<Game>,
    wrecks: Res<Wrecks>,
    pieces: Query<(&Piece, &Transform), With<Children>>,
    mut fx: ResMut<Fx>,
) {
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
        t.head += t.vel * step;
        t.age < TRAIL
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
        // It goes off in the piece that was closest, wherever that is by now.
        let local = (ship.rot.inverse() * place).as_vec3();
        let near = |piece: &Piece| piece.center.distance_squared(local);
        let (at, vel) =
            shard(&game, &pieces, ship, near).unwrap_or((game.position(ship) + place, ship.vel));
        fx.explosion(at, vel, size);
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
            let pos = game.on_screen(ship.to_world(leak.point), ship.vel);
            let drift = ship.vel + push + scatter;
            fx.gas(pos, drift, [0.5, 7.5], 2.0, STEAM * 1.25, 0.34 * strength);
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
            fx.flash(pos, ship.vel, 9.0, 0.09, ARC * 26.0);
        }
        // What is about to give out sparks now and then.
        if !ship.destroyed && fx.roll() < dt * 5.0 {
            let pick = (fx.roll() * ship.modules.len() as f32) as usize;
            let part = ship.modules.get(pick);
            if part.is_some_and(|m| m.kind.is_external() && m.state() == ModuleState::Critical) {
                let place = ship.spec.modules[pick].shape.center;
                let out = place.with_z(0.0).normalize_or(DVec3::Y);
                let pos = ship.to_world(place + out * 1.5);
                fx.embers(pos, ship.vel, Throw::towards(ship.rot * out, 9, 45.0));
            }
        }
        let burning = ship.modules.iter().any(|m| m.fire > 0.05);
        if ship.destroyed {
            // The pieces smoulder less and less, until nothing is left to see.
            let left = 1.0 - wrecks.age(ship.id) / REMAINS;
            if fx.roll() < dt * 6.0 * left {
                let spot = (fx.direction() * ship.spec.length * 0.4).as_vec3();
                let near = |piece: &Piece| piece.center.distance_squared(spot);
                if let Some((pos, vel)) = shard(&game, &pieces, ship, near) {
                    fx.fire(pos, vel, [1.4, 5.5], 0.7);
                    fx.gas(pos, vel, [2.0, 9.0], 2.0, SOOT, 0.22);
                }
            }
        } else if burning && fx.roll() < dt * 10.0 {
            let pos = ship.to_world(fx.direction() * ship.spec.length * 0.08);
            fx.fire(pos, ship.vel, [0.8, 3.2], 0.45);
        }
    }
    let mut slugs = HashMap::new();
    if !fx.trails.is_empty() {
        let rounds = game.battle.rounds.iter();
        slugs.extend(
            rounds
                .filter(|round| round.weapon == Weapon::Slug)
                .map(|round| (round.id, round)),
        );
    }
    for trail in &mut fx.trails {
        if let Some(slug) = slugs.get(&trail.round) {
            trail.head = game.blend(slug.prev_pos, slug.pos);
        }
    }
    for round in &game.battle.rounds {
        // Rockets burn for the first second of their flight.
        if round.weapon == Weapon::Rocket && round.age < 1.0 && fx.roll() < dt * 30.0 {
            let owner = game.battle.ship(round.owner).vel;
            let drift = owner.lerp(round.vel, 0.25);
            let pos = game.on_screen(round.pos, round.vel);
            fx.gas(pos, drift, [0.8, 5.0], 1.0, SOOT * 1.5, 0.26);
        }
    }
    for round in game.battle.rounds.iter().filter(|r| r.steer > 0.0) {
        // Puffs of the jets that keep a guided slug on course.
        if fx.roll() < dt * 9.0 {
            let pos = game.on_screen(round.pos, round.vel);
            let push = round.vel * 0.9 + fx.direction() * 40.0;
            fx.gas(pos, push, [0.5, 3.2], 0.6, STEAM, 0.24);
        }
    }
    for torpedo in game.battle.torpedoes.iter().filter(|t| t.is_burning()) {
        if fx.roll() < dt * 26.0 {
            let back = game.on_screen(torpedo.pos, torpedo.vel) - torpedo.nose * 4.0;
            let drift = torpedo.vel - torpedo.nose * 160.0;
            fx.gas(back, drift, [1.4, 10.0], 1.4, STEAM * 1.1, 0.13);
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
    mut commands: Commands,
    mut batches: ResMut<Batches>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut pages: Query<&mut Visibility, With<Page>>,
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
    let mut add = Sheet::default();
    let mut blend = Sheet::default();
    let mut beacon = Sheet::default();

    // The last battle outlives its screen; its lights should not.
    if let Some(game) = game.filter(|_| *screen.get() == Screen::Battle) {
        let ahead = view.forward();
        let mark = game.target.map(|id| game.place(game.battle.ship(id).pos));
        let mut line = |a: Vec3, b: Vec3, width: f32, color: Vec3, start: f32| {
            if ahead.dot(a - eye) < 0.0 && ahead.dot(b - eye) < 0.0 {
                return;
            }
            let least = [a, b].map(|at| at.distance(eye) * pixel * 0.85);
            // Thinner than a pixel, only its beacon is seen, except through the telescope.
            let seen = least[0].min(least[1]) < width;
            if seen || mark.is_some_and(|mark| mark.distance_squared(b) < 4.0e6) {
                add.line([a, b], [width; 2], color, start);
            }
            if least[0].max(least[1]) > width {
                let wide = least.map(|least| least.max(width));
                beacon.line([a, b], wide, color, start);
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
                    Vec3::new(0.7, 0.88, 1.0) * 30.0,
                    0.0,
                ),
                Weapon::Shell => {
                    let tint = Vec3::new(1.0, 0.58, 0.22) * 20.0;
                    line(head - motion * flown.min(0.010), head, 0.42, tint, 0.0);
                }
                Weapon::Coil => {
                    let tint = Vec3::new(0.55, 0.95, 1.0) * 16.0;
                    line(head - motion * flown.min(0.016), head, 0.55, tint, 0.0);
                }
                Weapon::Rocket => {
                    let glow = if round.age < 1.0 { 12.0 } else { 2.5 };
                    let tint = Vec3::new(1.0, 0.70, 0.40) * glow;
                    line(head - motion * flown.min(0.008), head, 0.24, tint, 0.0);
                }
                Weapon::Pdc | Weapon::Torpedo | Weapon::Fragment | Weapon::Laser => {
                    let fade = (round.life as f32 * 1.6).min(1.0);
                    let tint = tracer_color(owner.spec.faction) * 12.0 * fade;
                    line(head - motion * flown.min(0.018), head, 0.13, tint, 0.0);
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
            line(from, near, 0.16, tint * 2.6, 1.0);
            line(near, to, 0.05, tint * 0.8, 1.0);
            line(
                to - Vec3::Y * 0.01,
                to + Vec3::Y * 0.01,
                1.8,
                tint * 22.0,
                1.0,
            );
        }
        for trail in &fx.trails {
            let tint = Vec3::new(0.30, 0.52, 1.0) * 2.6 * trail.light();
            let ship = game.position(game.battle.ship(trail.ship));
            let (from, head) = (game.place(trail.base(ship)), game.place(trail.head));
            let length = from.distance(head).max(1.0);
            // Pieces are finer near the camera, where a long quad would warp.
            let nearest = closest_on_segment(from, head, eye);
            let width = 0.25 + trail.age * 0.7;
            for end in [from, head] {
                let (mut at, reach) = (nearest, end.distance(nearest));
                let mut step = 40.0;
                while reach > 1.0 && at.distance(nearest) < reach - 0.5 {
                    let next = nearest
                        + (end - nearest) / reach * (at.distance(nearest) + step).min(reach);
                    // Dark at the base, full at the slug, whichever way this piece was walked.
                    let mut ends = [at, next].map(|end| (end, end.distance(from) / length));
                    ends.sort_by(|a, b| a.1.total_cmp(&b.1));
                    let [(dim, low), (bright, high)] = ends;
                    line(
                        dim,
                        bright,
                        width,
                        tint * high * high,
                        low / high.max(1.0e-3),
                    );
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
            let mut streak = |stretch: f32, color: Vec3| {
                // Not longer than what it has flown.
                let motion = (particle.vel - my_velocity).as_vec3() * stretch.min(particle.age);
                line(at - motion, at, size, color, 1.0);
            };
            match particle.look {
                Look::Streak(stretch) => streak(stretch, particle.color * fade),
                Look::Ember(stretch) => streak(stretch, particle.color * cooling(t)),
                Look::Spot(..) | Look::Glint(_) => {}
            }
        }
        for particle in &fx.particles {
            let t = particle.age / particle.life;
            let at = game.place(particle.pos);
            let size = particle.size[0] + (particle.size[1] - particle.size[0]) * t;
            match particle.look {
                Look::Spot(kind, seed) => {
                    let sheet = if kind.hides() { &mut blend } else { &mut add };
                    let fade = kind.fade(t);
                    let size =
                        particle.size[0] + (particle.size[1] - particle.size[0]) * kind.grown(t);
                    let color = (particle.color * fade).extend(particle.veil);
                    sheet.spot(kind, at, size, color, t, seed);
                }
                Look::Glint(spin) => {
                    let shine = (particle.age * spin + spin * 7.0).sin().abs().powi(24);
                    let light = (0.05 + 7.0 * shine) * (1.0 - t);
                    add.glow(at, size * (1.0 + shine), particle.color * light);
                }
                Look::Streak(_) | Look::Ember(_) => {}
            }
        }
        let mut lamp = |at: Vec3, size: f32, least_pixels: f32, color: Vec3| {
            let least = at.distance(eye) * pixel * least_pixels;
            add.glow(at, size, color);
            if least > size {
                beacon.glow(at, least, color);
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
            if let Some(ship) = decoy.of {
                // From afar it has the drive flame of the ship it passes for.
                let size = game.battle.ship(ship).spec.radius as f32 * 0.16;
                let burn = if decoy.thrust().length_squared() > 0.0 {
                    1.0
                } else {
                    0.25
                };
                let hot = Vec3::new(0.62, 0.80, 1.0);
                lamp(at, size.max(2.0), 5.0 + 7.0 * burn, hot * 4.5 * burn);
                continue;
            }
            let fade = (1.0 - decoy.age as f32 / 10.0).max(0.0);
            lamp(at, 3.0, 6.0, Vec3::new(1.0, 0.9, 0.7) * 14.0 * fade);
        }
        for ship in game.battle.ships.iter().filter(|ship| ship.is_present()) {
            let transform = game.ship_transform(ship);
            if ship.is_jamming() {
                // Nobody sees radio, but the warning lamp of an antenna at full power blinks.
                let on = (game.battle.time * 2.4).fract() < 0.5;
                for (mount, gadget) in ship.spec.specials.iter().zip(&ship.gadgets) {
                    if gadget.active && on {
                        let top = mount.position + mount.axis * 2.6 * mount.scale;
                        let at = transform.transform_point(top.as_vec3());
                        lamp(at, 0.7, 4.0, Vec3::new(1.0, 0.25, 0.1) * 9.0);
                    }
                }
            }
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
    for (kind, sheet) in [
        (Kind::Blend, blend),
        (Kind::Add, add),
        (Kind::Beacon, beacon),
    ] {
        batches.show(kind, sheet, &mut commands, &mut buffers, &mut pages);
    }
}

/// Faint motes at rest in the battle's frame. Space has no such thing at this density, but
/// without it a drifting ship looks parked.
fn dust(game: &Game, view: &Transform, add: &mut Sheet) {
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
        add.line([at - reach, at + reach], [0.05; 2], Vec3::splat(light), 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::spec::{ShipClass, spec};
    use std::sync::Arc;

    #[test]
    fn the_line_of_a_shot_leaves_with_the_gun_and_is_soon_gone() {
        let mut trail = Trail {
            round: 1,
            ship: ShipId(0),
            muzzle: DVec3::Y * 5.0,
            head: DVec3::X * 14_000.0,
            vel: DVec3::ZERO,
            age: 0.0,
        };
        // Wherever the ship went since, the line still starts at the gun.
        let ship = DVec3::NEG_Z * 90.0;
        assert_eq!(trail.base(ship), ship + DVec3::Y * 5.0);
        let mut last = (0.0, 1.1);
        for step in 1..=11 {
            trail.age = TRAIL * step as f32 / 11.0;
            let now = (trail.base(ship).x, trail.light());
            assert!(now.0 > last.0 && now.1 < last.1, "{now:?} after {last:?}");
            last = now;
        }
        assert!((last.0 - 14_000.0).abs() < 1.0 && last.1 < 1e-6);
    }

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
    fn things_burn_only_where_there_is_something_to_burn() {
        let flames = |fx: &Fx| -> Vec<f32> {
            let burning = |p: &&Particle| matches!(p.look, Look::Spot(Spot::Fire, _));
            fx.particles
                .iter()
                .filter(burning)
                .map(|p| p.life)
                .collect()
        };
        let mut fx = Fx::default();
        fx.burst_in_vacuum(DVec3::X * 100.0, DVec3::ZERO, 16.0);
        assert_eq!(flames(&fx).len(), 0);
        assert!(fx.particles.len() > 50);
        fx.explosion(DVec3::X * 100.0, DVec3::ZERO, 16.0);
        let flames = flames(&fx);
        assert!(!flames.is_empty() && flames.iter().all(|life| *life < 1.0));
    }

    #[test]
    fn far_away_blasts_are_made_of_fewer_pieces() {
        let pieces = |away: f64| {
            let mut fx = Fx::default();
            fx.explosion(DVec3::X * away, DVec3::ZERO, 16.0);
            fx.particles.len()
        };
        assert!(pieces(9_000.0) * 4 < pieces(300.0));
        assert!(pieces(90_000.0) > 10, "still something to see");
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
