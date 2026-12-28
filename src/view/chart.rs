//! Map: the radar opened over the whole screen, above the console. The battlefield is seen from
//! outside, with rings at the level of our ship. Click and drag to send the ship somewhere; the
//! drag sets the height.

use super::camera::{
    Assist, Errand, Helm, MainCamera, Trigger, give, order_craft, send_flight, send_on,
};
use super::console::tag;
use super::flights::has_wing;
use super::game::{Game, Hold, Screen, step_battle};
use super::online::Online;
use super::squad::{self, Table, followers};
use super::ui::{CONSOLE, FRIEND, INK, Style, TEXT, WARN, distance, set_text, side_color};
use super::world::BEACON_LAYER;
use crate::sim::ai::{Order, Word};
use crate::sim::hangar::{FLIGHTS, Sortie};
use crate::sim::navigation::{stopping_distance, thrust};
use crate::sim::{ESCAPE_RANGE, ShipId};
use bevy::camera::visibility::RenderLayers;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::math::DVec3;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::window::{CursorIcon, PrimaryWindow, SystemCursorIcon};

#[derive(Resource, Debug)]
pub struct Chart {
    pub open: bool,
    yaw: f32,
    pitch: f32,
    /// Metres from the flagship.
    distance: f32,
    /// Destination being placed: point on the grid and height above it, relative to the ship.
    pick: Option<(Vec3, f32)>,
    /// Whether opening the chart is what stopped the clock.
    stopped_time: bool,
    /// Angles it is turning to by itself, after being asked to align.
    turning: Option<(f32, f32)>,
    /// Real seconds since it opened.
    age: f32,
    /// The table of the squadron takes the right side.
    commanding: bool,
}

/// Field of view of the camera over the map.
pub const FOV: f32 = 0.9;
/// Steepest look at the rings, just short of straight down.
const STEEP: f32 = 1.55;

impl Default for Chart {
    fn default() -> Self {
        Self {
            open: false,
            yaw: 0.6,
            pitch: 0.75,
            distance: 16_000.0,
            pick: None,
            stopped_time: false,
            turning: None,
            age: 0.0,
            commanding: false,
        }
    }
}

impl Chart {
    pub fn close(&mut self, hold: &mut Hold) {
        self.open = false;
        self.pick = None;
        if self.stopped_time {
            hold.tactical = false;
        }
    }

    /// Camera pose relative to the ship, which sits in the middle of what the console leaves
    /// free.
    pub fn view(&self) -> Transform {
        /// Seconds the map takes to pull back from the ship.
        const OPENING: f32 = 0.35;
        let turn = Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-self.pitch);
        let ease = 1.0 - (1.0 - (self.age / OPENING).min(1.0)).powi(3);
        let distance = self.distance * (0.25 + 0.75 * ease);
        let aside = distance * (FOV / 2.0).tan() * CONSOLE / 1080.0;
        let beside = if self.commanding {
            distance * (FOV / 2.0).tan() * (squad::TABLE + 20.0) / 1080.0
        } else {
            0.0
        };
        let eye = turn * (Vec3::Z * distance - Vec3::Y * aside + Vec3::X * beside);
        Transform::from_translation(eye).with_rotation(turn)
    }

    /// From above, then from the side, then at an angle again.
    fn align(&mut self) {
        let quarter = std::f32::consts::FRAC_PI_2;
        let square = (self.yaw / quarter).round() * quarter;
        let (yaw, pitch) = self.turning.unwrap_or((self.yaw, self.pitch));
        self.turning = Some(if pitch > STEEP - 0.05 {
            (square, 0.0)
        } else if pitch.abs() < 0.05 {
            (yaw + 0.6, 0.75)
        } else {
            (square, STEEP)
        });
    }
}

pub struct ChartPlugin;

impl Plugin for ChartPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Chart>()
            .add_systems(Startup, style_lines)
            .add_systems(OnEnter(Screen::Battle), open)
            .add_systems(OnExit(Screen::Battle), restore_cursor)
            .add_systems(
                Update,
                (toggle, steer, place_order)
                    .chain()
                    .before(step_battle)
                    .run_if(in_state(Screen::Battle)),
            )
            .add_systems(
                Update,
                (draw, point_cursor)
                    .after(super::camera::follow)
                    .run_if(in_state(Screen::Battle)),
            )
            .add_systems(
                PostUpdate,
                write_labels
                    .after(TransformSystems::Propagate)
                    .run_if(in_state(Screen::Battle)),
            );
    }
}

