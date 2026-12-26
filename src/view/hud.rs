//! Battle interface: markers over the world, ship status, weapons, target and event log.

use super::camera::{Assist, Helm, MainCamera, TelescopeImage, Trigger, concerns_player};
use super::chart::{Chart, trip};
use super::game::{Game, Mode, Screen, step_battle};
use super::online::Online;
use super::textures::Icon;
use super::ui::{
    BAD, DIM, FOE, FRIEND, Fonts, GOOD, LINE, PANEL, TEXT, WARN, distance, set_text, speed,
};
use super::world::Palette;
use crate::sim::ai::Order;
use crate::sim::math::{G, lead_direction};
use crate::sim::mission::{Fate, Objective};
use crate::sim::navigation::{AT_REST, stopping_distance};
use crate::sim::ordnance::rail_solution;
use crate::sim::ship::{Core, Health, ModuleState, PdcMode, RepairFocus, Ship};
use crate::sim::spec::ModuleKind;
use crate::sim::{Battle, ESCAPE_RANGE, Event, Loss, ShipId, Verdict};
use bevy::prelude::*;

const TORPEDO_MARKERS: usize = 32;
const SHIP_MARKERS: usize = 28;
const LOG_LINES: usize = 7;
const SCHEMATIC: Vec2 = Vec2::new(300.0, 128.0);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Marker {
    Ship(usize),
    Torpedo(usize),
    Nose,
    Lead,
    PdcLead,
    Prograde,
    /// Our own ship, on the chart only.
    Own,
}

#[derive(Component)]
struct MarkerLabel;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Readout {
    Alert,
    Flight,
    Assist,
    Paused,
    /// How to use the chart, while it is open.
    ChartHint,
    Objective,
    Rate,
    Orders,
    Target,
    TargetState,
    Crew,
    Log(usize),
    Verdict,
    VerdictDetail,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Gauge {
    Heat,
    DeltaV,
    Strain,
    Pressure,
    Throttle,
}

/// Frame of one box in the weapon bar.
#[derive(Component)]
struct Slot(Icon);

#[derive(Component)]
struct SlotIcon(Icon);

#[derive(Component, Clone, Copy)]
enum SlotText {
    Count(Icon),
    State(Icon),
}

/// Shade that drains as the weapon reloads.
#[derive(Component)]
struct SlotShade(Icon);

/// One lamp per gun, turret or tube.
#[derive(Component)]
struct SlotLamp(Icon, usize);

#[derive(Component)]
struct ModuleBox(usize);

#[derive(Component)]
struct CrewDot(usize);

#[derive(Component)]
struct HudRoot;

#[derive(Component)]
struct HelpPanel;

#[derive(Component)]
struct TelescopePanel;

#[derive(Resource, Default)]
struct Log(Vec<(String, Color, f32)>);

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Log>()
            .add_systems(OnEnter(Screen::Battle), spawn_hud)
            .add_systems(
                Update,
                (
                    write_log,
                    update_readouts,
                    update_gauges,
                    update_slots,
                    update_schematic,
                    update_panels,
                )
                    .after(step_battle)
                    .run_if(in_state(Screen::Battle)),
            )
            .add_systems(
                PostUpdate,
                place_markers
                    .after(TransformSystems::Propagate)
                    .run_if(in_state(Screen::Battle)),
            );
    }
}

fn panel(node: Node) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            padding: UiRect::axes(px(12), px(10)),
            border: UiRect::all(px(1)),
            flex_direction: FlexDirection::Column,
            row_gap: px(5),
            ..node
        },
        BackgroundColor(PANEL),
        BorderColor::all(LINE),
    )
}

fn spawn_hud(
    mut commands: Commands,
    fonts: Res<Fonts>,
    game: Res<Game>,
    telescope: Res<TelescopeImage>,
    palette: Res<Palette>,
    mut log: ResMut<Log>,
) {
    log.0.clear();
    let f = &*fonts;
    let me = game.me();
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
            HudRoot,
            Pickable::IGNORE,
            DespawnOnExit(Screen::Battle),
        ))
        .with_children(|root| {
            spawn_markers(root, f);
            spawn_status(root, f, me);
            spawn_weapons(root, f, &palette.icons, me);
            spawn_target(root, f, &telescope, me);

            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: px(20),
                top: px(18),
                flex_direction: FlexDirection::Column,
                row_gap: px(3),
                ..default()
            })
            .with_children(|list| {
                for line in 0..LOG_LINES {
                    list.spawn((f.text("", 14.0, TEXT), Readout::Log(line)));
                }
            });
            root.spawn(Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                top: px(92),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn((f.bold("", 20.0, BAD), Readout::Alert));
            });
            root.spawn(Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                top: px(20),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(5),
                ..default()
            })
            .with_children(|column| {
                column.spawn((f.bold("", 16.0, TEXT), Readout::Objective));
                column.spawn((f.text("", 13.0, DIM), Readout::Orders));
                column.spawn((f.bold("", 14.0, WARN), Readout::Rate));
            });
            root.spawn(Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                top: percent(40),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn((f.bold("", 26.0, WARN), Readout::Paused));
            });
            root.spawn(Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                bottom: px(196),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn((f.bold("", 14.0, WARN), Readout::ChartHint));
            });
            spawn_help(root, f);
            spawn_notice(root, f);
            super::radar::spawn(root, f);
        });
}

fn spawn_markers(root: &mut ChildSpawnerCommands, f: &Fonts) {
    let mut marker = |kind: Marker, size: f32, border: f32, color: Color, radius: BorderRadius| {
        root.spawn((
            kind,
            Node {
                position_type: PositionType::Absolute,
                width: px(size),
                height: px(size),
                border: UiRect::all(px(border)),
                border_radius: radius,
                ..default()
            },
            BorderColor::all(color),
            Visibility::Hidden,
        ))
        .with_children(|parent| {
            parent.spawn((
                f.text("", 12.0, color),
                MarkerLabel,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(size + 5.0),
                    top: px(match kind {
                        Marker::Ship(_) => -26.0,
                        Marker::Lead => 16.0,
                        Marker::Torpedo(_)
                        | Marker::Nose
                        | Marker::PdcLead
                        | Marker::Prograde
                        | Marker::Own => -4.0,
                    }),
                    ..default()
                },
            ));
        });
    };
    for slot in 0..SHIP_MARKERS {
        marker(Marker::Ship(slot), 30.0, 1.5, FOE, BorderRadius::ZERO);
    }
    for slot in 0..TORPEDO_MARKERS {
        marker(Marker::Torpedo(slot), 9.0, 2.0, WARN, BorderRadius::ZERO);
    }
    marker(Marker::Nose, 18.0, 1.5, TEXT, BorderRadius::MAX);
    marker(Marker::Lead, 22.0, 2.0, GOOD, BorderRadius::MAX);
    marker(Marker::PdcLead, 14.0, 2.0, WARN, BorderRadius::MAX);
    marker(Marker::Prograde, 12.0, 1.5, FRIEND, BorderRadius::MAX);
    marker(Marker::Own, 14.0, 2.0, GOOD, BorderRadius::MAX);
    // Fixed reticle.
    for (w, h) in [(18.0, 1.5), (1.5, 18.0)] {
        root.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(50),
                top: percent(50),
                width: px(w),
                height: px(h),
                margin: UiRect {
                    left: px(-w / 2.0),
                    top: px(-h / 2.0),
                    ..default()
                },
                ..default()
            },
            BackgroundColor(Color::srgba(0.9, 0.95, 1.0, 0.8)),
        ));
    }
}

