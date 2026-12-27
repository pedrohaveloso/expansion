//! Battle interface: markers over the world, ship status, weapons, target and event log.

use super::camera::{
    Assist, Helm, MainCamera, TELESCOPE_SIZE, TelescopeImage, Trigger, concerns, has,
};
use super::chart::{Chart, trip};
use super::damage::{self, state_color};
use super::game::{Game, Mode, Screen, step_battle};
use super::glyphs::{Glyph, of_module};
use super::keys::{relabel, say};
use super::online::Online;
use super::portraits::close_up;
use super::ui::{
    BAD, DIM, FOE, FRIEND, GOOD, INK, PLATE, RIM, SIDE, SIDE_INNER, SIDE_PAD, Style, TEXT, TRACK,
    WARN, column, distance, photo, row, set_text, side_color, speed,
};
use crate::sim::ai::Order;
use crate::sim::arms::Special;
use crate::sim::fit::Bay;
use crate::sim::hangar::{FLIGHTS, Sortie};
use crate::sim::math::{G, lead_direction};
use crate::sim::mission::{Fate, Objective};
use crate::sim::navigation::{AT_REST, stopping_distance};
use crate::sim::ordnance::{Course, Decoy, rail_solution};
use crate::sim::sense::Known;
use crate::sim::ship::{Core, Health, ModuleState, PdcMode, Power, SINK_ROOM, Ship};
use crate::sim::spec::{ModuleKind, ShipClass};
use crate::sim::stores::Store;
use crate::sim::{Battle, ESCAPE_RANGE, Event, Loss, ShipId, Verdict};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

const TORPEDO_MARKERS: usize = 32;
const SHIP_MARKERS: usize = 100;
const PHANTOM_MARKERS: usize = 4;
/// With more ships than this around, only the ones being looked at show their names.
const CROWD: usize = 14;
const LOG_LINES: usize = 5;
/// Broken parts named on the target panel.
const BROKEN: usize = 4;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Marker {
    Ship(usize),
    /// A drone that passes for a ship.
    Phantom(usize),
    Torpedo(usize),
    Nose,
    Lead,
    PdcLead,
    SpecialLead,
    Prograde,
    /// Our own ship, on the chart only.
    Own,
}

#[derive(Component)]
struct MarkerLabel;

/// Tracking below which a ship is a guess: a broken frame, and about how far it is.
const VAGUE: f64 = 0.35;
/// Tracking above which it is as plain as it gets.
const PLAIN: f64 = 0.70;

/// How strong the frame of a ship is drawn, from how well it is tracked.
fn firmness(quality: f64) -> f32 {
    let share = ((quality - VAGUE) / (PLAIN - VAGUE)).clamp(0.0, 1.0) as f32;
    0.55 + 0.45 * share
}

/// Distance of a ship, to the kilometre while it is only a guess.
fn range_of(metres: f64, quality: f64) -> String {
    if quality < VAGUE {
        format!("~{:.0} km", (metres / 1000.0).max(1.0))
    } else {
        distance(metres)
    }
}

/// Readings that would only show through a panel opened over them.
#[derive(Component)]
struct Beneath;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Readout {
    Alert,
    Assist,
    Paused,
    /// How to use the chart, while it is open.
    ChartHint,
    Objective,
    Rate,
    Speed,
    /// Speed relative to the target.
    Relative,
    Load,
    Throttle,
    Target,
    TargetClass,
    Distance,
    Closing,
    Aim,
    Verdict,
}

/// Plate that shows only while its reading has something to say.
#[derive(Component)]
struct Framed(Readout);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Gauge {
    /// How well our sensors hold the target.
    Track,
    Heat,
    DeltaV,
    Strain,
    Pressure,
    Throttle,
}

/// Number beside a gauge.
#[derive(Component)]
struct GaugeText(Gauge);

/// What the weapon bar holds, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Item {
    Railgun,
    Pdc,
    Torpedo,
    Special,
    Wing,
    Decoy,
    Radiator,
    Cabin,
    Power,
    Bay,
}

impl Item {
    const ALL: [Self; 10] = [
        Self::Railgun,
        Self::Pdc,
        Self::Torpedo,
        Self::Special,
        Self::Wing,
        Self::Decoy,
        Self::Radiator,
        Self::Cabin,
        Self::Power,
        Self::Bay,
    ];

    /// What the key of the slot takes in hand.
    fn trigger(self) -> Option<Trigger> {
        match self {
            Self::Railgun => Some(Trigger::Railgun),
            Self::Pdc => Some(Trigger::Pdc),
            Self::Torpedo => Some(Trigger::Torpedo),
            Self::Special => Some(Trigger::Special),
            Self::Wing => Some(Trigger::Wing),
            Self::Decoy | Self::Radiator | Self::Cabin | Self::Power | Self::Bay => None,
        }
    }

    /// Whether the ship has something to put in the slot.
    fn is_aboard(self, me: &Ship) -> bool {
        match (self, self.trigger()) {
            (_, Some(trigger)) => has(me, trigger),
            (Self::Bay, _) => matches!(me.spec.fit.bay, Bay::Sink | Bay::Phantoms),
            _ => true,
        }
    }
}

/// Plate of one box in the weapon bar, and the frame it gets while it is in hand.
#[derive(Component)]
struct Slot(Item);

#[derive(Component)]
struct SlotFrame(Item);

#[derive(Component)]
struct SlotImage(Item);

#[derive(Component, Clone, Copy)]
enum SlotText {
    Key(Item),
    /// Interceptors ready to leave by themselves.
    Interceptors,
    Count(Item),
    State(Item),
}

/// Shade that drains as the weapon reloads.
#[derive(Component)]
struct SlotShade(Item);

/// One lamp per gun, turret or tube.
#[derive(Component)]
struct SlotLamp(Item, usize);

/// One dot for each kind of munition in a slot.
#[derive(Component)]
struct SlotLot(Item, usize);

/// One order for the squadron: its plate, and what is written on it.
#[derive(Component)]
struct OrderPlate(usize);

#[derive(Component)]
struct OrderInk(usize);

#[derive(Component)]
struct OrderBar;

/// What is in force and changes with a key of its own.
#[derive(Component)]
enum OrderWord {
    To,
    Stance,
    Shape,
}

/// One line of the log.
#[derive(Component)]
struct LogLine(usize);

#[derive(Component)]
struct LogMark(usize);

#[derive(Component)]
struct LogText(usize);

/// One broken part of the target.
#[derive(Component)]
struct BrokenPart(usize);

#[derive(Component)]
struct BrokenMark(usize);

#[derive(Component)]
struct BrokenName(usize);

#[derive(Component)]
struct HudRoot;

/// The list of keys, or the way to it.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum HelpPanel {
    Every,
    Hint,
}

#[derive(Component)]
struct TelescopePanel;

/// Panels that only make sense with a ship to command.
#[derive(Component)]
pub struct Commanding;

struct Note {
    glyph: Glyph,
    text: String,
    color: Color,
    age: f32,
    /// How many times it happened in a row.
    times: u32,
}

#[derive(Resource, Default)]
struct Log(Vec<Note>);

impl Log {
    /// The same thing happening again renews its line instead of filling the screen.
    fn add(&mut self, glyph: Glyph, text: String, color: Color) {
        if let Some(at) = self.0.iter().position(|note| note.text == text) {
            let mut note = self.0.remove(at);
            note.age = 0.0;
            note.times += 1;
            self.0.push(note);
        } else {
            self.0.push(Note {
                glyph,
                text,
                color,
                age: 0.0,
                times: 1,
            });
        }
        let excess = self.0.len().saturating_sub(LOG_LINES);
        self.0.drain(..excess);
    }
}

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
                    update_orders,
                    update_target,
                    update_gauges,
                    update_slots,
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
            width: px(SIDE),
            padding: UiRect::all(px(SIDE_PAD)),
            flex_direction: FlexDirection::Column,
            row_gap: px(7),
            ..node
        },
        BackgroundColor(PLATE),
    )
}

/// Column of panels in one corner of the screen.
fn corner(left: bool, top: bool) -> Node {
    let edge = |here: bool| if here { px(RIM) } else { Val::Auto };
    Node {
        position_type: PositionType::Absolute,
        left: edge(left),
        right: edge(!left),
        top: edge(top),
        bottom: edge(!top),
        ..column(8.0)
    }
}

fn column_of_readings() -> Node {
    Node {
        align_items: AlignItems::Center,
        ..column(8.0)
    }
}

/// Row across the whole screen that centres what it holds.
fn middle(node: Node) -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(8),
        ..node
    }
}

/// Reading on its own plate, hidden while empty.
fn framed(f: &Style, readout: Readout, size: f32, color: Color) -> impl Bundle + use<> {
    (
        Framed(readout),
        Node {
            padding: UiRect::axes(px(16), px(5)),
            display: Display::None,
            ..default()
        },
        BackgroundColor(PLATE),
        children![(f.bold("", size, color), readout)],
    )
}

