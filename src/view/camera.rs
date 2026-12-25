//! Main camera, telescope camera, and everything the player does with keyboard and mouse.

use super::game::{Game, Screen, step_battle};
use super::settings::Settings;
use super::world::{BEACON_LAYER, Backdrop};
use crate::sim::ai::Order;
use crate::sim::math::{G, lead_direction};
use crate::sim::ordnance::{PDC_SPEED, rail_solution};
use crate::sim::ship::{PdcMode, RepairFocus};
use crate::sim::spec::ModuleKind;
use crate::sim::{Event, ShipId};
use bevy::camera::visibility::RenderLayers;
use bevy::camera::{Hdr, RenderTarget};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::light::EnvironmentMapLight;
use bevy::math::DVec3;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

const SENSITIVITY: f32 = 0.0021;
const WIDE_FOV: f32 = 1.05;
pub const TELESCOPE_SIZE: UVec2 = UVec2::new(520, 300);

#[derive(Component)]
pub struct MainCamera;

#[derive(Component)]
pub struct TelescopeCamera;

#[derive(Resource)]
pub struct TelescopeImage(pub Handle<Image>);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    Railgun,
    Pdc,
    Torpedo,
}

/// Which maneuver the flight computer is flying.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Assist {
    None,
    /// Nose on the railgun solution.
    Track,
    /// Turn and burn until at rest relative to the target.
    Match,
}

/// Player's view and weapon selections.
#[derive(Resource)]
pub struct Helm {
    /// Where the player is looking, world space.
    pub look: Vec3,
    up: Vec3,
    distance: f32,
    pub zoom: bool,
    magnification: f32,
    pub trigger: Trigger,
    pub assist: Assist,
    /// Power used while W or S is held: 1 is cruise, 2 is everything the frame can take.
    pub throttle: f64,
    /// Shift was pressed again at the cruise mark, unlocking the rest of the range.
    past_detent: bool,
    /// Direction the nose was last told to hold.
    heading: Vec3,
    pub help: bool,
    /// Real seconds until the key list closes by itself; F1 brings it back to stay.
    help_left: f32,
    /// Last instruction given to the squadron.
    pub order: Order,
}

impl Default for Helm {
    fn default() -> Self {
        Self {
            look: Vec3::Z,
            up: Vec3::Y,
            distance: 2.6,
            zoom: false,
            magnification: 8.0,
            trigger: Trigger::Railgun,
            assist: Assist::None,
            throttle: 0.6,
            past_detent: false,
            heading: Vec3::Z,
            help: true,
            help_left: 45.0,
            order: Order::Free,
        }
    }
}

impl Helm {
    pub fn up(&self) -> Vec3 {
        self.up
    }
}

#[derive(Resource, Default)]
pub struct Shake(f32);

impl Shake {
    pub fn add(&mut self, amount: f32) {
        self.0 = (self.0 + amount).min(3.0);
    }
}

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Helm>()
            .init_resource::<Shake>()
            .add_systems(PreStartup, spawn_cameras)
            .add_systems(OnEnter(Screen::Battle), enter_battle)
            .add_systems(OnExit(Screen::Battle), release_cursor)
            .add_systems(
                Update,
                (look, command)
                    .chain()
                    .before(step_battle)
                    .run_if(in_state(Screen::Battle)),
            )
            .add_systems(
                Update,
                (follow, aim_telescope)
                    .after(step_battle)
                    .run_if(in_state(Screen::Battle)),
            )
            .add_systems(
                PostUpdate,
                center_backdrop.before(TransformSystems::Propagate),
            );
    }
}