fn gauge(parent: &mut ChildSpawnerCommands, f: &Fonts, name: &str, kind: Gauge, width: f32) {
    parent
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: px(8),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Node {
                    width: px(78),
                    ..default()
                },
                children![f.text(name, 12.0, DIM)],
            ));
            row.spawn((
                Node {
                    width: px(width),
                    height: px(6),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.10)),
            ))
            .with_children(|track| {
                track.spawn((
                    kind,
                    Node {
                        height: percent(100),
                        width: percent(0),
                        ..default()
                    },
                    BackgroundColor(TEXT),
                ));
            });
        });
}

/// Pixels per metre at which the whole ship, radiators included, fits the sheet.
fn plan_scale(ship: &Ship) -> f32 {
    let mut beam = 1.0f32;
    for module in &ship.spec.modules {
        let (center, half) = (module.shape.center.as_vec3(), module.shape.half.as_vec3());
        beam = beam.max((center.x - center.y * 0.55).abs() + half.x);
    }
    let along = SCHEMATIC.x / (ship.spec.length as f32 * 1.06);
    along.min(SCHEMATIC.y * 0.5 / beam)
}

/// Where a ship-space point falls on the plan view, nose to the right.
fn plan(ship: &Ship, point: bevy::math::DVec3) -> Vec2 {
    let scale = plan_scale(ship);
    let p = point.as_vec3();
    // A little of the vertical axis keeps dorsal and ventral parts apart.
    Vec2::new(
        SCHEMATIC.x * 0.5 - p.z * scale,
        SCHEMATIC.y * 0.5 + (p.x - p.y * 0.55) * scale,
    )
}

fn spawn_status(root: &mut ChildSpawnerCommands, f: &Fonts, me: &Ship) {
    root.spawn(panel(Node {
        left: px(20),
        bottom: px(20),
        ..default()
    }))
    .with_children(|column| {
        let title = format!("{}, classe {}", me.name, me.spec.name);
        column.spawn(f.bold(&title, 15.0, TEXT));
        let arms = me.spec.arms;
        let carries = format!("{}, {}", arms.rail.spec().name, arms.cannon.spec().name);
        column.spawn(f.text(&carries, 12.0, DIM));
        column
            .spawn(Node {
                width: px(SCHEMATIC.x),
                height: px(SCHEMATIC.y),
                ..default()
            })
            .with_children(|sheet| {
                let scale = plan_scale(me);
                for volume in &me.spec.hull {
                    let half = volume.shape.half.as_vec3() * scale;
                    let at = plan(me, volume.shape.center) - Vec2::new(half.z, half.x);
                    sheet.spawn((
                        block(at, Vec2::new(half.z, half.x) * 2.0),
                        BackgroundColor(Color::srgba(0.45, 0.58, 0.70, 0.10)),
                    ));
                }
                for (index, module) in me.spec.modules.iter().enumerate() {
                    let half = (module.shape.half.as_vec3() * scale).max(Vec3::splat(2.0));
                    let at = plan(me, module.shape.center) - Vec2::new(half.z, half.x);
                    sheet.spawn((
                        ModuleBox(index),
                        Node {
                            border: UiRect::all(px(1)),
                            ..block(at, Vec2::new(half.z, half.x) * 2.0)
                        },
                        BorderColor::all(GOOD),
                        BackgroundColor(Color::NONE),
                    ));
                }
                for (index, member) in me.spec.crew.iter().enumerate() {
                    let at = plan(me, member.position) - 2.0;
                    sheet.spawn((
                        CrewDot(index),
                        Node {
                            border_radius: BorderRadius::MAX,
                            ..block(at, Vec2::splat(4.0))
                        },
                        BackgroundColor(TEXT),
                    ));
                }
            });
        column.spawn((f.text("", 13.0, TEXT), Readout::Crew));
        gauge(column, f, "Calor", Gauge::Heat, 210.0);
        gauge(column, f, "Δv", Gauge::DeltaV, 210.0);
        gauge(column, f, "Esforço", Gauge::Strain, 210.0);
        gauge(column, f, "Pressão", Gauge::Pressure, 210.0);
    });
}

fn block(at: Vec2, size: Vec2) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(at.x),
        top: px(at.y),
        width: px(size.x),
        height: px(size.y),
        ..default()
    }
}

const SLOT: f32 = 80.0;

/// How many separate units a slot stands for.
fn units(me: &Ship, icon: Icon) -> usize {
    match icon {
        Icon::Railgun => me.railguns.len(),
        Icon::Pdc => me.pdcs.len(),
        Icon::Torpedo => me.tubes.len(),
        Icon::Decoy | Icon::Radiator | Icon::Cabin => 0,
    }
}

fn slot_key(icon: Icon) -> &'static str {
    match icon {
        Icon::Railgun => "1",
        Icon::Pdc => "2",
        Icon::Torpedo => "3",
        Icon::Decoy => "V",
        Icon::Radiator => "L",
        Icon::Cabin => "K",
    }
}

fn spawn_weapons(
    root: &mut ChildSpawnerCommands,
    f: &Fonts,
    icons: &[Handle<Image>; 6],
    me: &Ship,
) {
    root.spawn(Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        bottom: px(20),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(7),
        ..default()
    })
    .with_children(|column| {
        column.spawn((f.bold("", 14.0, GOOD), Readout::Assist));
        column.spawn((
            Node {
                padding: UiRect::axes(px(10), px(3)),
                ..default()
            },
            BackgroundColor(PANEL),
            children![(f.text("", 13.0, TEXT), Readout::Flight)],
        ));
        column
            .spawn(Node {
                column_gap: px(6),
                align_items: AlignItems::FlexEnd,
                ..default()
            })
            .with_children(|row| {
                spawn_throttle(row);
                for (icon, image) in Icon::ALL.into_iter().zip(icons) {
                    if icon == Icon::Decoy {
                        // Weapons to the left, ship systems to the right.
                        row.spawn(Node {
                            width: px(12),
                            ..default()
                        });
                    }
                    spawn_slot(row, f, image, icon, units(me, icon));
                }
            });
    });
}