fn spawn_hud(
    mut commands: Commands,
    style: Res<Style>,
    game: Res<Game>,
    telescope: Res<TelescopeImage>,
    mut log: ResMut<Log>,
) {
    log.0.clear();
    let f = &*style;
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
            // The enemy on the left and our ship on the right: how each one is stands above,
            // and what we do about it below.
            root.spawn(corner(true, true)).with_children(|side| {
                spawn_target(side, f, &telescope, me);
            });
            root.spawn(corner(false, true)).with_children(|side| {
                spawn_status(side, f, me);
                spawn_log(side, f);
            });
            root.spawn(corner(true, false)).with_children(|side| {
                super::radar::spawn(side, f);
                super::flights::spawn(side, f, &game.battle, me);
            });
            spawn_weapons(root, f, me);
            root.spawn(middle(Node {
                top: px(RIM),
                ..default()
            }))
            .with_children(|top| {
                top.spawn((Beneath, column_of_readings()))
                    .with_children(|top| {
                        top.spawn(framed(f, Readout::Objective, 22.0, TEXT));
                        spawn_orders(top, f);
                        top.spawn(framed(f, Readout::Rate, 18.0, WARN));
                    });
                // Whatever else is open, this one stays on top.
                top.spawn((GlobalZIndex(7), Node::default()))
                    .with_child(framed(f, Readout::Alert, 28.0, INK));
            });
            root.spawn(middle(Node {
                top: percent(38),
                ..default()
            }))
            .with_child(framed(f, Readout::Paused, 30.0, WARN));
            spawn_key_hint(root, f);
            spawn_every_key(root, f);
            damage::spawn_board(root, f, me);
            spawn_notice(root, f);
        });
}

fn spawn_log(side: &mut ChildSpawnerCommands, f: &Style) {
    side.spawn(column(2.0)).with_children(|list| {
        for line in 0..LOG_LINES {
            list.spawn((
                LogLine(line),
                Node {
                    width: px(SIDE),
                    padding: UiRect::axes(px(SIDE_PAD), px(4)),
                    display: Display::None,
                    ..row(8.0)
                },
                BackgroundColor(PLATE),
                children![
                    (f.glyph(Glyph::Fire, 15.0, TEXT), LogMark(line)),
                    (
                        Node {
                            width: px(SIDE_INNER - 23.0),
                            ..default()
                        },
                        children![(f.paragraph("", 18.0, TEXT), LogText(line))],
                    )
                ],
            ));
        }
    });
}

const ORDERS: [(&str, Glyph, &str); 4] = [
    ("F5", Glyph::Decoy, "Livre"),
    ("F6", Glyph::Operations, "Atacar alvo"),
    ("F7", Glyph::Escort, "Me cobrir"),
    ("F8", Glyph::Escape, "Recuar"),
];

fn spawn_orders(top: &mut ChildSpawnerCommands, f: &Style) {
    top.spawn((
        OrderBar,
        Node {
            display: Display::None,
            align_items: AlignItems::Center,
            ..column(2.0)
        },
    ))
    .with_children(|lines| {
        lines.spawn(row(2.0)).with_children(|bar| {
            for (index, (key, glyph, name)) in ORDERS.into_iter().enumerate() {
                bar.spawn((
                    OrderPlate(index),
                    Node {
                        height: px(30),
                        padding: UiRect::horizontal(px(10)),
                        ..row(7.0)
                    },
                    BackgroundColor(PLATE),
                    children![
                        (f.bold(&relabel(key), 18.0, DIM), OrderInk(index)),
                        f.glyph(glyph, 16.0, DIM),
                        (f.bold(name, 18.0, TEXT), OrderInk(index))
                    ],
                ));
            }
        });
        lines.spawn(row(2.0)).with_children(|bar| {
            for (key, glyph, word) in [
                ("F4", Glyph::Online, OrderWord::To),
                ("F3", Glyph::Range, OrderWord::Stance),
                ("F2", Glyph::Follow, OrderWord::Shape),
            ] {
                bar.spawn((
                    Node {
                        height: px(28),
                        padding: UiRect::horizontal(px(10)),
                        ..row(7.0)
                    },
                    BackgroundColor(PLATE),
                    children![
                        f.bold(&relabel(key), 18.0, DIM),
                        f.glyph(glyph, 16.0, DIM),
                        (f.text("", 18.0, TEXT), word)
                    ],
                ));
            }
        });
    });
}

