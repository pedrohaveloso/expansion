//! Tactical chart: the battlefield from outside, with a grid at the flagship's level. Click
//! and drag to send the ship somewhere; the drag sets the height.

use super::camera::{Assist, Helm, MainCamera, Trigger, send_flight};
use super::game::{Game, Hold, Screen, step_battle};
use super::ui::{DIM, FOE, FRIEND, GOOD, WARN};
use super::world::BEACON_LAYER;
use crate::sim::ESCAPE_RANGE;
use crate::sim::navigation::stopping_distance;
use bevy::camera::visibility::RenderLayers;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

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
}

impl Default for Chart {
    fn default() -> Self {
        Self {
            open: false,
            yaw: 0.6,
            pitch: 0.75,
            distance: 16_000.0,
            pick: None,
            stopped_time: false,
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

    /// Camera pose relative to the ship at the middle of the chart.
    pub fn view(&self) -> Transform {
        let turn = Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-self.pitch);
        Transform::from_translation(turn * Vec3::Z * self.distance).looking_at(Vec3::ZERO, Vec3::Y)
    }
}

pub struct ChartPlugin;

impl Plugin for ChartPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Chart>()
            .add_systems(Startup, style_lines)
            .add_systems(OnEnter(Screen::Battle), |mut chart: ResMut<Chart>| {
                *chart = Chart::default();
            })
            .add_systems(
                Update,
                (toggle, steer, place_order)
                    .chain()
                    .before(step_battle)
                    .run_if(in_state(Screen::Battle)),
            )
            .add_systems(
                Update,
                draw.after(super::camera::follow)
                    .run_if(in_state(Screen::Battle)),
            );
    }
}

fn style_lines(mut store: ResMut<GizmoConfigStore>) {
    let (config, _) = store.config_mut::<DefaultGizmoConfigGroup>();
    config.render_layers = RenderLayers::layer(BEACON_LAYER);
    config.line.width = 1.6;
}

fn toggle(keys: Res<ButtonInput<KeyCode>>, mut chart: ResMut<Chart>, mut game: ResMut<Game>) {
    let blocked = game.hold.menu || game.reported || game.is_out();
    let close = blocked || keys.just_pressed(KeyCode::KeyM);
    if chart.open && close {
        chart.close(&mut game.hold);
    } else if !chart.open && !blocked && keys.just_pressed(KeyCode::KeyM) {
        chart.open = true;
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
        chart.distance = (farthest as f32 * 1.7).clamp(6_000.0, 70_000.0);
    }
}

fn steer(
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut chart: ResMut<Chart>,
) {
    if !chart.open {
        return;
    }
    if mouse.pressed(MouseButton::Right) {
        chart.yaw -= motion.delta.x * 0.005;
        chart.pitch = (chart.pitch + motion.delta.y * 0.005).clamp(-1.4, 1.4);
    }
    let wheel = scroll.delta.y.clamp(-3.0, 3.0);
    chart.distance = (chart.distance * 0.87f32.powf(wheel)).clamp(600.0, 120_000.0);
}

/// Point where a ray meets the horizontal plane at `height`, unless it is too flat to tell.
fn on_plane(origin: Vec3, dir: Vec3, height: f32) -> Option<Vec3> {
    let along = (height - origin.y) / dir.y;
    (dir.y.abs() > 0.02 && along > 0.0).then(|| origin + dir * along)
}

fn place_order(
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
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
    if mouse.just_pressed(MouseButton::Left) {
        // Clicking a ship selects it instead, or sends a flight to it.
        let sending = helm.trigger == Trigger::Wing;
        let near = game
            .battle
            .ships
            .iter()
            .filter(|ship| ship.team != game.me().team || sending)
            .filter(|ship| ship.is_effective())
            .filter_map(|ship| {
                let at = camera
                    .world_to_viewport(view, game.place(game.position(ship)))
                    .ok()?;
                Some((at.distance(cursor), ship.id))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, id)) = near.filter(|(gap, _)| *gap < 26.0) {
            if sending {
                send_flight(&mut game, &helm, id);
            } else {
                game.target = Some(id);
            }
            return;
        }
        let ray = camera.viewport_to_world(view, cursor).ok();
        chart.pick = ray
            .and_then(|ray| on_plane(ray.origin, *ray.direction, 0.0))
            .map(|point| (point, 0.0));
    }
    let distance = chart.distance;
    if let Some((_, height)) = &mut chart.pick {
        *height -= motion.delta.y * distance * 0.0011;
    }
    if mouse.just_released(MouseButton::Left)
        && let Some((point, height)) = chart.pick.take()
    {
        let goal = game.origin + (point + Vec3::Y * height).as_dvec3();
        helm.set_course(Assist::Travel(goal));
    }
}

