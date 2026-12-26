//! Main camera, telescope camera, and everything the player does with keyboard and mouse.

use super::chart::Chart;
use super::damage::Board;
use super::game::{Game, Screen, step_battle};
use super::online::Online;
use super::settings::{Flight, Settings};
use super::world::{BEACON_LAYER, Backdrop};
use crate::sim::ai::Order;
use crate::sim::hangar::Sortie;
use crate::sim::math::lead_direction;
use crate::sim::navigation::{self, Maneuver};
use crate::sim::ordnance::rail_solution;
use crate::sim::ship::{Controls, PdcMode, Ship};
use crate::sim::spec::ModuleKind;
use crate::sim::stores::Store;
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
    /// Laser, howitzer, rockets or mines.
    Special,
    /// The craft in the hangars.
    Wing,
}

/// Which maneuver the flight computer is flying.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Assist {
    None,
    /// Nose on the railgun solution.
    Track,
    /// Turn and burn until at rest relative to the target.
    Match,
    /// Come to rest and stay there.
    Stop,
    /// Go somewhere and stop.
    Travel(DVec3),
}

/// Player's view and weapon selections.
#[derive(Resource)]
#[expect(clippy::struct_excessive_bools, reason = "independent switches")]
pub struct Helm {
    /// Where the player is looking, world space.
    pub look: Vec3,
    up: Vec3,
    distance: f32,
    pub zoom: bool,
    magnification: f32,
    pub trigger: Trigger,
    /// Flight that the next order goes to.
    pub flight: usize,
    pub assist: Assist,
    /// Power used while W or S is held: 1 is cruise, 2 is everything the frame can take.
    pub throttle: f64,
    /// Shift was pressed again at the cruise mark, unlocking the rest of the range.
    past_detent: bool,
    /// Direction the nose was last told to hold.
    heading: Vec3,
    /// Where W or S last pointed the ship.
    course: Vec3,
    /// The drive stays on along `course` without holding anything.
    pub cruise: bool,
    /// View to come back to when free look ends.
    aside: Option<(Vec3, Vec3)>,
    /// Real seconds since W was last pressed, to spot a double press.
    since_w: f32,
    /// The few keys that greet a new player, or all of them once F1 is pressed.
    pub help: bool,
    every_key: bool,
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
            flight: 0,
            assist: Assist::None,
            throttle: 0.6,
            past_detent: false,
            heading: Vec3::Z,
            course: Vec3::Z,
            cruise: false,
            aside: None,
            since_w: f32::INFINITY,
            help: true,
            every_key: false,
            order: Order::Free,
        }
    }
}

impl Helm {
    pub fn show_every_key(&mut self) {
        self.help = true;
        self.every_key = true;
    }

    /// Every key was asked for, not just the few that greet a battle.
    pub fn wants_every_key(&self) -> bool {
        self.help && self.every_key
    }

    /// Hands the ship to the flight computer.
    pub fn set_course(&mut self, assist: Assist) {
        self.assist = assist;
        self.cruise = false;
    }