fn spawn_cameras(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    // Faint bounce light: starlight above, planetshine below.
    let fill = |images: &mut Assets<Image>| {
        EnvironmentMapLight::hemispherical_gradient(
            images,
            Color::srgb(0.20, 0.24, 0.32),
            Color::srgb(0.26, 0.26, 0.28),
            Color::srgb(0.42, 0.36, 0.28),
        )
        .with_intensity(900.0)
    };
    let main_fill = fill(&mut images);
    let far_fill = fill(&mut images);
    commands.spawn((
        MainCamera,
        Camera3d::default(),
        Hdr,
        Tonemapping::TonyMcMapface,
        Bloom {
            intensity: 0.14,
            ..Bloom::NATURAL
        },
        Msaa::Sample4,
        Projection::Perspective(PerspectiveProjection {
            fov: WIDE_FOV,
            near: 0.5,
            ..default()
        }),
        main_fill,
        Transform::default(),
        RenderLayers::from_layers(&[0, BEACON_LAYER]),
        IsDefaultUiCamera,
    ));
    let image = images.add(Image::new_target_texture(
        TELESCOPE_SIZE.x,
        TELESCOPE_SIZE.y,
        TextureFormat::Rgba8Unorm,
        Some(TextureFormat::Rgba8UnormSrgb),
    ));
    commands.insert_resource(TelescopeImage(image.clone()));
    commands.spawn((
        TelescopeCamera,
        Camera3d::default(),
        Camera {
            order: -2,
            is_active: false,
            ..default()
        },
        RenderTarget::Image(image.into()),
        Tonemapping::TonyMcMapface,
        Msaa::Sample4,
        Projection::Perspective(PerspectiveProjection {
            fov: 0.5,
            near: 0.5,
            ..default()
        }),
        far_fill,
        Transform::default(),
        RenderLayers::layer(0),
    ));
}

pub fn enter_battle(
    game: Res<Game>,
    settings: Res<Settings>,
    mut helm: ResMut<Helm>,
    mut shake: ResMut<Shake>,
    mut telescope: Single<&mut Camera, With<TelescopeCamera>>,
) {
    let forward = game.me().forward().as_vec3();
    *helm = Helm {
        look: forward,
        heading: forward,
        help: settings.show_keys,
        ..default()
    };
    shake.0 = 0.0;
    telescope.is_active = true;
}

fn release_cursor(
    mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>,
    mut telescope: Single<&mut Camera, With<TelescopeCamera>>,
) {
    grab(&mut cursor, false);
    telescope.is_active = false;
}

pub fn grab(cursor: &mut CursorOptions, held: bool) {
    cursor.visible = !held;
    cursor.grab_mode = if held {
        CursorGrabMode::Locked
    } else {
        CursorGrabMode::None
    };
}

fn look(
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    game: Res<Game>,
    settings: Res<Settings>,
    time: Res<Time>,
    mut helm: ResMut<Helm>,
) {
    if game.hold.menu || game.hold.away || game.reported {
        return;
    }
    helm.zoom = mouse.pressed(MouseButton::Right);
    let slow = if helm.zoom {
        1.4 / helm.magnification
    } else {
        1.0
    };
    let mut turn = motion.delta * SENSITIVITY * slow * f32::from(settings.sensitivity) / 10.0;
    if settings.invert_y {
        turn.y = -turn.y;
    }
    let right = helm.look.cross(helm.up).normalize_or(Vec3::X);
    let spin = Quat::from_axis_angle(helm.up, -turn.x) * Quat::from_axis_angle(right, -turn.y);
    helm.look = (spin * helm.look).normalize();
    helm.up = right.cross(helm.look).normalize_or(Vec3::Y);
    let mut roll = 0.0;
    if keys.pressed(KeyCode::KeyQ) {
        roll -= 1.0;
    }
    if keys.pressed(KeyCode::KeyE) {
        roll += 1.0;
    }
    helm.up = Quat::from_axis_angle(helm.look, roll * time.delta_secs() * 0.9) * helm.up;
    let wheel = scroll.delta.y.clamp(-3.0, 3.0);
    if helm.zoom {
        helm.magnification = (helm.magnification * 1.15f32.powf(wheel)).clamp(3.0, 40.0);
    } else {
        helm.distance = (helm.distance * 0.87f32.powf(wheel)).clamp(1.25, 400.0);
    }
}