fn style_lines(mut store: ResMut<GizmoConfigStore>) {
    let (config, _) = store.config_mut::<DefaultGizmoConfigGroup>();
    config.render_layers = RenderLayers::layer(BEACON_LAYER);
    config.line.width = 1.6;
}

/// Everything the map writes, and the shade that sets it apart from the battle.
#[derive(Component)]
struct Shade;

#[derive(Component)]
struct RingLabel(usize);

#[derive(Component)]
struct GoalLabel;

/// Beside the pointer, what a click would tell the ships that were chosen.
#[derive(Component)]
struct ClickLabel;

#[derive(Component)]
struct ClickWords;

fn open(mut commands: Commands, mut chart: ResMut<Chart>, style: Res<Style>) {
    *chart = Chart::default();
    let f = &*style;
    commands
        .spawn((
            Shade,
            DespawnOnExit(Screen::Battle),
            Visibility::Hidden,
            GlobalZIndex(-1),
            Pickable::IGNORE,
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
            BackgroundColor(Color::srgba(0.01, 0.014, 0.016, 0.42)),
        ))
        .with_children(|shade| {
            for ring in 1..=RINGS {
                shade.spawn((
                    f.text("", 18.0, TEXT.with_alpha(0.6)),
                    RingLabel(ring),
                    Node {
                        position_type: PositionType::Absolute,
                        ..default()
                    },
                ));
            }
            shade.spawn((
                f.bold("", 20.0, TEXT),
                TextShadow::default(),
                GoalLabel,
                Node {
                    position_type: PositionType::Absolute,
                    ..default()
                },
            ));
            shade
                .spawn((
                    ClickLabel,
                    Visibility::Hidden,
                    Node {
                        position_type: PositionType::Absolute,
                        padding: UiRect::axes(px(8), px(2)),
                        ..default()
                    },
                    BackgroundColor(TEXT),
                ))
                .with_child((f.bold("", 18.0, INK), ClickWords));
            for (line, words) in [
                "Clique: ir até o ponto",
                "Arraste: altura",
                "Clique em aliada: escolher para a ordem",
                "Shift: escolher mais de uma",
                "Botão direito: girar",
                "{C} Ver de cima ou de lado",
                "{Q} Soltar o tempo",
                "{M} Fechar",
            ]
            .into_iter()
            .enumerate()
            {
                shade.spawn(tag(f, 24.0, 64.0 + line as f32 * 31.0, words));
            }
        });
}

fn restore_cursor(mut commands: Commands, window: Single<Entity, With<PrimaryWindow>>) {
    commands.entity(*window).remove::<CursorIcon>();
}

/// Rings on the map, and how far apart they are.
const RINGS: usize = 5;

fn spacing(distance: f32) -> f32 {
    [250.0, 500.0, 1_000.0, 2_000.0, 4_000.0, 5_000.0, 10_000.0]
        .into_iter()
        .find(|step| step * RINGS as f32 >= distance * 0.6)
        .unwrap_or(20_000.0)
}

fn toggle(keys: Res<ButtonInput<KeyCode>>, mut chart: ResMut<Chart>, mut game: ResMut<Game>) {
    let blocked = game.hold.menu || game.reported || game.is_out();
    let close = blocked || keys.just_pressed(KeyCode::KeyM);
    let commanding = chart.open && (has_wing(&game) || !followers(&game).is_empty());
    if chart.commanding != commanding {
        chart.commanding = commanding;
    }
    if chart.open && close {
        chart.close(&mut game.hold);
    } else if !chart.open && !blocked && keys.just_pressed(KeyCode::KeyM) {
        chart.open = true;
        chart.age = 0.0;
        // Time to think; Enter lets the clock run with the chart open.
        chart.stopped_time = !game.hold.tactical;
        game.hold.tactical = true;
        let farthest = game
            .battle
            .ships
            .iter()
            .filter(|ship| ship.is_effective())
            .map(|ship| ship.pos.distance(game.me().pos))
            .fold(4_000.0, f64::max);
        chart.distance = (farthest as f32 * 2.0).clamp(6_000.0, 80_000.0);
    }
}

