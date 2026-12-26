//! Hit camera: a see-through copy of the ship that was hit, the path of the shot, and a
//! list of what it broke.

use super::game::{Game, Screen, step_battle};
use super::hud::describe_module;
use super::ships::Shipyard;
use super::ui::{
    BAD, DIM, FOE, PLATE, RIM, SIDE, SIDE_INNER, SIDE_PAD, Style, TEXT, WARN, set_text,
};
use super::world::{Effect, GlowMaterial, HOLOGRAM_LAYER};
use crate::sim::damage::{Impact, Outcome, Weapon};
use crate::sim::ship::{Health, ModuleState};
use crate::sim::{Event, ShipId};
use bevy::camera::RenderTarget;
use bevy::camera::visibility::RenderLayers;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

const SIZE: UVec2 = UVec2::new(520, 330);
const SHOW_SECONDS: f32 = 6.5;
const LINES: usize = 5;

#[derive(Component)]
struct HologramCamera;

#[derive(Component)]
struct HologramRoot;

#[derive(Component)]
struct HitPanel;

#[derive(Component)]
enum HitText {
    Title,
    Outcome,
    Line(usize),
}

/// Part of the shot's path that appears as the replay advances.
#[derive(Component)]
struct PathPiece {
    from: Vec3,
    to: Vec3,
    /// Replay time, seconds, at which this piece starts and ends growing.
    start: f32,
    end: f32,
    width: f32,
}

#[derive(Resource)]
struct HologramAssets {
    image: Handle<Image>,
    cube: Handle<Mesh>,
    ball: Handle<Mesh>,
    hull: Handle<GlowMaterial>,
    states: [Handle<GlowMaterial>; 4],
    crew: [Handle<GlowMaterial>; 3],
    path: Handle<GlowMaterial>,
    spall: Handle<GlowMaterial>,
}

#[derive(Resource, Default)]
struct HitCam {
    age: f32,
    /// How much the shot on display matters; a lesser one does not replace it early.
    weight: f32,
    side: Vec3,
    span: f32,
}

pub struct HitCamPlugin;

impl Plugin for HitCamPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HitCam>()
            .add_systems(PreStartup, setup)
            .add_systems(OnEnter(Screen::Battle), (reset, spawn_panel))
            .add_systems(
                Update,
                (pick_hit, replay)
                    .chain()
                    .after(step_battle)
                    .run_if(in_state(Screen::Battle)),
            );
    }
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut glows: ResMut<Assets<GlowMaterial>>,
) {
    let image = images.add(Image::new_target_texture(
        SIZE.x,
        SIZE.y,
        TextureFormat::Rgba8Unorm,
        Some(TextureFormat::Rgba8UnormSrgb),
    ));
    let mut solid = |r: f32, g: f32, b: f32, a: f32| {
        glows.add(GlowMaterial::new(
            Effect::Solid,
            LinearRgba::new(r, g, b, a),
            1.0,
        ))
    };
    let states = [
        solid(0.10, 0.42, 0.30, 0.30),
        solid(0.95, 0.58, 0.08, 0.72),
        solid(1.0, 0.16, 0.06, 0.82),
        solid(0.30, 0.01, 0.01, 0.95),
    ];
    let crew = [
        solid(0.75, 0.88, 1.0, 0.95),
        solid(1.0, 0.72, 0.10, 1.0),
        solid(1.0, 0.05, 0.03, 1.0),
    ];
    let path = solid(4.0, 3.4, 2.4, 1.0);
    let spall = solid(1.5, 0.62, 0.18, 0.9);
    let hull = glows.add(GlowMaterial::new(
        Effect::Hologram,
        LinearRgba::rgb(0.35, 0.62, 0.85),
        0.55,
    ));
    commands.spawn((
        HologramCamera,
        Camera3d::default(),
        Camera {
            order: -1,
            is_active: false,
            clear_color: ClearColorConfig::Custom(Color::srgb(0.008, 0.014, 0.022)),
            ..default()
        },
        RenderTarget::Image(image.clone().into()),
        Tonemapping::TonyMcMapface,
        Msaa::Sample4,
        Projection::Perspective(PerspectiveProjection {
            fov: 0.62,
            ..default()
        }),
        Transform::default(),
        RenderLayers::layer(HOLOGRAM_LAYER),
    ));
    commands.insert_resource(HologramAssets {
        image,
        cube: meshes.add(Cuboid::new(2.0, 2.0, 2.0)),
        ball: meshes.add(Capsule3d::new(0.32, 0.8)),
        hull,
        states,
        crew,
        path,
        spall,
    });
}

fn reset(
    mut cam: ResMut<HitCam>,
    mut commands: Commands,
    roots: Query<Entity, With<HologramRoot>>,
) {
    *cam = HitCam {
        age: SHOW_SECONDS,
        ..default()
    };
    for root in &roots {
        commands.entity(root).despawn();
    }
}

