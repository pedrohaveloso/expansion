//! Main camera, telescope camera, and everything the player does with keyboard and mouse.

use super::chart::Chart;
use super::damage::Board;
use super::game::{Game, Screen, step_battle};
use super::online::Online;
use super::settings::{Flight, Settings};
use super::world::{BEACON_LAYER, Backdrop};
use crate::sim::ai::{Command, Formation, Order, Stance, Word};
use crate::sim::arms::Method;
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

/// Orders in force for a ship of the squadron.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Standing {
    pub order: Order,
    pub stance: Stance,
    pub shape: Formation,
}

impl Standing {
    fn hear(&mut self, word: Word) {
        match word {
            Word::Go(order) => self.order = order,
            Word::Keep(stance) => self.stance = stance,
            Word::Form(shape) => self.shape = shape,
        }
    }
}

/// What the squadron was told, all together and ship by ship.
#[derive(Debug, Clone, Default)]
pub struct Wing {
    /// Who listens to the next order; everybody when there is nobody here.
    pub chosen: Vec<ShipId>,
    common: Standing,
    own: Vec<(ShipId, Standing)>,
}

impl Wing {
    /// Orders of whoever is listening.
    pub fn standing(&self) -> Standing {
        self.chosen
            .first()
            .map_or(self.common, |id| self.standing_of(*id))
    }

    /// Orders of one ship.
    pub fn standing_of(&self, ship: ShipId) -> Standing {
        let own = self.own.iter().find(|(id, _)| *id == ship);
        own.map_or(self.common, |(_, standing)| *standing)
    }

    /// Makes a ship the one that listens, or adds it to the others that do. Picking it again
    /// takes it out.
    pub fn pick(&mut self, ship: ShipId, add: bool) {
        let listening = self.chosen.contains(&ship);
        let alone = self.chosen.len() == 1;
        if !add {
            self.chosen.clear();
            if !(listening && alone) {
                self.chosen.push(ship);
            }
        } else if listening {
            self.chosen.retain(|id| *id != ship);
        } else {
            self.chosen.push(ship);
        }
    }

    /// Writes an order down and says who it is for, one command for each listener.
    fn tell(&mut self, word: Word) -> Vec<Command> {
        if self.chosen.is_empty() {
            self.common.hear(word);
            for (_, standing) in &mut self.own {
                standing.hear(word);
            }
            return vec![Command { to: None, word }];
        }
        for to in &self.chosen {
            if !self.own.iter().any(|(id, _)| id == to) {
                self.own.push((*to, self.common));
            }
            for (_, standing) in self.own.iter_mut().filter(|(id, _)| id == to) {
                standing.hear(word);
            }
        }
        let commands = self.chosen.iter().map(|to| Command {
            to: Some(*to),
            word,
        });
        commands.collect()
    }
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
    /// Craft that the next order goes to.
    pub hand: Hand,
    /// Orders for them, open around the crosshair while the key is held.
    wheel: Option<Wheel>,
    pub assist: Assist,
    /// Power used while W or S is held: 1 is cruise, 2 is everything the frame can take.
    pub throttle: f64,
    /// Shift was held or pressed again at the cruise mark, unlocking the rest of the range.
    past_detent: bool,
    /// Seconds Shift has been held at the cruise mark.
    rested: f64,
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
    /// The same for T, which goes on to the next enemy when it is pressed again.
    since_t: f32,
    /// The list of every key is open.
    pub help: bool,
    /// A camera on its own, for whoever has no ship left.
    pub drone: Option<Drone>,
    /// What the squadron was told.
    pub wing: Wing,
    /// The jammer was switched on.
    jamming: bool,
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
            hand: Hand::default(),
            wheel: None,
            assist: Assist::None,
            throttle: 0.6,
            past_detent: false,
            rested: 0.0,
            heading: Vec3::Z,
            course: Vec3::Z,
            cruise: false,
            aside: None,
            since_w: f32::INFINITY,
            since_t: f32::INFINITY,
            help: false,
            drone: None,
            wing: Wing::default(),
            jamming: false,
        }
    }
}

/// Whom of the craft an order is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Hand {
    #[default]
    Everybody,
    Flight(usize),
    /// One craft, by its place aboard.
    One {
        flight: usize,
        place: u8,
    },
}

impl Hand {
    pub fn holds(self, flight: usize) -> bool {
        match self {
            Self::Everybody => true,
            Self::Flight(one) | Self::One { flight: one, .. } => one == flight,
        }
    }

    fn place(self) -> Option<u8> {
        match self {
            Self::One { place, .. } => Some(place),
            Self::Everybody | Self::Flight(_) => None,
        }
    }

    /// Everybody, then each flight.
    fn next(self) -> Self {
        match self {
            Self::Everybody => Self::Flight(0),
            Self::Flight(0) => Self::Flight(1),
            Self::Flight(_) | Self::One { .. } => Self::Everybody,
        }
    }

    /// Flight whose craft stand for whoever is in hand.
    pub fn flight(self) -> usize {
        match self {
            Self::Everybody => 0,
            Self::Flight(flight) | Self::One { flight, .. } => flight,
        }
    }
}

/// What the craft can be told without pointing at anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Errand {
    Attack,
    Guard,
    Return,
    Patrol,
}

impl Errand {
    pub const ALL: [Self; 4] = [Self::Attack, Self::Guard, Self::Patrol, Self::Return];