fn steer(
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    mut chart: ResMut<Chart>,
) {
    if !chart.open {
        return;
    }
    chart.age += time.delta_secs();
    if keys.just_pressed(KeyCode::KeyC) {
        chart.align();
    }
    if let Some((yaw, pitch)) = chart.turning {
        let ease = (time.delta_secs() * 9.0).min(1.0);
        chart.yaw += (yaw - chart.yaw) * ease;
        chart.pitch += (pitch - chart.pitch) * ease;
        if (yaw - chart.yaw).abs() + (pitch - chart.pitch).abs() < 1e-3 {
            (chart.yaw, chart.pitch) = (yaw, pitch);
            chart.turning = None;
        }
    }
    if mouse.pressed(MouseButton::Right) {
        chart.turning = None;
        chart.yaw -= motion.delta.x * 0.005;
        chart.pitch = (chart.pitch + motion.delta.y * 0.005).clamp(-STEEP, STEEP);
    }
    let wheel = scroll.delta.y.clamp(-3.0, 3.0);
    chart.distance = (chart.distance * 0.87f32.powf(wheel)).clamp(600.0, 120_000.0);
}

/// Point where a ray meets the horizontal plane at `height`, unless it is too flat to tell.
fn on_plane(origin: Vec3, dir: Vec3, height: f32) -> Option<Vec3> {
    let along = (height - origin.y) / dir.y;
    (dir.y.abs() > 0.02 && along > 0.0).then(|| origin + dir * along)
}

/// What is under the pointer on the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Under {
    Ours,
    Friend(ShipId),
    Foe(ShipId),
    /// Nothing but space, or the interface over it.
    Space,
    Table,
}

/// Ship closest to the pointer, when it is close enough to be the one meant.
fn under(
    game: &Game,
    cursor: Option<Vec2>,
    camera: (&Camera, &GlobalTransform),
    table: bool,
) -> Under {
    let (camera, view) = camera;
    let Some(cursor) = cursor.filter(|_| !table) else {
        return Under::Table;
    };
    let me = game.me();
    let near = game
        .battle
        .ships
        .iter()
        .filter(|ship| ship.is_effective())
        .filter_map(|ship| {
            let at = camera.world_to_viewport(view, game.place(game.position(ship)));
            Some((at.ok()?.distance(cursor), ship))
        })
        .filter(|(gap, _)| *gap < NEAR)
        .min_by(|a, b| a.0.total_cmp(&b.0));
    match near {
        None => Under::Space,
        Some((_, ship)) if ship.id == me.id => Under::Ours,
        Some((_, ship)) if ship.team == me.team => Under::Friend(ship.id),
        Some((_, ship)) => Under::Foe(ship.id),
    }
}

/// A click chooses ships, tells the ones chosen what to do, or sends our own somewhere.
fn place_order(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    motion: Res<AccumulatedMouseMotion>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    tables: Query<&Hovered, With<Table>>,
    online: Res<Online>,
    mut chart: ResMut<Chart>,
    mut game: ResMut<Game>,
    mut helm: ResMut<Helm>,
) {
    if !chart.open || game.demo {
        return;
    }
    let (camera, view) = *camera;
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    let commanding = !helm.wing.chosen.is_empty();
    if mouse.just_pressed(MouseButton::Left) {
        let table = tables.iter().any(Hovered::get);
        let spot = under(&game, Some(cursor), (camera, view), table);
        // With a flight in hand, whoever is clicked is where it goes.
        let flight = helm.trigger == Trigger::Wing;
        match spot {
            Under::Table => return,
            Under::Foe(id) | Under::Friend(id) if flight => {
                send_flight(&mut game, &helm, id);
                return;
            }
            Under::Ours if flight => {
                send_on(&mut game, helm.hand, Errand::Guard, DVec3::ZERO);
                return;
            }
            Under::Ours => {
                helm.wing.chosen.clear();
                return;
            }
            Under::Friend(id) => {
                let guided = followers(&game).contains(&id);
                let add = keys.pressed(KeyCode::ShiftLeft);
                if guided {
                    helm.wing.pick(id, add);
                }
                return;
            }
            Under::Foe(id) => {
                game.target = Some(id);
                if commanding {
                    let word = Word::Go(Order::Focus(id));
                    give(word, &mut game, &mut helm.wing, &online);
                }
                return;
            }
            Under::Space => {
                let ray = camera.viewport_to_world(view, cursor).ok();
                chart.pick = ray
                    .and_then(|ray| on_plane(ray.origin, *ray.direction, 0.0))
                    .map(|point| (point, 0.0));
            }
        }
    }
    let distance = chart.distance;
    if let Some((_, height)) = &mut chart.pick {
        *height -= motion.delta.y * distance * 0.0011;
    }
    if mouse.just_released(MouseButton::Left)
        && let Some((point, height)) = chart.pick.take()
    {
        let goal = game.origin + (point + Vec3::Y * height).as_dvec3();
        if helm.trigger == Trigger::Wing {
            order_craft(&mut game, helm.hand, Sortie::Patrol(goal));
        } else if commanding {
            let word = Word::Go(Order::Hold(goal));
            give(word, &mut game, &mut helm.wing, &online);
        } else {
            helm.set_course(Assist::Travel(goal));
        }
    }
}

