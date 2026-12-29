//! The sheet of metal along the bottom of a battle: the radar and our own ship on the left,
//! the target on the right, and between them the speed, the weapons and the switches. The
//! ship in the world stays in the bay cut out of its middle.

use super::camera::{Hand, Helm, TELESCOPE_SIZE, TelescopeImage, Trigger, has};
use super::chronicle::weight;
use super::game::{Game, Mode, Screen, step_battle};
use super::glyphs::Glyph;
use super::keys::say;
use super::plan::{self, Layout, Looks, Trace};
use super::portraits::close_up;
use super::sheet::thousands;
use super::ui::{
    BAD, CONSOLE, DIM, FOE, FRIEND, INK, Style, TEXT, TRACK, WARN, column, photo, row, set_text,
    side_color, speed,
};
use crate::sim::arms::Special;
use crate::sim::fit::Bay;
use crate::sim::fuel::Fuel;
use crate::sim::math::G;
use crate::sim::ordnance::Course;
use crate::sim::sense::Known;
use crate::sim::ship::{ModuleState, PdcMode, Power, SINK_ROOM, Ship};
use crate::sim::spec::{ModuleKind, ShipClass};
use crate::sim::stores::Store;
use crate::sim::{Event, ShipId};
use bevy::prelude::*;

/// Panels that only make sense with a ship to command, and the ones for who has none.
#[derive(Component)]
pub struct Commanding;

#[derive(Component)]
struct Watching;

/// Everything on the right side: it needs a target.
#[derive(Component)]
struct Targeting;

/// Whether everything on screen says its name: while Alt is held, and during a lesson.
#[derive(Resource, Default, PartialEq)]
pub struct Names(pub bool);

/// Name of something on screen, seen only when asked for.
#[derive(Component)]
pub struct NameTag;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Reading {
    Name,
    Speed,
    Load,
    Target,
    /// Class of the target.
    About,
    Crew,
    Watched,
    Leave,
    Camera,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Gauge {
    Heat,
    DeltaV,
    Throttle,
}

/// Number beside a gauge.
#[derive(Component)]
struct GaugeText(Gauge);

/// Hands left, with a mark at the fewest that can run the ship.
#[derive(Component)]
struct CrewBar;

const CREW_BAR: f32 = 44.0;

#[derive(Component)]
struct SideFlag(Side);

#[derive(Component)]
struct Telescope;

/// Ship on one side of the console: ours, or whoever we follow, and the target.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Ours,
    Theirs,
}

impl Side {
    /// Size of its plan, and of the parts bolted outside.
    fn sheet(self) -> (Vec2, f32) {
        match self {
            Self::Ours => (Vec2::new(304.0, 120.0), 14.0),
            Self::Theirs => (Vec2::new(242.0, 120.0), 13.0),
        }
    }
}

/// Holds the plan of a ship, drawn again when another one takes its place.
#[derive(Component)]
struct PlanFrame {
    side: Side,
    shown: Option<Shown>,
}

struct Shown {
    ship: ShipId,
    /// Nothing is known but that something is there.
    blind: bool,
    layout: Layout,
    plan: Option<Entity>,
}

/// What the center of the console holds, in order.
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

/// Plate of one weapon or switch.
#[derive(Component)]
struct Slot(Item);

/// Bright edge of the weapon in hand.
#[derive(Component)]
struct SlotEdge(Item);

/// Picture of a weapon, and how tall it is for its width.
#[derive(Component)]
struct SlotImage(Item, f32);

/// Small picture of how a weapon is set: the slug, the mode of the cannons, the course.
#[derive(Component)]
struct SlotSetting(Item);

#[derive(Component, Clone, Copy)]
enum SlotText {
    Key(Item),
    /// Interceptors ready to leave by themselves.
    Interceptors,
    /// Which craft listen.
    Hand,
    Count(Item),
}

/// Line that fills as the weapon reloads.
#[derive(Component)]
struct SlotLoad(Item);

/// One lamp per gun, turret or tube.
#[derive(Component)]
struct SlotLamp(Item, usize);

/// One dot for each kind of munition in a slot.
#[derive(Component)]
struct SlotLot(Item, usize);

pub struct ConsolePlugin;

impl Plugin for ConsolePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Names>().add_systems(
            Update,
            (
                (name_things, show_names).chain(),
                (draw_plans, trace_hits).chain(),
                update_readings,
                update_people,
                update_gauges,
                (open_slot, update_slots, update_switches),
                update_panels,
                aim_picture,
            )
                .after(step_battle)
                .run_if(in_state(Screen::Battle)),
        );
    }
}

fn at(left: f32, top: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(left),
        top: px(top),
        ..default()
    }
}

fn sized(left: f32, top: f32, width: f32, height: f32) -> Node {
    Node {
        width: px(width),
        height: px(height),
        ..at(left, top)
    }
}

/// Name over something, hidden until somebody asks. `{V}` becomes the key in use.
pub fn tag(f: &Style, left: f32, top: f32, words: &str) -> impl Bundle + use<> {
    (
        NameTag,
        Visibility::Hidden,
        GlobalZIndex(3),
        Node {
            padding: UiRect::axes(px(8), px(2)),
            ..at(left, top)
        },
        BackgroundColor(TEXT),
        Pickable::IGNORE,
        children![f.bold(&say(words), 18.0, INK)],
    )
}

/// Half of the bay at its bottom, where the center of the console fits.
const HALF: f32 = 336.0;
/// Side wings, from the edge of the screen to the bay.
const WING: f32 = 566.0;

pub fn spawn(root: &mut ChildSpawnerCommands, f: &Style, telescope: &TelescopeImage, me: &Ship) {
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            bottom: px(0),
            height: px(CONSOLE),
            ..default()
        },
        f.console(),
        Pickable::IGNORE,
    ))
    .with_children(|sheet| {
        sheet
            .spawn(sized(0.0, 0.0, WING, CONSOLE))
            .with_children(|wing| spawn_ours(wing, f, me));
        sheet
            .spawn(Node {
                position_type: PositionType::Absolute,
                left: percent(50),
                margin: UiRect::left(px(-HALF)),
                width: px(2.0 * HALF),
                height: percent(100),
                ..default()
            })
            .with_children(|middle| {
                spawn_center(middle, f, me);
                spawn_watching(middle, f);
            });
        sheet
            .spawn((
                Targeting,
                Visibility::Hidden,
                Node {
                    position_type: PositionType::Absolute,
                    right: px(0),
                    width: px(WING),
                    height: percent(100),
                    ..default()
                },
            ))
            .with_children(|wing| spawn_theirs(wing, f, telescope));
    });
}