    /// Looking around without steering.
    pub fn is_free(&self) -> bool {
        self.aside.is_some()
    }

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
    chart: Res<Chart>,
    board: Res<Board>,
    time: Res<Time>,
    mut helm: ResMut<Helm>,
) {
    if game.hold.menu || game.hold.away || game.reported || chart.open || board.open {
        return;
    }
    // Free look: the ship keeps its course, and the view comes back afterwards.
    if keys.just_pressed(KeyCode::KeyC) {
        helm.aside = Some((helm.look, helm.up));
    }
    if !keys.pressed(KeyCode::KeyC)
        && let Some((look, up)) = helm.aside.take()
    {
        (helm.look, helm.up) = (look, up);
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
    // Ease the horizon back to level; without gravity it wanders off otherwise.
    let level = Vec3::Y - helm.look * helm.look.y;
    if level.length() > 0.25 {
        let ease = (time.delta_secs() * 1.4).min(1.0);
        helm.up = helm.up.lerp(level.normalize(), ease).normalize_or(helm.up);
        helm.up = helm
            .look
            .cross(helm.up)
            .cross(helm.look)
            .normalize_or(helm.up);
    }
    let wheel = scroll.delta.y.clamp(-3.0, 3.0);
    if helm.zoom {
        helm.magnification = (helm.magnification * 1.15f32.powf(wheel)).clamp(3.0, 40.0);
    } else {
        helm.distance = (helm.distance * 0.87f32.powf(wheel)).clamp(1.25, 400.0);
    }
}

/// Two presses of W closer than this keep the drive on.
const DOUBLE_PRESS: f32 = 0.35;

fn command(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut settings: ResMut<Settings>,
    chart: Res<Chart>,
    board: Res<Board>,
    time: Res<Time>,
    online: Res<Online>,
    mut helm: ResMut<Helm>,
    mut game: ResMut<Game>,
) {
    let game = &mut *game;
    if keys.just_pressed(KeyCode::F1) {
        if helm.wants_every_key() {
            helm.help = false;
            // Whoever closes it knows where it is; it does not greet them again.
            if settings.show_keys {
                settings.show_keys = false;
            }
        } else {
            helm.show_every_key();
        }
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
    for (key, trigger) in [
        (KeyCode::Digit1, Trigger::Railgun),
        (KeyCode::Digit2, Trigger::Pdc),
        (KeyCode::Digit3, Trigger::Torpedo),
        (KeyCode::Digit4, Trigger::Special),
        (KeyCode::Digit5, Trigger::Wing),
    ] {
        if keys.just_pressed(key) {
            take_up(game, &mut helm, trigger);
        }
    }
    if game.demo {
        helm.throttle = game.me().controls.throttle;
        return;
    }
    set_power(&keys, time.delta_secs_f64(), &mut helm);
    choose_maneuver(&keys, time.delta_secs(), game, &mut helm);

    let target = game.target;
    let me = game.battle.ship(game.player);
    let look = helm.look.as_dvec3();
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
    // On the chart and on the board the mouse gives orders; it does not shoot.
    let aiming = !chart.open && !board.open;
    let firing = mouse.pressed(MouseButton::Left) && aiming;
    let keel_shot = firing && helm.trigger == Trigger::Railgun && !me.spec.has_turrets();

    let pressing = keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::KeyS);
    let mut plan = if pressing || helm.cruise {
        let course = helm.course.as_dvec3();
        match settings.flight {
            Flight::Steady => navigation::steady(me, course, helm.throttle),
            Flight::Assisted => navigation::follow(me, course, helm.throttle),
            Flight::Raw => raw_burn(me, course, helm.throttle),
        }
    } else {
        match (helm.assist, target) {
            (Assist::Stop, _) => navigation::halt(me),
            (Assist::Travel(goal), _) => {
                navigation::travel(&game.battle, me, goal).unwrap_or_else(|| {
                    helm.assist = Assist::Stop;
                    navigation::halt(me)
                })
            }
            (Assist::Match, Some(id)) => match_velocity(me, game.battle.ship(id)),
            (Assist::Track, Some(_)) => point_at(rail_aim),
            (Assist::None, _) if settings.flight == Flight::Steady => navigation::settle(me),
            (Assist::None | Assist::Track | Assist::Match, _) => Maneuver::IDLE,
        }
    };
    if keel_shot {
        // A fixed gun needs the whole hull. The drive waits unless it happens to line up.
        if plan.heading.is_none_or(|way| way.dot(rail_aim) < 0.99) {
            plan.throttle = 0.0;
        }
        plan.heading = Some(rail_aim);
    }
    if let Some(heading) = plan.heading {
        helm.heading = heading.as_vec3();
    }

    let axis = |plus: KeyCode, minus: KeyCode| {
        f64::from(i8::from(keys.pressed(plus)) - i8::from(keys.pressed(minus)))
    };
    // Thruster keys follow the screen, not the hull, and win over the flight computer.
    let slide = helm.look.cross(helm.up).as_dvec3() * axis(KeyCode::KeyD, KeyCode::KeyA)
        + helm.up.as_dvec3() * axis(KeyCode::Space, KeyCode::KeyZ);
    let push = if slide == DVec3::ZERO {
        plan.push
    } else {
        slide
    };
    let strafe = me.rot.inverse() * push;
    let pdc_aim = (firing && helm.trigger == Trigger::Pdc).then(|| assisted_pdc_aim(game, look));

    // The hull rolls to give its turrets a line of fire; the view does not follow.
    let engaging = helm.trigger == Trigger::Railgun || tracking;
    let roll = solution
        .filter(|_| engaging)
        .and_then(|(dir, _)| navigation::bank(me, helm.heading.as_dvec3(), dir));

    // On its target the fire control of a special weapon works out the lead by itself.
    let on_target =
        target.is_some_and(|id| look.angle_between(game.battle.ship(id).pos - me.pos) < 0.06);
    let special_aim = (helm.trigger == Trigger::Special && !on_target).then_some(look);

    let controls = &mut game.battle.ships[game.player.0].controls;
    controls.heading = helm.heading.as_dvec3();
    controls.up = roll.unwrap_or(helm.up.as_dvec3());
    controls.throttle = plan.throttle;
    controls.strafe = strafe;
    controls.target = target;
    controls.rail_aim = Some(rail_aim);
    controls.fire_rail = firing && helm.trigger == Trigger::Railgun;
    controls.fire_torpedo =
        keys.pressed(KeyCode::KeyG) || firing && helm.trigger == Trigger::Torpedo;
    controls.fire_special = firing && helm.trigger == Trigger::Special;
    controls.special_aim = special_aim;
    controls.pdc_aim = pdc_aim;
    controls.drop_decoy = keys.pressed(KeyCode::KeyV);
    controls.eject_core = keys.pressed(KeyCode::KeyB);
    if keys.just_pressed(KeyCode::KeyU) {
        controls.flights = [Sortie::Hold; 2];
    }
    flip_switches(&keys, controls);
    if helm.trigger == Trigger::Wing && aiming && mouse.just_pressed(MouseButton::Left) {
        let mark = ship_in_sight(game, look).or(target);
        if let Some(mark) = mark {
            send_flight(game, &helm, mark);
        }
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
        if game.battle.is_replica() {
            online.order(order);
        } else {
            game.battle.order_wing(game.player, order);
        }
    }
}

fn set_power(keys: &ButtonInput<KeyCode>, dt: f64, helm: &mut Helm) {
    let step = dt * 0.8;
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
}

/// Reads the keys that decide who is flying and where to.
fn choose_maneuver(keys: &ButtonInput<KeyCode>, dt: f32, game: &Game, helm: &mut Helm) {
    helm.since_w += dt;
    let (forward, backward) = (keys.pressed(KeyCode::KeyW), keys.pressed(KeyCode::KeyS));
    if forward || backward {
        helm.assist = Assist::None;
        if !helm.is_free() {
            // The ship keeps following the view for as long as the key is down.
            helm.course = if forward { helm.look } else { -helm.look };
        }
    }
    if keys.just_pressed(KeyCode::KeyW) {
        helm.cruise = helm.since_w < DOUBLE_PRESS;
        helm.since_w = 0.0;
    }
    if keys.just_pressed(KeyCode::KeyS) {
        helm.cruise = false;
    }
    let near = |id: ShipId| {
        // Stop short of a ship, on this side of it.
        let ship = game.battle.ship(id);
        let away = (game.me().pos - ship.pos).normalize_or(DVec3::Z);
        ship.pos + away * 2_500.0
    };
    let ahead = game.me().pos + helm.look.as_dvec3() * 4_000.0;
    for (key, assist) in [
        (KeyCode::KeyX, Assist::Stop),
        (KeyCode::KeyF, Assist::Track),
        (KeyCode::KeyY, Assist::Match),
        (
            KeyCode::KeyE,
            Assist::Travel(ship_in_sight(game, helm.look.as_dvec3()).map_or(ahead, near)),
        ),
    ] {
        if !keys.just_pressed(key) {
            continue;
        }
        let same = std::mem::discriminant(&helm.assist) == std::mem::discriminant(&assist);
        // Pressing again hands the ship back, except that a new destination replaces the old.
        let again = same && !matches!(assist, Assist::Travel(_));
        helm.set_course(if again { Assist::None } else { assist });
    }
}

fn flip_switches(keys: &ButtonInput<KeyCode>, controls: &mut Controls) {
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
    if keys.just_pressed(KeyCode::KeyH) {
        controls.aim_part = match controls.aim_part {
            None => Some(ModuleKind::Drive),
            Some(ModuleKind::Drive) => Some(ModuleKind::Reactor),
            Some(ModuleKind::Reactor) => Some(ModuleKind::Railgun),
            Some(ModuleKind::Railgun) => Some(ModuleKind::Magazine),
            Some(_) => None,
        };
    }
    if keys.just_pressed(KeyCode::KeyL) {
        controls.radiators_out = !controls.radiators_out;
    }
    if keys.just_pressed(KeyCode::KeyK) {
        controls.vented = !controls.vented;
    }
}

fn point_at(dir: DVec3) -> Maneuver {
    Maneuver {
        heading: Some(dir),
        ..Maneuver::IDLE
    }
}

/// Without flight assistance: nose on the course, drive on, and inertia is your problem.
fn raw_burn(me: &Ship, course: DVec3, power: f64) -> Maneuver {
    Maneuver {
        throttle: if me.forward().dot(course) > 0.97 {
            power
        } else {
            0.0
        },
        ..point_at(course)
    }
}

fn match_velocity(me: &Ship, target: &Ship) -> Maneuver {
    navigation::seek_velocity(me, target.vel, 1.0)
}

/// Whether the ship has what this trigger works.
pub fn has(me: &Ship, trigger: Trigger) -> bool {
    match trigger {
        Trigger::Railgun | Trigger::Pdc | Trigger::Torpedo => true,
        Trigger::Special => me.spec.arms.special.is_some(),
        Trigger::Wing => me.spec.wing.is_some(),
    }
}

/// Takes a weapon in hand. The key of the one already in hand changes what it is loaded
/// with, or which flight listens.
fn take_up(game: &mut Game, helm: &mut Helm, trigger: Trigger) {
    let me = &mut game.battle.ships[game.player.0];
    if !has(me, trigger) {
        return;
    }
    if helm.trigger != trigger {
        helm.trigger = trigger;
        return;
    }
    match trigger {
        Trigger::Railgun => me.controls.slug = next_lot(&me.slugs, me.controls.slug),
        Trigger::Torpedo => me.controls.missile = next_lot(&me.torpedoes, me.controls.missile),
        Trigger::Wing => helm.flight = 1 - helm.flight.min(1),
        Trigger::Pdc | Trigger::Special => {}
    }
}

/// The next kind there is any of.
fn next_lot<T>(store: &Store<T>, pick: u8) -> u8 {
    let count = store.lots.len();
    (1..=count)
        .map(|shift| (usize::from(pick) + shift) % count)
        .find(|&lot| store.lots[lot].1 > 0)
        .map_or(pick, |lot| lot as u8)
}

/// Orders the flight in hand to attack a ship, or to stay with a friend.
pub fn send_flight(game: &mut Game, helm: &Helm, mark: ShipId) {
    let (ours, player) = (game.battle.ship(mark).team == game.me().team, game.player.0);
    let sortie = if ours {
        Sortie::Escort(mark)
    } else {
        Sortie::Strike(mark)
    };
    if let Some(flight) = game.battle.ships[player]
        .controls
        .flights
        .get_mut(helm.flight)
    {
        *flight = sortie;
    }
}

/// Enemy or friend close to the middle of the screen. Our own craft do not count.
fn ship_in_sight(game: &Game, look: DVec3) -> Option<ShipId> {
    let me = game.me();
    game.battle
        .ships
        .iter()
        .filter(|ship| ship.id != me.id && ship.is_effective())
        .filter(|ship| ship.berth.is_none_or(|berth| berth.carrier != me.id))
        .map(|ship| (look.angle_between(ship.pos - me.pos), ship.id))
        .filter(|(angle, _)| *angle < 0.06)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id)| id)
}