fn spawn_throttle(row: &mut ChildSpawnerCommands) {
    row.spawn((
        Node {
            width: px(14),
            height: px(SLOT),
            border: UiRect::all(px(1)),
            margin: UiRect::right(px(6)),
            ..default()
        },
        BackgroundColor(PANEL),
        BorderColor::all(LINE),
    ))
    .with_children(|track| {
        track.spawn((
            Gauge::Throttle,
            Node {
                position_type: PositionType::Absolute,
                bottom: px(0),
                width: percent(100),
                height: percent(0),
                ..default()
            },
            BackgroundColor(FRIEND),
        ));
        // Cruise limit; anything above strains the crew.
        track.spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: percent(50),
                left: px(-4),
                width: px(20),
                height: px(2),
                ..default()
            },
            BackgroundColor(WARN),
        ));
    });
}

fn spawn_slot(
    row: &mut ChildSpawnerCommands,
    f: &Fonts,
    image: &Handle<Image>,
    icon: Icon,
    lamps: usize,
) {
    row.spawn((
        Slot(icon),
        Node {
            width: px(SLOT),
            height: px(SLOT),
            border: UiRect::all(px(2)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(PANEL),
        BorderColor::all(LINE),
    ))
    .with_children(|slot| {
        slot.spawn((
            SlotShade(icon),
            Node {
                position_type: PositionType::Absolute,
                bottom: px(0),
                width: percent(100),
                height: percent(0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.42, 0.62, 0.80, 0.16)),
        ));
        slot.spawn((
            SlotIcon(icon),
            ImageNode::new(image.clone()),
            Node {
                position_type: PositionType::Absolute,
                left: px(17),
                top: px(10),
                width: px(37),
                height: px(37),
                ..default()
            },
        ));
        let corner = |left: Val, right: Val, top: Val, bottom: Val| Node {
            position_type: PositionType::Absolute,
            left,
            right,
            top,
            bottom,
            ..default()
        };
        slot.spawn((
            f.bold(slot_key(icon), 12.0, DIM),
            corner(px(5), Val::Auto, px(2), Val::Auto),
        ));
        slot.spawn((
            f.bold("", 15.0, TEXT),
            SlotText::Count(icon),
            corner(Val::Auto, px(5), Val::Auto, px(16)),
        ));
        slot.spawn((
            f.text("", 11.0, DIM),
            SlotText::State(icon),
            corner(px(5), Val::Auto, Val::Auto, px(3)),
        ));
        if lamps > 0 {
            slot.spawn(Node {
                flex_direction: FlexDirection::ColumnReverse,
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(2),
                column_gap: px(2),
                height: px(36),
                ..corner(Val::Auto, px(4), px(5), Val::Auto)
            })
            .with_children(|stack| {
                for unit in 0..lamps {
                    stack.spawn((
                        SlotLamp(icon, unit),
                        Node {
                            width: px(5),
                            height: px(4),
                            ..default()
                        },
                        BackgroundColor(GOOD),
                    ));
                }
            });
        }
    });
}

/// Condition of one gun, turret or tube.
fn unit_color(me: &Ship, icon: Icon, unit: usize) -> Color {
    let (module, ready) = match icon {
        Icon::Railgun => (
            me.spec.railguns[unit].module,
            me.railguns[unit].cooldown <= 0.0,
        ),
        Icon::Pdc => (me.spec.pdcs[unit].module, me.pdcs[unit].ammo > 0),
        Icon::Torpedo => (me.spec.tubes[unit].module, me.tubes[unit] <= 0.0),
        Icon::Decoy | Icon::Radiator | Icon::Cabin => return DIM,
    };
    match me.modules[module].state() {
        ModuleState::Destroyed => BAD,
        ModuleState::Damaged | ModuleState::Critical => WARN,
        ModuleState::Working if ready => GOOD,
        ModuleState::Working => DIM.with_alpha(0.5),
    }
}

/// Readiness of the soonest working unit, 0..=1.
fn readiness(me: &Ship, icon: Icon) -> f64 {
    let best = |waits: &mut dyn Iterator<Item = (usize, f64)>, full: f64| {
        waits
            .filter(|(module, _)| me.modules[*module].output() > 0.0)
            .map(|(_, wait)| 1.0 - wait / full)
            .fold(0.0, f64::max)
    };
    match icon {
        Icon::Railgun => {
            let mut waits = me
                .spec
                .railguns
                .iter()
                .zip(&me.railguns)
                .map(|(m, g)| (m.module, g.cooldown));
            best(&mut waits, me.spec.rail_reload)
        }
        Icon::Torpedo => {
            let mut waits = me
                .spec
                .tubes
                .iter()
                .zip(&me.tubes)
                .map(|(m, wait)| (m.module, *wait));
            best(&mut waits, me.spec.tube_reload)
        }
        Icon::Decoy => 1.0 - me.decoy_cooldown / 3.0,
        Icon::Radiator => me.radiators,
        Icon::Cabin => me.atmosphere,
        Icon::Pdc => 0.0,
    }
}

/// Number and caption shown in a slot, and whether it can be used at all.
fn slot_reading(me: &Ship, icon: Icon) -> (String, &'static str, bool) {
    let powered = me.power() > 0.0;
    let working = |kind: ModuleKind| me.output(kind) > 0.0;
    match icon {
        Icon::Railgun => {
            let usable = me.main_power() > 0.0 && working(ModuleKind::Railgun);
            let state = if !usable {
                "sem ação"
            } else if readiness(me, icon) >= 1.0 {
                "pronta"
            } else {
                "carregando"
            };
            (me.slugs.to_string(), state, usable && me.slugs > 0)
        }
        Icon::Pdc => {
            let rounds: u32 = me.pdcs.iter().map(|pdc| pdc.ammo).sum();
            let state = match me.controls.pdc_mode {
                PdcMode::Defend => "R: defesa",
                PdcMode::Free => "R: livre",
                PdcMode::Hold => "R: cessar",
            };
            (
                rounds.to_string(),
                state,
                powered && working(ModuleKind::Pdc) && rounds > 0,
            )
        }
        Icon::Torpedo => {
            let usable = powered && working(ModuleKind::Tube) && working(ModuleKind::Magazine);
            let state = if !usable {
                "sem ação"
            } else if readiness(me, icon) >= 1.0 {
                "pronto"
            } else {
                "carregando"
            };
            (me.torpedoes.to_string(), state, usable && me.torpedoes > 0)
        }
        Icon::Decoy => (me.decoys.to_string(), "iscas", me.decoys > 0),
        Icon::Radiator => {
            let state = if me.controls.radiators_out {
                "abertos"
            } else {
                "recolhidos"
            };
            (String::new(), state, working(ModuleKind::Radiator))
        }
        Icon::Cabin => {
            let state = if me.controls.vented {
                "em vácuo"
            } else {
                "pressurizada"
            };
            (String::new(), state, true)
        }
    }
}

fn is_selected(helm: &Helm, icon: Icon) -> bool {
    match icon {
        Icon::Railgun => helm.trigger == Trigger::Railgun,
        Icon::Pdc => helm.trigger == Trigger::Pdc,
        Icon::Torpedo => helm.trigger == Trigger::Torpedo,
        Icon::Decoy | Icon::Radiator | Icon::Cabin => false,
    }
}

fn update_slots(
    game: Res<Game>,
    helm: Res<Helm>,
    mut frames: Query<(&Slot, &mut BorderColor)>,
    mut icons: Query<(&SlotIcon, &mut ImageNode)>,
    mut texts: Query<(&SlotText, &mut Text)>,
    mut shades: Query<(&SlotShade, &mut Node)>,
    mut lamps: Query<(&SlotLamp, &mut BackgroundColor)>,
) {
    let me = game.me();
    for (slot, mut border) in &mut frames {
        let color = if is_selected(&helm, slot.0) {
            WARN
        } else {
            LINE
        };
        border.set_if_neq(BorderColor::all(color));
    }
    for (slot, mut image) in &mut icons {
        let (_, _, usable) = slot_reading(me, slot.0);
        let color = if !usable {
            BAD.with_alpha(0.55)
        } else if is_selected(&helm, slot.0) {
            TEXT
        } else {
            TEXT.with_alpha(0.72)
        };
        if image.color != color {
            image.color = color;
        }
    }
    for (kind, mut text) in &mut texts {
        let content = match *kind {
            SlotText::Count(icon) => slot_reading(me, icon).0,
            SlotText::State(icon) => slot_reading(me, icon).1.into(),
        };
        set_text(&mut text, content);
    }
    for (slot, mut node) in &mut shades {
        // Only a weapon still loading needs the shade.
        let ready = readiness(me, slot.0).clamp(0.0, 1.0);
        let height = percent(if ready < 1.0 {
            ready as f32 * 100.0
        } else {
            0.0
        });
        if node.height != height {
            node.height = height;
        }
    }
    for (lamp, mut color) in &mut lamps {
        color.set_if_neq(BackgroundColor(unit_color(me, lamp.0, lamp.1)));
    }
}

fn spawn_target(root: &mut ChildSpawnerCommands, f: &Fonts, telescope: &TelescopeImage, me: &Ship) {
    root.spawn((
        TelescopePanel,
        panel(Node {
            right: px(20),
            top: px(18),
            width: px(364),
            ..default()
        }),
    ))
    .with_children(|column| {
        column.spawn((
            ImageNode::new(telescope.0.clone()),
            Node {
                width: px(338),
                height: px(195),
                ..default()
            },
        ));
        column.spawn((f.bold("", 15.0, FOE), Readout::Target));
        column.spawn((f.text("", 13.0, TEXT), Readout::TargetState));
        super::reach::spawn_band(column, f, me.spec.arms.missile.spec());
    });
}

const HELP: [(&str, &str); 25] = [
    ("Mouse", "olhar em volta (a nave não gira)"),
    ("W", "virar para onde você olha e acelerar"),
    ("W duas vezes", "manter o motor ligado nesse rumo"),
    ("S", "acelerar para trás"),
    ("X", "parar a nave"),
    ("C (segurar)", "câmera livre: olhar sem mudar o rumo"),
    ("E", "ir até o ponto ou a nave na mira"),
    ("M", "mapa: clique para mandar a nave"),
    ("Shift / Ctrl", "mais ou menos potência"),
    ("A D Espaço Z", "propulsores laterais"),
    ("Y", "igualar velocidade com o alvo"),
    ("F", "manter o nariz na solução de tiro"),
    ("1 2 3 e clique", "railgun, canhões, mísseis"),
    ("G", "lançar mísseis direto"),
    ("H", "escolher o sistema a atingir"),
    ("R", "modo dos canhões automáticos"),
    ("V", "soltar iscas"),
    ("N / J", "prioridade dos reparos, recuar"),
    ("Botão direito", "mira telescópica (roda ajusta o zoom)"),
    ("T / Tab", "próximo alvo, alvo na mira"),
    ("L / K", "radiadores, pressurizar a cabine"),
    ("B", "ejetar o reator em falha"),
    ("Enter", "pausa tática"),
    (", e .", "tempo mais lento ou mais rápido"),
    ("P  Esc  F1", "piloto automático, menu, esta ajuda"),
];

fn spawn_help(root: &mut ChildSpawnerCommands, f: &Fonts) {
    root.spawn((
        HelpPanel,
        panel(Node {
            left: px(20),
            top: px(190),
            row_gap: px(4),
            ..default()
        }),
    ))
    .with_children(|column| {
        for (keys, action) in HELP {
            column
                .spawn(Node {
                    column_gap: px(10),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Node {
                            width: px(118),
                            ..default()
                        },
                        children![f.bold(keys, 12.0, TEXT)],
                    ));
                    row.spawn(f.text(action, 12.0, DIM));
                });
        }
    });
}