fn spawn_panel(mut commands: Commands, style: Res<Style>, assets: Res<HologramAssets>) {
    commands
        .spawn((
            HitPanel,
            Visibility::Hidden,
            DespawnOnExit(Screen::Battle),
            Node {
                position_type: PositionType::Absolute,
                right: px(RIM),
                bottom: px(RIM),
                width: px(SIDE),
                padding: UiRect::all(px(SIDE_PAD)),
                flex_direction: FlexDirection::Column,
                row_gap: px(4),
                ..default()
            },
            BackgroundColor(PLATE),
        ))
        .with_children(|column| {
            column.spawn((style.bold("", 18.0, TEXT), HitText::Title));
            column.spawn((
                ImageNode::new(assets.image.clone()),
                Node {
                    width: px(SIDE_INNER),
                    height: px(SIDE_INNER * 215.0 / 340.0),
                    ..default()
                },
            ));
            column.spawn((style.text("", 15.0, TEXT), HitText::Outcome));
            for line in 0..LINES {
                column.spawn((style.text("", 15.0, TEXT), HitText::Line(line)));
            }
        });
}

/// How interesting a hit is to the player; zero means not at all.
fn weight(game: &Game, ship: ShipId, by: ShipId, impact: &Impact) -> f32 {
    let subject = game.subject().id;
    if ship != subject && by != subject {
        return 0.0;
    }
    let mut weight = match impact.weapon {
        Weapon::Torpedo => 4.0,
        Weapon::Slug => 3.0,
        Weapon::Shell => 2.0,
        Weapon::Pdc | Weapon::Fragment | Weapon::Rocket | Weapon::Laser => 0.0,
    };
    for (_, state) in &impact.modules {
        weight += match state {
            ModuleState::Working => 0.0,
            ModuleState::Damaged => 0.3,
            ModuleState::Critical => 0.7,
            ModuleState::Destroyed => 1.0,
        };
    }
    weight + impact.crew.len() as f32 * 1.2
}

fn pick_hit(
    mut commands: Commands,
    game: Res<Game>,
    yard: Res<Shipyard>,
    assets: Res<HologramAssets>,
    mut cam: ResMut<HitCam>,
    roots: Query<Entity, With<HologramRoot>>,
    mut texts: Query<(&HitText, &mut Text, &mut TextColor)>,
) {
    let mut best: Option<(f32, ShipId, &Impact)> = None;
    for event in &game.events {
        if let Event::Impact { ship, by, impact } = event {
            let value = weight(&game, *ship, *by, impact);
            if value > 0.0 && best.is_none_or(|(other, ..)| value >= other) {
                best = Some((value, *ship, impact));
            }
        }
    }
    let Some((value, id, impact)) = best else {
        return;
    };
    let busy = cam.age < 2.2 && value < cam.weight;
    if busy || (cam.age < 0.9 && value <= cam.weight + 1.0) {
        return;
    }
    let ship = game.battle.ship(id);
    let Some(entry) = yard.classes.get(&ship.spec.class) else {
        return;
    };
    for root in &roots {
        commands.entity(root).despawn();
    }
    let dir = impact.dir.as_vec3();
    // Look across the shot, slightly from above.
    let side = dir.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
    let side = if side.dot(Vec3::X) < 0.0 { -side } else { side };
    *cam = HitCam {
        age: 0.0,
        weight: value,
        side: (side + Vec3::Y * 0.45).normalize(),
        span: ship.spec.length as f32,
    };
    let common = (
        RenderLayers::layer(HOLOGRAM_LAYER),
        NotShadowCaster,
        NotShadowReceiver,
    );
    commands
        .spawn((
            HologramRoot,
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(Screen::Battle),
        ))
        .with_children(|root| {
            for mesh in entry
                .sections
                .iter()
                .flat_map(|section| section[..2].iter().flatten())
            {
                root.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(assets.hull.clone()),
                    common.clone(),
                ));
            }
            for (module, spec) in ship.modules.iter().zip(&ship.spec.modules) {
                let state = match module.state() {
                    ModuleState::Working => 0,
                    ModuleState::Damaged => 1,
                    ModuleState::Critical => 2,
                    ModuleState::Destroyed => 3,
                };
                root.spawn((
                    Mesh3d(assets.cube.clone()),
                    MeshMaterial3d(assets.states[state].clone()),
                    Transform::from_translation(spec.shape.center.as_vec3())
                        .with_scale(spec.shape.half.as_vec3().max(Vec3::splat(0.2))),
                    common.clone(),
                ));
            }
            for member in &ship.crew {
                let state = match member.health {
                    Health::Fit => 0,
                    Health::Wounded => 1,
                    Health::Dead => 2,
                };
                // Thrust is "up" inside the ship, so people stand along Z.
                let scale = (ship.spec.length as f32 / 66.0).clamp(0.8, 2.2);
                root.spawn((
                    Mesh3d(assets.ball.clone()),
                    MeshMaterial3d(assets.crew[state].clone()),
                    Transform::from_translation(member.position.as_vec3())
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::splat(scale)),
                    common.clone(),
                ));
            }
            let entry_point = impact.entry.as_vec3();
            let end = impact.exit.map_or(impact.path_end.as_vec3(), |exit| {
                exit.as_vec3() + dir * 14.0
            });
            let total = entry_point.distance(end).max(1.0);
            let thick = ship.spec.length as f32 / 260.0;
            let mut piece = |from: Vec3,
                             to: Vec3,
                             start: f32,
                             end: f32,
                             width: f32,
                             material: &Handle<GlowMaterial>| {
                root.spawn((
                    PathPiece {
                        from,
                        to,
                        start,
                        end,
                        width,
                    },
                    Mesh3d(assets.cube.clone()),
                    MeshMaterial3d(material.clone()),
                    Transform::from_scale(Vec3::ZERO),
                    common.clone(),
                ));
            };
            let approach = entry_point - dir * ship.spec.length as f32 * 0.5;
            piece(approach, entry_point, 0.0, 0.5, thick, &assets.path);
            if impact.outcome != Outcome::Ricochet {
                piece(entry_point, end, 0.5, 1.3, thick, &assets.path);
            }
            for (from, to) in impact.spall.iter().take(90) {
                let (from, to) = (from.as_vec3(), to.as_vec3());
                let when = 0.5 + (from.distance(entry_point) / total).min(1.0) * 0.8;
                piece(from, to, when, when + 0.35, thick * 0.38, &assets.spall);
            }
        });
    write_report(&game, id, impact, &mut texts);
}