fn faint(color: Color, alpha: f32) -> Color {
    color.with_alpha(alpha)
}

/// Stem from the grid to a point, so height can be read at a glance.
fn stem(gizmos: &mut Gizmos, at: Vec3, color: Color) {
    let foot = Vec3::new(at.x, 0.0, at.z);
    gizmos.line(foot, at, color);
    let size = 0.012 * at.length().max(3_000.0);
    gizmos.line(foot - Vec3::X * size, foot + Vec3::X * size, color);
    gizmos.line(foot - Vec3::Z * size, foot + Vec3::Z * size, color);
}

fn draw(game: Res<Game>, helm: Res<Helm>, chart: Res<Chart>, mut gizmos: Gizmos) {
    let me = game.me();
    if game.is_out() {
        return;
    }
    if let Assist::Travel(goal) = helm.assist {
        let goal = game.place(goal);
        gizmos.line(
            Vec3::ZERO,
            goal,
            faint(GOOD, if chart.open { 0.9 } else { 0.35 }),
        );
        if chart.open {
            stem(&mut gizmos, goal, faint(GOOD, 0.6));
        }
    }
    if !chart.open {
        return;
    }
    let flat = |at: Vec3| Isometry3d::new(at, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2));
    for ring in 1..=6 {
        let radius = ring as f32 * 4_000.0;
        gizmos
            .circle(flat(Vec3::ZERO), radius, faint(DIM, 0.22))
            .resolution(96);
    }
    for spoke in 0..6 {
        let dir =
            Quat::from_rotation_y(spoke as f32 * std::f32::consts::FRAC_PI_6) * Vec3::X * 24_000.0;
        gizmos.line(-dir, dir, faint(DIM, 0.13));
    }
    if me.controls.retreat {
        gizmos
            .circle(flat(Vec3::ZERO), ESCAPE_RANGE as f32, faint(WARN, 0.5))
            .resolution(128);
    }
    if let Some(reach) = super::reach::current(&game) {
        for (radius, color) in [(reach.most, WARN), (reach.sure, GOOD)] {
            gizmos
                .circle(flat(Vec3::ZERO), radius as f32, faint(color, 0.6))
                .resolution(128);
        }
    }
    for ship in game.battle.ships.iter().filter(|ship| ship.is_effective()) {
        let at = game.place(game.position(ship));
        let color = if ship.team == me.team { FRIEND } else { FOE };
        if ship.id != me.id {
            stem(&mut gizmos, at, faint(color, 0.45));
        }
        // Where it will be in ten seconds if nobody touches the throttle.
        let ahead = at + (ship.vel * 10.0).as_vec3();
        gizmos.arrow(at, ahead, faint(color, 0.9));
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
        gizmos.circle(flat(at), rock.radius as f32, faint(DIM, 0.35));
        gizmos.line(Vec3::new(at.x, 0.0, at.z), at, faint(DIM, 0.12));
    }
    if let Some((point, height)) = chart.pick {
        let goal = point + Vec3::Y * height;
        gizmos.line(Vec3::ZERO, goal, WARN);
        stem(&mut gizmos, goal, WARN);
        gizmos.sphere(
            Isometry3d::from_translation(goal),
            chart.distance * 0.01,
            WARN,
        );
    }
}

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
        let chart = Chart::default();
        let view = chart.view();
        let hit = on_plane(view.translation, *view.forward(), 0.0).expect("looks at the ship");
        assert!(hit.length() < 1.0, "{hit}");
        assert!(on_plane(Vec3::Y * 100.0, Vec3::Y, 0.0).is_none());
        assert!(on_plane(Vec3::Y * 100.0, Vec3::X, 0.0).is_none());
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
