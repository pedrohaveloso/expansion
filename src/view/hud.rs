//! Battle interface: markers over the world, ship status, weapons, target and event log.

use super::camera::{Assist, Helm, MainCamera, TelescopeImage, Trigger, concerns_player};
use super::game::{Game, Screen, step_battle};
use super::textures::Icon;
use super::ui::{
    BAD, DIM, FOE, FRIEND, Fonts, GOOD, LINE, PANEL, TEXT, WARN, distance, set_text, speed,
};
use super::world::Palette;
use crate::sim::math::{G, lead_direction};
use crate::sim::ordnance::{PDC_SPEED, rail_solution};
use crate::sim::ship::{Core, Health, ModuleState, PdcMode, Ship};
use crate::sim::spec::ModuleKind;
use crate::sim::{Event, ShipId, Verdict};
use bevy::prelude::*;

const TORPEDO_MARKERS: usize = 32;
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
    Retrograde,
}

#[derive(Component)]
struct MarkerLabel;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Readout {
    Alert,
    Flight,
    Assist,
    Paused,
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
struct HelpPanel;

#[derive(Component)]
struct VerdictPanel;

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
            Pickable::IGNORE,
            DespawnOnExit(Screen::Battle),
        ))
        .with_children(|root| {
            spawn_markers(root, f, &game);
            spawn_status(root, f, me);
            spawn_weapons(root, f, &palette.icons, me);
            spawn_target(root, f, &telescope);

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
                top: percent(40),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn((f.bold("", 26.0, WARN), Readout::Paused));
            });
            spawn_help(root, f);
            spawn_verdict(root, f);
        });
}

fn spawn_markers(root: &mut ChildSpawnerCommands, f: &Fonts, game: &Game) {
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
                        | Marker::Retrograde => -4.0,
                    }),
                    ..default()
                },
            ));
        });
    };
    let me = game.me();
    for (index, ship) in game.battle.ships.iter().enumerate() {
        if ship.id != me.id {
            let color = if ship.team == me.team { FRIEND } else { FOE };
            marker(Marker::Ship(index), 30.0, 1.5, color, BorderRadius::ZERO);
        }
    }
    for slot in 0..TORPEDO_MARKERS {
        marker(Marker::Torpedo(slot), 9.0, 2.0, WARN, BorderRadius::ZERO);
    }
    marker(Marker::Nose, 18.0, 1.5, TEXT, BorderRadius::MAX);
    marker(Marker::Lead, 22.0, 2.0, GOOD, BorderRadius::MAX);
    marker(Marker::PdcLead, 14.0, 2.0, WARN, BorderRadius::MAX);
    marker(Marker::Prograde, 12.0, 1.5, FRIEND, BorderRadius::MAX);
    marker(Marker::Retrograde, 12.0, 1.5, DIM, BorderRadius::MAX);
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