fn write_report(
    game: &Game,
    id: ShipId,
    impact: &Impact,
    texts: &mut Query<(&HitText, &mut Text, &mut TextColor)>,
) {
    let ship = game.battle.ship(id);
    let mine = id == game.subject().id;
    let mut lines: Vec<(String, Color)> = Vec::new();
    for (member, health) in &impact.crew {
        let role = ship.crew[*member].role.name();
        lines.push(match health {
            Health::Dead => (format!("{role} morto"), BAD),
            Health::Wounded | Health::Fit => (format!("{role} ferido"), WARN),
        });
    }
    let mut modules: Vec<_> = impact.modules.iter().collect();
    modules.sort_by(|a, b| {
        let left = ship.modules[a.0].integrity;
        left.total_cmp(&ship.modules[b.0].integrity)
    });
    for (module, state) in modules {
        let tint = match state {
            ModuleState::Working => DIM,
            ModuleState::Damaged => WARN,
            ModuleState::Critical | ModuleState::Destroyed => BAD,
        };
        let kind = ship.spec.modules[*module].kind;
        lines.push((describe_module(kind, *state), tint));
    }
    let outcome = match impact.outcome {
        Outcome::Ricochet => "ricocheteou na blindagem",
        Outcome::Stopped => "parou na blindagem",
        Outcome::Penetrated => "penetrou o casco",
        Outcome::ThroughAndThrough => "atravessou a nave",
    };
    for (kind, mut text, mut color) in texts.iter_mut() {
        let (content, tint) = match kind {
            HitText::Title => {
                let title = if mine {
                    "Fomos atingidos".into()
                } else {
                    format!("Acerto em {}", ship.name)
                };
                (title, if mine { FOE } else { TEXT })
            }
            HitText::Outcome => (format!("{} {outcome}", impact.weapon.name()), TEXT),
            HitText::Line(line) => lines.get(*line).cloned().unwrap_or((String::new(), TEXT)),
        };
        set_text(&mut text, content);
        color.0 = tint;
    }
}

fn replay(
    time: Res<Time>,
    game: Res<Game>,
    board: Res<super::damage::Board>,
    mut cam: ResMut<HitCam>,
    camera: Single<(&mut Transform, &mut Camera), With<HologramCamera>>,
    mut panel: Single<&mut Visibility, With<HitPanel>>,
    mut pieces: Query<(&PathPiece, &mut Transform), Without<HologramCamera>>,
) {
    let (mut view, mut camera) = camera.into_inner();
    if !game.paused {
        cam.age += time.delta_secs();
    }
    let active = cam.age < SHOW_SECONDS && !game.reported && !board.open;
    camera.is_active = active;
    panel.set_if_neq(if active {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if !active {
        return;
    }
    let turn = Quat::from_rotation_y((cam.age - 1.5) * 0.09);
    *view = Transform::from_translation(turn * cam.side * cam.span * 1.35)
        .looking_at(Vec3::ZERO, Vec3::Y);
    for (piece, mut transform) in &mut pieces {
        let grown = ((cam.age - piece.start) / (piece.end - piece.start)).clamp(0.0, 1.0);
        let tip = piece.from.lerp(piece.to, grown);
        let length = piece.from.distance(tip);
        if length < 0.01 {
            transform.scale = Vec3::ZERO;
            continue;
        }
        let dir = (tip - piece.from) / length;
        *transform = Transform::from_translation(piece.from.midpoint(tip))
            .with_rotation(Quat::from_rotation_arc(Vec3::Z, dir))
            .with_scale(Vec3::new(piece.width, piece.width, length * 0.5));
    }
}