fn well(f: &Style, node: Node) -> impl Bundle + use<> {
    (node, BackgroundColor(f.livery.deep))
}

fn spawn_ours(wing: &mut ChildSpawnerCommands, f: &Style, me: &Ship) {
    super::radar::spawn(wing, f, Vec2::new(20.0, 28.0));
    wing.spawn((f.flag(me.spec.faction, 28.0), SideFlag(Side::Ours)))
        .insert(sized(212.0, 11.0, 28.0, 18.7));
    wing.spawn((f.bold("", 21.0, TEXT), Reading::Name))
        .insert(at(248.0, 7.0));
    wing.spawn((
        Commanding,
        Node {
            position_type: PositionType::Absolute,
            right: px(WING - 524.0),
            top: px(12),
            ..row(0.0)
        },
    ))
    .with_children(|people| {
        people.spawn(f.glyph(Glyph::Crew, 18.0, DIM));
        people
            .spawn((
                Node {
                    width: px(CREW_BAR),
                    height: px(6),
                    margin: UiRect::horizontal(px(7)),
                    ..default()
                },
                BackgroundColor(f.livery.lift),
            ))
            .with_children(|bar| {
                bar.spawn((
                    CrewBar,
                    sized(0.0, 0.0, CREW_BAR, 6.0),
                    BackgroundColor(TEXT),
                ));
                // Below this mark nobody can run the ship.
                let least = me.spec.skeleton as f32 / me.spec.complement().max(1) as f32;
                bar.spawn((
                    sized(least * CREW_BAR - 1.0, -3.0, 2.0, 12.0),
                    BackgroundColor(BAD),
                ));
            });
        people.spawn((f.bold("", 19.0, TEXT), Reading::Crew));
    });
    wing.spawn(well(f, sized(212.0, 38.0, 312.0, 126.0)))
        .with_children(|well| {
            well.spawn((
                PlanFrame {
                    side: Side::Ours,
                    shown: None,
                },
                at(4.0, 3.0),
            ));
        });
    gauge(wing, f, 212.0, Glyph::Heat, Gauge::Heat);
    gauge(wing, f, 378.0, Glyph::Fuel, Gauge::DeltaV);
    wing.spawn(tag(f, 78.0, 4.0, "{M} Mapa"));
    wing.spawn(tag(f, 216.0, 134.0, "{N} Avarias"));
    wing.spawn(tag(f, 208.0, 206.0, "Calor"));
    wing.spawn(tag(f, 374.0, 206.0, "Propelente"));
}

/// Pictogram and number over a thin bar.
fn gauge(wing: &mut ChildSpawnerCommands, f: &Style, left: f32, glyph: Glyph, kind: Gauge) {
    const WIDTH: f32 = 146.0;
    wing.spawn((Commanding, sized(left, 176.0, WIDTH, 30.0)))
        .with_children(|cell| {
            cell.spawn(f.glyph(glyph, 20.0, f.livery.soft));
            cell.spawn(Node {
                position_type: PositionType::Absolute,
                right: px(0),
                top: px(-8),
                ..default()
            })
            .with_child((f.bold("", 19.0, TEXT), GaugeText(kind)));
            cell.spawn((
                sized(28.0, 17.0, WIDTH - 28.0, 4.0),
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

fn spawn_theirs(wing: &mut ChildSpawnerCommands, f: &Style, telescope: &TelescopeImage) {
    wing.spawn((
        f.flag(crate::sim::spec::Faction::Earth, 28.0),
        SideFlag(Side::Theirs),
    ))
    .insert(sized(42.0, 11.0, 28.0, 18.7));
    wing.spawn((f.bold("", 21.0, FOE), Reading::Target))
        .insert(at(76.0, 7.0));
    wing.spawn(Node {
        position_type: PositionType::Absolute,
        right: px(WING - 292.0),
        top: px(9),
        ..default()
    })
    .with_child((f.text("", 19.0, f.livery.soft), Reading::About));
    wing.spawn(well(f, sized(42.0, 38.0, 250.0, 126.0)))
        .with_children(|well| {
            well.spawn((
                PlanFrame {
                    side: Side::Theirs,
                    shown: None,
                },
                at(4.0, 3.0),
            ));
        });
    // The picture is a little wider than its frame.
    let wide = 150.0 * TELESCOPE_SIZE.x as f32 / TELESCOPE_SIZE.y as f32;
    wing.spawn(well(
        f,
        Node {
            overflow: Overflow::clip(),
            justify_content: JustifyContent::Center,
            ..sized(304.0, 14.0, 240.0, 150.0)
        },
    ))
    .with_child((Telescope, photo(telescope.0.clone(), wide, 150.0)));
    super::reach::spawn(wing, f, Vec2::new(42.0, 190.0));
    wing.spawn(tag(f, 46.0, 134.0, "{H} Parte mirada"));
    wing.spawn(tag(f, 308.0, 134.0, "Luneta"));
}

/// Speed, throttle, weapons and switches.
fn spawn_center(middle: &mut ChildSpawnerCommands, f: &Style, me: &Ship) {
    middle
        .spawn((
            Commanding,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
        ))
        .with_children(|bar| {
            bar.spawn((f.bold("", 42.0, TEXT), Reading::Speed))
                .insert(at(34.0, 140.0));
            bar.spawn((f.text("", 19.0, f.livery.soft), Reading::Load))
                .insert(at(36.0, 194.0));
            bar.spawn(well(f, sized(152.0, 150.0, 11.0, 76.0)))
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
                        BackgroundColor(TEXT),
                    ));
                    // Cruise; anything above strains the crew.
                    track.spawn((sized(-3.0, 37.0, 17.0, 2.0), BackgroundColor(WARN)));
                });
            bar.spawn(tag(f, 34.0, 104.0, "Velocidade"));
            let weapons: Vec<Item> = Item::ALL
                .into_iter()
                .filter(|item| item.trigger().is_some() && item.is_aboard(me))
                .collect();
            for (index, item) in weapons.iter().enumerate() {
                spawn_slot(bar, f, me, *item, index);
                // Names of narrow slots take turns on two lines.
                let top = if weapons.len() > 3 && index % 2 == 1 {
                    72.0
                } else {
                    104.0
                };
                bar.spawn((tag(f, SHELF.0, top, item.name()), SlotName(index)));
            }
            let switches: Vec<Item> = Item::ALL
                .into_iter()
                .filter(|item| item.trigger().is_none() && item.is_aboard(me))
                .collect();
            let across = switches.len().div_ceil(2);
            // The count of the decoys, first of all, needs more room than a picture.
            let first = if across > 2 { 48.0 } else { 50.0 };
            let rest = (100.0 - first) / (across - 1).max(1) as f32;
            for (index, item) in switches.iter().enumerate() {
                // Short of the bands painted along the slope.
                let (left, width) = match index % across {
                    0 => (540.0, first),
                    nth => (540.0 + first + (nth - 1) as f32 * rest, rest),
                };
                let top = 144.0 + (index / across) as f32 * 45.0;
                spawn_switch(bar, f, *item, me, (left, top, width - 2.0));
                let words = format!("{{{}}} {}", item.key(), item.name());
                bar.spawn(tag(f, 556.0, 112.0 - 31.0 * index as f32, &words));
            }
        });
}

/// What is left to do without a ship: whose eyes we borrow, and three keys.
fn spawn_watching(middle: &mut ChildSpawnerCommands, f: &Style) {
    middle
        .spawn((
            Watching,
            Node {
                display: Display::None,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..sized(44.0, 146.0, 584.0, 80.0)
            },
        ))
        .with_children(|line| {
            line.spawn((f.bold("", 24.0, FRIEND), Reading::Watched));
            line.spawn(row(26.0)).with_children(|keys| {
                for (key, reading) in [
                    ("T", None),
                    ("C", Some(Reading::Camera)),
                    ("Enter", Some(Reading::Leave)),
                ] {
                    keys.spawn(Node {
                        align_items: AlignItems::Center,
                        ..column(6.0)
                    })
                    .with_children(|pair| {
                        pair.spawn(f.key(key));
                        match reading {
                            None => pair.spawn(f.text("Próxima", 18.0, TEXT)),
                            Some(reading) => pair.spawn((f.text("", 18.0, TEXT), reading)),
                        };
                    });
                }
            });
        });
}

impl Item {
    fn key(self) -> &'static str {
        slot_key(self)
    }

    fn name(self) -> &'static str {
        match self {
            Self::Railgun => "Railgun",
            Self::Pdc => "Canhões",
            Self::Torpedo => "Mísseis",
            Self::Special => "Especial",
            Self::Wing => "Caças",
            Self::Decoy => "Iscas",
            Self::Radiator => "Radiadores",
            Self::Cabin => "Ar da cabine",
            Self::Power => "Energia",
            Self::Bay => "Baia",
        }
    }
}