fn command(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
    mut helm: ResMut<Helm>,
    mut game: ResMut<Game>,
) {
    let game = &mut *game;
    if keys.just_pressed(KeyCode::F1) {
        helm.help = !helm.help;
        helm.help_left = f32::INFINITY;
    }
    helm.help_left -= time.delta_secs();
    if helm.help_left < 0.0 {
        helm.help = false;
    }
    if game.hold.menu || game.hold.away || game.reported {
        return;
    }
    if game.is_out() {
        // Nothing to command, but the battle may go on without us.
        if keys.just_pressed(KeyCode::Tab) {
            game.watch_next();
        }
        return;
    }
    if keys.just_pressed(KeyCode::KeyP) {
        game.toggle_autopilot();
    }
    if keys.just_pressed(KeyCode::KeyT) {
        game.target = next_target(game, game.target);
    }
    if keys.just_pressed(KeyCode::Tab) {
        game.target = target_near(game, helm.look.as_dvec3()).or(game.target);
    }
    if keys.just_pressed(KeyCode::Digit1) {
        helm.trigger = Trigger::Railgun;
    }
    if keys.just_pressed(KeyCode::Digit2) {
        helm.trigger = Trigger::Pdc;
    }
    if keys.just_pressed(KeyCode::Digit3) {
        helm.trigger = Trigger::Torpedo;
    }
    if game.demo {
        let controls = &game.me().controls;
        helm.throttle = controls.throttle;
        return;
    }

    let step = time.delta_secs_f64() * 0.8;
    if keys.pressed(KeyCode::ShiftLeft) {
        // Rest at the cruise mark; a second press goes past it.
        if keys.just_pressed(KeyCode::ShiftLeft) {
            helm.past_detent = helm.throttle >= 1.0;
        }
        let limit = if helm.past_detent { 2.0 } else { 1.0 };
        helm.throttle = (helm.throttle + step).min(limit);
    }
    if keys.pressed(KeyCode::ControlLeft) {
        helm.throttle = (helm.throttle - step).max(0.05);
    }
    // W burns away from the camera, S turns around and burns toward it.
    let push = i8::from(keys.pressed(KeyCode::KeyW)) - i8::from(keys.pressed(KeyCode::KeyS));
    if push != 0 || keys.just_pressed(KeyCode::KeyX) {
        helm.assist = Assist::None;
    }
    let toggle = |current: Assist, wanted: Assist| {
        if current == wanted {
            Assist::None
        } else {
            wanted
        }
    };
    if keys.just_pressed(KeyCode::KeyF) {
        helm.assist = toggle(helm.assist, Assist::Track);
    }
    if keys.just_pressed(KeyCode::KeyZ) {
        helm.assist = toggle(helm.assist, Assist::Match);
    }

    let axis = |plus: KeyCode, minus: KeyCode| {
        f64::from(i8::from(keys.pressed(plus)) - i8::from(keys.pressed(minus)))
    };
    // Thruster keys follow the screen, not the hull, so they stay intuitive while turning.
    let right = helm.look.cross(helm.up);
    let slide = right.as_dvec3() * axis(KeyCode::KeyD, KeyCode::KeyA)
        + helm.up.as_dvec3() * axis(KeyCode::Space, KeyCode::KeyC);

    let target = game.target;
    let me = game.battle.ship(game.player);
    let strafe = me.rot.inverse() * slide;
    let look = helm.look.as_dvec3();
    let mut throttle = 0.0;
    let solution = target.and_then(|id| {
        let mount = me.spec.railguns.first()?;
        rail_solution(
            me,
            me.to_world(mount.position),
            game.battle.ship(id),
            me.controls.aim_part,
        )
    });
    // The fire control computer takes over the last degree of aim.
    let tracking = helm.assist == Assist::Track;
    let rail_aim = match solution {
        Some((dir, _)) if tracking || look.angle_between(dir) < 0.035 => dir,
        Some(_) | None => look,
    };
    let firing = mouse.pressed(MouseButton::Left);
    let keel_shot = firing && helm.trigger == Trigger::Railgun && !me.spec.has_turrets();
    // A fixed gun aims with the hull, and so does tracking.
    let mut wanted = (keel_shot || tracking && target.is_some()).then_some(rail_aim);
    if push != 0 {
        let away = look * f64::from(push);
        let course = wanted.filter(|aim| aim.dot(away) > 0.99).unwrap_or(away);
        // Cut the drive, swing around, and only then burn.
        if me.forward().dot(course) > 0.97 {
            throttle = helm.throttle;
        }
        wanted = Some(course);
    } else if let (Assist::Match, Some(id)) = (helm.assist, target) {
        let excess = me.vel - game.battle.ship(id).vel;
        let speed = excess.length();
        if speed < 4.0 {
            helm.assist = Assist::None;
        } else {
            let course = -excess / speed;
            if me.forward().dot(course) > 0.985 {
                throttle = (speed / (me.spec.cruise_g * G)).clamp(0.05, 1.0);
            }
            wanted = Some(course);
        }
    }
    if let Some(course) = wanted {
        helm.heading = course.as_vec3();
    }
    let pdc_aim = (firing && helm.trigger == Trigger::Pdc).then(|| assisted_pdc_aim(game, look));

    let controls = &mut game.battle.ships[game.player.0].controls;
    controls.heading = helm.heading.as_dvec3();
    controls.up = helm.up.as_dvec3();
    controls.throttle = throttle;
    controls.strafe = strafe;
    controls.target = target;
    controls.rail_aim = Some(rail_aim);
    controls.fire_rail = firing && helm.trigger == Trigger::Railgun;
    controls.fire_torpedo =
        keys.pressed(KeyCode::KeyG) || firing && helm.trigger == Trigger::Torpedo;
    controls.pdc_aim = pdc_aim;
    controls.drop_decoy = keys.pressed(KeyCode::KeyV);
    controls.eject_core = keys.pressed(KeyCode::KeyB);
    if keys.just_pressed(KeyCode::KeyR) {
        controls.pdc_mode = match controls.pdc_mode {
            PdcMode::Defend => PdcMode::Free,
            PdcMode::Free => PdcMode::Hold,
            PdcMode::Hold => PdcMode::Defend,
        };
    }
    if keys.just_pressed(KeyCode::KeyJ) {
        controls.retreat = !controls.retreat;
    }
    if keys.just_pressed(KeyCode::KeyN) {
        controls.repair_focus = match controls.repair_focus {
            RepairFocus::Balanced => RepairFocus::Mobility,
            RepairFocus::Mobility => RepairFocus::Weapons,
            RepairFocus::Weapons => RepairFocus::Survival,
            RepairFocus::Survival => RepairFocus::Balanced,
        };
    }
    if keys.just_pressed(KeyCode::KeyH) {
        controls.aim_part = match controls.aim_part {
            None => Some(ModuleKind::Drive),
            Some(ModuleKind::Drive) => Some(ModuleKind::Reactor),
            Some(ModuleKind::Reactor) => Some(ModuleKind::Railgun),
            Some(ModuleKind::Railgun) => Some(ModuleKind::Magazine),
            Some(_) => None,
        };
    }
    let order = [
        (KeyCode::F5, Some(Order::Free)),
        (KeyCode::F6, target.map(Order::Focus)),
        (KeyCode::F7, Some(Order::Cover(game.player))),
        (KeyCode::F8, Some(Order::Withdraw)),
    ]
    .into_iter()
    .find(|(key, _)| keys.just_pressed(*key))
    .and_then(|(_, order)| order);
    if let Some(order) = order {
        helm.order = order;
        game.battle.order_wing(game.player, order);
    }
    let controls = &mut game.battle.ships[game.player.0].controls;
    if keys.just_pressed(KeyCode::KeyL) {
        controls.radiators_out = !controls.radiators_out;
    }
    if keys.just_pressed(KeyCode::KeyK) {
        controls.vented = !controls.vented;
    }
}