fn spawn_notice(root: &mut ChildSpawnerCommands, f: &Fonts) {
    root.spawn(Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        top: percent(24),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(8),
        ..default()
    })
    .with_children(|column| {
        column.spawn((f.bold("", 40.0, TEXT), Readout::Verdict));
        column.spawn((f.text("", 16.0, TEXT), Readout::VerdictDetail));
    });
}

fn state_color(state: ModuleState) -> Color {
    match state {
        ModuleState::Working => GOOD,
        ModuleState::Damaged => WARN,
        ModuleState::Critical => BAD,
        ModuleState::Destroyed => Color::srgb(0.34, 0.10, 0.08),
    }
}

/// Module name with its state, in agreement: "Ponte destruída", "Sensores críticos".
pub fn describe_module(kind: ModuleKind, state: ModuleState) -> String {
    let stem = match state {
        ModuleState::Working => "operante",
        ModuleState::Damaged => agree(kind, "danificado"),
        ModuleState::Critical => agree(kind, "crítico"),
        ModuleState::Destroyed => agree(kind, "destruído"),
    };
    let plural = if kind.is_plural() { "s" } else { "" };
    format!("{} {stem}{plural}", kind.name())
}

fn agree(kind: ModuleKind, masculine: &'static str) -> &'static str {
    if !kind.is_feminine() {
        return masculine;
    }
    match masculine {
        "danificado" => "danificada",
        "crítico" => "crítica",
        "destruído" => "destruída",
        other => other,
    }
}

fn write_log(
    time: Res<Time>,
    game: Res<Game>,
    mut log: ResMut<Log>,
    mut lines: Query<(&Readout, &mut Text, &mut TextColor)>,
) {
    for event in &game.events {
        let mine = concerns_player(&game, event);
        if !mine && is_noise(&game, event) {
            continue;
        }
        if let Some((text, color)) = describe(&game, event, mine) {
            log.0.push((text, color, 0.0));
        }
    }
    for line in &mut log.0 {
        line.2 += time.delta_secs();
    }
    let excess = log.0.len().saturating_sub(LOG_LINES);
    log.0.drain(..excess);
    log.0.retain(|line| line.2 < 14.0);
    for (readout, mut text, mut color) in &mut lines {
        if let Readout::Log(slot) = readout {
            let entry = log.0.get(*slot);
            set_text(
                &mut text,
                entry.map_or(String::new(), |line| line.0.clone()),
            );
            let tint = entry.map_or(TEXT, |line| {
                line.1.with_alpha((14.0 - line.2).clamp(0.0, 1.0))
            });
            color.set_if_neq(TextColor(tint));
        }
    }
}

/// Damage to ships nobody is looking at would drown everything else.
fn is_noise(game: &Game, event: &Event) -> bool {
    match event {
        Event::ModuleDamaged { ship, state, .. } => {
            game.target != Some(*ship) || *state != ModuleState::Destroyed
        }
        _ => false,
    }
}

/// Large message in the middle of the screen, with a line of explanation.
fn notice(game: &Game) -> (String, String) {
    let me = game.me();
    if let Some(verdict) = game.verdict {
        if game.mode == Mode::Survival {
            return ("Fim da linha".into(), String::new());
        }
        let title = match verdict {
            Verdict::Won(team) if team == me.team => "Vitória",
            Verdict::Won(_) => "Derrota",
            Verdict::Draw | Verdict::Ongoing => "Ninguém restou",
        };
        return (title.into(), String::new());
    }
    if !game.is_out() {
        return Default::default();
    }
    let title = if me.withdrawn {
        "Você deixou a batalha"
    } else if me.destroyed {
        "Nave perdida"
    } else {
        "Nave fora de combate"
    };
    let watching = &game.watched().name;
    (
        title.into(),
        if game.online {
            format!("Acompanhando {watching}. Tab troca de nave")
        } else {
            format!("Acompanhando {watching}. Tab troca de nave, Enter encerra")
        },
    )
}

/// Current goal and how it stands, in one line.
fn objective(battle: &Battle, me: &Ship) -> String {
    let left = |until: f64| {
        let seconds = (until - battle.time).max(0.0).ceil() as u32;
        format!("{}:{:02}", seconds / 60, seconds % 60)
    };
    match &battle.objective {
        Objective::Annihilate => {
            let foes = battle
                .ships
                .iter()
                .filter(|ship| ship.team != me.team && ship.is_effective())
                .count();
            format!("Tire de ação as naves inimigas: {foes} restantes")
        }
        Objective::Destroy(target) => {
            let prey = battle.ship(*target);
            if prey.spec.is_civilian() {
                let gap = battle.pursuit(*target);
                format!(
                    "Impeça a fuga de {}: {} de {}",
                    prey.name,
                    distance(gap),
                    distance(ESCAPE_RANGE)
                )
            } else {
                format!("Tire {} de ação", prey.name)
            }
        }
        Objective::Protect { wards, until } => {
            let safe = wards
                .iter()
                .filter(|ward| battle.ship(**ward).is_effective() || battle.ship(**ward).withdrawn)
                .count();
            format!(
                "Proteja o comboio: {}, {safe} de {} cargueiros",
                left(*until),
                wards.len()
            )
        }
        Objective::Practice => String::new(),
        Objective::Escape => format!(
            "Fuja: {} de {} do inimigo mais próximo",
            distance(battle.pursuit(me.id).min(ESCAPE_RANGE)),
            distance(ESCAPE_RANGE)
        ),
        Objective::Survive { until } => format!("Resista: {}", left(*until)),
        Objective::Endless => match battle.director.wave {
            0 => "Prepare-se: a primeira onda está chegando".into(),
            wave => format!("Onda {wave}"),
        },
    }
}

/// Squadron size and standing order; empty when flying alone.
fn orders(game: &Game, helm: &Helm) -> String {
    let me = game.me();
    let wing = game
        .battle
        .ships
        .iter()
        .filter(|ship| ship.team == me.team && ship.id != me.id)
        .filter(|ship| ship.is_effective() && !ship.spec.is_civilian())
        .count();
    if wing == 0 {
        return String::new();
    }
    let order = match helm.order {
        Order::Free => "agir livremente".to_string(),
        Order::Focus(target) => format!("atacar {}", game.battle.ship(target).name),
        Order::Cover(_) => "cobrir nossa nave".into(),
        Order::Withdraw => "recuar".into(),
        Order::Transit(_) => "seguir viagem".into(),
    };
    format!("Esquadra ({wing}): {order}     F5 livre  F6 meu alvo  F7 me cobrir  F8 recuar")
}

fn describe(game: &Game, event: &Event, mine: bool) -> Option<(String, Color)> {
    let who = |ship: &ShipId| {
        let ship = game.battle.ship(*ship);
        if mine {
            String::new()
        } else {
            format!("{}: ", ship.name)
        }
    };
    let part = |ship: &ShipId, module: usize| game.battle.ship(*ship).spec.modules[module].kind;
    let tone = |bad: Color| if mine { bad } else { DIM };
    let entry = match event {
        Event::ModuleDamaged {
            ship,
            module,
            state,
        } => (
            format!(
                "{}{}",
                who(ship),
                describe_module(part(ship, *module), *state)
            ),
            tone(state_color(*state).mix(&TEXT, 0.25)),
        ),
        Event::ModuleRepaired {
            ship,
            module,
            state,
        } if mine => (
            format!(
                "Reparo: {}",
                describe_module(part(ship, *module), *state).to_lowercase()
            ),
            GOOD,
        ),
        Event::CrewHurt {
            ship,
            member,
            role,
            health,
        } if mine => {
            let name = &game.battle.ship(*ship).crew[*member].name;
            let post = role.department();
            if *health == Health::Dead {
                (format!("Perdemos {name} ({post})"), BAD)
            } else {
                (format!("{name} ({post}) com ferimentos"), WARN)
            }
        }
        Event::HelmRelieved { .. } if mine => ("Outro tripulante assumiu o leme".into(), WARN),
        Event::FireStarted { ship, module } if mine => {
            (format!("Fogo: {}", part(ship, *module).name()), BAD)
        }
        Event::CoreBreaching { ship } => (
            format!("{}contenção do reator falhando", who(ship)),
            tone(BAD),
        ),
        Event::CoreEjected { ship } => (format!("{}reator desligado", who(ship)), tone(WARN)),
        Event::ShipDestroyed { ship, cause } => {
            let name = &game.battle.ship(*ship).name;
            let reason = match cause {
                Loss::Magazine => "paiol detonou",
                Loss::Reactor => "reator explodiu",
                Loss::Collision => "colisão",
            };
            (format!("{name} destruída: {reason}"), TEXT)
        }
        Event::TorpedoLaunched { ship, target } => {
            let shooter = game.battle.ship(*ship);
            if *target == game.player {
                (format!("{} lançou míssil contra nós", shooter.name), WARN)
            } else {
                return None;
            }
        }
        Event::Collision { speed, .. } if mine => (format!("Colisão a {speed:.0} m/s"), BAD),
        Event::Defeated { ship, fate, .. } => {
            let name = &game.battle.ship(*ship).name;
            let text = match fate {
                Fate::CrewLost => format!("{name}: ninguém responde a bordo"),
                Fate::Disabled => format!("{name} à deriva"),
                Fate::Withdrew => format!("{name} escapou"),
                // The explosion already has its own line.
                Fate::ReactorExploded | Fate::MagazineExploded | Fate::Collision => return None,
            };
            (text, TEXT)
        }
        Event::Reinforcements { team } => {
            let ours = *team == game.me().team;
            let text = if ours {
                "Reforços chegando para nós"
            } else {
                "Reforços inimigos na área"
            };
            (text.into(), if ours { GOOD } else { WARN })
        }
        Event::Wave { number } => (format!("Onda {number}"), WARN),
        Event::ModuleRepaired { .. }
        | Event::CrewHurt { .. }
        | Event::HelmRelieved { .. }
        | Event::FireStarted { .. }
        | Event::RailFired { .. }
        | Event::TorpedoKilled { .. }
        | Event::Detonation { .. }
        | Event::DecoyDropped { .. }
        | Event::RockHit { .. }
        | Event::Collision { .. }
        | Event::Impact { .. } => return None,
    };
    Some(entry)
}

fn update_readouts(
    game: Res<Game>,
    helm: Res<Helm>,
    chart: Res<Chart>,
    online: Res<Online>,
    mut texts: Query<(&Readout, &mut Text, &mut TextColor)>,
) {
    let me = game.me();
    let threats = game.battle.inbound(game.player);
    for (readout, mut text, mut color) in &mut texts {
        let content = match readout {
            Readout::Log(_) => continue,
            Readout::Alert => {
                let (content, tint) = alert(me, &threats);
                color.set_if_neq(TextColor(tint));
                content
            }
            Readout::Flight => {
                let relative = game
                    .target
                    .map(|id| (me.vel - game.battle.ship(id).vel).length());
                let relative = relative.map_or(String::new(), |v| {
                    format!("     Relativa ao alvo {}", speed(v))
                });
                format!(
                    "Velocidade {}     Potência {:.0}%     {:.1} g     Δv {:.1} km/s{relative}",
                    speed(me.vel.length()),
                    helm.throttle * 100.0,
                    me.acc.length() / G,
                    me.delta_v / 1000.0
                )
                .replace('.', ",")
            }
            Readout::Assist => {
                if game.demo {
                    "Piloto automático".into()
                } else if me.controls.retreat {
                    "Recuando: abra distância de todos os inimigos (J cancela)".into()
                } else {
                    match helm.assist {
                        _ if helm.is_free() => "Câmera livre: solte C para voltar".into(),
                        _ if helm.cruise => {
                            "Mantendo o rumo: olhe à vontade. X freia, W muda o rumo".into()
                        }
                        Assist::None => String::new(),
                        Assist::Track => "Nariz na solução de tiro".into(),
                        Assist::Match => "Igualando velocidade com o alvo".into(),
                        Assist::Stop if me.vel.length() < AT_REST * 2.0 => "Parada".into(),
                        Assist::Stop => format!(
                            "Freando: para em {}",
                            distance(stopping_distance(me))
                        ),
                        Assist::Travel(goal) => {
                            let (left, time) = trip(me.pos, me.vel, goal);
                            let time = time.map_or(String::new(), |t| format!(", {t:.0} s"));
                            format!("Indo ao ponto marcado: {}{time}", distance(left))
                        }
                    }
                }
            }
            Readout::Paused if game.hold.others => online.waiting().into(),
            Readout::Paused if game.hold.away && !game.online => "Pausado: clique na janela para voltar".into(),
            Readout::Paused if game.hold.loading => "Preparando as naves".into(),
            Readout::ChartHint if chart.open => {
                "Clique e arraste: destino e altura. Botão direito gira, roda aproxima. Enter solta o tempo, M fecha".into()
            }
            Readout::Paused if game.hold.tactical && !chart.open && !game.online => {
                "Pausa tática: olhe, escolha alvos e dê ordens. Enter continua".into()
            }
            Readout::Target => game.target.map_or(String::new(), |id| {
                let ship = game.battle.ship(id);
                format!("{}, {}", ship.name, ship.spec.name)
            }),
            Readout::TargetState => game.target.map_or("Sem alvo".into(), |id| {
                target_state(me, game.battle.ship(id))
            }),
            Readout::Crew => {
                let count = |health| me.crew.iter().filter(|c| c.health == health).count();
                format!(
                    "Tripulação: {} aptos, {} feridos, {} mortos\nN reparos: {}",
                    count(Health::Fit),
                    count(Health::Wounded),
                    count(Health::Dead),
                    repair_name(me.controls.repair_focus)
                )
            }
            Readout::Verdict => notice(&game).0,
            Readout::VerdictDetail => notice(&game).1,
            Readout::Objective => objective(&game.battle, me),
            Readout::Rate if game.online => online.connection(),
            Readout::Rate if (game.rate - 1.0).abs() > 0.01 => {
                format!("Tempo {}x", game.rate).replace('.', ",")
            }
            Readout::Paused | Readout::ChartHint | Readout::Rate => String::new(),
            Readout::Orders => orders(&game, &helm),
        };
        set_text(&mut text, content);
    }
}

fn repair_name(focus: RepairFocus) -> &'static str {
    match focus {
        RepairFocus::Balanced => "sem prioridade",
        RepairFocus::Mobility => "motor e manobra",
        RepairFocus::Weapons => "armas e sensores",
        RepairFocus::Survival => "reator e tripulação",
    }
}