/// Room for the weapons, and where it begins.
const SHELF: (f32, f32) = (170.0, 366.0);

/// Left edge and width of every weapon: the one in hand opens and the others close up.
fn spans(count: usize, held: usize) -> Vec<(f32, f32)> {
    let closed = match count {
        0..=3 => 88.0,
        4 => 72.0,
        _ => 64.0,
    };
    let open = SHELF.1 - closed * count.saturating_sub(1) as f32;
    let mut left = SHELF.0;
    let mut spans = Vec::new();
    for index in 0..count {
        let width = if index == held { open } else { closed };
        spans.push((left, width - 2.0));
        left += width;
    }
    spans
}

/// Place of a slot among those of the ship.
#[derive(Component)]
struct SlotPlace(usize);

/// Its name, over it while Alt is held.
#[derive(Component)]
struct SlotName(usize);

/// What a slot only tells while its weapon is in hand.
#[derive(Component)]
struct SlotDetail(Item);

fn spawn_slot(bar: &mut ChildSpawnerCommands, f: &Style, me: &Ship, item: Item, place: usize) {
    let arms = me.spec.arms;
    let (image, size) = match item {
        Item::Railgun => f.rail(arms.rail, 100.0),
        Item::Pdc => f.cannon(arms.cannon, 100.0),
        Item::Torpedo => f.missile(arms.missile, 100.0),
        Item::Special => f.special(arms.special.unwrap_or(Special::Farol), 100.0),
        Item::Wing | Item::Decoy | Item::Radiator | Item::Cabin | Item::Power | Item::Bay => {
            close_up(f, wing_class(me, 0), 100.0)
        }
    };
    let shape = if let (Val::Px(wide), Val::Px(tall)) = (size.width, size.height) {
        tall / wide.max(1.0)
    } else {
        0.3
    };
    bar.spawn((
        Slot(item),
        SlotPlace(place),
        Node {
            overflow: Overflow::clip(),
            ..sized(SHELF.0, 144.0, 60.0, 86.0)
        },
        BackgroundColor(Color::NONE),
    ))
    .with_children(|slot| {
        slot.spawn((
            SlotEdge(item),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: px(2),
                ..default()
            },
            BackgroundColor(Color::NONE),
        ));
        slot.spawn((SlotImage(item, shape), image, at(24.0, 9.0)));
        slot.spawn((
            f.bold(&say(&format!("{{{}}}", item.key())), 18.0, DIM),
            SlotText::Key(item),
        ))
        .insert(at(8.0, 4.0));
        slot.spawn(Node {
            position_type: PositionType::Absolute,
            right: px(7),
            bottom: px(5),
            ..default()
        })
        .with_child((f.bold("", 20.0, TEXT), SlotText::Count(item)));
        spawn_setting(slot, f, me, item);
        let lots = lots(me, item);
        if lots.len() > 1 {
            slot.spawn((
                SlotDetail(item),
                Node {
                    column_gap: px(3),
                    ..at(8.0, 32.0)
                },
            ))
            .with_children(|dots| {
                for lot in 0..lots.len() {
                    dots.spawn((
                        SlotLot(item, lot),
                        Node {
                            width: px(5),
                            height: px(5),
                            border_radius: BorderRadius::MAX,
                            ..default()
                        },
                        BackgroundColor(DIM),
                    ));
                }
            });
        }
        slot.spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: px(0),
                width: percent(100),
                height: px(3),
                ..default()
            },
            BackgroundColor(TRACK),
            children![(
                SlotLoad(item),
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

/// How a weapon is set, and what else there is to know about it once it is in hand: the slug,
/// a lamp for every gun, the interceptors or whoever listens in the hangar.
fn spawn_setting(slot: &mut ChildSpawnerCommands, f: &Style, me: &Ship, item: Item) {
    let foot = |left: f32, bottom: f32| Node {
        position_type: PositionType::Absolute,
        left: px(left),
        bottom: px(bottom),
        ..row(3.0)
    };
    match item {
        Item::Railgun => {
            let (image, size) = f.slug(me.slug(), 62.0);
            slot.spawn((
                SlotSetting(item),
                SlotDetail(item),
                image,
                Node {
                    width: size.width,
                    height: size.height,
                    ..foot(5.0, 9.0)
                },
            ));
        }
        // Whether the cannons fire by themselves matters with any weapon in hand.
        Item::Pdc | Item::Torpedo => {
            slot.spawn((
                SlotSetting(item),
                f.glyph(Glyph::Escort, 17.0, f.livery.soft),
            ))
            .insert(Node {
                position_type: PositionType::Absolute,
                right: px(6),
                top: px(6),
                width: px(17),
                height: px(17),
                ..default()
            });
        }
        Item::Wing => {
            slot.spawn((SlotDetail(item), foot(8.0, 6.0)))
                .with_child((f.bold("", 18.0, TEXT), SlotText::Hand));
        }
        Item::Special | Item::Decoy | Item::Radiator | Item::Cabin | Item::Power | Item::Bay => {}
    }
    if item == Item::Pdc && me.interceptors > 0 {
        slot.spawn((SlotDetail(item), foot(7.0, 6.0)))
            .with_children(|line| {
                line.spawn(f.glyph(Glyph::Interceptor, 14.0, FRIEND));
                line.spawn((f.bold("", 18.0, FRIEND), SlotText::Interceptors));
            });
    }
    // A single gun is already in the picture.
    let count = units(me, item);
    if count < 2 {
        return;
    }
    slot.spawn((
        SlotDetail(item),
        Node {
            column_gap: px(2),
            ..foot(8.0, 32.0)
        },
    ))
    .with_children(|lamps| {
        for unit in 0..count {
            lamps.spawn((
                SlotLamp(item, unit),
                Node {
                    width: px(5),
                    height: px(8),
                    border: UiRect::all(px(1)),
                    ..default()
                },
                BorderColor::all(TEXT),
                BackgroundColor(TEXT),
            ));
        }
    });
}

/// Opens the weapon in hand and closes the others.
fn open_slot(
    helm: Res<Helm>,
    mut slots: Query<(&Slot, &SlotPlace, &mut Node)>,
    mut details: Query<(&SlotDetail, &mut Node), Without<Slot>>,
    mut images: Query<(&SlotImage, &mut Node), (Without<Slot>, Without<SlotDetail>)>,
    mut names: Query<
        (&SlotName, &mut Node),
        (Without<Slot>, Without<SlotDetail>, Without<SlotImage>),
    >,
) {
    let count = slots.iter().len();
    let held = slots
        .iter()
        .find(|(slot, ..)| is_selected(&helm, slot.0))
        .map_or(count, |(_, place, _)| place.0);
    let spans = spans(count, held.min(count.saturating_sub(1)));
    let fit = |node: &mut Mut<Node>, left: f32, width: f32| {
        if node.left != px(left) || node.width != px(width) {
            (node.left, node.width) = (px(left), px(width));
        }
    };
    for (_, place, mut node) in &mut slots {
        if let Some((left, width)) = spans.get(place.0) {
            fit(&mut node, *left, *width);
        }
    }
    for (name, mut node) in &mut names {
        if let Some((left, _)) = spans.get(name.0)
            && node.left != px(*left)
        {
            node.left = px(*left);
        }
    }
    for (detail, mut node) in &mut details {
        let display = if is_selected(&helm, detail.0) {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    for (image, mut node) in &mut images {
        let place = slots
            .iter()
            .find(|(slot, ..)| slot.0 == image.0)
            .map_or(0, |(_, place, _)| place.0);
        let width = spans.get(place).map_or(60.0, |span| span.1);
        // Closed, the picture goes under the key and takes the whole width.
        let (left, top, wide) = if is_selected(&helm, image.0) {
            (26.0, 9.0, (width - 52.0).min(100.0))
        } else {
            (5.0, 31.0, width - 10.0)
        };
        if node.top != px(top) || node.width != px(wide) {
            (node.top, node.height) = (px(top), px(wide * image.1));
            fit(&mut node, left, wide);
        }
    }
}

/// Something that is on or off, with a count for what is spent.
#[derive(Component)]
struct Switch(Item);

#[derive(Component)]
struct SwitchMark(Item);

fn spawn_switch(
    bar: &mut ChildSpawnerCommands,
    f: &Style,
    item: Item,
    me: &Ship,
    (left, top, width): (f32, f32, f32),
) {
    let glyph = match item {
        Item::Radiator => Glyph::Radiator,
        Item::Cabin => Glyph::Cabin,
        Item::Power => Glyph::Power,
        Item::Bay if me.spec.fit.bay == Bay::Phantoms => Glyph::Phantom,
        Item::Bay => Glyph::Heat,
        Item::Railgun | Item::Pdc | Item::Torpedo | Item::Special | Item::Wing | Item::Decoy => {
            Glyph::Decoy
        }
    };
    bar.spawn((
        Switch(item),
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: px(3),
            ..sized(left, top, width, 41.0)
        },
        BackgroundColor(Color::NONE),
    ))
    .with_children(|switch| {
        let counted = matches!(item, Item::Decoy);
        let size = if counted || width < 30.0 { 20.0 } else { 24.0 };
        switch.spawn((f.glyph(glyph, size, TEXT), SwitchMark(item)));
        if counted || item == Item::Bay && me.spec.fit.bay == Bay::Phantoms {
            switch.spawn((f.bold("", 18.0, TEXT), SlotText::Count(item)));
        }
        if fills(me, item) {
            switch.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    bottom: px(0),
                    width: percent(100),
                    height: px(3),
                    ..default()
                },
                BackgroundColor(TRACK),
                children![(
                    SlotLoad(item),
                    Node {
                        height: percent(100),
                        width: percent(0),
                        ..default()
                    },
                    BackgroundColor(TEXT),
                )],
            ));
        }
    });
}

/// Whether a switch takes its time, and shows how far it is.
fn fills(me: &Ship, item: Item) -> bool {
    match item {
        Item::Decoy | Item::Radiator => true,
        Item::Bay => me.spec.fit.bay == Bay::Sink,
        Item::Cabin
        | Item::Power
        | Item::Railgun
        | Item::Pdc
        | Item::Torpedo
        | Item::Special
        | Item::Wing => false,
    }
}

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

fn count_of<T: Copy + PartialEq>(store: &Store<T>, kind: T) -> u32 {
    let lot = store.lots.iter().find(|(other, _)| *other == kind);
    lot.map_or(0, |(_, count)| *count)
}

fn is_selected(helm: &Helm, item: Item) -> bool {
    item.trigger() == Some(helm.trigger)
}

/// Condition of one gun, turret or tube: fill and edge.
fn unit_color(me: &Ship, item: Item, unit: usize) -> (Color, Color) {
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
            return (DIM, DIM);
        }
    };
    match me.modules[module].state() {
        ModuleState::Destroyed => (Color::NONE, BAD),
        ModuleState::Damaged | ModuleState::Critical => (WARN, WARN),
        ModuleState::Working if ready => (TEXT, TEXT),
        ModuleState::Working => (TEXT.with_alpha(0.25), TEXT.with_alpha(0.4)),
    }
}