/// Manual cannon fire snaps to the lead of a torpedo or ship close to the reticle.
fn assisted_pdc_aim(game: &Game, look: DVec3) -> DVec3 {
    let me = game.me();
    let torpedoes = game
        .battle
        .torpedoes
        .iter()
        .filter(|t| t.team != me.team)
        .map(|t| (t.pos, t.vel, t.acc));
    let ships = game
        .battle
        .ships
        .iter()
        .filter(|s| s.team != me.team && !s.destroyed)
        .map(|s| (s.pos, s.vel, s.acc));
    let mut best = (0.045, look);
    for (pos, vel, acc) in torpedoes.chain(ships) {
        let Some((dir, flight)) = lead_direction(pos - me.pos, vel - me.vel, acc, PDC_SPEED) else {
            continue;
        };
        let sight = (pos - me.pos).normalize_or(dir);
        let angle = look.angle_between(dir).min(look.angle_between(sight));
        if flight < 2.8 && angle < best.0 {
            best = (angle, dir);
        }
    }
    best.1
}

fn next_target(game: &Game, current: Option<ShipId>) -> Option<ShipId> {
    let team = game.me().team;
    let enemies: Vec<ShipId> = game
        .battle
        .ships
        .iter()
        .filter(|ship| ship.team != team && ship.is_effective())
        .map(|ship| ship.id)
        .collect();
    let at = enemies.iter().position(|id| Some(*id) == current);
    let next = at.map_or(0, |index| index + 1);
    enemies.get(next).or(enemies.first()).copied()
}