fn alert(me: &Ship, threats: &[(usize, f64)]) -> (String, Color) {
    if me.destroyed {
        return (String::new(), BAD);
    }
    match me.core {
        Core::Breaching(left) => {
            return (
                format!("CONTENÇÃO DO REATOR: {left:.0} s. Segure B para ejetar"),
                BAD,
            );
        }
        Core::Offline => {
            return (format!("Sem reator. Bateria: {:.0} s", me.battery), WARN);
        }
        Core::Online => {}
    }
    if me.safety > 0.0 {
        return (format!("Armas livres em {:.0} s", me.safety.ceil()), GOOD);
    }
    if let Some((_, time)) = threats.first() {
        let plural = if threats.len() > 1 {
            "mísseis"
        } else {
            "míssil"
        };
        let tint = if *time < 6.0 { BAD } else { WARN };
        return (
            format!("{} {plural} a caminho: {time:.0} s", threats.len()),
            tint,
        );
    }
    if me.strain > 0.8 {
        return ("Tripulação no limite: alivie a aceleração".into(), WARN);
    }
    if me.heat > 0.9 {
        return (
            "Superaquecimento: abra os radiadores ou reduza".into(),
            WARN,
        );
    }
    (String::new(), TEXT)
}

fn target_state(me: &Ship, target: &Ship) -> String {
    let offset = target.pos - me.pos;
    let range = offset.length();
    let closing = (me.vel - target.vel).dot(offset) / range.max(1.0);
    let part = me
        .controls
        .aim_part
        .map_or("centro da nave", ModuleKind::name);
    let mut lines = format!(
        "{}, aproximação {}\nH mira: {}",
        distance(range),
        speed(closing),
        part.to_lowercase()
    );
    let mut broken: Vec<&str> = Vec::new();
    for (module, spec) in target.modules.iter().zip(&target.spec.modules) {
        if matches!(
            module.state(),
            ModuleState::Critical | ModuleState::Destroyed
        ) {
            let name = spec.kind.name();
            if !broken.contains(&name) {
                broken.push(name);
            }
        }
    }
    lines.push('\n');
    if broken.is_empty() {
        lines += "Sem avarias graves";
    } else {
        broken.truncate(4);
        lines += "Fora de ação:\n";
        lines += &broken.join("\n");
    }
    lines
}