/// Number shown in a slot, and whether it can be used at all.
fn slot_reading(me: &Ship, item: Item) -> (String, bool) {
    let powered = me.power() > 0.0;
    let working = |kind: ModuleKind| me.output(kind) > 0.0;
    match item {
        Item::Railgun => {
            let left = count_of(&me.slugs, me.slug());
            let usable = me.main_power() > 0.0 && working(ModuleKind::Railgun);
            (left.to_string(), usable && left > 0)
        }
        Item::Torpedo => {
            let left = count_of(&me.torpedoes, me.missile());
            let usable =
                powered && working(ModuleKind::Tube) && working(ModuleKind::Magazine) && left > 0;
            (left.to_string(), usable)
        }
        Item::Pdc => {
            let rounds: u32 = me.pdcs.iter().map(|pdc| pdc.ammo).sum();
            let usable = powered && working(ModuleKind::Pdc) && rounds > 0;
            // Beside five weapons there is room for five digits.
            let words = if rounds < 100_000 {
                rounds.to_string()
            } else {
                format!("{}k", rounds / 1_000)
            };
            (words, usable)
        }
        Item::Special if is_laser(me) => (String::new(), me.has_special()),
        Item::Special => (me.special_rounds().to_string(), me.has_special()),
        Item::Wing => (String::new(), working(ModuleKind::Hangar)),
        Item::Decoy => (me.decoys.to_string(), me.decoys > 0),
        Item::Radiator => (String::new(), working(ModuleKind::Radiator)),
        Item::Cabin => (String::new(), true),
        Item::Power => (String::new(), me.main_power() > 0.0),
        Item::Bay if me.spec.fit.bay == Bay::Sink => (String::new(), me.sunk < SINK_ROOM * 0.98),
        Item::Bay => (me.phantoms.to_string(), me.phantoms > 0),
    }
}