fn target_near(game: &Game, look: DVec3) -> Option<ShipId> {
    let me = game.me();
    let angle = |id: &ShipId| {
        let offset = game.battle.ship(*id).pos - me.pos;
        look.angle_between(offset)
    };
    game.battle
        .ships
        .iter()
        .filter(|ship| ship.team != me.team && ship.is_effective())
        .map(|ship| ship.id)
        .min_by(|a, b| angle(a).total_cmp(&angle(b)))
}

fn follow(
    time: Res<Time>,
    game: Res<Game>,
    mut helm: ResMut<Helm>,
    mut shake: ResMut<Shake>,
    camera: Single<(&mut Transform, &mut Projection), With<MainCamera>>,
) {
    let (mut transform, mut projection) = camera.into_inner();
    let me = game.watched();
    if game.demo && !game.paused {
        // Nobody holds the mouse: frame the enemy past our own ship.
        let sight = game.target.map_or_else(
            || me.forward(),
            |id| (game.battle.ship(id).pos - me.pos).normalize_or(DVec3::Z),
        );
        let ease = (time.delta_secs() * 0.8).min(1.0);
        helm.look = helm.look.lerp(sight.as_vec3(), ease).normalize_or(Vec3::Z);
        let right = helm.look.cross(helm.up).normalize_or(Vec3::X);
        helm.up = right.cross(helm.look).normalize_or(Vec3::Y);
    }
    shake.0 *= (-time.delta_secs() * 4.5).exp();
    let t = time.elapsed_secs();
    let hum = me.burn as f32 * 0.05;
    let rattle = |a: f32, b: f32| f32::midpoint((t * a).sin(), (t * b).cos()) * (shake.0 + hum);
    let tremor = Quat::from_euler(
        EulerRot::XYZ,
        rattle(61.0, 83.0) * 0.007,
        rattle(71.0, 57.0) * 0.007,
        rattle(47.0, 91.0) * 0.004,
    );
    let length = me.spec.length as f32;
    let (position, fov) = if helm.zoom {
        // Gunsight: sit just ahead of the hull so it never blocks the view.
        let ahead = helm.look * length * 0.62 + helm.up * length * 0.12;
        (ahead, WIDE_FOV / helm.magnification)
    } else {
        let radius = length * 0.62 * helm.distance;
        (helm.up * radius * 0.27 - helm.look * radius, WIDE_FOV)
    };
    *transform = Transform::from_translation(position).looking_to(helm.look, helm.up);
    let steady = if helm.zoom {
        1.0 / helm.magnification
    } else {
        1.0
    };
    transform.rotation *= Quat::IDENTITY.slerp(tremor, steady);
    if let Projection::Perspective(lens) = &mut *projection {
        lens.fov += (fov - lens.fov) * (time.delta_secs() * 16.0).min(1.0);
    }
}

