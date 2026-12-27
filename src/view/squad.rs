//! The rest of the squadron: how each ship is, what they were told, and who listens.

use super::camera::Helm;
use super::console::tag;
use super::game::{Game, Screen, step_battle};
use super::glyphs::Glyph;
use super::keys::relabel;
use super::portraits::close_up;
use super::ui::{BAD, FRIEND, INK, Style, TEXT, WARN, column, row, set_text};
use crate::sim::ShipId;
use crate::sim::ai::Order;
use crate::sim::ship::{Health, Ship};
use crate::sim::spec::ModuleKind;
use bevy::prelude::*;

/// Ships with a card of their own; the others are counted.
const CARDS: usize = 5;
const WIDTH: f32 = 330.0;

/// What a card tells about a ship: the systems it cannot fight without, and its people.
const VITALS: [(Glyph, Option<ModuleKind>); 5] = [
    (Glyph::Drive, Some(ModuleKind::Drive)),
    (Glyph::Railgun, Some(ModuleKind::Railgun)),
    (Glyph::Sensors, Some(ModuleKind::Sensors)),
    (Glyph::Reactor, Some(ModuleKind::Reactor)),
    (Glyph::Crew, None),
];

#[derive(Component)]
struct Panel;

/// Cards are made again whenever somebody joins or leaves.
#[derive(Component)]
struct Cards(Vec<ShipId>);

#[derive(Component)]
struct Card(ShipId);

#[derive(Component)]
struct Vital(ShipId, usize);

/// One order for the squadron: its plate, and what is written on it.
#[derive(Component)]
struct OrderPlate(usize);

#[derive(Component)]
struct OrderInk(usize);

#[derive(Component)]
struct OrderMark(usize);

/// What is in force and changes with a key of its own.
#[derive(Component, Clone, Copy)]
enum Word {
    To,
    Stance,
    Shape,
}

const ORDERS: [(&str, Glyph, &str); 4] = [
    ("F5", Glyph::Decoy, "Livre"),
    ("F6", Glyph::Operations, "Atacar"),
    ("F7", Glyph::Escort, "Cobrir"),
    ("F8", Glyph::Escape, "Recuar"),
];

pub struct SquadPlugin;

impl Plugin for SquadPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (list, paint, tell)
                .chain()
                .after(step_battle)
                .run_if(in_state(Screen::Battle)),
        );
    }
}

/// Whoever follows our orders, the one listening first.
fn followers(game: &Game, helm: &Helm) -> Vec<ShipId> {
    let me = game.me();
    let mut list: Vec<ShipId> = game
        .battle
        .ships
        .iter()
        .filter(|ship| {
            ship.team == me.team
                && ship.id != me.id
                && ship.berth.is_none()
                && ship.holds_field()
                && !ship.spec.is_civilian()
        })
        .map(|ship| ship.id)
        .collect();
    list.sort_by_key(|id| helm.wing.to != Some(*id));
    list
}

pub fn spawn(root: &mut ChildSpawnerCommands, f: &Style) {
    root.spawn((
        Panel,
        Node {
            position_type: PositionType::Absolute,
            right: px(22),
            top: px(22),
            width: px(WIDTH),
            display: Display::None,
            ..column(8.0)
        },
    ))
    .with_children(|panel| {
        panel.spawn((Cards(Vec::new()), column(3.0)));
        panel.spawn(row(2.0)).with_children(|bar| {
            for (index, (key, glyph, name)) in ORDERS.into_iter().enumerate() {
                bar.spawn((
                    OrderPlate(index),
                    Node {
                        flex_grow: 1.0,
                        height: px(58),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..column(3.0)
                    },
                    BackgroundColor(f.livery.field),
                ))
                .with_children(|plate| {
                    plate.spawn((f.glyph(glyph, 24.0, TEXT), OrderMark(index)));
                    plate.spawn((f.bold(&relabel(key), 18.0, TEXT), OrderInk(index)));
                    plate.spawn(tag(f, 0.0, 62.0, name));
                });
            }
        });
        panel
            .spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                margin: UiRect::top(px(24)),
                ..row(8.0)
            })
            .with_children(|line| {
                for (key, word) in [("F4", Word::To), ("F3", Word::Stance), ("F2", Word::Shape)] {
                    line.spawn(row(6.0)).with_children(|pair| {
                        pair.spawn((f.bold("", 18.0, TEXT), TextShadow::default(), word));
                        pair.spawn(tag(f, 0.0, 26.0, &format!("{{{key}}}")));
                    });
                }
            });
    });
}