/// Picture of how a weapon is set, when it is not set as usual.
fn setting(style: &Style, me: &Ship, item: Item) -> Option<Handle<Image>> {
    let glyph = match item {
        Item::Railgun => return Some(style.slug(me.slug(), 1.0).0.image),
        Item::Pdc => match me.controls.pdc_mode {
            PdcMode::Defend => Glyph::Escort,
            PdcMode::Free => Glyph::Operations,
            PdcMode::Hold => Glyph::Lock,
        },
        Item::Torpedo => match me.controls.course {
            Course::Direct => return None,
            Course::Fan => Glyph::Missiles,
            Course::Silent => Glyph::Phantom,
        },
        Item::Special
        | Item::Wing
        | Item::Decoy
        | Item::Radiator
        | Item::Cabin
        | Item::Power
        | Item::Bay => return None,
    };
    Some(style.glyph_image(glyph))
}

fn update_slots(
    game: Res<Game>,
    helm: Res<Helm>,
    style: Res<Style>,
    mut plates: Query<
        (&Slot, &mut BackgroundColor),
        (Without<SlotLamp>, Without<SlotLot>, Without<SlotEdge>),
    >,
    mut edges: Query<(&SlotEdge, &mut BackgroundColor), (Without<SlotLamp>, Without<SlotLot>)>,
    mut images: Query<(&SlotImage, &mut ImageNode), Without<SlotSetting>>,
    mut settings: Query<(&SlotSetting, &mut ImageNode, &mut Visibility)>,
    mut texts: Query<(&SlotText, &mut Text, &mut TextColor)>,
    mut loads: Query<(&SlotLoad, &mut Node)>,
    mut lamps: Query<(&SlotLamp, &mut BackgroundColor, &mut BorderColor), Without<SlotLot>>,
    mut dots: Query<(&SlotLot, &mut BackgroundColor)>,
) {
    let me = game.me();
    for (slot, mut fill) in &mut plates {
        let held = is_selected(&helm, slot.0);
        fill.set_if_neq(BackgroundColor(if held {
            style.livery.lift
        } else {
            Color::NONE
        }));
    }
    for (slot, mut fill) in &mut edges {
        let held = is_selected(&helm, slot.0);
        fill.set_if_neq(BackgroundColor(if held { TEXT } else { Color::NONE }));
    }
    for (slot, mut image) in &mut images {
        let color = if slot_reading(me, slot.0).1 {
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
            Item::Wing => Some(close_up(&style, wing_class(me, helm.hand.flight()), 1.0).0),
            _ => None,
        };
        if let Some(next) = next
            && image.image != next.image
        {
            (image.image, image.rect) = (next.image, next.rect);
        }
    }
    for (slot, mut image, mut visibility) in &mut settings {
        let picture = setting(&style, me, slot.0);
        visibility.set_if_neq(if picture.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some(picture) = picture
            && image.image != picture
        {
            image.image = picture;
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
            SlotText::Hand => {
                let words = match helm.hand {
                    Hand::Everybody => "Todos".into(),
                    hand => super::flights::call_hand(&game, hand),
                };
                (Item::Wing, Some(words))
            }
            SlotText::Count(Item::Wing) => {
                let flights = (0..2).filter(|flight| helm.hand.holds(*flight));
                let left = flights.map(|flight| {
                    let muster = game.battle.muster(me.id, flight);
                    muster.ready + muster.out + muster.turning
                });
                (Item::Wing, Some(left.sum::<usize>().to_string()))
            }
            SlotText::Count(item) => (item, Some(slot_reading(me, item).0)),
        };
        if let Some(content) = content {
            set_text(&mut text, content);
        }
        let usable = slot_reading(me, item).1;
        let tint = match kind {
            SlotText::Key(_) if is_selected(&helm, item) => TEXT,
            SlotText::Count(_) if !usable => BAD,
            SlotText::Interceptors if me.interceptors > 0 => FRIEND,
            SlotText::Count(_) | SlotText::Hand => TEXT,
            SlotText::Interceptors | SlotText::Key(_) => DIM,
        };
        color.set_if_neq(TextColor(tint));
    }
    for (slot, mut node) in &mut loads {
        let width = percent(readiness(me, slot.0).clamp(0.0, 1.0) as f32 * 100.0);
        if node.width != width {
            node.width = width;
        }
    }
    for (lamp, mut fill, mut edge) in &mut lamps {
        let (inside, rim) = unit_color(me, lamp.0, lamp.1);
        fill.set_if_neq(BackgroundColor(inside));
        edge.set_if_neq(BorderColor::all(rim));
    }
}

/// How a switch stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stand {
    Off,
    On,
    /// Not again yet.
    Waiting,
    /// This key solves what is wrong right now.
    Wanted,
    Broken,
}