    /// Where it stands around the crosshair, with Y down like the mouse.
    pub fn way(self) -> Vec2 {
        match self {
            Self::Attack => Vec2::NEG_Y,
            Self::Guard => Vec2::X,
            Self::Return => Vec2::Y,
            Self::Patrol => Vec2::NEG_X,
        }
    }

    /// The one the hand leans to, if it leans enough to tell.
    pub fn toward(lean: Vec2) -> Option<Self> {
        if lean.length() < Wheel::RIM * 0.35 {
            return None;
        }
        let along = |errand: &Self| errand.way().dot(lean);
        Self::ALL
            .into_iter()
            .max_by(|a, b| along(a).total_cmp(&along(b)))
    }
}

/// The orders around the crosshair, from the moment the key goes down.
#[derive(Debug, Clone, Copy)]
struct Wheel {
    held: f32,
    /// How far the mouse went since they opened.
    lean: Vec2,
    /// The craft were already in hand, so a tap changes who listens.
    known: bool,
}

impl Wheel {
    /// Seconds that tell holding from tapping.
    const HOLD: f32 = 0.2;
    /// Mouse travel at which leaning more changes nothing.
    const RIM: f32 = 90.0;

    fn is_open(&self) -> bool {
        self.held > Self::HOLD
    }
}

/// Camera that flies freely over the battlefield.
#[derive(Debug, Clone, Copy)]
pub struct Drone {
    pub pos: DVec3,
    vel: DVec3,
    /// Speed with a key held, m/s; the wheel changes it.
    pub pace: f64,
}

/// How far above the ship the camera flies, by how far behind it is. It decides how low the
/// ship sits on the screen: clear of the crosshair above and of the console below.
const RISE: f32 = 0.225;

impl Helm {
    /// From the seat of a craft back to our own ship.
    pub fn come_back(&mut self, game: &mut Game) {
        if let Some((look, up)) = self.aside.take() {
            (self.look, self.up) = (look, up);
        }
        game.watch(game.player);
    }

    /// Where the camera is behind a ship of a given length.
    fn behind(&self, length: f32) -> Vec3 {
        let radius = length * 0.62 * self.distance;
        self.up * radius * RISE - self.look * radius
    }

    /// Hands the ship to the flight computer.
    pub fn set_course(&mut self, assist: Assist) {
        self.assist = assist;
        self.cruise = false;
    }

    /// How far the hand leans while the orders for the craft are open.
    pub fn wheel_lean(&self) -> Option<Vec2> {
        self.wheel.filter(Wheel::is_open).map(|wheel| wheel.lean)
    }

    /// Weapon in hand for pictures: by its key, or 6 for the orders of the craft, open.
    pub fn take(&mut self, number: usize) {
        self.trigger = match number {
            1 => Trigger::Railgun,
            2 => Trigger::Pdc,
            3 => Trigger::Torpedo,
            4 => Trigger::Special,
            5 | 6 => Trigger::Wing,
            _ => return,
        };
        self.wheel = (number == 6).then_some(Wheel {
            held: 1.0,
            lean: Vec2::new(60.0, 0.0),
            known: true,
        });
    }