const SLOT: f32 = 96.0;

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
        column.spawn((f.text("", 14.0, TEXT), Readout::Flight));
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
                left: px(24),
                top: px(12),
                width: px(44),
                height: px(44),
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
            corner(px(6), Val::Auto, px(3), Val::Auto),
        ));
        slot.spawn((
            f.bold("", 17.0, TEXT),
            SlotText::Count(icon),
            corner(Val::Auto, px(6), Val::Auto, px(20)),
        ));
        slot.spawn((
            f.text("", 11.0, DIM),
            SlotText::State(icon),
            corner(px(6), Val::Auto, Val::Auto, px(6)),
        ));
        if lamps > 0 {
            slot.spawn(Node {
                flex_direction: FlexDirection::ColumnReverse,
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(2),
                column_gap: px(2),
                height: px(44),
                ..corner(Val::Auto, px(5), px(6), Val::Auto)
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

fn spawn_target(root: &mut ChildSpawnerCommands, f: &Fonts, telescope: &TelescopeImage) {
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
    });
}

const HELP: [(&str, &str); 17] = [
    ("Mouse", "olhar em volta (a nave não gira)"),
    ("W", "virar para onde você olha e acelerar"),
    ("S", "virar ao contrário e acelerar para trás"),
    ("Shift / Ctrl", "mais ou menos potência"),
    ("Shift outra vez", "passar do limite (fere a tripulação)"),
    ("A D Espaço C", "propulsores laterais"),
    ("Z", "igualar velocidade com o alvo"),
    ("F", "manter o nariz na solução de tiro"),
    ("1 2 3 e clique", "railgun, canhões, torpedos"),
    ("G", "lançar torpedos direto"),
    ("R", "modo dos canhões automáticos"),
    ("V", "soltar iscas"),
    ("Botão direito", "mira telescópica (roda ajusta o zoom)"),
    ("T / Tab", "próximo alvo, alvo na mira"),
    ("L / K", "radiadores, pressurizar a cabine"),
    ("B", "ejetar o reator em falha"),
    ("Q E  P  Esc  F1", "rolar, automático, menu, esta ajuda"),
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

fn spawn_verdict(root: &mut ChildSpawnerCommands, f: &Fonts) {
    root.spawn((
        VerdictPanel,
        Visibility::Hidden,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            top: percent(26),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(10),
            ..default()
        },
    ))
    .with_children(|column| {
        column.spawn((f.bold("", 44.0, TEXT), Readout::Verdict));
        column.spawn((f.text("", 16.0, TEXT), Readout::VerdictDetail));
        column.spawn(f.text("Enter: nova batalha     Esc: menu", 15.0, DIM));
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
        Event::CrewHurt { ship, role, health } if mine => {
            let verb = if *health == Health::Dead {
                "morto"
            } else {
                "ferido"
            };
            (format!("{}{} {verb}", who(ship), role.name()), BAD)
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
            let reason = if *cause == ModuleKind::Magazine {
                "paiol detonou"
            } else {
                "reator explodiu"
            };
            (format!("{name} destruída: {reason}"), TEXT)
        }
        Event::TorpedoLaunched { ship, target } => {
            let shooter = game.battle.ship(*ship);
            if *target == game.player {
                (format!("{} lançou torpedo contra nós", shooter.name), WARN)
            } else {
                return None;
            }
        }
        Event::ModuleRepaired { .. }
        | Event::CrewHurt { .. }
        | Event::HelmRelieved { .. }
        | Event::FireStarted { .. }
        | Event::RailFired { .. }
        | Event::TorpedoKilled { .. }
        | Event::Detonation { .. }
        | Event::DecoyDropped { .. }
        | Event::Impact { .. } => return None,
    };
    Some(entry)
}

fn update_readouts(
    game: Res<Game>,
    helm: Res<Helm>,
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
                    format!("     Velocidade relativa {}", speed(v))
                });
                format!(
                    "Potência {:.0}%     {:.1} g     Δv {:.1} km/s{relative}",
                    helm.throttle * 100.0,
                    me.acc.length() / G,
                    me.delta_v / 1000.0
                )
                .replace('.', ",")
            }
            Readout::Assist => {
                if game.demo {
                    "Piloto automático".into()
                } else {
                    match helm.assist {
                        Assist::None => String::new(),
                        Assist::Track => "Nariz na solução de tiro".into(),
                        Assist::Match => "Igualando velocidade".into(),
                    }
                }
            }
            Readout::Paused if game.paused => "Pausado: clique na janela para voltar".into(),
            Readout::Paused => String::new(),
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
                    "Tripulação: {} aptos, {} feridos, {} mortos",
                    count(Health::Fit),
                    count(Health::Wounded),
                    count(Health::Dead)
                )
            }
            Readout::Verdict => match game.verdict {
                Some(Verdict::Won(team)) if team == me.team => "Vitória".into(),
                Some(Verdict::Won(_)) => "Derrota".into(),
                Some(Verdict::Draw) => "Ninguém restou".into(),
                Some(Verdict::Ongoing) | None if me.destroyed => "Nave perdida".into(),
                Some(Verdict::Ongoing) | None => String::new(),
            },
            Readout::VerdictDetail => format!(
                "{:.0} s de combate, {} de {} tripulantes vivos",
                game.battle.time,
                if me.destroyed { 0 } else { me.alive_crew() },
                me.crew.len()
            ),
        };
        set_text(&mut text, content);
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
    if let Some((_, time)) = threats.first() {
        let plural = if threats.len() > 1 {
            "torpedos"
        } else {
            "torpedo"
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
    let mut lines = format!("{}, aproximação {}", distance(range), speed(closing));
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
    mut help: Single<
        &mut Visibility,
        (
            With<HelpPanel>,
            Without<VerdictPanel>,
            Without<TelescopePanel>,
        ),
    >,
    mut verdict: Single<
        &mut Visibility,
        (
            With<VerdictPanel>,
            Without<HelpPanel>,
            Without<TelescopePanel>,
        ),
    >,
    mut telescope: Single<
        &mut Visibility,
        (
            With<TelescopePanel>,
            Without<HelpPanel>,
            Without<VerdictPanel>,
        ),
    >,
) {
    let show = |on: bool| {
        if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    let over = game.verdict.is_some() || game.me().destroyed;
    help.set_if_neq(show(helm.help && !over));
    verdict.set_if_neq(show(over));
    telescope.set_if_neq(show(game.target.is_some()));
}

fn place_markers(
    game: Res<Game>,
    helm: Res<Helm>,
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
    mut labels: Query<&mut Text, With<MarkerLabel>>,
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
    for (marker, mut node, mut visibility, mut border, children) in &mut markers {
        let mut label = String::new();
        let mut tint = None;
        let at = match *marker {
            _ if me.destroyed => None,
            Marker::Ship(index) => {
                let ship = &game.battle.ships[index];
                let range = ship.pos.distance(me.pos);
                label = format!("{}\n{}", ship.name, distance(range));
                let base = if ship.team == me.team { FRIEND } else { FOE };
                let selected = game.target == Some(ship.id);
                tint = Some(if !ship.is_effective() {
                    DIM.with_alpha(0.5)
                } else if selected || ship.team == me.team {
                    base
                } else {
                    base.with_alpha(0.55)
                });
                Some(game.place(game.position(ship)))
            }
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
                let (dir, flight) = rail_solution(me, me.to_world(mount.position), target)?;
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
                        lead_direction(pos - me.pos, vel - me.vel, acc, PDC_SPEED)
                    })
                    .filter(|(_, flight)| *flight < 2.8)
                    .and_then(|(dir, _)| far(dir))
            }
            Marker::Prograde | Marker::Retrograde => target.and_then(|target| {
                let drift = (me.vel - target.vel).try_normalize()?;
                let ahead = *marker == Marker::Prograde;
                label = if ahead {
                    "avanço".into()
                } else {
                    "freio".into()
                };
                far(if ahead { drift } else { -drift })
            }),
        };
        let spot = at.and_then(|at| camera.world_to_viewport(view, at).ok());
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
        if let Some(mut text) = children
            .first()
            .and_then(|child| labels.get_mut(*child).ok())
        {
            set_text(&mut text, label);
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