fn faint(color: Color, alpha: f32) -> Color {
    color.with_alpha(alpha)
}

/// Dashes from one point to another.
fn dashed(gizmos: &mut Gizmos, from: Vec3, to: Vec3, dash: f32, color: Color) {
    let count = (from.distance(to) / dash).clamp(1.0, 90.0) as usize;
    for index in 0..count {
        let point = |share: f32| from.lerp(to, (index as f32 + share) / count as f32);
        gizmos.line(point(0.0), point(0.5), color);
    }
}

/// Stem from our level to a point, so height can be read at a glance: solid up, broken down.
fn stem(gizmos: &mut Gizmos, at: Vec3, dash: f32, color: Color) {
    let foot = Vec3::new(at.x, 0.0, at.z);
    if at.y >= 0.0 {
        gizmos.line(foot, at, color);
    } else {
        dashed(gizmos, foot, at, dash, color);
    }
    gizmos.line(
        foot - Vec3::X * dash * 0.5,
        foot + Vec3::X * dash * 0.5,
        color,
    );
    gizmos.line(
        foot - Vec3::Z * dash * 0.5,
        foot + Vec3::Z * dash * 0.5,
        color,
    );
}

/// Where along a trip the ship turns around to brake, as a share of the way.
fn flip(distance: f64, closing: f64, thrust: f64) -> f64 {
    if distance <= 0.0 || thrust <= 0.0 {
        return 0.0;
    }
    (0.5 - closing * closing.abs() / (4.0 * thrust * distance)).clamp(0.0, 1.0)
}

/// The way to a point: solid while the ship speeds up, broken from where it turns to brake.
fn draw_trip(gizmos: &mut Gizmos, game: &Game, helm: &Helm, goal: Vec3, dash: f32, color: Color) {
    let me = game.me();
    let length = f64::from(goal.length());
    let closing = me.vel.dot(goal.as_dvec3()) / length.max(1.0);
    let turn = goal * flip(length, closing, thrust(me) * helm.throttle.max(0.1)) as f32;
    gizmos.line(Vec3::ZERO, turn, color);
    dashed(gizmos, turn, goal, dash, color);
    gizmos.sphere(Isometry3d::from_translation(turn), dash * 0.35, color);
}

/// Where each flight outside was sent, as a line from the middle of it.
fn draw_flights(gizmos: &mut Gizmos, game: &Game, helm: &Helm, dash: f32) {
    let me = game.me();
    for flight in 0..FLIGHTS.len() {
        let out = game.battle.ships.iter().filter(|ship| {
            ship.is_effective()
                && ship.berth.is_some_and(|berth| {
                    berth.carrier == me.id && usize::from(berth.flight) == flight && !berth.docked
                })
        });
        let places: Vec<Vec3> = out.map(|ship| game.place(game.position(ship))).collect();
        if places.is_empty() {
            continue;
        }
        let from = places.iter().sum::<Vec3>() / places.len() as f32;
        let chosen = helm.trigger == Trigger::Wing && helm.hand.holds(flight);
        let ink = faint(
            if chosen { TEXT } else { FRIEND },
            if chosen { 0.95 } else { 0.4 },
        );
        let to = match game.battle.errand(me.id, flight as u8) {
            Sortie::Strike(mark) | Sortie::Escort(mark) => {
                game.place(game.position(game.battle.ship(mark)))
            }
            Sortie::Patrol(place) => {
                let place = game.place(place);
                stem(gizmos, place, dash, ink);
                place
            }
            Sortie::Hold => continue,
        };
        dashed(gizmos, from, to, dash, ink);
    }
}