/// Follows the target along our own line of sight, so its aspect is what our optics see.
fn aim_telescope(
    game: Res<Game>,
    camera: Single<(&mut Transform, &mut Camera), With<TelescopeCamera>>,
) {
    let (mut transform, mut camera) = camera.into_inner();
    let Some(target) = game.target else {
        camera.is_active = false;
        return;
    };
    camera.is_active = true;
    let ship = game.battle.ship(target);
    let at = game.place(game.position(ship));
    let sight = at.normalize_or(Vec3::Z);
    let reach = (ship.spec.length as f32 * 2.7).min(at.length() * 0.9);
    let up = if sight.dot(Vec3::Y).abs() > 0.98 {
        Vec3::X
    } else {
        Vec3::Y
    };
    *transform = Transform::from_translation(at - sight * reach).looking_to(sight, up);
}

fn center_backdrop(
    camera: Single<&Transform, (With<MainCamera>, Without<Backdrop>)>,
    mut backdrops: Query<&mut Transform, With<Backdrop>>,
) {
    for mut transform in &mut backdrops {
        transform.translation = camera.translation;
    }
}

/// Events worth a line in the log or a sound, filtered to what the crew would notice.
pub fn concerns_player(game: &Game, event: &Event) -> bool {
    match event {
        Event::RailFired { ship, .. }
        | Event::TorpedoLaunched { ship, .. }
        | Event::DecoyDropped { ship }
        | Event::Impact { ship, .. }
        | Event::ModuleDamaged { ship, .. }
        | Event::ModuleRepaired { ship, .. }
        | Event::CrewHurt { ship, .. }
        | Event::HelmRelieved { ship }
        | Event::FireStarted { ship, .. }
        | Event::CoreBreaching { ship }
        | Event::CoreEjected { ship }
        | Event::Collision { ship, .. }
        | Event::Defeated { ship, .. }
        | Event::ShipDestroyed { ship, .. } => *ship == game.player,
        Event::Reinforcements { .. } | Event::Wave { .. } => true,
        Event::TorpedoKilled { pos, .. }
        | Event::RockHit { pos, .. }
        | Event::Detonation { pos, .. } => pos.distance(game.me().pos) < 3000.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::DT;
    use crate::sim::spec::ShipClass;
    use crate::view::game::{Mode, Setup};
    use bevy::ecs::system::RunSystemOnce;
    use std::time::Duration;

    struct Session(World);

    impl Session {
        fn new(class: ShipClass) -> Self {
            let mut setup = Setup {
                player: class,
                ..default()
            };
            setup.apply_duel();
            let mut game = Game::new(setup.battle(3), Mode::Custom, false);
            // Nobody shoots back, and nothing is in the way, while the controls are under test.
            game.battle.rocks.clear();
            game.battle.set_pilot(ShipId(1), None);
            game.target = Some(ShipId(1));
            let look = game.me().forward().as_vec3();
            let mut world = World::new();
            world.insert_resource(Helm {
                look,
                heading: look,
                ..default()
            });
            world.insert_resource(game);
            world.insert_resource(ButtonInput::<KeyCode>::default());
            world.insert_resource(ButtonInput::<MouseButton>::default());
            let mut time = Time::<()>::default();
            time.advance_by(Duration::from_secs_f64(DT));
            world.insert_resource(time);
            Self(world)
        }

        fn hold(&mut self, keys: &[KeyCode], seconds: f64) {
            let mut input = self.0.resource_mut::<ButtonInput<KeyCode>>();
            input.reset_all();
            for key in keys {
                input.press(*key);
            }
            for _ in 0..(seconds / DT) as usize {
                self.0.run_system_once(command).expect("system runs");
                self.0.resource_mut::<Game>().battle.step();
                self.0.resource_mut::<ButtonInput<KeyCode>>().clear();
            }
        }

        fn look_along(&mut self, dir: Vec3) {
            self.0.resource_mut::<Helm>().look = dir;
        }

        fn me(&self) -> &crate::sim::ship::Ship {
            self.0.resource::<Game>().me()
        }
    }

    #[test]
    fn looking_around_does_not_turn_the_ship() {
        let mut session = Session::new(ShipClass::Equinox);
        let before = session.me().forward();
        session.look_along(Vec3::X);
        session.hold(&[], 4.0);
        assert!(session.me().forward().dot(before) > 0.9999);
        assert!(session.me().burn <= 0.0);
    }

    #[test]
    fn w_goes_where_the_camera_looks_and_stops_on_release() {
        let mut session = Session::new(ShipClass::Equinox);
        let start = session.me().vel;
        session.look_along(Vec3::X);
        session.hold(&[KeyCode::KeyW], 12.0);
        let gained = session.me().vel - start;
        assert!(session.me().forward().dot(DVec3::X) > 0.99);
        assert!(
            gained.normalize().dot(DVec3::X) > 0.98,
            "burned toward {gained}"
        );
        session.hold(&[], 1.0);
        let coasting = session.me().vel;
        session.hold(&[], 3.0);
        assert!((session.me().vel - coasting).length() < 1e-6);
    }

    #[test]
    fn s_cuts_the_drive_flips_and_burns_backwards() {
        let mut session = Session::new(ShipClass::Equinox);
        let ahead = session.me().forward();
        let start = session.me().vel;
        session.hold(&[KeyCode::KeyS], 0.8);
        assert!(session.me().burn <= 0.0, "burning before the flip is done");
        session.hold(&[KeyCode::KeyS], 14.0);
        let gained = session.me().vel - start;
        assert!(session.me().forward().dot(ahead) < -0.99);
        assert!(gained.dot(ahead) < -100.0, "gained {gained}");
        // The camera never moved.
        let look = session.0.resource::<Helm>().look.as_dvec3();
        assert!(look.dot(ahead) > 0.9999);
    }

    #[test]
    fn shift_rests_at_the_cruise_mark_until_pressed_again() {
        let mut session = Session::new(ShipClass::Equinox);
        let throttle = |session: &Session| session.0.resource::<Helm>().throttle;
        session.hold(&[KeyCode::ShiftLeft], 5.0);
        assert!((throttle(&session) - 1.0).abs() < 1e-9);
        session.hold(&[KeyCode::ShiftLeft], 5.0);
        assert!((throttle(&session) - 2.0).abs() < 1e-9);
        session.hold(&[KeyCode::ControlLeft], 9.0);
        assert!(throttle(&session) < 0.1);
    }

    #[test]
    fn a_fixed_gun_turns_the_ship_to_shoot() {
        let mut session = Session::new(ShipClass::Stiletto);
        session.look_along(Vec3::X);
        session
            .0
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        session.hold(&[], 6.0);
        assert!(session.me().forward().dot(DVec3::X) > 0.999);
        assert!(session.me().slugs < session.me().spec.rail_slugs);
    }
}