fn list(
    mut commands: Commands,
    style: Res<Style>,
    game: Res<Game>,
    helm: Res<Helm>,
    mut panel: Single<&mut Node, With<Panel>>,
    mut cards: Single<(Entity, &mut Cards)>,
) {
    let f = &*style;
    let here = if game.is_out() {
        Vec::new()
    } else {
        followers(&game, &helm)
    };
    let display = if here.is_empty() {
        Display::None
    } else {
        Display::Flex
    };
    if panel.display != display {
        panel.display = display;
    }
    let (entity, cards) = &mut *cards;
    if cards.0 == here {
        return;
    }
    commands
        .entity(*entity)
        .despawn_children()
        .with_children(|list| {
            for id in here.iter().take(CARDS) {
                let ship = game.battle.ship(*id);
                list.spawn((
                    Card(*id),
                    Node {
                        height: px(58),
                        padding: UiRect::horizontal(px(12)),
                        border: UiRect::left(px(3)),
                        ..row(12.0)
                    },
                    BorderColor::all(Color::NONE),
                    f.plate(),
                ))
                .with_children(|card| {
                    card.spawn(close_up(f, ship.spec.class, 92.0));
                    card.spawn(column(3.0)).with_children(|words| {
                        words.spawn(f.bold(&ship.name, 19.0, FRIEND));
                        words.spawn(row(9.0)).with_children(|vitals| {
                            for (index, (glyph, _)) in VITALS.into_iter().enumerate() {
                                vitals.spawn((f.glyph(glyph, 18.0, TEXT), Vital(*id, index)));
                            }
                        });
                    });
                });
            }
            let more = here.len().saturating_sub(CARDS);
            if more > 0 {
                list.spawn((
                    f.bold(&format!("e mais {more}"), 18.0, TEXT),
                    TextShadow::default(),
                ));
            }
        });
    cards.0 = here;
}

/// Colour of one of the vitals: faint while there is nothing to worry about.
fn worry(ship: &Ship, vital: usize) -> Color {
    let people = || {
        let fit = ship.crew.iter().filter(|c| c.health == Health::Fit);
        fit.count() as f64 / ship.crew.len().max(1) as f64
    };
    let share = VITALS[vital]
        .1
        .map_or_else(people, |kind| ship.output(kind));
    if share > 0.95 {
        TEXT.with_alpha(0.32)
    } else if share > 0.35 {
        WARN
    } else {
        BAD
    }
}

fn paint(
    game: Res<Game>,
    helm: Res<Helm>,
    mut cards: Query<(&Card, &mut BorderColor)>,
    mut vitals: Query<(&Vital, &mut ImageNode)>,
) {
    for (card, mut edge) in &mut cards {
        let listens = helm.wing.to == Some(card.0);
        edge.set_if_neq(BorderColor::all(if listens { TEXT } else { Color::NONE }));
    }
    for (vital, mut image) in &mut vitals {
        let ship = game.battle.ship(vital.0);
        let tint = worry(ship, vital.1);
        // A ship built without something does not miss it.
        let built = VITALS[vital.1]
            .1
            .is_none_or(|kind| ship.spec.modules.iter().any(|module| module.kind == kind));
        let tint = if built { tint } else { Color::NONE };
        if image.color != tint {
            image.color = tint;
        }
    }
}

fn tell(
    game: Res<Game>,
    helm: Res<Helm>,
    style: Res<Style>,
    mut plates: Query<(&OrderPlate, &mut BackgroundColor)>,
    mut inks: Query<(&OrderInk, &mut TextColor)>,
    mut marks: Query<(&OrderMark, &mut ImageNode)>,
    mut words: Query<(&Word, &mut Text)>,
) {
    let told = helm.wing.standing();
    let standing = match told.order {
        Order::Free | Order::Transit(_) => 0,
        Order::Focus(_) => 1,
        Order::Cover(_) => 2,
        Order::Withdraw => 3,
    };
    for (plate, mut fill) in &mut plates {
        let chosen = plate.0 == standing;
        fill.set_if_neq(BackgroundColor(if chosen {
            style.livery.pale
        } else {
            style.livery.field
        }));
    }
    let ink = |index: usize| if index == standing { INK } else { TEXT };
    for (mark, mut color) in &mut inks {
        color.set_if_neq(TextColor(ink(mark.0)));
    }
    for (mark, mut image) in &mut marks {
        if image.color != ink(mark.0) {
            image.color = ink(mark.0);
        }
    }
    for (which, mut text) in &mut words {
        let content = match which {
            Word::To => helm
                .wing
                .to
                .map_or("Todas".into(), |id| game.battle.ship(id).name.clone()),
            Word::Stance => told.stance.name().into(),
            Word::Shape => told.shape.name().into(),
        };
        set_text(&mut text, content);
    }
}