/// What each ship of the squadron was told, as a line to whoever or wherever it is about.
fn draw_orders(gizmos: &mut Gizmos, game: &Game, helm: &Helm, dash: f32) {
    for id in followers(game) {
        let from = game.place(game.position(game.battle.ship(id)));
        let chosen = helm.wing.chosen.contains(&id);
        let ink = faint(
            if chosen { TEXT } else { FRIEND },
            if chosen { 0.95 } else { 0.4 },
        );
        let to = match helm.wing.standing_of(id).order {
            Order::Focus(prey) if game.battle.ship(prey).is_effective() => {
                game.place(game.position(game.battle.ship(prey)))
            }
            Order::Cover(ward) => game.place(game.position(game.battle.ship(ward))),
            Order::Hold(place) => {
                let place = game.place(place);
                stem(gizmos, place, dash, ink);
                place
            }
            Order::Focus(_) | Order::Free | Order::Withdraw | Order::Transit(_) => continue,
        };
        dashed(gizmos, from, to, dash, ink);
    }
}

fn draw(game: Res<Game>, helm: Res<Helm>, chart: Res<Chart>, mut gizmos: Gizmos) {
    let me = game.me();
    if game.is_out() {
        return;
    }
    let dash = chart.distance * 0.014;
    if let Assist::Travel(goal) = helm.assist {
        let goal = game.place(goal);
        if chart.open {
            draw_trip(&mut gizmos, &game, &helm, goal, dash, TEXT);
            stem(&mut gizmos, goal, dash, faint(TEXT, 0.6));
        } else {
            gizmos.line(Vec3::ZERO, goal, faint(TEXT, 0.3));
        }
    }
    if !chart.open {
        return;
    }
    let flat = |at: Vec3| Isometry3d::new(at, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2));
    let step = spacing(chart.distance);
    for ring in 1..=RINGS {
        gizmos
            .circle(flat(Vec3::ZERO), ring as f32 * step, faint(TEXT, 0.2))
            .resolution(128);
    }
    let edge = RINGS as f32 * step;
    for way in [Vec3::X, Vec3::Z] {
        gizmos.line(-way * edge, way * edge, faint(TEXT, 0.12));
    }
    draw_orders(&mut gizmos, &game, &helm, dash);
    draw_flights(&mut gizmos, &game, &helm, dash);
    if me.controls.retreat {
        gizmos
            .circle(flat(Vec3::ZERO), ESCAPE_RANGE as f32, faint(WARN, 0.8))
            .resolution(128);
    }
    if let Some(reach) = super::reach::current(&game) {
        // The same signs as the ruler: solid is certain, broken only if it does not run.
        gizmos
            .circle(flat(Vec3::ZERO), reach.sure as f32, faint(TEXT, 0.75))
            .resolution(128);
        let turn = std::f32::consts::TAU / 96.0;
        let at = |angle: f32| Vec3::new(angle.cos(), 0.0, angle.sin()) * reach.most as f32;
        for arc in 0..96 {
            let from = arc as f32 * turn;
            gizmos.line(at(from), at(from + turn * 0.5), faint(TEXT, 0.75));
        }
    }
    for ship in game.battle.ships.iter().filter(|ship| ship.is_effective()) {
        let at = game.place(game.position(ship));
        let color = side_color(ship, me.team);
        if ship.id != me.id {
            stem(&mut gizmos, at, dash, faint(color, 0.7));
        }
        // Where it will be in ten seconds if nobody touches the throttle.
        let ahead = at + (ship.vel * 10.0).as_vec3();
        gizmos.line(at, ahead, faint(color, 0.9));
    }
    let nose = me.forward().as_vec3() * chart.distance * 0.06;
    gizmos.line(Vec3::ZERO, nose, WARN);
    if me.vel.length() > 5.0 {
        let stop = (me.vel.normalize() * stopping_distance(me)).as_vec3();
        gizmos.sphere(
            Isometry3d::from_translation(stop),
            chart.distance * 0.008,
            faint(FRIEND, 0.8),
        );
    }
    for rock in &game.battle.rocks {
        let at = game.place(rock.center);
        gizmos.circle(flat(at), rock.radius as f32, faint(TEXT, 0.25));
        gizmos.line(Vec3::new(at.x, 0.0, at.z), at, faint(TEXT, 0.1));
    }
    if let Some((point, height)) = chart.pick {
        let goal = point + Vec3::Y * height;
        if helm.wing.chosen.is_empty() {
            draw_trip(&mut gizmos, &game, &helm, goal, dash, WARN);
        }
        for id in &helm.wing.chosen {
            let from = game.place(game.position(game.battle.ship(*id)));
            dashed(&mut gizmos, from, goal, dash, WARN);
        }
        stem(&mut gizmos, goal, dash, WARN);
    }
}