/// Manual cannon fire snaps to the lead of a torpedo or ship close to the reticle.
fn assisted_pdc_aim(game: &Game, look: DVec3) -> DVec3 {
    let me = game.me();
    let speed = me.spec.arms.cannon.spec().speed;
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
        let Some((dir, flight)) = lead_direction(pos - me.pos, vel - me.vel, acc, speed) else {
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
    // Craft wait until every ship had its turn.
    let (ships, craft): (Vec<&Ship>, Vec<&Ship>) = game
        .battle
        .ships
        .iter()
        .filter(|ship| ship.team != team && ship.is_effective())
        .partition(|ship| ship.berth.is_none());
    let enemies: Vec<ShipId> = ships.iter().chain(&craft).map(|ship| ship.id).collect();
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

pub fn follow(
    time: Res<Time>,
    game: Res<Game>,
    chart: Res<Chart>,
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
    if chart.open {
        *transform = chart.view();
        if let Projection::Perspective(lens) = &mut *projection {
            lens.fov = 0.9;
        }
        return;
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
        | Event::SpecialFired { ship, .. }
        | Event::CraftLaunched { ship, .. }
        | Event::CraftLanded { ship, .. }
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
            let mut game = Game::new(setup.battle(3), Mode::Custom, ShipId(0), false);
            // Nobody shoots back, and nothing is in the way, while the controls are under test.
            game.battle.rocks.clear();
            game.battle.lock_weapons(0.0);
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
            world.insert_resource(Settings::default());
            world.insert_resource(Chart::default());
            world.insert_resource(Board::default());
            world.insert_resource(Online::default());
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
        let mut session = Session::new(ShipClass::Gibraltar);
        let before = session.me().forward();
        session.look_along(Vec3::X);
        session.hold(&[], 4.0);
        assert!(session.me().forward().dot(before) > 0.9999);
        assert!(session.me().burn <= 0.0);
    }

    #[test]
    fn w_adds_speed_along_the_view_and_leaves_the_drift_alone() {
        let mut session = Session::new(ShipClass::Gibraltar);
        session.0.resource_mut::<Settings>().flight = Flight::Raw;
        let start = session.me().vel;
        session.look_along(Vec3::X);
        session.hold(&[KeyCode::KeyW], 15.0);
        let gained = session.me().vel - start;
        assert!(gained.normalize().dot(DVec3::X) > 0.98, "gained {gained}");
        assert!(
            session.me().vel.z < start.z * 0.8,
            "the drift was cancelled"
        );
    }

    #[test]
    fn assisted_w_goes_where_the_camera_looks_and_coasts_on_release() {
        let mut session = Session::new(ShipClass::Gibraltar);
        session.0.resource_mut::<Settings>().flight = Flight::Assisted;
        session.look_along(Vec3::X);
        session.hold(&[KeyCode::KeyW], 25.0);
        let way = session.me().vel.normalize();
        // The speed it started with, sideways to this course, is gone.
        assert!(way.dot(DVec3::X) > 0.99, "going {way}");
        session.hold(&[], 1.0);
        let coasting = session.me().vel;
        session.hold(&[], 3.0);
        assert!((session.me().vel - coasting).length() < 1e-6);
    }

    #[test]
    fn steady_flight_sheds_the_drift_and_keeps_the_speed_ahead() {
        let mut session = Session::new(ShipClass::Gibraltar);
        session.look_along(Vec3::X);
        session.hold(&[KeyCode::KeyW], 1.0);
        assert!(
            session.me().vel.x > 2.0,
            "no answer before the turn is done"
        );
        session.hold(&[KeyCode::KeyW], 14.0);
        let way = session.me().vel.normalize();
        assert!(way.dot(DVec3::X) > 0.99, "going {way}");
        let speed = session.me().vel.length();
        session.hold(&[], 6.0);
        assert!((session.me().vel.length() - speed).abs() < 2.0, "it braked");
        // A sidestep stops by itself once the key is up.
        session.hold(&[KeyCode::Space], 2.0);
        assert!(session.me().vel.y.abs() > 20.0);
        session.hold(&[], 8.0);
        assert!(session.me().vel.y.abs() < 3.0);
    }

    #[test]
    fn free_look_keeps_the_course_and_gives_the_view_back() {
        let mut session = Session::new(ShipClass::Gibraltar);
        let start = session.me().vel;
        session.look_along(Vec3::X);
        session.hold(&[KeyCode::KeyW], 6.0);
        {
            let mut helm = session.0.resource_mut::<Helm>();
            helm.aside = Some((helm.look, helm.up));
            helm.look = Vec3::NEG_X;
        }
        session.hold(&[KeyCode::KeyW, KeyCode::KeyC], 6.0);
        let gained = session.me().vel - start;
        assert!(gained.normalize().dot(DVec3::X) > 0.9, "gained {gained}");
        assert!(
            session.me().forward().dot(DVec3::X) > 0.5,
            "turned with the view"
        );
    }

    #[test]
    fn the_key_list_greets_only_until_it_is_closed() {
        let mut session = Session::new(ShipClass::Gibraltar);
        session.0.resource_mut::<Helm>().help = true;
        let state = |session: &Session| {
            let helm = session.0.resource::<Helm>();
            let greets = session.0.resource::<Settings>().show_keys;
            (helm.help, helm.wants_every_key(), greets)
        };
        session.hold(&[KeyCode::F1], DT * 2.0);
        assert_eq!(state(&session), (true, true, true));
        session.hold(&[], DT * 2.0);
        session.hold(&[KeyCode::F1], DT * 2.0);
        assert_eq!(state(&session), (false, false, false));
    }

    #[test]
    fn a_double_press_keeps_the_drive_on_until_told_otherwise() {
        let mut session = Session::new(ShipClass::Gibraltar);
        session.look_along(Vec3::X);
        session.hold(&[KeyCode::KeyW], 0.1);
        session.hold(&[], 0.05);
        session.hold(&[KeyCode::KeyW], 0.1);
        session.hold(&[], 4.0);
        // Looking elsewhere changes nothing now.
        session.look_along(Vec3::Y);
        let before = session.me().vel.dot(DVec3::X);
        session.hold(&[], 6.0);
        assert!(session.me().vel.dot(DVec3::X) > before + 50.0);
        session.hold(&[KeyCode::KeyX], 0.1);
        assert!(!session.0.resource::<Helm>().cruise);
    }

    #[test]
    fn x_brings_the_ship_to_rest() {
        for class in [ShipClass::Akna, ShipClass::Adriatic] {
            let mut session = Session::new(class);
            assert!(session.me().vel.length() > 50.0);
            session.hold(&[KeyCode::KeyX], 0.1);
            session.hold(&[], 45.0);
            assert!(
                session.me().vel.length() < 2.0,
                "{class:?} at {}",
                session.me().vel
            );
        }
    }

    #[test]
    fn e_flies_to_the_point_in_sight_and_parks() {
        let mut session = Session::new(ShipClass::Artemis);
        session.look_along(Vec3::Y);
        let goal = session.me().pos + DVec3::Y * 4_000.0;
        session.hold(&[KeyCode::KeyE], 0.1);
        session.hold(&[], 70.0);
        assert!(session.me().pos.distance(goal) < 250.0);
        assert!(session.me().vel.length() < 3.0);
        assert_eq!(session.0.resource::<Helm>().assist, Assist::Stop);
    }

    #[test]
    fn s_flips_and_burns_backwards() {
        let mut session = Session::new(ShipClass::Gibraltar);
        let ahead = session.me().forward();
        let start = session.me().vel;
        session.hold(&[KeyCode::KeyS], 0.6);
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
        let mut session = Session::new(ShipClass::Gibraltar);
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
        let mut session = Session::new(ShipClass::Artemis);
        session.look_along(Vec3::X);
        session
            .0
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        session.hold(&[], 6.0);
        assert!(session.me().forward().dot(DVec3::X) > 0.999);
        assert!(session.me().slugs.total() < session.me().spec.rail_slugs);
    }
}