fn stand(me: &Ship, item: Item) -> Stand {
    let on = |on: bool| if on { Stand::On } else { Stand::Off };
    match item {
        Item::Radiator if me.output(ModuleKind::Radiator) <= 0.0 => Stand::Broken,
        Item::Radiator if me.heat > HOT && !me.controls.radiators_out => Stand::Wanted,
        Item::Radiator => on(me.controls.radiators_out),
        Item::Cabin => on(!me.controls.vented),
        Item::Power if me.main_power() <= 0.0 => Stand::Broken,
        Item::Bay if me.spec.fit.bay == Bay::Sink => on(me.sunk < SINK_ROOM * 0.98),
        Item::Bay => on(me.phantoms > 0),
        Item::Decoy if me.decoys > 0 && me.decoy_cooldown > 0.0 => Stand::Waiting,
        Item::Decoy => on(me.decoys > 0),
        Item::Power | Item::Railgun | Item::Pdc | Item::Torpedo | Item::Special | Item::Wing => {
            Stand::On
        }
    }
}

/// Heat at which the ship asks for its radiators.
pub const HOT: f64 = 0.85;

fn update_switches(
    time: Res<Time>,
    game: Res<Game>,
    style: Res<Style>,
    mut plates: Query<(&Switch, &mut BackgroundColor)>,
    mut marks: Query<(&SwitchMark, &mut ImageNode)>,
) {
    let me = game.me();
    let lit = (time.elapsed_secs() * 2.0).fract() < 0.6;
    for (switch, mut fill) in &mut plates {
        let paint = match stand(me, switch.0) {
            Stand::Wanted if lit => WARN,
            Stand::On => style.livery.lift,
            Stand::Off | Stand::Waiting | Stand::Wanted | Stand::Broken => Color::NONE,
        };
        fill.set_if_neq(BackgroundColor(paint));
    }
    for (mark, mut image) in &mut marks {
        let tint = match stand(me, mark.0) {
            Stand::Wanted if lit => INK,
            Stand::Wanted => WARN,
            Stand::On => TEXT,
            Stand::Off | Stand::Waiting => TEXT.with_alpha(0.35),
            Stand::Broken => BAD,
        };
        if image.color != tint {
            image.color = tint;
        }
        if mark.0 == Item::Power {
            let picture = style.glyph_image(match me.controls.power {
                Power::Even => Glyph::Power,
                Power::Drive => Glyph::Drive,
                Power::Guns => Glyph::Railgun,
                Power::Defence => Glyph::Escort,
            });
            if image.image != picture {
                image.image = picture;
            }
        }
    }
}

/// What is left to burn and, when something is wrong, the time it takes to end.
fn fuel_words(me: &Ship, now: f64) -> String {
    match me.fuel() {
        Fuel::Dry(Some(wait)) => format!("motor em {}", clock(wait)),
        Fuel::Dry(None) => "sem tanque".into(),
        // Takes turns with the amount.
        Fuel::Leaking(left) if now % 4.0 < 2.0 => format!("vaza {}", clock(left)),
        Fuel::Leaking(_) | Fuel::Fine => {
            format!("{:.1} km/s", me.delta_v / 1000.0).replace('.', ",")
        }
    }
}

/// Minutes and seconds left.
pub fn clock(seconds: f64) -> String {
    let whole = seconds.ceil() as u32;
    format!("{}:{:02}", whole / 60, whole % 60)
}