/// Distances on the rings, and beside the point being chosen.
fn write_labels(
    game: Res<Game>,
    chart: Res<Chart>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    scale: Res<UiScale>,
    mut shade: Single<&mut Visibility, With<Shade>>,
    mut rings: Query<(&RingLabel, &mut Text, &mut Node), Without<GoalLabel>>,
    mut goal: Single<(&mut Text, &mut Node), (With<GoalLabel>, Without<RingLabel>)>,
) {
    shade.set_if_neq(if chart.open && !game.is_out() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if !chart.open {
        return;
    }
    let (camera, view) = *camera;
    let spot = |at: Vec3| {
        let seen = camera.world_to_viewport(view, at).ok();
        seen.map(|seen| seen / scale.0)
    };
    let step = spacing(chart.distance);
    // On the side nearest to the right of the screen, whichever way the map is turned.
    let right = view.right();
    let way = Vec3::new(right.x, 0.0, right.z).normalize_or(Vec3::X);
    for (ring, mut text, mut node) in &mut rings {
        let radius = ring.0 as f32 * step;
        set_text(&mut text, distance(f64::from(radius)).replace(",0 ", " "));
        let at = spot(way * radius).unwrap_or(Vec2::splat(-400.0));
        (node.left, node.top) = (px(at.x + 6.0), px(at.y + 2.0));
    }
    let (text, node) = &mut *goal;
    let place = chart.pick.and_then(|(point, height)| {
        let goal = point + Vec3::Y * height;
        let side = if height < 0.0 { "abaixo" } else { "acima" };
        let mut words = distance(f64::from(goal.length()));
        if height.abs() > 50.0 {
            words = format!("{words}, {} {side}", distance(f64::from(height.abs())));
        }
        Some((spot(goal)?, words))
    });
    let (at, words) = place.unwrap_or((Vec2::splat(-400.0), String::new()));
    set_text(text, words);
    (node.left, node.top) = (px(at.x + 16.0), px(at.y - 12.0));
}

/// The pointer and the words beside it say what a click would do.
fn point_cursor(
    mut commands: Commands,
    chart: Res<Chart>,
    game: Res<Game>,
    helm: Res<Helm>,
    scale: Res<UiScale>,
    mouse: Res<ButtonInput<MouseButton>>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    window: Single<(Entity, &Window), With<PrimaryWindow>>,
    tables: Query<&Hovered, With<Table>>,
    mut label: Single<(&mut Node, &mut Visibility), With<ClickLabel>>,
    mut words: Single<&mut Text, With<ClickWords>>,
    mut worn: Local<Option<SystemCursorIcon>>,
) {
    let (entity, window) = *window;
    let cursor = window.cursor_position();
    let table = tables.iter().any(Hovered::get);
    let spot = under(&game, cursor, *camera, table);
    let wanted = chart.open.then(|| {
        if mouse.pressed(MouseButton::Right) {
            SystemCursorIcon::Grabbing
        } else if chart.pick.is_some() {
            SystemCursorIcon::NsResize
        } else {
            match spot {
                Under::Ours | Under::Friend(_) | Under::Foe(_) => SystemCursorIcon::Pointer,
                Under::Space => SystemCursorIcon::Crosshair,
                Under::Table => SystemCursorIcon::Default,
            }
        }
    });
    let craft = helm.trigger == Trigger::Wing;
    let commanding = craft || !helm.wing.chosen.is_empty();
    let deed = match spot {
        _ if !commanding || !chart.open || chart.pick.is_some() => String::new(),
        Under::Friend(id) if craft => format!("Proteger {}", game.call(id)),
        Under::Ours if craft => "Proteger a nossa nave".into(),
        Under::Space if craft => "Patrulhar este ponto".into(),
        Under::Foe(id) => format!("Atacar {}", game.call(id)),
        Under::Space => "Defender este ponto".into(),
        Under::Ours => "Voltar para a nossa nave".into(),
        Under::Friend(_) | Under::Table => String::new(),
    };
    let (node, visibility) = &mut *label;
    visibility.set_if_neq(if deed.is_empty() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
    if let Some(at) = cursor.map(|at| at / scale.0) {
        (node.left, node.top) = (px(at.x + 18.0), px(at.y + 16.0));
    }
    set_text(&mut words, deed);
    if *worn == wanted {
        return;
    }
    *worn = wanted;
    match wanted {
        Some(icon) => commands.entity(entity).insert(CursorIcon::System(icon)),
        None => commands.entity(entity).remove::<CursorIcon>(),
    };
}

/// How close to a ship a click counts as on it, in pixels.
const NEAR: f32 = 26.0;

/// How far the destination is, and how long the trip should still take at this speed.
pub fn trip(position: DVec3, velocity: DVec3, goal: DVec3) -> (f64, Option<f64>) {
    let offset = goal - position;
    let distance = offset.length();
    let closing = velocity.dot(offset) / distance.max(1.0);
    (distance, (closing > 5.0).then(|| distance / closing))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clicks_land_on_the_grid() {
        let chart = Chart {
            age: 9.0,
            ..default()
        };
        let view = chart.view();
        // The ship is above the middle of the screen, halfway up what the console leaves free.
        let up = (FOV / 2.0).tan() * CONSOLE / 1080.0;
        let sight = view.rotation * Vec3::new(0.0, up, -1.0);
        let hit = on_plane(view.translation, sight, 0.0).expect("looks at the ship");
        assert!(hit.length() < 1.0, "{hit}");
        assert!(on_plane(Vec3::Y * 100.0, Vec3::Y, 0.0).is_none());
        assert!(on_plane(Vec3::Y * 100.0, Vec3::X, 0.0).is_none());
    }

    #[test]
    fn the_map_aligns_from_above_and_then_from_the_side() {
        let mut chart = Chart::default();
        chart.align();
        assert_eq!(chart.turning, Some((0.0, STEEP)));
        chart.align();
        assert_eq!(chart.turning, Some((0.0, 0.0)));
        chart.align();
        assert_eq!(chart.turning, Some((0.6, 0.75)));
    }

    #[test]
    fn a_ship_already_fast_turns_around_sooner() {
        assert!((flip(10_000.0, 0.0, 20.0) - 0.5).abs() < 1e-9);
        assert!(flip(10_000.0, 300.0, 20.0) < 0.5);
        assert!(flip(10_000.0, -300.0, 20.0) > 0.5);
        assert!(flip(10_000.0, 3_000.0, 20.0).abs() < 1e-9);
        assert!(flip(0.0, 10.0, 20.0).abs() < 1e-9);
    }

    #[test]
    fn the_rings_reach_the_edge_of_what_is_seen() {
        for distance in [600.0, 6_000.0, 16_000.0, 70_000.0, 120_000.0] {
            let edge = spacing(distance) * RINGS as f32;
            assert!(
                edge >= distance * 0.6 && edge < distance * 3.0,
                "{distance}"
            );
        }
    }

    #[test]
    fn trip_time_needs_progress() {
        let (distance, time) = trip(DVec3::ZERO, DVec3::X * 100.0, DVec3::X * 1000.0);
        assert!((distance - 1000.0).abs() < 1e-9 && (time.expect("closing") - 10.0).abs() < 1e-9);
        assert!(
            trip(DVec3::ZERO, DVec3::NEG_X, DVec3::X * 1000.0)
                .1
                .is_none()
        );
    }
}