fn update_gauges(
    game: Res<Game>,
    helm: Res<Helm>,
    mut gauges: Query<(&Gauge, &mut Node, &mut BackgroundColor)>,
) {
    let me = game.me();
    let rising = |value: f64| {
        if value > 0.85 {
            BAD
        } else if value > 0.6 {
            WARN
        } else {
            TEXT
        }
    };
    for (gauge, mut node, mut color) in &mut gauges {
        let (value, tint) = match gauge {
            Gauge::Heat => (me.heat, rising(me.heat)),
            Gauge::DeltaV => {
                let left = me.delta_v / me.spec.delta_v;
                (left, if left < 0.2 { BAD } else { TEXT })
            }
            Gauge::Strain => (me.strain, rising(me.strain)),
            Gauge::Pressure => (me.atmosphere, FRIEND),
            Gauge::Throttle => {
                let tint = if helm.throttle > 1.0 { WARN } else { FRIEND };
                // Dim while the drive is cut: this is the setting, not the thrust.
                let burning = me.controls.throttle > 0.0;
                (
                    helm.throttle / 2.0,
                    tint.with_alpha(if burning { 1.0 } else { 0.45 }),
                )
            }
        };
        let width = percent((value.clamp(0.0, 1.0) * 100.0) as f32);
        let length = if *gauge == Gauge::Throttle {
            &mut node.bypass_change_detection().height
        } else {
            &mut node.bypass_change_detection().width
        };
        if *length != width {
            *length = width;
            node.set_changed();
        }
        color.set_if_neq(BackgroundColor(tint));
    }
}