fn spawn_markers(root: &mut ChildSpawnerCommands, f: &Style) {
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
            ImageNode::new(f.glyph_image(Glyph::Contact)).with_color(Color::NONE),
            Visibility::Hidden,
        ))
        .with_children(|parent| {
            parent.spawn((
                f.bold("", 18.0, color),
                // Names also pass over bright planets.
                TextBackgroundColor(PLATE.with_alpha(0.42)),
                MarkerLabel,
                Node {
                    position_type: PositionType::Absolute,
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
    for slot in 0..PHANTOM_MARKERS {
        marker(Marker::Phantom(slot), 30.0, 1.5, FOE, BorderRadius::ZERO);
    }
    marker(Marker::Nose, 18.0, 1.5, TEXT, BorderRadius::MAX);
    marker(Marker::Lead, 22.0, 2.0, GOOD, BorderRadius::MAX);
    marker(Marker::PdcLead, 14.0, 2.0, WARN, BorderRadius::MAX);
    marker(Marker::SpecialLead, 26.0, 2.0, GOOD, BorderRadius::MAX);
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

/// Name and number over a bar, two to a line.
fn gauge(parent: &mut ChildSpawnerCommands, f: &Style, glyph: Glyph, name: &str, kind: Gauge) {
    let width = (SIDE_INNER - 16.0) / 2.0;
    parent
        .spawn(Node {
            width: px(width),
            ..column(4.0)
        })
        .with_children(|cell| {
            cell.spawn(row(6.0)).with_children(|line| {
                line.spawn(f.glyph(glyph, 15.0, DIM));
                line.spawn((
                    Node {
                        flex_grow: 1.0,
                        ..default()
                    },
                    children![f.text(name, 18.0, DIM)],
                ));
                line.spawn((f.bold("", 18.0, TEXT), GaugeText(kind)));
            });
            cell.spawn((
                Node {
                    width: percent(100),
                    height: px(5),
                    ..default()
                },
                BackgroundColor(TRACK),
                children![(
                    kind,
                    Node {
                        height: percent(100),
                        width: percent(0),
                        ..default()
                    },
                    BackgroundColor(TEXT),
                )],
            ));
        });
}

fn spawn_status(side: &mut ChildSpawnerCommands, f: &Style, me: &Ship) {
    side.spawn((Commanding, panel(Node::default())))
        .with_children(|column| {
            column.spawn(row(8.0)).with_children(|name| {
                name.spawn(f.bold(&me.name, 18.0, TEXT));
                name.spawn(f.text(me.spec.name, 18.0, DIM));
            });
            damage::spawn_plan(column, f, me, damage::SMALL);
            damage::spawn_crew(column, f, me);
            column
                .spawn(Node {
                    width: px(SIDE_INNER),
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: px(16),
                    row_gap: px(10),
                    margin: UiRect::top(px(4)),
                    ..default()
                })
                .with_children(|grid| {
                    gauge(grid, f, Glyph::Heat, "Calor", Gauge::Heat);
                    gauge(grid, f, Glyph::Fuel, "Δv", Gauge::DeltaV);
                    gauge(grid, f, Glyph::Strain, "Esforço", Gauge::Strain);
                    gauge(grid, f, Glyph::Pressure, "Pressão", Gauge::Pressure);
                });
        });
}

/// Height of the weapon bar.
const BAR: f32 = 88.0;

/// How many separate units a slot stands for.
fn units(me: &Ship, item: Item) -> usize {
    match item {
        Item::Railgun => me.railguns.len(),
        Item::Pdc => me.pdcs.len(),
        Item::Torpedo => me.tubes.len(),
        Item::Special => me.gadgets.len(),
        Item::Wing | Item::Decoy | Item::Radiator | Item::Cabin | Item::Power | Item::Bay => 0,
    }
}

fn slot_key(item: Item) -> &'static str {
    match item {
        Item::Railgun => "1",
        Item::Pdc => "2",
        Item::Torpedo => "3",
        Item::Special => "4",
        Item::Wing => "5",
        Item::Decoy => "V",
        Item::Radiator => "L",
        Item::Cabin => "K",
        Item::Power => "I",
        Item::Bay => "7",
    }
}

fn spawn_weapons(root: &mut ChildSpawnerCommands, f: &Style, me: &Ship) {
    root.spawn(middle(Node {
        bottom: px(RIM),
        ..default()
    }))
    .with_children(|column| {
        column.spawn(framed(f, Readout::ChartHint, 18.0, WARN));
        column
            .spawn((Beneath, Node::default()))
            .with_child(framed(f, Readout::Assist, 18.0, GOOD));
        column
            .spawn((
                Commanding,
                Node {
                    column_gap: px(6),
                    ..default()
                },
            ))
            .with_children(|bar| {
                spawn_flight(bar, f);
                for item in Item::ALL {
                    if item == Item::Decoy {
                        // Weapons to the left, ship systems to the right.
                        bar.spawn(Node {
                            width: px(4),
                            ..default()
                        });
                    }
                    if item.is_aboard(me) {
                        spawn_slot(bar, f, me, item);
                    }
                }
            });
    });
}

/// Speed, load and the throttle.
fn spawn_flight(bar: &mut ChildSpawnerCommands, f: &Style) {
    bar.spawn((
        Node {
            height: px(BAR),
            padding: UiRect::axes(px(12), px(8)),
            column_gap: px(8),
            ..default()
        },
        BackgroundColor(PLATE),
    ))
    .with_children(|plate| {
        plate
            .spawn(Node {
                width: px(130),
                justify_content: JustifyContent::SpaceBetween,
                ..column(0.0)
            })
            .with_children(|words| {
                words.spawn((f.title("", 36.0, TEXT), Readout::Speed));
                words.spawn(row(6.0)).with_children(|line| {
                    line.spawn((f.text("", 18.0, DIM), Readout::Relative));
                });
            });
        plate
            .spawn(Node {
                width: px(52),
                align_items: AlignItems::FlexEnd,
                justify_content: JustifyContent::SpaceBetween,
                ..column(0.0)
            })
            .with_children(|words| {
                words.spawn((f.bold("", 22.0, TEXT), Readout::Throttle));
                words.spawn((f.text("", 18.0, DIM), Readout::Load));
            });
        plate
            .spawn((
                Node {
                    width: px(12),
                    height: percent(100),
                    ..default()
                },
                BackgroundColor(TRACK),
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
    });
}

fn spawn_slot(bar: &mut ChildSpawnerCommands, f: &Style, me: &Ship, item: Item) {
    let arms = me.spec.arms;
    let (width, picture) = match item {
        Item::Railgun => (132.0, f.rail(arms.rail, 108.0)),
        Item::Pdc => (136.0, f.cannon(arms.cannon, 108.0)),
        Item::Torpedo => (132.0, f.missile(arms.missile, 108.0)),
        Item::Special => {
            let special = arms.special.unwrap_or(Special::Farol);
            (108.0, f.special(special, 92.0))
        }
        Item::Wing => (108.0, close_up(f, wing_class(me, 0), 88.0)),
        Item::Decoy => (72.0, photo(f.glyph_image(Glyph::Decoy), 30.0, 30.0)),
        Item::Radiator => (72.0, photo(f.glyph_image(Glyph::Radiator), 30.0, 30.0)),
        Item::Cabin => (72.0, photo(f.glyph_image(Glyph::Cabin), 30.0, 30.0)),
        Item::Power => (72.0, photo(f.glyph_image(Glyph::Power), 30.0, 30.0)),
        Item::Bay => {
            let glyph = match me.spec.fit.bay {
                Bay::Phantoms => Glyph::Phantom,
                Bay::Sink | Bay::Workshop | Bay::Flares | Bay::Empty => Glyph::Heat,
            };
            (72.0, photo(f.glyph_image(glyph), 30.0, 30.0))
        }
    };
    let corner = |left: Val, right: Val, top: Val, bottom: Val| Node {
        position_type: PositionType::Absolute,
        left,
        right,
        top,
        bottom,
        ..default()
    };
    bar.spawn((
        Slot(item),
        Node {
            width: px(width),
            height: px(BAR),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(PLATE),
    ))
    .with_children(|slot| {
        slot.spawn((
            SlotShade(item),
            Node {
                width: percent(100),
                height: percent(0),
                ..corner(px(0), Val::Auto, Val::Auto, px(0))
            },
            BackgroundColor(FRIEND.with_alpha(0.24)),
        ));
        let (image, size) = picture;
        slot.spawn((
            SlotImage(item),
            image,
            Node {
                width: size.width,
                height: size.height,
                ..corner(
                    if item.trigger().is_some() {
                        px(8)
                    } else {
                        px((width - 30.0) / 2.0)
                    },
                    Val::Auto,
                    px(22),
                    Val::Auto,
                )
            },
        ));
        slot.spawn((
            f.bold(&relabel(slot_key(item)), 18.0, DIM),
            SlotText::Key(item),
            corner(px(8), Val::Auto, px(3), Val::Auto),
        ));
        slot.spawn((
            f.bold("", 24.0, TEXT),
            SlotText::Count(item),
            corner(Val::Auto, px(8), Val::Auto, px(3)),
        ));
        if item == Item::Pdc && me.interceptors > 0 {
            slot.spawn((
                row(3.0),
                children![
                    f.glyph(Glyph::Interceptor, 15.0, FRIEND),
                    (f.bold("", 18.0, FRIEND), SlotText::Interceptors)
                ],
            ))
            .insert(Node {
                column_gap: px(2),
                align_items: AlignItems::Center,
                ..corner(px(25), Val::Auto, px(3), Val::Auto)
            });
        }
        slot.spawn((
            f.bold("", 18.0, DIM),
            SlotText::State(item),
            corner(px(8), Val::Auto, Val::Auto, px(4)),
        ));
        let lots = lots(me, item);
        if lots.len() > 1 {
            slot.spawn(Node {
                column_gap: px(3),
                ..corner(px(9), Val::Auto, px(23), Val::Auto)
            })
            .with_children(|dots| {
                for lot in 0..lots.len() {
                    dots.spawn((
                        SlotLot(item, lot),
                        Node {
                            width: px(6),
                            height: px(6),
                            border_radius: BorderRadius::MAX,
                            ..default()
                        },
                        BackgroundColor(DIM),
                    ));
                }
            });
        }
        slot.spawn(Node {
            column_gap: px(2),
            row_gap: px(2),
            flex_wrap: FlexWrap::WrapReverse,
            justify_content: JustifyContent::FlexEnd,
            // Beside the interceptors there is room for half as many.
            max_width: px(if item == Item::Pdc { 68.0 } else { 92.0 }),
            ..corner(Val::Auto, px(8), px(8), Val::Auto)
        })
        .with_children(|lamps| {
            for unit in 0..units(me, item) {
                lamps.spawn((
                    SlotLamp(item, unit),
                    Node {
                        width: px(6),
                        height: px(5),
                        ..default()
                    },
                    BackgroundColor(GOOD),
                ));
            }
        });
        // Drawn over the plate: a border of its own would leave the plate smaller than its
        // neighbours while no weapon is in hand.
        slot.spawn((
            SlotFrame(item),
            Node {
                width: percent(100),
                height: percent(100),
                border: UiRect::all(px(3)),
                ..corner(px(0), Val::Auto, px(0), Val::Auto)
            },
            BorderColor::all(Color::NONE),
        ));
    });
}

/// What the craft of a flight are.
fn wing_class(me: &Ship, flight: usize) -> ShipClass {
    me.loadout
        .flights
        .map_or(me.spec.class, |flights| flights[flight.min(1)])
}

/// How many there are of each kind of munition in a slot, in the order the key follows.
fn lots(me: &Ship, item: Item) -> Vec<u32> {
    match item {
        Item::Railgun => me.slugs.lots.iter().map(|lot| lot.1).collect(),
        Item::Torpedo => me.torpedoes.lots.iter().map(|lot| lot.1).collect(),
        Item::Pdc
        | Item::Special
        | Item::Wing
        | Item::Decoy
        | Item::Radiator
        | Item::Cabin
        | Item::Power
        | Item::Bay => Vec::new(),
    }
}

/// Condition of one gun, turret or tube.
fn unit_color(me: &Ship, item: Item, unit: usize) -> Color {
    let (module, ready) = match item {
        Item::Railgun => (
            me.spec.railguns[unit].module,
            me.railguns[unit].cooldown <= 0.0,
        ),
        Item::Pdc => (me.spec.pdcs[unit].module, me.pdcs[unit].ammo > 0),
        Item::Torpedo => (me.spec.tubes[unit].module, me.tubes[unit] <= 0.0),
        Item::Special => {
            let gadget = &me.gadgets[unit];
            let fed = gadget.rounds > 0 || is_laser(me);
            (me.spec.specials[unit].module, gadget.cooldown <= 0.0 && fed)
        }
        Item::Wing | Item::Decoy | Item::Radiator | Item::Cabin | Item::Power | Item::Bay => {
            return DIM;
        }
    };
    match me.modules[module].state() {
        ModuleState::Destroyed => BAD,
        ModuleState::Damaged | ModuleState::Critical => WARN,
        ModuleState::Working if ready => GOOD,
        ModuleState::Working => DIM.with_alpha(0.5),
    }
}

/// Lasers run on power: there is no ammunition to count.
fn is_laser(me: &Ship) -> bool {
    let special = me.spec.arms.special;
    special.is_some_and(|special| special.spec().needs_no_rounds())
}

/// Readiness of the soonest working unit, 0..=1.
fn readiness(me: &Ship, item: Item) -> f64 {
    let best = |waits: &mut dyn Iterator<Item = (usize, f64)>, full: f64| {
        waits
            .filter(|(module, _)| me.modules[*module].output() > 0.0)
            .map(|(_, wait)| 1.0 - wait / full)
            .fold(0.0, f64::max)
    };
    match item {
        Item::Railgun => {
            let mut waits = me
                .spec
                .railguns
                .iter()
                .zip(&me.railguns)
                .map(|(m, g)| (m.module, g.cooldown));
            best(&mut waits, me.spec.rail_reload)
        }
        Item::Torpedo => {
            let mut waits = me
                .spec
                .tubes
                .iter()
                .zip(&me.tubes)
                .map(|(m, wait)| (m.module, *wait));
            best(&mut waits, me.spec.tube_reload)
        }
        Item::Special => {
            let reload = me.spec.arms.special.map_or(0.0, |s| s.spec().reload);
            let mut waits = me
                .spec
                .specials
                .iter()
                .zip(&me.gadgets)
                .map(|(m, gadget)| (m.module, gadget.cooldown));
            if reload > 0.0 {
                best(&mut waits, reload)
            } else {
                1.0
            }
        }
        Item::Decoy => 1.0 - me.decoy_cooldown / crate::sim::ordnance::DECOY_REST,
        Item::Radiator => me.radiators,
        Item::Cabin => me.atmosphere,
        // The sink fills up like a tank.
        Item::Bay if me.spec.fit.bay == Bay::Sink => me.sunk / SINK_ROOM,
        Item::Wing | Item::Power | Item::Bay => 1.0,
        Item::Pdc => 0.0,
    }
}

/// Number and caption shown in a slot, and whether it can be used at all. The caption only
/// says what the picture, the shade and the lamps do not.
fn slot_reading(me: &Ship, item: Item) -> (String, &'static str, bool) {
    let powered = me.power() > 0.0;
    let working = |kind: ModuleKind| me.output(kind) > 0.0;
    // How many are left of the kind that would be fired, and its name.
    let weapon = |left: u32, name: &'static str, usable: bool| {
        let state = if usable { name } else { "sem ação" };
        (left.to_string(), state, usable && left > 0)
    };
    match item {
        Item::Railgun => weapon(
            count_of(&me.slugs, me.slug()),
            me.slug().spec().name,
            me.main_power() > 0.0 && working(ModuleKind::Railgun),
        ),
        Item::Torpedo => weapon(
            count_of(&me.torpedoes, me.missile()),
            match me.controls.course {
                // The picture already says which one it is.
                Course::Direct => me.missile().spec().name,
                course => course.name(),
            },
            powered && working(ModuleKind::Tube) && working(ModuleKind::Magazine),
        ),
        Item::Pdc => {
            let rounds: u32 = me.pdcs.iter().map(|pdc| pdc.ammo).sum();
            let state = match me.controls.pdc_mode {
                PdcMode::Defend => "defesa",
                PdcMode::Free => "livre",
                PdcMode::Hold => "cessar",
            };
            (
                rounds.to_string(),
                state,
                powered && working(ModuleKind::Pdc) && rounds > 0,
            )
        }
        Item::Special => {
            let count = if is_laser(me) {
                String::new()
            } else {
                me.special_rounds().to_string()
            };
            let usable = me.has_special();
            let state = match usable {
                true if me.is_jamming() => "ligado",
                true => "",
                false => "sem ação",
            };
            (count, state, usable)
        }
        Item::Wing => (String::new(), "", working(ModuleKind::Hangar)),
        Item::Decoy => (me.decoys.to_string(), "", me.decoys > 0),
        Item::Radiator => {
            let state = if me.controls.radiators_out {
                "abertos"
            } else {
                "fechados"
            };
            (String::new(), state, working(ModuleKind::Radiator))
        }
        Item::Cabin => {
            let state = if me.controls.vented {
                "vácuo"
            } else {
                "com ar"
            };
            (String::new(), state, true)
        }
        Item::Power => (
            String::new(),
            me.controls.power.name(),
            me.main_power() > 0.0,
        ),
        Item::Bay if me.spec.fit.bay == Bay::Sink => {
            let full = me.sunk > SINK_ROOM * 0.98;
            let state = if full { "cheio" } else { "calor" };
            (String::new(), state, !full)
        }
        Item::Bay => (me.phantoms.to_string(), "", me.phantoms > 0),
    }
}

fn count_of<T: Copy + PartialEq>(store: &Store<T>, kind: T) -> u32 {
    let lot = store.lots.iter().find(|(other, _)| *other == kind);
    lot.map_or(0, |(_, count)| *count)
}

fn is_selected(helm: &Helm, item: Item) -> bool {
    item.trigger() == Some(helm.trigger)
}

fn update_slots(
    game: Res<Game>,
    helm: Res<Helm>,
    style: Res<Style>,
    mut plates: Query<(&Slot, &mut BackgroundColor), Without<SlotLamp>>,
    mut frames: Query<(&SlotFrame, &mut BorderColor)>,
    mut images: Query<(&SlotImage, &mut ImageNode)>,
    mut texts: Query<(&SlotText, &mut Text, &mut TextColor)>,
    mut shades: Query<(&SlotShade, &mut Node)>,
    mut lamps: Query<(&SlotLamp, &mut BackgroundColor), (Without<Slot>, Without<SlotLot>)>,
    mut dots: Query<(&SlotLot, &mut BackgroundColor), Without<Slot>>,
) {
    /// Fill of the weapon in hand.
    const HELD: Color = Color::srgb(0.17, 0.23, 0.31);
    let me = game.me();
    let flight = helm.flight.min(1);
    let muster = game.battle.muster(me.id, flight);
    for (slot, mut fill) in &mut plates {
        let held = is_selected(&helm, slot.0);
        fill.set_if_neq(BackgroundColor(if held { HELD } else { PLATE }));
    }
    for (slot, mut edge) in &mut frames {
        let held = is_selected(&helm, slot.0);
        edge.set_if_neq(BorderColor::all(if held { TEXT } else { Color::NONE }));
    }
    for (slot, mut image) in &mut images {
        let (_, _, usable) = slot_reading(me, slot.0);
        let color = if usable {
            Color::WHITE
        } else {
            BAD.with_alpha(0.55)
        };
        if image.color != color {
            image.color = color;
        }
        // The picture is of the missile that would leave next, or of the flight in hand.
        let next = match slot.0 {
            Item::Torpedo => Some(style.missile(me.missile(), 1.0).0),
            Item::Wing => Some(close_up(&style, wing_class(me, helm.flight), 1.0).0),
            Item::Power => Some(ImageNode::new(style.glyph_image(match me.controls.power {
                Power::Even => Glyph::Power,
                Power::Drive => Glyph::Drive,
                Power::Guns => Glyph::Railgun,
                Power::Defence => Glyph::Escort,
            }))),
            Item::Railgun
            | Item::Pdc
            | Item::Special
            | Item::Decoy
            | Item::Radiator
            | Item::Cabin
            | Item::Bay => None,
        };
        if let Some(next) = next
            && image.image != next.image
        {
            (image.image, image.rect) = (next.image, next.rect);
        }
    }
    for (dot, mut color) in &mut dots {
        let count = lots(me, dot.0).get(dot.1).copied().unwrap_or_default();
        let loaded = match dot.0 {
            Item::Railgun => me.slugs.lots.get(dot.1).map(|lot| lot.0) == Some(me.slug()),
            _ => me.torpedoes.lots.get(dot.1).map(|lot| lot.0) == Some(me.missile()),
        };
        color.set_if_neq(BackgroundColor(match (loaded, count) {
            (_, 0) => TRACK,
            (true, _) => TEXT,
            (false, _) => DIM.with_alpha(0.55),
        }));
    }
    for (kind, mut text, mut color) in &mut texts {
        let (item, content) = match *kind {
            SlotText::Key(item) => (item, None),
            SlotText::Interceptors => (Item::Pdc, Some(me.interceptors.to_string())),
            SlotText::Count(Item::Wing) => {
                let left = muster.ready + muster.out + muster.turning;
                (Item::Wing, Some(left.to_string()))
            }
            SlotText::State(Item::Wing) => (Item::Wing, Some(FLIGHTS[flight].into())),
            SlotText::Count(item) => (item, Some(slot_reading(me, item).0)),
            // The one weapon whose caption is a choice, so it names the key that makes it.
            SlotText::State(Item::Pdc) => {
                let state = slot_reading(me, Item::Pdc).1;
                (Item::Pdc, Some(format!("{} {state}", relabel("R"))))
            }
            SlotText::State(item) => (item, Some(slot_reading(me, item).1.to_string())),
        };
        if let Some(content) = content {
            set_text(&mut text, content);
        }
        let usable = slot_reading(me, item).2;
        let tint = match kind {
            SlotText::Key(_) if is_selected(&helm, item) => TEXT,
            SlotText::Count(_) | SlotText::State(_) if !usable => BAD,
            SlotText::Interceptors if me.interceptors > 0 => FRIEND,
            SlotText::Count(_) => TEXT,
            SlotText::Interceptors | SlotText::Key(_) | SlotText::State(_) => DIM,
        };
        color.set_if_neq(TextColor(tint));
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

fn spawn_target(side: &mut ChildSpawnerCommands, f: &Style, telescope: &TelescopeImage, me: &Ship) {
    side.spawn((TelescopePanel, panel(Node::default())))
        .with_children(|column| {
            column.spawn(photo(
                telescope.0.clone(),
                SIDE_INNER,
                SIDE_INNER * TELESCOPE_SIZE.y as f32 / TELESCOPE_SIZE.x as f32,
            ));
            column.spawn(row(8.0)).with_children(|name| {
                name.spawn((f.bold("", 18.0, FOE), Readout::Target));
                name.spawn((f.text("", 18.0, DIM), Readout::TargetClass));
            });
            column
                .spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Baseline,
                    ..row(0.0)
                })
                .with_children(|line| {
                    line.spawn((f.title("", 26.0, TEXT), Readout::Distance));
                    line.spawn((f.bold("", 18.0, DIM), Readout::Closing));
                });
            gauge(column, f, Glyph::Sensors, "Rastreio", Gauge::Track);
            column.spawn(row(8.0)).with_children(|line| {
                line.spawn(f.key("H"));
                line.spawn(f.glyph(Glyph::Operations, 15.0, DIM));
                line.spawn((f.text("", 18.0, TEXT), Readout::Aim));
            });
            for part in 0..BROKEN {
                column.spawn((
                    BrokenPart(part),
                    Node {
                        display: Display::None,
                        ..row(8.0)
                    },
                    children![
                        (f.glyph(Glyph::Fire, 15.0, WARN), BrokenMark(part)),
                        (f.text("", 18.0, WARN), BrokenName(part))
                    ],
                ));
            }
            super::reach::spawn_band(column, f, me.missile());
        });
}

const EVERY_KEY: [(&str, &[(&str, &str)]); 4] = [
    (
        "Pilotar",
        &[
            ("W", "virar para onde você olha e acelerar"),
            ("W W", "manter o motor ligado nesse rumo"),
            ("S", "acelerar para trás"),
            ("X", "parar"),
            ("Shift Z", "mais ou menos potência"),
            ("A D Espaço Ctrl", "propulsores laterais"),
            ("C", "olhar sem mudar o rumo; sem nave, câmera livre"),
            ("E", "ir até o que está na mira"),
            ("Y", "igualar velocidade com o alvo"),
            ("J", "recuar da batalha"),
        ],
    ),
    (
        "Atirar",
        &[
            ("1 2 3", "railgun, canhões, mísseis"),
            ("4", "arma especial da nave"),
            ("1 1", "trocar a munição; 3 3 troca o míssil"),
            ("Clique", "atirar"),
            ("G", "lançar mísseis direto"),
            ("8", "voo do míssil: direto, leque ou silencioso"),
            ("F", "manter o nariz na solução de tiro"),
            ("H", "sistema do alvo a atingir"),
            ("R", "modo dos canhões automáticos"),
            ("V", "soltar iscas"),
            ("T", "próximo alvo"),
            ("Tab", "alvo na mira"),
            ("Botão direito", "mira telescópica"),
        ],
    ),
    (
        "Cuidar da nave",
        &[
            ("N", "avarias: o que consertar primeiro"),
            ("L", "radiadores"),
            ("K", "ar da cabine"),
            ("B", "ejetar o reator em falha"),
            ("I", "energia: igual, motor, armas ou defesa"),
            ("7", "segure para usar a baia de serviço"),
        ],
    ),
    (
        "Comandar",
        &[
            ("M", "mapa"),
            ("F5 a F8", "ordens à esquadra"),
            ("F2 F3", "formação e distância da esquadra"),
            ("F4", "ordem para todas ou para uma nave"),
            ("5", "esquadrilha Alfa ou Bravo"),
            ("6", "um caça de cada vez"),
            ("Clique", "com 5 ou 6: atacar ou proteger quem está na mira"),
            ("U", "recolher a esquadrilha ou o caça"),
            ("O", "ver a batalha pelo caça"),
            ("Q", "pausa tática"),
            (", e .", "velocidade do tempo"),
            ("P", "piloto automático"),
            ("Esc", "fechar o que está aberto, ou menu"),
        ],
    ),
];

fn spawn_key_lines(
    column: &mut ChildSpawnerCommands,
    f: &Style,
    keys: &[(&str, &str)],
    width: f32,
) {
    for (key, action) in keys {
        column.spawn(row(11.0)).with_children(|line| {
            line.spawn(Node {
                width: px(width),
                justify_content: JustifyContent::FlexEnd,
                ..default()
            })
            .with_child(f.key(key));
            line.spawn(f.text(action, 18.0, TEXT));
        });
    }
}

/// Where to find the keys once their list is closed.
fn spawn_key_hint(root: &mut ChildSpawnerCommands, f: &Style) {
    root.spawn((
        HelpPanel::Hint,
        Node {
            position_type: PositionType::Absolute,
            right: px(RIM + SIDE + 8.0),
            top: px(RIM),
            padding: UiRect::axes(px(8), px(3)),
            ..row(8.0)
        },
        BackgroundColor(PLATE),
        children![f.key("F1"), f.text("teclas", 18.0, DIM)],
    ));
}

fn spawn_every_key(root: &mut ChildSpawnerCommands, f: &Style) {
    root.spawn((
        HelpPanel::Every,
        Visibility::Hidden,
        GlobalZIndex(5),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            top: percent(7),
            justify_content: JustifyContent::Center,
            ..default()
        },
    ))
    .with_children(|center| {
        center
            .spawn((
                Node {
                    padding: UiRect::all(px(30)),
                    column_gap: px(40),
                    ..default()
                },
                BackgroundColor(PLATE.with_alpha(0.96)),
            ))
            .with_children(|board| {
                for half in EVERY_KEY.chunks(2) {
                    board.spawn(column(8.0)).with_children(|column| {
                        for (title, keys) in half {
                            column.spawn((
                                Node {
                                    margin: UiRect::top(px(10)),
                                    ..default()
                                },
                                children![f.bold(title, 24.0, TEXT)],
                            ));
                            spawn_key_lines(column, f, keys, 112.0);
                        }
                    });
                }
            });
    });
}

fn spawn_notice(root: &mut ChildSpawnerCommands, f: &Style) {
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
        column.spawn((f.title("", 84.0, TEXT), Readout::Verdict));
    });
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
    style: Res<Style>,
    mut log: ResMut<Log>,
    mut lines: Query<(&LogLine, &mut Node, &mut BackgroundColor)>,
    mut marks: Query<(&LogMark, &mut ImageNode)>,
    mut texts: Query<(&LogText, &mut Text, &mut TextColor)>,
) {
    /// Seconds a line stays, the last of them fading.
    const STAY: f32 = 12.0;
    for event in &game.events {
        let subject = game.subject();
        let mine = concerns(Some(subject.id), subject.pos, event);
        if !mine && is_noise(&game, event) {
            continue;
        }
        if let Some((text, color)) = describe(&game, event, mine) {
            log.add(mark(&game, event), text, color);
        }
    }
    for note in &mut log.0 {
        note.age += time.delta_secs();
    }
    log.0.retain(|note| note.age < STAY);
    let fade = |note: &Note| (STAY - note.age).clamp(0.0, 1.0);
    for (line, mut node, mut fill) in &mut lines {
        let note = log.0.get(line.0);
        let display = if note.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        let alpha = note.map_or(0.0, |note| fade(note) * PLATE.alpha());
        fill.set_if_neq(BackgroundColor(PLATE.with_alpha(alpha)));
    }
    for (line, mut image) in &mut marks {
        if let Some(note) = log.0.get(line.0) {
            let (glyph, color) = (
                style.glyph_image(note.glyph),
                note.color.with_alpha(fade(note)),
            );
            if image.image != glyph || image.color != color {
                (image.image, image.color) = (glyph, color);
            }
        }
    }
    for (line, mut text, mut color) in &mut texts {
        if let Some(note) = log.0.get(line.0) {
            let content = if note.times > 1 {
                format!("{} ×{}", note.text, note.times)
            } else {
                note.text.clone()
            };
            set_text(&mut text, content);
            color.set_if_neq(TextColor(note.color.with_alpha(fade(note))));
        }
    }
}

/// Pictogram of an event on the log.
fn mark(game: &Game, event: &Event) -> Glyph {
    match event {
        Event::ModuleDamaged { ship, module, .. } | Event::ModuleRepaired { ship, module, .. } => {
            of_module(game.battle.ship(*ship).spec.modules[*module].kind)
        }
        Event::CrewHurt { health, .. } if *health == Health::Dead => Glyph::Skull,
        Event::CrewHurt { .. } | Event::HelmRelieved { .. } => Glyph::Crew,
        Event::CoreBreaching { .. } | Event::CoreEjected { .. } => Glyph::Reactor,
        Event::TorpedoLaunched { .. } | Event::TorpedoKilled { .. } => Glyph::Missiles,
        Event::Collision { .. } | Event::RockHit { .. } => Glyph::Rock,
        Event::Defeated { .. } | Event::ShipDestroyed { .. } => Glyph::Skull,
        Event::Reinforcements { .. } => Glyph::Follow,
        Event::Wave { .. } => Glyph::Survival,
        Event::DecoyDropped { .. } | Event::InterceptorLaunched { .. } => Glyph::Decoy,
        Event::RailFired { .. } => Glyph::Railgun,
        Event::SpecialFired { .. } => Glyph::Special,
        Event::CraftLaunched { .. } | Event::CraftLanded { .. } => Glyph::Craft,
        Event::FireStarted { .. }
        | Event::Detonation { .. }
        | Event::Lance { .. }
        | Event::Impact { .. } => Glyph::Fire,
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

/// Large message in the middle of the screen.
fn notice(game: &Game) -> &'static str {
    let me = game.me();
    if game.replay {
        return "";
    }
    if let Some(verdict) = game.verdict {
        return match verdict {
            _ if game.mode == Mode::Survival => "Fim da linha",
            Verdict::Won(team) if team == me.team => "Vitória",
            Verdict::Won(_) => "Derrota",
            Verdict::Draw | Verdict::Ongoing => "Ninguém restou",
        };
    }
    if !game.is_out() {
        ""
    } else if me.withdrawn {
        "Você deixou a batalha"
    } else if me.destroyed {
        "Nave perdida"
    } else {
        "Nave fora de combate"
    }
}

/// What somebody without a ship can still do.
fn spectating(game: &Game, helm: &Helm) -> String {
    let leave = if game.replay {
        "     {,} e {.}: velocidade do tempo"
    } else if game.online {
        ""
    } else {
        "     Enter: encerrar"
    };
    if let Some(drone) = helm.drone {
        return format!(
            "Câmera livre a {}     W A S D: voar     Roda: velocidade     C: voltar à nave{leave}",
            speed(drone.pace)
        );
    }
    let name = &game.watched().name;
    let verb = if game.replay {
        "Revendo com"
    } else {
        "Acompanhando"
    };
    format!("{verb} {name}     Tab: outra nave     C: câmera livre{leave}")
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
                .filter(|ship| ship.is_foe_of(me.team) && ship.holds_field())
                .count();
            match foes {
                0 => String::new(),
                1 => "Falta 1 nave inimiga".into(),
                _ => format!("Faltam {foes} naves inimigas"),
            }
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
                "Proteja o comboio: {}, {safe}/{} cargueiros",
                left(*until),
                wards.len()
            )
        }
        Objective::Practice => String::new(),
        Objective::Spare(bystander) => format!(
            "Vença sem acertar a nave de passageiros {}",
            battle.ship(*bystander).name
        ),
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

/// Shows the orders while there is somebody to follow them, with the standing one lit.
fn update_orders(
    game: Res<Game>,
    helm: Res<Helm>,
    mut bar: Single<&mut Node, With<OrderBar>>,
    mut plates: Query<(&OrderPlate, &mut BackgroundColor)>,
    mut inks: Query<(&OrderInk, &mut TextColor)>,
    mut words: Query<(&OrderWord, &mut Text)>,
) {
    let me = game.me();
    let led = !game.is_out()
        && game.battle.ships.iter().any(|ship| {
            ship.team == me.team
                && ship.id != me.id
                && ship.holds_field()
                && !ship.spec.is_civilian()
        });
    let display = if led { Display::Flex } else { Display::None };
    if bar.display != display {
        bar.display = display;
    }
    let told = helm.wing.standing();
    let standing = match told.order {
        Order::Free | Order::Transit(_) => 0,
        Order::Focus(_) => 1,
        Order::Cover(_) => 2,
        Order::Withdraw => 3,
    };
    for (which, mut text) in &mut words {
        let content = match which {
            OrderWord::To => helm.wing.to.map_or("toda a esquadra".into(), |id| {
                game.battle.ship(id).name.clone()
            }),
            OrderWord::Stance => told.stance.name().into(),
            OrderWord::Shape => told.shape.name().into(),
        };
        set_text(&mut text, content);
    }
    for (plate, mut fill) in &mut plates {
        fill.set_if_neq(BackgroundColor(if plate.0 == standing {
            TEXT
        } else {
            PLATE
        }));
    }
    for (ink, mut color) in &mut inks {
        color.set_if_neq(TextColor(if ink.0 == standing { INK } else { TEXT }));
    }
}

/// Parts of the target that no longer work.
fn update_target(
    game: Res<Game>,
    style: Res<Style>,
    mut lines: Query<(&BrokenPart, &mut Node)>,
    mut marks: Query<(&BrokenMark, &mut ImageNode)>,
    mut names: Query<(&BrokenName, &mut Text)>,
) {
    let mut broken: Vec<ModuleKind> = Vec::new();
    let told = |id: &ShipId| game.track(*id).known == Known::Name;
    if let Some(target) = game.target.filter(told).map(|id| game.battle.ship(id)) {
        for (module, spec) in target.modules.iter().zip(&target.spec.modules) {
            let out = matches!(
                module.state(),
                ModuleState::Critical | ModuleState::Destroyed
            );
            if out && !broken.contains(&spec.kind) {
                broken.push(spec.kind);
            }
        }
    }
    for (line, mut node) in &mut lines {
        let display = if line.0 < broken.len() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    for (line, mut image) in &mut marks {
        if let Some(kind) = broken.get(line.0) {
            let glyph = style.glyph_image(of_module(*kind));
            if image.image != glyph {
                image.image = glyph;
            }
        }
    }
    for (line, mut text) in &mut names {
        if let Some(kind) = broken.get(line.0) {
            let rest = broken.len() - BROKEN.min(broken.len());
            let more = if line.0 + 1 == BROKEN && rest > 0 {
                format!(" e mais {rest}")
            } else {
                String::new()
            };
            set_text(&mut text, format!("{}{more}", kind.name()));
        }
    }
}

fn describe(game: &Game, event: &Event, mine: bool) -> Option<(String, Color)> {
    let who = |ship: &ShipId| {
        let ship = game.battle.ship(*ship);
        if mine {
            String::new()
        } else {
            format!("{}: ", game.call(ship.id))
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
            let name = game.call(*ship);
            let reason = match cause {
                Loss::Magazine => "paiol detonou",
                Loss::Reactor => "reator explodiu",
                Loss::Collision => "colisão",
                Loss::Cargo => "carga explodiu",
            };
            (format!("{name} destruída: {reason}"), TEXT)
        }
        Event::TorpedoLaunched { ship, target } => {
            if *target == game.player {
                let shooter = game.call(*ship);
                (format!("{shooter} lançou míssil contra nós"), WARN)
            } else {
                return None;
            }
        }
        Event::Collision { speed, .. } if mine => (format!("Colisão a {speed:.0} m/s"), BAD),
        Event::Defeated { ship, fate, .. } => {
            let name = game.call(*ship);
            let text = match fate {
                Fate::CrewLost => format!("{name}: ninguém responde a bordo"),
                Fate::Disabled => format!("{name} à deriva"),
                Fate::Withdrew => format!("{name} escapou"),
                // The explosion already has its own line.
                Fate::ReactorExploded
                | Fate::MagazineExploded
                | Fate::CargoExploded
                | Fate::Collision => return None,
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
        Event::Lance { .. } => ("Ogiva dirigida detonada".into(), WARN),
        Event::ModuleRepaired { .. }
        | Event::CrewHurt { .. }
        | Event::HelmRelieved { .. }
        | Event::FireStarted { .. }
        | Event::RailFired { .. }
        | Event::SpecialFired { .. }
        | Event::CraftLaunched { .. }
        | Event::CraftLanded { .. }
        | Event::TorpedoKilled { .. }
        | Event::Detonation { .. }
        | Event::DecoyDropped { .. }
        | Event::InterceptorLaunched { .. }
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
    time: Res<Time>,
    mut lost_for: Local<f32>,
    mut texts: Query<(&Readout, &mut Text, &mut TextColor)>,
    mut frames: Query<(&Framed, &mut Node, &mut BackgroundColor)>,
) {
    let me = game.me();
    let (warning, urgency) = if game.is_out() {
        (String::new(), WARN)
    } else {
        alert(
            me,
            &game.battle.inbound(game.player),
            game.battle.clarity(me),
        )
    };
    // The news of the loss makes room for the battle that goes on.
    *lost_for = if game.is_out() && game.verdict.is_none() {
        *lost_for + time.delta_secs()
    } else {
        0.0
    };
    let mut empty: Vec<Readout> = Vec::new();
    for (readout, mut text, mut color) in &mut texts {
        let content = if *readout == Readout::Verdict && *lost_for > 4.0 {
            String::new()
        } else {
            read(*readout, &game, &helm, &chart, &online, &warning)
        };
        if content.is_empty() {
            empty.push(*readout);
        }
        if *readout == Readout::Target {
            let ours = game
                .target
                .is_some_and(|id| game.battle.ship(id).team == me.team);
            color.set_if_neq(TextColor(if ours { FRIEND } else { FOE }));
        }
        set_text(&mut text, content);
    }
    for (frame, mut node, mut fill) in &mut frames {
        let display = if empty.contains(&frame.0) {
            Display::None
        } else {
            Display::Flex
        };
        if node.display != display {
            node.display = display;
        }
        if frame.0 == Readout::Alert {
            fill.set_if_neq(BackgroundColor(urgency));
        }
    }
}

fn read(
    readout: Readout,
    game: &Game,
    helm: &Helm,
    chart: &Chart,
    online: &Online,
    warning: &str,
) -> String {
    let me = game.me();
    let target = game.target.map(|id| game.battle.ship(id));
    let about = |tell: &dyn Fn(&Ship) -> String| target.map_or(String::new(), tell);
    match readout {
        Readout::Alert => warning.to_string(),
        Readout::Speed => speed(me.vel.length()),
        Readout::Relative => {
            about(&|target| format!("alvo {}", speed((me.vel - target.vel).length())))
        }
        Readout::Load => format!("{:.1} g", me.acc.length() / G).replace('.', ","),
        Readout::Throttle => format!("{:.0}%", helm.throttle * 100.0),
        Readout::Assist => assistance(game, helm),
        Readout::Paused if game.hold.others => online.waiting().into(),
        Readout::Paused if game.hold.away && !game.online => {
            "Pausado: clique na janela para voltar".into()
        }
        Readout::Paused if game.hold.loading => "Preparando as naves".into(),
        Readout::Paused if game.hold.tactical && !chart.open && !game.online => {
            say("Pausa tática. {Q} continua")
        }
        Readout::ChartHint if chart.open => say(
            "Arraste: destino e altura     Botão direito: girar     {Q}: soltar o tempo     {M}: fechar",
        ),
        Readout::Target => about(&|target| game.call(target.id)),
        Readout::TargetClass => about(&|target| {
            if game.track(target.id).known == Known::Contact {
                "classe desconhecida".into()
            } else {
                target.spec.name.to_string()
            }
        }),
        Readout::Distance => about(&|target| {
            let quality = game.track(target.id).quality;
            range_of((target.pos - me.pos).length(), quality)
        }),
        Readout::Closing => about(&|target| {
            let offset = target.pos - me.pos;
            let closing = (me.vel - target.vel).dot(offset) / offset.length().max(1.0);
            if closing < 0.0 {
                format!("afasta {}", speed(-closing))
            } else {
                format!("aproxima {}", speed(closing))
            }
        }),
        Readout::Aim => me
            .controls
            .aim_part
            .map_or("Centro da nave", ModuleKind::name)
            .to_string(),
        Readout::Verdict => notice(game).into(),
        Readout::Objective => objective(&game.battle, me),
        // Online, the rate only keeps both computers in step.
        Readout::Rate if !game.online && (game.rate - 1.0).abs() > 0.01 => {
            format!("Tempo {}×", game.rate).replace('.', ",")
        }
        Readout::Paused | Readout::ChartHint | Readout::Rate => String::new(),
    }
}

/// What the flight computer is doing on its own.
fn assistance(game: &Game, helm: &Helm) -> String {
    let me = game.me();
    if game.is_out() {
        return spectating(game, helm);
    }
    if game.demo {
        return "Piloto automático".into();
    }
    if me.controls.retreat {
        return say("Recuando: abra distância de todos os inimigos ({J} cancela)");
    }
    match helm.assist {
        _ if game.is_aside() => format!(
            "Vendo por {}. {} volta para a nave",
            game.watched().name,
            relabel("O")
        ),
        _ if helm.is_free() => say("Câmera livre: solte {C} para voltar"),
        _ if helm.cruise => say("Mantendo o rumo: {X} freia, {W} muda o rumo"),
        Assist::None => String::new(),
        Assist::Track => "Nariz na solução de tiro".into(),
        Assist::Match => "Igualando velocidade com o alvo".into(),
        Assist::Stop if me.vel.length() < AT_REST * 2.0 => "Parada".into(),
        Assist::Stop => format!("Freando: para em {}", distance(stopping_distance(me))),
        Assist::Travel(goal) => {
            let (left, time) = trip(me.pos, me.vel, goal);
            let time = time.map_or(String::new(), |t| format!(", {t:.0} s"));
            format!("Indo ao ponto marcado: {}{time}", distance(left))
        }
    }
}

fn alert(me: &Ship, threats: &[(usize, f64)], clarity: f64) -> (String, Color) {
    if me.destroyed {
        return (String::new(), BAD);
    }
    match me.core {
        Core::Breaching(left) => {
            return (
                format!(
                    "Reator em falha: {left:.0} s. Segure {} para ejetar",
                    relabel("B")
                ),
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
    if clarity < 0.6 {
        return ("Sensores sob interferência".into(), WARN);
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

fn update_gauges(
    game: Res<Game>,
    helm: Res<Helm>,
    mut gauges: Query<(&Gauge, &mut Node, &mut BackgroundColor)>,
    mut numbers: Query<(&GaugeText, &mut Text)>,
) {
    let me = game.me();
    let track = game.target.map_or(0.0, |id| game.track(id).quality);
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
            Gauge::Track => {
                let tint = if track < 0.35 {
                    BAD
                } else if track < 0.7 {
                    WARN
                } else {
                    GOOD
                };
                (track, tint)
            }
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
    for (number, mut text) in &mut numbers {
        let share = |value: f64| format!("{:.0}%", value.clamp(0.0, 1.0) * 100.0);
        let content = match number.0 {
            Gauge::Heat => share(me.heat),
            Gauge::Track => share(track),
            Gauge::DeltaV => format!("{:.1} km/s", me.delta_v / 1000.0).replace('.', ","),
            Gauge::Strain => share(me.strain),
            Gauge::Pressure => share(me.atmosphere),
            Gauge::Throttle => String::new(),
        };
        set_text(&mut text, content);
    }
}

fn update_panels(
    game: Res<Game>,
    helm: Res<Helm>,
    chart: Res<Chart>,
    board: Res<damage::Board>,
    mut help: Query<(&HelpPanel, &mut Visibility), (Without<TelescopePanel>, Without<HudRoot>)>,
    mut telescope: Single<
        &mut Visibility,
        (With<TelescopePanel>, Without<HelpPanel>, Without<HudRoot>),
    >,
    mut root: Single<&mut Visibility, (With<HudRoot>, Without<HelpPanel>, Without<TelescopePanel>)>,
    mut commanding: Query<&mut Node, With<Commanding>>,
    mut beneath: Query<
        &mut Visibility,
        (
            With<Beneath>,
            Without<HelpPanel>,
            Without<HudRoot>,
            Without<TelescopePanel>,
        ),
    >,
) {
    let display = if game.is_out() {
        Display::None
    } else {
        Display::Flex
    };
    for mut node in &mut commanding {
        if node.display != display {
            node.display = display;
        }
    }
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
    let busy = chart.open || board.open;
    for mut visibility in &mut beneath {
        visibility.set_if_neq(show(!board.open));
    }
    let helped = helm.help && !game.is_out() && !busy;
    for (panel, mut visibility) in &mut help {
        let wanted = match panel {
            HelpPanel::Every => helped,
            HelpPanel::Hint => !helped,
        };
        visibility.set_if_neq(show(wanted));
    }
    telescope.set_if_neq(show(game.target.is_some() && !game.is_out() && !busy));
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
            &mut ImageNode,
            &Children,
        ),
        Without<MarkerLabel>,
    >,
    mut labels: Query<(&mut Text, &mut TextColor, &mut Node, &mut Visibility), With<MarkerLabel>>,
    mut corners: Local<HashMap<Entity, usize>>,
) {
    let (camera, view) = *camera;
    let mut tags: Vec<(Entity, String, Tag)> = Vec::new();
    let mut boxes: Vec<Rect> = Vec::new();
    let me = game.me();
    // Without a ship of our own, distances are from whatever the camera is on.
    let drone = helm.drone.filter(|_| game.is_out());
    let eye = drone.map_or(game.subject().pos, |drone| drone.pos);
    let seat = drone.is_none().then(|| game.subject().id);
    let far = |dir: bevy::math::DVec3| Some(view.translation() + dir.as_vec3() * 5.0e4);
    let hostile: Vec<usize> = {
        let mut list: Vec<usize> = (0..game.battle.torpedoes.len())
            .filter(|&index| {
                let torpedo = &game.battle.torpedoes[index];
                torpedo.team != me.team && !torpedo.model.is_interceptor()
            })
            .collect();
        let range = |index: &usize| game.battle.torpedoes[*index].pos.distance_squared(eye);
        list.sort_by(|a, b| range(a).total_cmp(&range(b)));
        list
    };
    let target = game.target.map(|id| game.battle.ship(id));
    // Only a flight with somebody outside is really after anyone.
    let sorties = [0, 1].map(|flight| {
        let out = game.battle.muster(me.id, usize::from(flight)).out > 0;
        out.then(|| game.battle.errand(me.id, flight))
    });
    let drones = game.battle.decoys.iter();
    let phantoms: Vec<&Decoy> = drones.filter(|decoy| decoy.of.is_some()).collect();
    // Hulks stop mattering a while after they die.
    let others: Vec<&Ship> = game
        .battle
        .ships
        .iter()
        .filter(|ship| Some(ship.id) != seat && ship.is_present())
        .filter(|ship| ship.is_effective() || ship.pos.distance(eye) < 9000.0)
        .collect();
    for (marker, mut node, mut visibility, mut border, mut dashes, children) in &mut markers {
        let mut label = String::new();
        let mut tint = None;
        let mut quality = 1.0;
        let at = match *marker {
            Marker::Nose
            | Marker::Lead
            | Marker::PdcLead
            | Marker::SpecialLead
            | Marker::Prograde
            | Marker::Own
                if game.is_out() =>
            {
                None
            }
            Marker::Nose
            | Marker::Lead
            | Marker::PdcLead
            | Marker::SpecialLead
            | Marker::Prograde
                if chart.open =>
            {
                None
            }
            Marker::Ship(slot) => others.get(slot).map(|ship| {
                let range = ship.pos.distance(eye);
                quality = game.track(ship.id).quality;
                let base = side_color(ship, me.team);
                let selected = game.target == Some(ship.id);
                // A swarm would bury the screen in names.
                let small = ship.berth.is_some();
                let looked = || {
                    let way = game.place(game.position(ship)) - view.translation();
                    view.forward().angle_between(way) < 0.07
                };
                let named = others.len() <= CROWD || looked();
                if selected || !small && named {
                    label = format!("{}\n{}", game.call(ship.id), range_of(range, quality));
                }
                if me.spec.wing > 0 {
                    for (flight, name) in FLIGHTS.into_iter().enumerate() {
                        if sorties[flight] == Some(Sortie::Strike(ship.id)) {
                            label = format!("{label}  {name}");
                        }
                    }
                }
                let side = px(if small { 14.0 } else { 30.0 });
                if node.width != side {
                    (node.width, node.height) = (side, side);
                }
                // Friends fly close together, so on the chart only their names fit.
                if chart.open && ship.team == me.team && !small {
                    label = game.call(ship.id);
                }
                tint = Some(if !ship.is_effective() {
                    DIM.with_alpha(0.5)
                } else if selected || ship.team == me.team {
                    base
                } else {
                    base.with_alpha(0.75 * firmness(quality))
                });
                game.place(game.position(ship))
            }),
            Marker::Phantom(slot) => phantoms.get(slot).map(|drone| {
                let ours = drone.team == me.team;
                if !ours && let Some(ship) = drone.of {
                    // Nothing on the screen may give it away.
                    quality = game.track(ship).quality;
                    let range = range_of(drone.pos.distance(eye), quality);
                    label = format!("{}\n{range}", game.call(ship));
                }
                let base = if ours { FRIEND } else { FOE };
                tint = Some(base.with_alpha(0.75 * firmness(quality)));
                game.place(game.blend(drone.prev_pos, drone.pos))
            }),
            Marker::Torpedo(slot) => hostile.get(slot).map(|&index| {
                let torpedo = &game.battle.torpedoes[index];
                if slot == 0 {
                    label = distance(torpedo.pos.distance(eye));
                }
                game.place(game.blend(torpedo.prev_pos, torpedo.pos))
            }),
            Marker::Nose => far(me.forward()),
            // A special weapon in hand has a mark of its own.
            Marker::Lead if helm.trigger == Trigger::Special => None,
            Marker::Lead => target.and_then(|target| {
                let mount = me.spec.railguns.first()?;
                let (dir, flight) = rail_solution(
                    me,
                    me.to_world(mount.position),
                    target,
                    me.controls.aim_part,
                )?;
                let bears = me.rail_bears(dir);
                label = if bears {
                    format!("{flight:.1} s").replace('.', ",")
                } else {
                    "sem ângulo".into()
                };
                tint = Some(if bears { GOOD } else { DIM });
                far(dir)
            }),
            Marker::SpecialLead => game
                .battle
                .special_solution(me.id)
                .filter(|_| helm.trigger == Trigger::Special)
                .and_then(|firing| {
                    let (words, ink) = if !firing.within {
                        (format!("longe: alcança {}", distance(firing.reach)), WARN)
                    } else if !firing.bears {
                        ("sem ângulo".into(), DIM)
                    } else if firing.flight > 0.0 {
                        (format!("{:.1} s", firing.flight).replace('.', ","), GOOD)
                    } else {
                        (String::new(), GOOD)
                    };
                    label = words;
                    tint = Some(ink);
                    far(firing.dir)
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
            Marker::Phantom(_)
            | Marker::Nose
            | Marker::Lead
            | Marker::PdcLead
            | Marker::SpecialLead
            | Marker::Prograde
            | Marker::Own => false,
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
            let (frame, broken) = if quality < VAGUE {
                (Color::NONE, tint)
            } else {
                (tint, Color::NONE)
            };
            border.set_if_neq(BorderColor::all(frame));
            if dashes.color != broken {
                dashes.color = broken;
            }
        }
        let half = match node.width {
            Val::Px(width) => width / 2.0,
            _ => 0.0,
        };
        node.left = px(spot.x - half);
        node.top = px(spot.y - half);
        if matches!(marker, Marker::Ship(_)) {
            boxes.push(Rect::from_center_half_size(spot, Vec2::splat(half)));
        }
        let Some(child) = children.first().copied() else {
            continue;
        };
        if let (Some(tint), Ok((_, mut color, ..))) = (tint, labels.get_mut(child)) {
            color.set_if_neq(TextColor(tint));
        }
        let leads = matches!(marker, Marker::Lead | Marker::SpecialLead);
        let rank = match *marker {
            Marker::Own => 0,
            Marker::Ship(_) if vital => 1,
            Marker::Lead | Marker::SpecialLead => 2,
            Marker::Torpedo(_) => 3,
            Marker::Ship(_) | Marker::Phantom(_) => 4,
            Marker::Nose | Marker::PdcLead | Marker::Prograde => 5,
        };
        let last = corners.get(&child).copied();
        let tag = Tag::new(&label, spot, half, rank, last.unwrap_or(usize::from(leads)));
        tags.push((child, label, tag));
    }
    let sizes: Vec<Tag> = tags.iter().map(|(.., tag)| *tag).collect();
    let spread = spread_out(&sizes, &boxes);
    for ((child, mut label, tag), place) in tags.into_iter().zip(spread) {
        let Ok((mut text, _, mut node, mut visibility)) = labels.get_mut(child) else {
            continue;
        };
        let Some(Spread { corner, others }) = place else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        corners.insert(child, corner);
        if others > 0 {
            // Neighbours without room for their own names are counted beside this one.
            let end = label.find('\n').unwrap_or(label.len());
            label.insert_str(end, &format!(" +{others}"));
        }
        set_text(&mut text, label);
        // Children are placed from the corner of the box they belong to.
        let at = tag.corner(corner) - tag.at + tag.half;
        let wanted = (px(at.x.round()), px(at.y.round()));
        if (node.left, node.top) != wanted {
            (node.left, node.top) = wanted;
        }
    }
}

/// What is written beside a marker, and the room it takes.
#[derive(Debug, Clone, Copy)]
struct Tag {
    /// Middle of the marker on screen, and half its width.
    at: Vec2,
    half: f32,
    size: Vec2,
    /// The lower ones choose their place first.
    rank: u8,
    /// Corner it was in, tried before the others so names do not jump around.
    liked: usize,
}

/// Where a tag went, and how many neighbours it speaks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Spread {
    corner: usize,
    others: usize,
}

impl Tag {
    const CORNERS: usize = 6;

    fn new(label: &str, at: Vec2, half: f32, rank: u8, liked: usize) -> Self {
        // Close enough for condensed letters of one size.
        let longest = label.lines().map(|line| line.chars().count()).max();
        let size = Vec2::new(
            longest.unwrap_or(0) as f32 * 8.2,
            label.lines().count() as f32 * 22.0,
        );
        Self {
            at,
            half,
            size,
            rank,
            liked,
        }
    }

    /// Top left of the words in one of the places around the marker.
    fn corner(&self, corner: usize) -> Vec2 {
        let (gap, size) = (self.half + 5.0, self.size);
        self.at
            + match corner {
                0 => Vec2::new(gap, -size.y * 0.75),
                1 => Vec2::new(-gap - size.x, -size.y * 0.75),
                2 => Vec2::new(gap, 0.0),
                3 => Vec2::new(-gap - size.x, 0.0),
                4 => Vec2::new(-size.x / 2.0, -gap - size.y),
                _ => Vec2::new(-size.x / 2.0, gap),
            }
    }
}

/// Finds each tag a place where it covers neither another one nor a ship. The ones without
/// room are counted on the neighbour that was in the way.
fn spread_out(tags: &[Tag], boxes: &[Rect]) -> Vec<Option<Spread>> {
    let mut places: Vec<Option<Spread>> = vec![None; tags.len()];
    let mut taken: Vec<(Rect, usize)> = Vec::new();
    let mut order: Vec<usize> = (0..tags.len()).collect();
    order.sort_by_key(|&index| tags[index].rank);
    let clash = |a: &Rect, b: &Rect| !a.intersect(*b).is_empty();
    for index in order {
        let tag = &tags[index];
        if tag.size.x <= 0.0 {
            places[index] = Some(Spread {
                corner: tag.liked,
                others: 0,
            });
            continue;
        }
        let area = |corner: usize| {
            let from = tag.corner(corner);
            Rect::from_corners(from, from + tag.size)
        };
        let choices = std::iter::once(tag.liked).chain(0..Tag::CORNERS);
        let free = choices.clone().find(|&corner| {
            let area = area(corner);
            let own = |ship: &&Rect| ship.center().distance(tag.at) > 1.0;
            !taken.iter().any(|(other, _)| clash(&area, other))
                && !boxes.iter().filter(own).any(|ship| clash(&area, ship))
        });
        // Covering part of a ship is better than leaving the target without a name.
        let free = free.or_else(|| {
            (tag.rank < 4).then(|| {
                choices.clone().find(|&corner| {
                    let area = area(corner);
                    !taken.iter().any(|(other, _)| clash(&area, other))
                })
            })?
        });
        if let Some(corner) = free {
            taken.push((area(corner), index));
            places[index] = Some(Spread { corner, others: 0 });
        } else if tag.rank == 4 {
            let host = taken
                .iter()
                .filter(|(_, other)| matches!(tags[*other].rank, 1 | 4))
                .min_by(|a, b| {
                    let gap = |other: usize| tags[other].at.distance_squared(tag.at);
                    gap(a.1).total_cmp(&gap(b.1))
                });
            if let Some(host) = host.and_then(|(_, other)| places[*other].as_mut()) {
                host.others += 1;
            }
        }
    }
    places
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ship_barely_seen_is_drawn_as_a_guess() {
        assert_eq!(range_of(14_320.0, 0.2), "~14 km");
        assert_eq!(range_of(300.0, 0.0), "~1 km");
        assert_eq!(range_of(14_320.0, VAGUE), "14,3 km");
        assert!(firmness(0.0) < firmness(0.5) && firmness(0.5) < firmness(PLAIN));
        assert!((firmness(1.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn names_never_cover_each_other() {
        let spots = [
            (500.0, 300.0),
            (512.0, 306.0),
            (560.0, 296.0),
            (498.0, 330.0),
        ];
        let tags: Vec<Tag> = spots
            .iter()
            .map(|&(x, y)| Tag::new("NDV Supremacia\n7,1 km", Vec2::new(x, y), 15.0, 4, 0))
            .collect();
        let places = spread_out(&tags, &[]);
        let areas: Vec<Rect> = tags
            .iter()
            .zip(&places)
            .filter_map(|(tag, place)| {
                let from = tag.corner((*place)?.corner);
                Some(Rect::from_corners(from, from + tag.size))
            })
            .collect();
        for (index, one) in areas.iter().enumerate() {
            for other in &areas[index + 1..] {
                assert!(one.intersect(*other).is_empty(), "{one:?} and {other:?}");
            }
        }
        assert!(areas.len() >= 2);
    }

    #[test]
    fn whoever_has_no_room_is_counted_beside_a_neighbour() {
        // A dozen ships on the same spot: only so many names fit around it.
        let tag = Tag::new(
            "NDV Disciplina\n7,5 km",
            Vec2::new(500.0, 300.0),
            15.0,
            4,
            0,
        );
        let places = spread_out(&[tag; 12], &[]);
        let shown = places.iter().flatten().count();
        let counted: usize = places.iter().flatten().map(|place| place.others).sum();
        assert!((2..12).contains(&shown));
        assert_eq!(shown + counted, 12);
    }

    #[test]
    fn the_target_keeps_its_name_in_a_crowd() {
        let at = Vec2::new(500.0, 300.0);
        let mut tags = vec![Tag::new("NDV Mandato\n7,5 km", at, 15.0, 4, 0); 12];
        tags[11].rank = 1;
        let crowd = vec![Rect::from_center_half_size(at + 20.0, Vec2::splat(200.0)); 2];
        assert!(spread_out(&tags, &crowd)[11].is_some());
    }

    #[test]
    fn the_log_counts_what_repeats_instead_of_listing_it() {
        let mut log = Log::default();
        for _ in 0..3 {
            log.add(Glyph::Fire, "Sensores danificados".into(), WARN);
        }
        assert_eq!(log.0.len(), 1);
        assert_eq!(log.0[0].times, 3);
        for line in 0..9 {
            log.add(Glyph::Fire, format!("{line}"), WARN);
        }
        assert_eq!(log.0.len(), LOG_LINES);
        assert_eq!(log.0[LOG_LINES - 1].text, "8");
    }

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