    /// The table speaks to the ships again, and not to the craft.
    pub fn address_ships(&mut self) {
        if self.trigger == Trigger::Wing {
            self.trigger = Trigger::Railgun;
        }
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
    mut helm: ResMut<Helm>,
    mut shake: ResMut<Shake>,
    mut telescope: Single<&mut Camera, With<TelescopeCamera>>,
) {
    let forward = game.me().forward().as_vec3();
    *helm = Helm {
        look: forward,
        heading: forward,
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
    let aside = game.is_aside();
    if keys.just_pressed(KeyCode::KeyC) && !aside {
        helm.aside = Some((helm.look, helm.up));
    }
    if !keys.pressed(KeyCode::KeyC)
        && !aside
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
    if let Some(wheel) = helm.wheel.as_mut().filter(|wheel| wheel.is_open()) {
        // The hand is choosing an order; the view waits.
        wheel.lean = (wheel.lean + motion.delta).clamp_length_max(Wheel::RIM);
        return;
    }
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
    } else if let Some(drone) = &mut helm.drone {
        drone.pace = (drone.pace * 1.25f64.powf(f64::from(wheel))).clamp(20.0, 8_000.0);
    } else {
        helm.distance = (helm.distance * 0.87f32.powf(wheel)).clamp(1.25, 400.0);
    }
}

/// Two presses of W closer than this keep the drive on.
const DOUBLE_PRESS: f32 = 0.35;

fn command(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    settings: Res<Settings>,
    chart: Res<Chart>,
    board: Res<Board>,
    time: Res<Time>,
    online: Res<Online>,
    mut helm: ResMut<Helm>,
    mut game: ResMut<Game>,
) {
    let game = &mut *game;
    if keys.just_pressed(KeyCode::F1) {
        helm.help = !helm.help;
    }
    if game.hold.menu || game.hold.away || game.reported {
        return;
    }
    if game.is_out() {
        // Nothing to command, but the battle may go on without us.
        spectate(&keys, time.delta_secs_f64(), game, &mut helm);
        return;
    }
    if keys.just_pressed(KeyCode::KeyP) {
        game.toggle_autopilot();
    }
    command_craft(&keys, game, &mut helm, chart.open || board.open);
    let reading = chart.open || board.open;
    hold_wheel(&keys, time.delta_secs(), game, &mut helm, reading);
    helm.since_t += time.delta_secs();
    if keys.just_pressed(KeyCode::KeyT) {
        game.target = pick_target(game, helm.look.as_dvec3(), helm.since_t < CYCLE);
        helm.since_t = 0.0;
    }
    for (key, trigger) in [
        (KeyCode::Digit1, Trigger::Railgun),
        (KeyCode::Digit2, Trigger::Pdc),
        (KeyCode::Digit3, Trigger::Torpedo),
        (KeyCode::Digit4, Trigger::Special),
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
    // From the seat of a craft, our own ship keeps looking where it did.
    let look = match helm.aside {
        Some((look, _)) if game.is_aside() => look.as_dvec3(),
        _ => helm.look.as_dvec3(),
    };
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
    let firing = mouse.pressed(MouseButton::Left) && aiming && !game.is_aside();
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
    let slide = if game.is_aside() {
        DVec3::ZERO
    } else {
        helm.look.cross(helm.up).as_dvec3() * axis(KeyCode::KeyD, KeyCode::KeyA)
            + helm.up.as_dvec3() * axis(KeyCode::Space, KeyCode::ControlLeft)
    };
    let push = if slide == DVec3::ZERO {
        plan.push
    } else {
        slide
    };
    let strafe = me.rot.inverse() * push;
    let pdc_aim = (firing && helm.trigger == Trigger::Pdc).then(|| assisted_pdc_aim(game, look));

    // The hull rolls to give its turrets a line of fire; the view does not follow.
    let heading = helm.heading.as_dvec3();
    let firing_line = game.battle.special_solution(me.id).map(|firing| firing.dir);
    let roll = if helm.trigger == Trigger::Special {
        firing_line.and_then(|dir| navigation::bank(me, heading, dir, me.spec.special_decks()))
    } else if (helm.trigger == Trigger::Railgun || tracking) && me.spec.has_turrets() {
        solution.and_then(|(dir, _)| navigation::bank(me, heading, dir, me.spec.rail_decks()))
    } else {
        None
    };

    // On its target the fire control of a special weapon works out the lead by itself.
    let near = |way: DVec3| look.angle_between(way) < 0.06;
    let on_target = target.is_some_and(|id| near(game.battle.ship(id).pos - me.pos))
        || firing_line.is_some_and(near);
    let special_aim = (helm.trigger == Trigger::Special && !on_target).then_some(look);

    // A jammer stays on until it is switched off: holding a button for minutes helps nobody.
    let special = me.spec.arms.special.map(|special| special.spec().method);
    let jams = special == Some(Method::Jammer);
    let pulled = helm.trigger == Trigger::Special && mouse.just_pressed(MouseButton::Left);
    helm.jamming = jams && helm.jamming != (pulled && aiming && !game.is_aside());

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
    controls.fire_special = if jams {
        helm.jamming
    } else {
        firing && helm.trigger == Trigger::Special
    };
    controls.special_aim = special_aim;
    controls.pdc_aim = pdc_aim;
    controls.drop_decoy = keys.pressed(KeyCode::KeyV);
    controls.eject_core = keys.pressed(KeyCode::KeyB);
    flip_switches(&keys, controls);
    let wing = helm.trigger == Trigger::Wing || game.is_aside();
    if wing && aiming && helm.wheel.is_none() && mouse.just_pressed(MouseButton::Left) {
        let mark = ship_in_sight(game, helm.look.as_dvec3()).or(target);
        if let Some(mark) = mark {
            send_flight(game, &helm, mark);
        }
    }

    if keys.just_pressed(KeyCode::F4) {
        let next = next_captain(game, helm.wing.chosen.first().copied());
        helm.wing.chosen = next.into_iter().collect();
    }
    let now = helm.wing.standing();
    let shapes = Formation::ALL;
    let stances = Stance::ALL;
    let word = [
        (
            KeyCode::F2,
            Some(Word::Form(shapes[(now.shape as usize + 1) % shapes.len()])),
        ),
        (
            KeyCode::F3,
            Some(Word::Keep(
                stances[(now.stance as usize + 1) % stances.len()],
            )),
        ),
        (KeyCode::F5, Some(Word::Go(Order::Free))),
        (KeyCode::F6, target.map(|id| Word::Go(Order::Focus(id)))),
        (KeyCode::F7, Some(Word::Go(Order::Cover(game.player)))),
        (KeyCode::F8, Some(Word::Go(Order::Withdraw))),
    ]
    .into_iter()
    .find(|(key, _)| keys.just_pressed(*key))
    .and_then(|(_, word)| word);
    if let Some(word) = word {
        give(word, game, &mut helm.wing, &online);
    }
}

/// Tells the squadron something, through the network when somebody else decides the battle.
pub fn give(word: Word, game: &mut Game, wing: &mut Wing, online: &Online) {
    for command in wing.tell(word) {
        if game.battle.is_replica() {
            online.order(command);
        } else {
            game.order(command);
        }
    }
}

/// Whoever the next order is for: everybody, then each ship of the squadron in turn.
fn next_captain(game: &Game, current: Option<ShipId>) -> Option<ShipId> {
    let me = game.me();
    let mut wing = (game.battle.ships.iter()).filter(|ship| {
        ship.team == me.team
            && ship.id != me.id
            && ship.berth.is_none()
            && ship.holds_field()
            && !ship.spec.is_civilian()
    });
    wing.find(|ship| current.is_none_or(|current| ship.id.0 > current.0))
        .map(|ship| ship.id)
}

/// Following the others after losing our ship, or flying among them with a camera of our own.
fn spectate(keys: &ButtonInput<KeyCode>, dt: f64, game: &mut Game, helm: &mut Helm) {
    if keys.just_pressed(KeyCode::KeyT) {
        // From the free camera it goes back to the ship it left before moving to another.
        if helm.drone.take().is_none() {
            game.watch_next();
        }
    }
    if keys.just_pressed(KeyCode::KeyC) && helm.drone.take().is_none() {
        let ship = game.watched();
        let place = game.position(ship) + helm.behind(ship.spec.length as f32).as_dvec3();
        helm.drone = Some(Drone {
            pos: place,
            vel: ship.vel,
            pace: 400.0,
        });
    }
    let (look, up) = (helm.look, helm.up);
    let Some(drone) = &mut helm.drone else {
        return;
    };
    let axis = |plus: KeyCode, minus: KeyCode| {
        f32::from(i8::from(keys.pressed(plus)) - i8::from(keys.pressed(minus)))
    };
    let way = look * axis(KeyCode::KeyW, KeyCode::KeyS)
        + look.cross(up) * axis(KeyCode::KeyD, KeyCode::KeyA)
        + up * axis(KeyCode::Space, KeyCode::ControlLeft);
    let haste = if keys.pressed(KeyCode::ShiftLeft) {
        4.0
    } else {
        1.0
    };
    let wanted = way.normalize_or_zero().as_dvec3() * drone.pace * haste;
    drone.vel = drone.vel.lerp(wanted, 1.0 - (-dt * 5.0).exp());
    drone.pos += drone.vel * dt;
}

fn set_power(keys: &ButtonInput<KeyCode>, dt: f64, helm: &mut Helm) {
    /// Long enough to let go at the cruise mark, short enough not to feel stuck.
    const REST: f64 = 0.35;
    let step = dt * 0.8;
    if keys.pressed(KeyCode::ShiftLeft) {
        // Rests at the cruise mark, then goes past it. A new press does not wait.
        if keys.just_pressed(KeyCode::ShiftLeft) {
            helm.past_detent = helm.throttle >= 1.0;
            helm.rested = 0.0;
        }
        if helm.throttle >= 1.0 {
            helm.rested += dt;
            helm.past_detent |= helm.rested > REST;
        }
        let limit = if helm.past_detent { 2.0 } else { 1.0 };
        helm.throttle = (helm.throttle + step).min(limit);
    }
    if keys.pressed(KeyCode::KeyZ) {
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
            PdcMode::Free => PdcMode::Defend,
            PdcMode::Defend => PdcMode::Hold,
            PdcMode::Hold => PdcMode::Free,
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
    if keys.just_pressed(KeyCode::KeyI) {
        controls.power = controls.power.next();
    }
    controls.use_bay = keys.pressed(KeyCode::Digit7);
    if keys.just_pressed(KeyCode::Digit8) {
        controls.course = controls.course.next();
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
        Trigger::Wing => me.spec.wing > 0,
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
        // The craft have a key that does more than this.
        Trigger::Pdc | Trigger::Special | Trigger::Wing => {}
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

/// Craft in hand, or that could be, still able to take orders: flight, place aboard and ship.
fn hands(game: &Game, hand: Hand) -> Vec<(usize, u8, ShipId)> {
    let mut hands = Vec::new();
    for ship in &game.battle.ships {
        let lost = ship.destroyed || ship.withdrawn || !ship.is_manned();
        if let Some(berth) = ship.berth
            && berth.carrier == game.player
            && hand.holds(usize::from(berth.flight))
            && !lost
        {
            hands.push((usize::from(berth.flight), berth.place, ship.id));
        }
    }
    hands
}

/// Keys of whoever has a hangar: one craft at a time, back home, and the view from one of them.
fn command_craft(keys: &ButtonInput<KeyCode>, game: &mut Game, helm: &mut Helm, busy: bool) {
    let hands = hands(game, helm.hand);
    let known = |place: u8| hands.iter().position(|one| one.1 == place);
    // Lost while it was the one in hand: the order is for the whole flight again.
    if let Hand::One { flight, place } = helm.hand
        && known(place).is_none()
    {
        helm.hand = Hand::Flight(flight);
    }
    if keys.just_pressed(KeyCode::Digit6) && !hands.is_empty() {
        helm.trigger = Trigger::Wing;
        let at = helm.hand.place().and_then(known).map_or(0, |at| at + 1);
        helm.hand = match (hands.get(at), helm.hand) {
            (Some((flight, place, _)), _) => Hand::One {
                flight: *flight,
                place: *place,
            },
            (None, Hand::One { flight, .. }) => Hand::Flight(flight),
            (None, whole) => whole,
        };
    }
    if keys.just_pressed(KeyCode::KeyU) {
        order_craft(game, helm.hand, Sortie::Hold);
    }
    let flies = |id: ShipId| {
        let craft = game.battle.ship(id);
        craft.is_effective() && !craft.is_docked()
    };
    let seat = |place: u8| known(place).map(|at| hands[at].2).filter(|id| flies(*id));
    let target = if game.is_aside() {
        // It stays until it is over: asked to, back in the hangar, lost, or something to read.
        let over = busy || keys.just_pressed(KeyCode::KeyO) || !flies(game.watched().id);
        let picked = (helm.hand.place()).filter(|_| keys.just_pressed(KeyCode::Digit6));
        if over {
            Some(game.player)
        } else {
            picked.and_then(seat)
        }
    } else if keys.just_pressed(KeyCode::KeyO) && !busy {
        let first = hands.iter().map(|one| one.2).find(|id| flies(*id));
        helm.hand.place().map_or(first, seat)
    } else {
        None
    };
    let Some(target) = target else { return };
    if target == game.player {
        helm.come_back(game);
        return;
    }
    if !game.is_aside() {
        helm.aside = Some(helm.aside.unwrap_or((helm.look, helm.up)));
        helm.look = game.battle.ship(target).forward().as_vec3();
    }
    game.watch(target);
}

/// The key of the craft: a tap changes who listens, and holding it opens the orders around
/// the crosshair. Moving the view picks one, and letting go gives it.
fn hold_wheel(keys: &ButtonInput<KeyCode>, dt: f32, game: &mut Game, helm: &mut Helm, busy: bool) {
    if !has(game.me(), Trigger::Wing) {
        return;
    }
    if keys.just_pressed(KeyCode::Digit5) {
        let known = helm.trigger == Trigger::Wing;
        helm.trigger = Trigger::Wing;
        helm.wheel = Some(Wheel {
            held: 0.0,
            lean: Vec2::ZERO,
            known,
        });
    }
    if keys.pressed(KeyCode::Digit5) {
        if let Some(wheel) = helm.wheel.as_mut().filter(|_| !busy) {
            wheel.held += dt;
        }
        return;
    }
    let Some(wheel) = helm.wheel.take() else {
        return;
    };
    if wheel.is_open() {
        if let Some(errand) = Errand::toward(wheel.lean) {
            let ahead = helm.look.as_dvec3() * PATROL;
            send_on(game, helm.hand, errand, ahead);
        }
    } else if wheel.known {
        helm.hand = helm.hand.next();
    }
}

/// How far ahead the craft patrol when told to with the view, metres.
const PATROL: f64 = 5_000.0;

/// Gives one of the four orders. `ahead` is from our ship to the place to patrol.
pub fn send_on(game: &mut Game, hand: Hand, errand: Errand, ahead: DVec3) {
    let me = game.me();
    let order = match errand {
        Errand::Attack => {
            let foes = game.battle.ships.iter();
            let nearest = foes
                .filter(|ship| ship.is_foe_of(me.team) && ship.holds_field())
                .min_by(|a, b| {
                    let gap = |ship: &Ship| ship.pos.distance_squared(me.pos);
                    gap(a).total_cmp(&gap(b))
                });
            let aimed = game.target.filter(|id| {
                let ship = game.battle.ship(*id);
                ship.is_effective() && ship.is_foe_of(me.team)
            });
            let Some(mark) = aimed.or(nearest.map(|ship| ship.id)) else {
                return;
            };
            Sortie::Strike(mark)
        }
        Errand::Guard => Sortie::Escort(me.id),
        Errand::Patrol => Sortie::Patrol(me.pos + ahead),
        Errand::Return => Sortie::Hold,
    };
    order_craft(game, hand, order);
}

/// Gives an order to the craft in hand. One to a whole flight takes back what any of them had
/// been told alone.
pub fn order_craft(game: &mut Game, hand: Hand, order: Sortie) {
    let places: Vec<usize> = hands(game, hand)
        .iter()
        .map(|one| usize::from(one.1))
        .collect();
    let controls = &mut game.battle.ships[game.player.0].controls;
    if let Some(place) = hand.place() {
        if let Some(own) = controls.solo.get_mut(usize::from(place)) {
            *own = Some(order);
        }
        return;
    }
    for (flight, now) in controls.flights.iter_mut().enumerate() {
        if hand.holds(flight) {
            *now = order;
        }
    }
    for place in places {
        if let Some(own) = controls.solo.get_mut(place) {
            *own = None;
        }
    }
}

/// Sends the craft in hand to a ship: against it, or to look after it if it is ours.
pub fn send_flight(game: &mut Game, helm: &Helm, mark: ShipId) {
    let ours = game.battle.ship(mark).team == game.me().team;
    let sortie = if ours {
        Sortie::Escort(mark)
    } else {
        Sortie::Strike(mark)
    };
    order_craft(game, helm.hand, sortie);
}

/// Enemy or friend close to the middle of the screen. Our own craft do not count.
fn ship_in_sight(game: &Game, look: DVec3) -> Option<ShipId> {
    let (me, eye) = (game.me(), game.watched());
    let from = |ship: &Ship| ship.pos - eye.pos;
    game.battle
        .ships
        .iter()
        // From the seat of a craft, our own ship is one more friend to look after.
        .filter(|ship| ship.id != eye.id && ship.is_effective())
        .filter(|ship| ship.berth.is_none_or(|berth| berth.carrier != me.id))
        .map(|ship| (look.angle_between(from(ship)), ship.id))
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
        .filter(|s| s.is_foe_of(me.team) && !s.destroyed)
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

/// Presses of T closer than this go through the enemies one by one.
const CYCLE: f32 = 1.6;

/// The enemy we are looking at, or the next one when T is pressed again right away.
fn pick_target(game: &Game, look: DVec3, again: bool) -> Option<ShipId> {
    let seen = target_near(game, look).filter(|id| !again && Some(*id) != game.target);
    seen.or_else(|| next_target(game, game.target))
}

fn next_target(game: &Game, current: Option<ShipId>) -> Option<ShipId> {
    let team = game.me().team;
    // Craft wait until every ship had its turn.
    let (ships, craft): (Vec<&Ship>, Vec<&Ship>) = game
        .battle
        .ships
        .iter()
        .filter(|ship| ship.is_foe_of(team) && ship.is_effective())
        .partition(|ship| ship.berth.is_none());
    let enemies: Vec<ShipId> = ships.iter().chain(&craft).map(|ship| ship.id).collect();
    let at = enemies.iter().position(|id| Some(*id) == current);
    let next = at.map_or(0, |index| index + 1);
    enemies.get(next).or(enemies.first()).copied()
}

/// Enemy closest to the middle of the screen, if there is one anywhere near it.
fn target_near(game: &Game, look: DVec3) -> Option<ShipId> {
    const NEAR: f64 = 0.16;
    let me = game.me();
    let angle = |id: &ShipId| {
        let offset = game.battle.ship(*id).pos - me.pos;
        look.angle_between(offset)
    };
    game.battle
        .ships
        .iter()
        .filter(|ship| ship.is_foe_of(me.team) && ship.is_effective())
        .map(|ship| ship.id)
        .filter(|id| angle(id) < NEAR)
        .min_by(|a, b| angle(a).total_cmp(&angle(b)))
}

pub fn follow(
    time: Res<Time>,
    game: Res<Game>,
    chart: Res<Chart>,
    options: Res<super::Options>,
    mut hand: Local<super::roam::Hand>,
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
        if options.roam {
            let view = hand.follow(sight.as_vec3(), game.battle.time, time.delta_secs());
            helm.look = view.look;
            helm.up = Vec3::Y;
            helm.distance = view.distance;
            helm.zoom = view.zoom.is_some();
            helm.magnification = view.zoom.unwrap_or(helm.magnification);
            helm.trigger = view.weapon;
        } else {
            let ease = (time.delta_secs() * 0.8).min(1.0);
            helm.look = helm.look.lerp(sight.as_vec3(), ease).normalize_or(Vec3::Z);
        }
        let right = helm.look.cross(helm.up).normalize_or(Vec3::X);
        helm.up = right.cross(helm.look).normalize_or(Vec3::Y);
    }
    if chart.open {
        *transform = chart.view();
        if let Projection::Perspective(lens) = &mut *projection {
            lens.fov = super::chart::FOV;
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
    if let Some(drone) = helm.drone.filter(|_| game.is_out()) {
        *transform =
            Transform::from_translation(game.place(drone.pos)).looking_to(helm.look, helm.up);
        if let Projection::Perspective(lens) = &mut *projection {
            lens.fov = if helm.zoom {
                WIDE_FOV / helm.magnification
            } else {
                WIDE_FOV
            };
        }
        return;
    }
    let length = me.spec.length as f32;
    let (position, fov) = if helm.zoom {
        // Gunsight: sit just ahead of the hull so it never blocks the view.
        let ahead = helm.look * length * 0.62 + helm.up * length * 0.12;
        (ahead, WIDE_FOV / helm.magnification)
    } else {
        (helm.behind(length), WIDE_FOV)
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
    mut turn: Local<u32>,
) {
    /// The picture is small and the ship in it is far: one frame in this many is enough.
    const EVERY: u32 = 2;
    let (mut transform, mut camera) = camera.into_inner();
    *turn = turn.wrapping_add(1);
    let Some(target) = game.target.filter(|_| turn.is_multiple_of(EVERY)) else {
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

/// Events worth a line in the log or a sound, filtered to what the crew of a ship would
/// notice. A camera without a ship only notices what happens close to it.
pub fn concerns(ours: Option<ShipId>, place: DVec3, event: &Event) -> bool {
    match event {
        Event::RailFired { ship, .. }
        | Event::TorpedoLaunched { ship, .. }
        | Event::DecoyDropped { ship }
        | Event::InterceptorLaunched { ship }
        | Event::Impact { ship, .. }
        | Event::ModuleDamaged { ship, .. }
        | Event::ModuleRepaired { ship, .. }
        | Event::CrewHurt { ship, .. }
        | Event::OfficerHurt { ship, .. }
        | Event::HelmRelieved { ship }
        | Event::FireStarted { ship, .. }
        | Event::CoreBreaching { ship }
        | Event::CoreEjected { ship }
        | Event::Collision { ship, .. }
        | Event::SpecialFired { ship, .. }
        | Event::CraftLaunched { ship, .. }
        | Event::CraftLanded { ship, .. }
        | Event::Defeated { ship, .. }
        | Event::ShipDestroyed { ship, .. } => ours == Some(*ship),
        Event::Reinforcements { .. } | Event::Wave { .. } => true,
        Event::TorpedoKilled { pos, .. }
        | Event::RockHit { pos, .. }
        | Event::Lance { pos, .. }
        | Event::Detonation { pos, .. } => pos.distance(place) < 3000.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::DT;
    use crate::sim::arms::Special;
    use crate::sim::fit::{Bay, Fit};
    use crate::sim::ordnance::Course;
    use crate::sim::ship::Power;
    use crate::sim::spec::ShipClass;
    use crate::sim::stores::Loadout;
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
    fn without_a_ship_the_camera_follows_others_or_flies_alone() {
        let mut session = Session::new(ShipClass::Gibraltar);
        {
            let battle = &mut session.0.resource_mut::<Game>().battle;
            battle.add_ship(
                ShipClass::Bering,
                "Aliada".into(),
                0,
                DVec3::X * 900.0,
                None,
            );
            let mut events = Vec::new();
            battle.ships[0].blow_up(crate::sim::Loss::Magazine, &mut events);
        }
        session.hold(&[KeyCode::KeyT], DT);
        assert_eq!(session.0.resource::<Game>().subject().name, "Aliada");
        assert!(session.0.resource::<Helm>().drone.is_none());
        // Off the ship, and forward for as long as the key is down.
        session.look_along(Vec3::Y);
        session.hold(&[KeyCode::KeyC], DT);
        let start = session.0.resource::<Helm>().drone.expect("flying").pos;
        session.hold(&[KeyCode::KeyW], 2.0);
        let flown = session.0.resource::<Helm>().drone.expect("flying").pos - start;
        assert!(flown.y > 300.0 && flown.y > flown.x.abs(), "flew {flown}");
        // The keys of the lost ship do nothing to anybody else.
        assert_eq!(session.0.resource::<Game>().subject().name, "Aliada");
        session.hold(&[KeyCode::KeyT], DT);
        assert!(session.0.resource::<Helm>().drone.is_none());
        assert_eq!(session.0.resource::<Game>().subject().name, "Aliada");
    }

    fn deck() -> Session {
        let mut session = Session::new(ShipClass::Labrador);
        session.0.resource_mut::<Game>().battle.man_hangars();
        session
    }

    #[test]
    fn one_craft_is_picked_sent_watched_and_called_back() {
        let mut session = deck();
        session.hold(&[KeyCode::Digit6], DT);
        let picked = session.0.resource::<Helm>().hand;
        assert_eq!(
            picked,
            Hand::One {
                flight: 0,
                place: 0
            }
        );
        let enemy = ShipId(1);
        {
            let world = &mut session.0;
            let helm = std::mem::take(&mut *world.resource_mut::<Helm>());
            send_flight(&mut world.resource_mut::<Game>(), &helm, enemy);
            *world.resource_mut::<Helm>() = helm;
        }
        assert_eq!(session.me().controls.solo[0], Some(Sortie::Strike(enemy)));
        assert_eq!(session.me().controls.flights, [Sortie::Hold; 2]);
        session.hold(&[], 5.0);
        // Its own ship neither turns nor fires while the camera is away.
        let before = session.me().forward();
        session.hold(&[KeyCode::KeyO], DT);
        let craft = session.0.resource::<Game>().watched().id;
        assert!(session.0.resource::<Game>().is_aside());
        assert_eq!(
            session
                .0
                .resource::<Game>()
                .battle
                .ship(craft)
                .berth
                .map(|b| b.place),
            Some(0)
        );
        session.hold(&[KeyCode::KeyD], 1.0);
        assert!(session.me().forward().dot(before) > 0.99);
        assert_eq!(session.me().controls.strafe, DVec3::ZERO);
        // Called home, the view comes back with it at the latest.
        session.hold(&[KeyCode::KeyU], DT);
        assert_eq!(session.me().controls.solo[0], Some(Sortie::Hold));
        session.hold(&[KeyCode::KeyO], DT);
        assert!(!session.0.resource::<Game>().is_aside());
        // An order to the flight also takes back what one of them was told.
        session.0.resource_mut::<Helm>().hand = Hand::Flight(0);
        session.hold(&[KeyCode::KeyU], DT);
        assert_eq!(session.me().controls.solo[0], None);
    }

    #[test]
    fn a_tap_changes_who_listens_and_holding_gives_an_order() {
        let mut session = deck();
        let hand = |session: &Session| session.0.resource::<Helm>().hand;
        assert_eq!(hand(&session), Hand::Everybody);
        // The first tap only takes the craft in hand.
        let mut seen = Vec::new();
        for _ in 0..4 {
            session.hold(&[KeyCode::Digit5], DT * 3.0);
            session.hold(&[], DT * 2.0);
            seen.push(hand(&session));
        }
        let (alfa, bravo) = (Hand::Flight(0), Hand::Flight(1));
        assert_eq!(seen, [Hand::Everybody, alfa, bravo, Hand::Everybody]);
        assert_eq!(session.me().controls.flights, [Sortie::Hold; 2]);
        // Held and let go without choosing: nobody moves, and nobody else listens.
        session.hold(&[KeyCode::Digit5], 0.5);
        assert!(session.0.resource::<Helm>().wheel_lean().is_some());
        session.hold(&[], DT * 2.0);
        assert_eq!(hand(&session), Hand::Everybody);
        assert_eq!(session.me().controls.flights, [Sortie::Hold; 2]);
        // Leaning up sends both flights against the only enemy there is.
        let before = session.0.resource::<Helm>().look;
        session.hold(&[KeyCode::Digit5], 0.5);
        if let Some(wheel) = &mut session.0.resource_mut::<Helm>().wheel {
            wheel.lean = Vec2::new(8.0, -70.0);
        }
        session.hold(&[], DT * 2.0);
        assert_eq!(
            session.me().controls.flights,
            [Sortie::Strike(ShipId(1)); 2]
        );
        assert_eq!(session.0.resource::<Helm>().look, before, "the view waited");
    }

    #[test]
    fn a_hand_leans_to_the_nearest_order() {
        let toward = |x: f32, y: f32| Errand::toward(Vec2::new(x, y));
        assert_eq!(toward(3.0, -60.0), Some(Errand::Attack));
        assert_eq!(toward(70.0, 20.0), Some(Errand::Guard));
        assert_eq!(toward(-70.0, 20.0), Some(Errand::Patrol));
        assert_eq!(toward(10.0, 80.0), Some(Errand::Return));
        assert_eq!(toward(4.0, 6.0), None, "too little to tell");
    }

    #[test]
    fn a_patrol_starts_ahead_of_the_view() {
        let mut session = deck();
        let ahead = DVec3::new(0.0, 0.0, 5_000.0);
        let from = session.me().pos;
        let mut game = session.0.resource_mut::<Game>();
        send_on(&mut game, Hand::Flight(1), Errand::Patrol, ahead);
        let flights = session.me().controls.flights;
        assert_eq!(flights, [Sortie::Hold, Sortie::Patrol(from + ahead)]);
    }

    #[test]
    fn the_key_list_opens_and_closes_only_when_asked() {
        let mut session = Session::new(ShipClass::Gibraltar);
        for open in [true, false] {
            session.hold(&[], DT * 2.0);
            assert_eq!(session.0.resource::<Helm>().help, !open);
            session.hold(&[KeyCode::F1], DT * 2.0);
            assert_eq!(session.0.resource::<Helm>().help, open);
        }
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
    fn shift_rests_at_the_cruise_mark_and_then_goes_past_it() {
        let mut session = Session::new(ShipClass::Gibraltar);
        let throttle = |session: &Session| session.0.resource::<Helm>().throttle;
        session.hold(&[KeyCode::ShiftLeft], 0.7);
        assert!((throttle(&session) - 1.0).abs() < 1e-9, "it rests there");
        session.hold(&[KeyCode::ShiftLeft], 0.3);
        assert!(throttle(&session) > 1.1, "a new press goes on at once");
        session.hold(&[KeyCode::KeyZ], 9.0);
        session.hold(&[KeyCode::ShiftLeft], 4.0);
        assert!(
            (throttle(&session) - 2.0).abs() < 1e-9,
            "one press is enough"
        );
        session.hold(&[KeyCode::KeyZ], 9.0);
        assert!(throttle(&session) < 0.1);
    }

    #[test]
    fn the_reactor_feeds_what_the_key_asks_for() {
        let mut session = Session::new(ShipClass::Gibraltar);
        for wanted in [Power::Drive, Power::Guns, Power::Defence, Power::Even] {
            session.hold(&[KeyCode::KeyI], 0.1);
            assert_eq!(session.me().controls.power, wanted);
        }
    }

    #[test]
    fn a_jammer_stays_on_until_the_next_click() {
        let class = ShipClass::Adriatic;
        let mut session = Session::new(class);
        let choices = crate::sim::fit::choices(class).specials;
        let jams = |arm: &Option<Special>| *arm == Some(Special::Estatica);
        let special = choices.iter().position(jams).expect("offered") as u8;
        let mut loadout = Loadout::standard(class);
        let fit = Fit {
            special,
            ..Fit::default()
        };
        loadout.set_fit(class, fit);
        let battle = &mut session.0.resource_mut::<Game>().battle;
        battle.equip(ShipId(0), &loadout);
        session.0.resource_mut::<Helm>().trigger = Trigger::Special;
        for wanted in [true, false, true] {
            let mut mouse = session.0.resource_mut::<ButtonInput<MouseButton>>();
            mouse.reset_all();
            mouse.press(MouseButton::Left);
            session.hold(&[], DT);
            session.0.resource_mut::<ButtonInput<MouseButton>>().clear();
            session.hold(&[], 0.5);
            assert_eq!(session.me().is_jamming(), wanted);
        }
    }

    #[test]
    fn missiles_fly_as_the_key_asks() {
        let mut session = Session::new(ShipClass::Gibraltar);
        for wanted in [Course::Fan, Course::Silent, Course::Direct] {
            session.hold(&[KeyCode::Digit8], 0.1);
            assert_eq!(session.me().controls.course, wanted);
        }
    }

    #[test]
    fn a_heat_sink_works_while_its_key_is_held() {
        let mut session = Session::new(ShipClass::Gibraltar);
        let mut loadout = Loadout::standard(ShipClass::Gibraltar);
        loadout.set_fit(
            ShipClass::Gibraltar,
            Fit {
                bay: Bay::Sink,
                ..Fit::default()
            },
        );
        let battle = &mut session.0.resource_mut::<Game>().battle;
        battle.equip(ShipId(0), &loadout);
        battle.ships[0].heat = 0.8;
        session.hold(&[KeyCode::Digit7], 3.0);
        assert!(session.me().heat < 0.65, "{}", session.me().heat);
        assert!(session.me().sunk > 0.1);
        session.hold(&[], 0.1);
        assert!(!session.me().controls.use_bay);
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