fn update_schematic(
    time: Res<Time>,
    game: Res<Game>,
    mut boxes: Query<(&ModuleBox, &mut BorderColor, &mut BackgroundColor), Without<CrewDot>>,
    mut dots: Query<(&CrewDot, &mut BackgroundColor), Without<ModuleBox>>,
) {
    let me = game.me();
    let blink = (time.elapsed_secs() * 9.0).sin() * 0.5 + 0.5;
    for (module, mut border, mut fill) in &mut boxes {
        let module = &me.modules[module.0];
        let color = if me.destroyed {
            state_color(ModuleState::Destroyed)
        } else {
            state_color(module.state())
        };
        border.set_if_neq(BorderColor::all(color.with_alpha(0.9)));
        let fill_color = if module.fire > 0.0 {
            Color::srgba(1.0, 0.45, 0.1, 0.35 + 0.5 * blink)
        } else {
            let alpha = if module.state() == ModuleState::Working {
                0.10
            } else {
                0.45
            };
            color.with_alpha(alpha)
        };
        fill.set_if_neq(BackgroundColor(fill_color));
    }
    for (dot, mut color) in &mut dots {
        let tint = match me.crew[dot.0].health {
            Health::Fit => TEXT,
            Health::Wounded => WARN,
            Health::Dead => BAD,
        };
        color.set_if_neq(BackgroundColor(tint));
    }
}