fn update_gauges(
    game: Res<Game>,
    helm: Res<Helm>,
    mut gauges: Query<(&Gauge, &mut Node, &mut BackgroundColor)>,
    mut numbers: Query<(&GaugeText, &mut Text, &mut TextColor)>,
) {
    let me = game.me();
    let left = me.delta_v / me.spec.delta_v;
    let heat = match me.heat {
        heat if heat > HOT => BAD,
        heat if heat > 0.6 => WARN,
        _ => TEXT,
    };
    let fuel = match me.fuel() {
        // Blinks with the loss, once a second.
        Fuel::Leaking(_) if game.battle.time.fract() < 0.5 => BAD,
        Fuel::Leaking(_) => WARN,
        _ if left < 0.2 => BAD,
        _ => TEXT,
    };
    for (gauge, mut node, mut color) in &mut gauges {
        let (value, tint) = match gauge {
            Gauge::Heat => (me.heat, heat),
            Gauge::DeltaV => (left, fuel),
            Gauge::Throttle => {
                let tint = if helm.throttle > 1.0 { WARN } else { TEXT };
                // Dim while the drive is cut: this is the setting, not the thrust.
                let burning = me.controls.throttle > 0.0;
                (
                    helm.throttle / 2.0,
                    tint.with_alpha(if burning { 1.0 } else { 0.45 }),
                )
            }
        };
        let share = percent((value.clamp(0.0, 1.0) * 100.0) as f32);
        let length = if *gauge == Gauge::Throttle {
            &mut node.bypass_change_detection().height
        } else {
            &mut node.bypass_change_detection().width
        };
        if *length != share {
            *length = share;
            node.set_changed();
        }
        color.set_if_neq(BackgroundColor(tint));
    }
    for (number, mut text, mut color) in &mut numbers {
        let (content, tint) = match number.0 {
            Gauge::Heat => (format!("{:.0}%", me.heat.clamp(0.0, 1.0) * 100.0), heat),
            Gauge::DeltaV => (fuel_words(me, game.battle.time), fuel),
            Gauge::Throttle => (String::new(), TEXT),
        };
        set_text(&mut text, content);
        color.set_if_neq(TextColor(tint));
    }
}

/// Colour of the crew: whole, thinned out, or close to being too few.
fn crew_tint(ship: &Ship) -> Color {
    let least = f64::from(ship.spec.skeleton);
    match ship.hands() {
        hands if hands < least * 1.6 => BAD,
        hands if hands < f64::from(ship.spec.complement()) * 0.85 => WARN,
        _ => TEXT,
    }
}

fn update_people(
    game: Res<Game>,
    mut bar: Single<(&mut Node, &mut BackgroundColor), With<CrewBar>>,
) {
    let me = game.me();
    let left = me.hands() as f32 / me.spec.complement().max(1) as f32;
    let width = px((left * CREW_BAR).round());
    if bar.0.width != width {
        bar.0.width = width;
    }
    bar.1.set_if_neq(BackgroundColor(crew_tint(me)));
}

fn update_readings(
    game: Res<Game>,
    helm: Res<Helm>,
    time: Res<Time>,
    mut aimed: Local<(Option<ModuleKind>, f32)>,
    mut texts: Query<(&Reading, &mut Text, &mut TextColor)>,
) {
    /// Seconds the name of a new aim stays in the place of the class.
    const TELL: f32 = 2.5;
    let me = game.me();
    let subject = game.subject();
    let target = game.target.map(|id| game.battle.ship(id));
    let part = me.controls.aim_part;
    if aimed.0 == part {
        aimed.1 -= time.delta_secs();
    } else {
        *aimed = (part, TELL);
    }
    for (reading, mut text, mut color) in &mut texts {
        let (content, tint) = match reading {
            Reading::Name => (subject.name.clone(), side_color(subject, me.team)),
            Reading::Speed => (format!("{:.0}", me.vel.length()), TEXT),
            Reading::Load => (
                format!("m/s  {:.1} g", me.acc.length() / G).replace('.', ","),
                color.0,
            ),
            Reading::Crew => (thousands(f64::from(me.living())), crew_tint(me)),
            // A new aim takes the place of the name for a moment.
            Reading::Target if target.is_some() && aimed.1 > 0.0 => {
                let part = part.map_or("Centro da nave", ModuleKind::name);
                (part.into(), TEXT)
            }
            Reading::Target => target.map_or((String::new(), FOE), |target| {
                (game.call(target.id), side_color(target, me.team))
            }),
            Reading::About => {
                let known = target
                    .filter(|target| game.track(target.id).known != Known::Contact)
                    // Beside a long name there is no room for it.
                    .filter(|target| {
                        let long = |words: &str| words.chars().count();
                        let both = long(&game.call(target.id)) + long(target.spec.name);
                        aimed.1 <= 0.0 && both <= 20
                    });
                let name = known.map_or("", |target| target.spec.name);
                (name.into(), DIM)
            }
            Reading::Watched => match helm.drone {
                Some(drone) => (format!("Câmera a {}", speed(drone.pace)), TEXT),
                None => (
                    if game.replay { "Revendo" } else { "Na câmera" }.into(),
                    TEXT,
                ),
            },
            Reading::Camera if helm.drone.is_some() => ("Voltar".into(), TEXT),
            Reading::Camera => ("Câmera livre".into(), TEXT),
            Reading::Leave if game.online => (String::new(), TEXT),
            Reading::Leave if game.replay => ("Pausar".into(), TEXT),
            Reading::Leave => ("Encerrar".into(), TEXT),
        };
        set_text(&mut text, content);
        color.set_if_neq(TextColor(tint));
    }
}

fn update_panels(
    game: Res<Game>,
    mut commanding: Query<&mut Node, (With<Commanding>, Without<Watching>)>,
    mut watching: Query<&mut Node, (With<Watching>, Without<Commanding>)>,
    mut targeting: Single<&mut Visibility, With<Targeting>>,
    mut flags: Query<(&SideFlag, &mut ImageNode, &mut Visibility), Without<Targeting>>,
    palette: Res<super::world::Palette>,
) {
    let show = |on: bool| if on { Display::Flex } else { Display::None };
    for mut node in &mut commanding {
        if node.display != show(!game.is_out()) {
            node.display = show(!game.is_out());
        }
    }
    for mut node in &mut watching {
        if node.display != show(game.is_out()) {
            node.display = show(game.is_out());
        }
    }
    let seen = |on: bool| {
        if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    targeting.set_if_neq(seen(game.target.is_some()));
    for (flag, mut image, mut visibility) in &mut flags {
        let ship = match flag.0 {
            Side::Ours => Some(game.subject()),
            Side::Theirs => game.target.map(|id| game.battle.ship(id)),
        };
        let told =
            ship.filter(|ship| flag.0 == Side::Ours || game.track(ship.id).known != Known::Contact);
        visibility.set_if_neq(seen(told.is_some()));
        if let Some(ship) = told {
            let picture = &palette.flags[super::world::faction_index(ship.spec.faction)];
            if image.image != *picture {
                image.image = picture.clone();
            }
        }
    }
}

/// The picture of something barely tracked is as faint as what we know about it.
fn aim_picture(game: Res<Game>, mut picture: Single<&mut ImageNode, With<Telescope>>) {
    let quality = game.target.map_or(0.0, |id| game.track(id).quality);
    let tint = if quality < super::hud::VAGUE {
        Color::srgb(0.30, 0.30, 0.30)
    } else {
        let light = super::hud::firmness(quality);
        Color::srgb(light, light, light)
    };
    if picture.color != tint {
        picture.color = tint;
    }
}

fn name_things(keys: Res<ButtonInput<KeyCode>>, game: Res<Game>, mut names: ResMut<Names>) {
    let asked = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    let learning = matches!(game.mode, Mode::Lesson(_)) && !game.reported;
    names.set_if_neq(Names(asked || learning));
}

fn show_names(names: Res<Names>, mut tags: Query<&mut Visibility, With<NameTag>>) {
    for mut visibility in &mut tags {
        visibility.set_if_neq(if names.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// Draws the plan of whoever is on each side, and says how each part is.
fn draw_plans(
    mut commands: Commands,
    style: Res<Style>,
    game: Res<Game>,
    mut frames: Query<(Entity, &mut PlanFrame)>,
    mut plans: Query<&mut Looks>,
) {
    let me = game.me();
    for (entity, mut frame) in &mut frames {
        let ship = match frame.side {
            Side::Ours => Some(game.subject()),
            Side::Theirs => game.target.map(|id| game.battle.ship(id)),
        };
        let Some(ship) = ship else {
            continue;
        };
        let known = if frame.side == Side::Ours {
            Known::Name
        } else {
            game.track(ship.id).known
        };
        let blind = known == Known::Contact;
        let stale = frame
            .shown
            .as_ref()
            .is_none_or(|shown| shown.ship != ship.id || shown.blind != blind);
        if stale {
            let (sheet, chip) = frame.side.sheet();
            let mut layout = Layout::of(&ship.spec, sheet, chip);
            if frame.side == Side::Theirs {
                layout = layout.flip();
            }
            let mut plan = None;
            commands
                .entity(entity)
                .despawn_children()
                .with_children(|page| {
                    if blind {
                        spawn_unknown(page, sheet);
                    } else {
                        let looks = Looks::whole(&ship.spec);
                        plan = Some(plan::spawn(
                            page,
                            &style,
                            &layout,
                            looks,
                            chip * 1.25,
                            |_, _, _| {},
                        ));
                    }
                });
            frame.shown = Some(Shown {
                ship: ship.id,
                blind,
                layout,
                plan,
            });
            continue;
        }
        let plan = frame.shown.as_ref().and_then(|shown| shown.plan);
        let Some(mut looks) = plan.and_then(|plan| plans.get_mut(plan).ok()) else {
            continue;
        };
        let aim = me.controls.aim_part.filter(|_| frame.side == Side::Theirs);
        let first = me
            .controls
            .repair_first
            .filter(|_| ship.id == me.id && frame.side == Side::Ours);
        let picked =
            |module: usize| first == Some(module) || aim == Some(ship.spec.modules[module].kind);
        // What is broken on a ship shows only once we can tell which one it is.
        let mut fresh = if known == Known::Name {
            Looks::of(ship, picked)
        } else {
            Looks::whole(&ship.spec)
        };
        for (module, look) in fresh.0.iter_mut().enumerate() {
            look.picked = picked(module);
        }
        looks.set_if_neq(fresh);
    }
}

/// A box of dashes where the plan of a known ship would be.
fn spawn_unknown(page: &mut ChildSpawnerCommands, sheet: Vec2) {
    let area = Rect::from_center_size(sheet / 2.0, sheet * Vec2::new(0.88, 0.44));
    let corners = [
        area.min,
        Vec2::new(area.max.x, area.min.y),
        area.max,
        Vec2::new(area.min.x, area.max.y),
        area.min,
    ];
    for side in corners.windows(2) {
        let count = (side[0].distance(side[1]) / 15.0).round().max(1.0);
        for dash in 0..count as usize {
            let point = |share: f32| side[0].lerp(side[1], (dash as f32 + share) / count);
            page.spawn(plan::stroke(
                point(0.22),
                point(0.78),
                2.0,
                FOE.with_alpha(0.7),
            ));
        }
    }
}

/// Draws the heaviest hit of the moment on the plan of the ship it struck.
fn trace_hits(
    mut commands: Commands,
    game: Res<Game>,
    frames: Query<&PlanFrame>,
    traces: Query<(Entity, &ChildOf), With<Trace>>,
) {
    for frame in &frames {
        let Some(shown) = &frame.shown else {
            continue;
        };
        let Some(plan) = shown.plan else {
            continue;
        };
        let mut best: Option<(f32, &crate::sim::damage::Impact)> = None;
        for event in &game.events {
            if let Event::Impact { ship, by, impact } = event
                && *ship == shown.ship
            {
                let crew = game.battle.ship(*ship).spec.complement();
                let value = weight(game.subject().id, *ship, *by, crew, impact);
                if value > 0.0 && best.is_none_or(|(other, _)| value >= other) {
                    best = Some((value, impact));
                }
            }
        }
        let Some((_, impact)) = best else {
            continue;
        };
        plan::trace(&mut commands, &traces, plan, &shown.layout, impact, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::ui::measure;

    #[test]
    fn the_weapon_in_hand_opens_and_the_others_still_fit() {
        // The rounds of every cannon of the largest ships.
        let rounds = measure("52000", 20.0) + 7.0;
        for count in 3..=5 {
            for held in 0..count {
                let spans = spans(count, held);
                assert_eq!(spans.len(), count);
                let end = spans.last().map_or(0.0, |(left, width)| left + width);
                assert!((end - (SHELF.0 + SHELF.1 - 2.0)).abs() < 0.1, "{end}");
                for pair in spans.windows(2) {
                    assert!((pair[0].0 + pair[0].1 + 2.0 - pair[1].0).abs() < 0.1);
                }
                for (index, (_, width)) in spans.iter().enumerate() {
                    let least = if index == held { 105.0 } else { rounds };
                    assert!(*width > least, "{count} weapons, {index}: {width}");
                }
            }
        }
    }
}