fn update_panels(
    game: Res<Game>,
    helm: Res<Helm>,
    chart: Res<Chart>,
    mut help: Single<&mut Visibility, (With<HelpPanel>, Without<TelescopePanel>, Without<HudRoot>)>,
    mut telescope: Single<
        &mut Visibility,
        (With<TelescopePanel>, Without<HelpPanel>, Without<HudRoot>),
    >,
    mut root: Single<&mut Visibility, (With<HudRoot>, Without<HelpPanel>, Without<TelescopePanel>)>,
) {
    let show = |on: bool| {
        if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    // A lesson ends with the panel of the coach on screen, not with a report.
    let covered = game.reported && !matches!(game.mode, Mode::Lesson(_));
    root.set_if_neq(show(!covered));
    help.set_if_neq(show(helm.help && !game.is_out() && !chart.open));
    telescope.set_if_neq(show(game.target.is_some() && !game.is_out() && !chart.open));
}

/// Point near the edge of the screen in the direction of something out of view.
fn rim(view: &GlobalTransform, at: Vec3, size: Vec2) -> Vec2 {
    let local = view.affine().inverse().transform_point3(at);
    let way = Vec2::new(local.x, -local.y).normalize_or(Vec2::Y);
    let room = size * Vec2::new(0.36, 0.30);
    size / 2.0 + way * room
}

fn place_markers(
    game: Res<Game>,
    helm: Res<Helm>,
    chart: Res<Chart>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    mut markers: Query<
        (
            &Marker,
            &mut Node,
            &mut Visibility,
            &mut BorderColor,
            &Children,
        ),
        Without<MarkerLabel>,
    >,
    mut labels: Query<(&mut Text, &mut TextColor), With<MarkerLabel>>,
) {
    let (camera, view) = *camera;
    let me = game.me();
    let far = |dir: bevy::math::DVec3| Some(view.translation() + dir.as_vec3() * 5.0e4);
    let hostile: Vec<usize> = {
        let mut list: Vec<usize> = (0..game.battle.torpedoes.len())
            .filter(|&index| game.battle.torpedoes[index].team != me.team)
            .collect();
        let range = |index: &usize| game.battle.torpedoes[*index].pos.distance_squared(me.pos);
        list.sort_by(|a, b| range(a).total_cmp(&range(b)));
        list
    };
    let target = game.target.map(|id| game.battle.ship(id));
    // Hulks stop mattering a while after they die.
    let others: Vec<&Ship> = game
        .battle
        .ships
        .iter()
        .filter(|ship| ship.id != me.id && !ship.withdrawn)
        .filter(|ship| ship.is_effective() || ship.pos.distance(me.pos) < 9000.0)
        .collect();
    for (marker, mut node, mut visibility, mut border, children) in &mut markers {
        let mut label = String::new();
        let mut tint = None;
        let at = match *marker {
            Marker::Nose | Marker::Lead | Marker::PdcLead | Marker::Prograde | Marker::Own
                if game.is_out() =>
            {
                None
            }
            Marker::Nose | Marker::Lead | Marker::PdcLead | Marker::Prograde if chart.open => None,
            Marker::Ship(slot) => others.get(slot).map(|ship| {
                let range = ship.pos.distance(me.pos);
                label = format!("{}\n{}", ship.name, distance(range));
                let base = if ship.team == me.team { FRIEND } else { FOE };
                let selected = game.target == Some(ship.id);
                // Friends fly close together, so on the chart only their names fit.
                if chart.open && ship.team == me.team {
                    label.clone_from(&ship.name);
                }
                tint = Some(if !ship.is_effective() {
                    DIM.with_alpha(0.5)
                } else if selected || ship.team == me.team {
                    base
                } else {
                    base.with_alpha(0.55)
                });
                game.place(game.position(ship))
            }),
            Marker::Torpedo(slot) => hostile.get(slot).map(|&index| {
                let torpedo = &game.battle.torpedoes[index];
                if slot == 0 {
                    label = distance(torpedo.pos.distance(me.pos));
                }
                game.place(game.blend(torpedo.prev_pos, torpedo.pos))
            }),
            Marker::Nose => far(me.forward()),
            Marker::Lead => target.and_then(|target| {
                let mount = me.spec.railguns.first()?;
                let (dir, flight) = rail_solution(
                    me,
                    me.to_world(mount.position),
                    target,
                    me.controls.aim_part,
                )?;
                label = format!("{flight:.1} s").replace('.', ",");
                far(dir)
            }),
            Marker::PdcLead => {
                let threat = hostile.first().map(|&index| {
                    let torpedo = &game.battle.torpedoes[index];
                    (torpedo.pos, torpedo.vel, torpedo.acc)
                });
                let object = threat.or(target.map(|ship| (ship.pos, ship.vel, ship.acc)));
                object
                    .filter(|_| helm.trigger == Trigger::Pdc)
                    .and_then(|(pos, vel, acc)| {
                        lead_direction(
                            pos - me.pos,
                            vel - me.vel,
                            acc,
                            me.spec.arms.cannon.spec().speed,
                        )
                    })
                    .filter(|(_, flight)| *flight < 2.8)
                    .and_then(|(dir, _)| far(dir))
            }
            Marker::Prograde => me
                .vel
                .try_normalize()
                .filter(|_| me.vel.length() > 8.0)
                .and_then(|way| {
                    label = "rumo".into();
                    far(way)
                }),
            Marker::Own => chart.open.then(|| {
                label.clone_from(&me.name);
                game.place(game.position(me))
            }),
        };
        let vital = match *marker {
            Marker::Ship(slot) => others
                .get(slot)
                .is_some_and(|ship| game.target == Some(ship.id)),
            Marker::Torpedo(slot) => slot < 5,
            Marker::Nose | Marker::Lead | Marker::PdcLead | Marker::Prograde | Marker::Own => false,
        };
        let spot = at.and_then(|at| {
            let seen = camera.world_to_viewport(view, at).ok();
            let size = camera.logical_viewport_size()?;
            let inside =
                seen.filter(|s| s.cmpge(Vec2::splat(12.0)).all() && s.cmple(size - 12.0).all());
            // What matters is pinned to the rim when it is out of sight.
            inside.or_else(|| vital.then(|| rim(view, at, size)))
        });
        let Some(spot) = spot else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        if let Some(tint) = tint {
            border.set_if_neq(BorderColor::all(tint));
        }
        let half = match node.width {
            Val::Px(width) => width / 2.0,
            _ => 0.0,
        };
        node.left = px(spot.x - half);
        node.top = px(spot.y - half);
        if let Some((mut text, mut color)) = children
            .first()
            .and_then(|child| labels.get_mut(*child).ok())
        {
            set_text(&mut text, label);
            if let Some(tint) = tint {
                color.set_if_neq(TextColor(tint));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_messages_agree_in_gender_and_number() {
        let say = |kind, state| describe_module(kind, state);
        assert_eq!(
            say(ModuleKind::Bridge, ModuleState::Damaged),
            "Ponte danificada"
        );
        assert_eq!(
            say(ModuleKind::Reactor, ModuleState::Critical),
            "Reator crítico"
        );
        assert_eq!(
            say(ModuleKind::Sensors, ModuleState::Destroyed),
            "Sensores destruídos"
        );
        assert_eq!(
            say(ModuleKind::Railgun, ModuleState::Working),
            "Railgun operante"
        );
    }
}
