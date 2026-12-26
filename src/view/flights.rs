//! Flight deck of a carrier: what each flight is made of, where its craft are and what they
//! were told to do.

use super::camera::{Helm, Trigger};
use super::game::{Game, Screen, step_battle};
use super::glyphs::Glyph;
use super::portraits::close_up;
use super::ui::{
    BAD, DIM, FRIEND, GOOD, PLATE, SIDE, Style, TEXT, TRACK, WARN, column, distance, row, set_text,
};
use crate::sim::hangar::{FLIGHTS, Sortie, TURNAROUND};
use crate::sim::ship::Ship;
use crate::sim::{Battle, ShipId};
use bevy::prelude::*;

/// Fill of the flight or of the craft that takes the next order.
const HELD: Color = Color::srgb(0.17, 0.23, 0.31);
/// Width of one craft on the board.
const CRAFT: f32 = 20.0;

#[derive(Component)]
struct FlightPlate(usize);

#[derive(Component)]
struct FlightOrder(usize);

#[derive(Component)]
struct FlightMark(usize);

/// Place of a craft on the board, lit while it is the one in hand.
#[derive(Component)]
struct CraftSpot {
    flight: usize,
    place: u8,
}

/// One craft: the ship it is, and what is left of its fuel or of the wait in the hangar.
#[derive(Component)]
struct CraftIcon(ShipId);

#[derive(Component)]
struct CraftBar(ShipId);

pub struct FlightsPlugin;

impl Plugin for FlightsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            update.after(step_battle).run_if(in_state(Screen::Battle)),
        );
    }
}

fn crew_of(battle: &Battle, carrier: ShipId, flight: usize) -> impl Iterator<Item = &Ship> {
    battle.ships.iter().filter(move |ship| {
        ship.berth
            .is_some_and(|berth| berth.carrier == carrier && usize::from(berth.flight) == flight)
    })
}

pub fn spawn(side: &mut ChildSpawnerCommands, f: &Style, battle: &Battle, me: &Ship) {
    let Some(classes) = me.loadout.flights.filter(|_| me.spec.wing > 0) else {
        return;
    };
    side.spawn((
        super::hud::Commanding,
        Node {
            width: px(SIDE),
            padding: UiRect::all(px(4)),
            ..column(2.0)
        },
        BackgroundColor(PLATE),
    ))
    .with_children(|panel| {
        for (flight, name) in FLIGHTS.into_iter().enumerate() {
            panel
                .spawn((
                    FlightPlate(flight),
                    Node {
                        padding: UiRect::axes(px(8), px(6)),
                        ..column(3.0)
                    },
                    BackgroundColor(Color::NONE),
                ))
                .with_children(|plate| {
                    plate.spawn(row(8.0)).with_children(|line| {
                        line.spawn((
                            Node {
                                width: px(42),
                                ..default()
                            },
                            children![f.bold(name, 16.0, TEXT)],
                        ));
                        line.spawn(close_up(f, classes[flight], 70.0));
                        line.spawn(Node {
                            column_gap: px(1),
                            ..default()
                        })
                        .with_children(|deck| {
                            for craft in crew_of(battle, me.id, flight) {
                                let place = craft.berth.map_or(0, |berth| berth.place);
                                deck.spawn((
                                    CraftSpot { flight, place },
                                    Node {
                                        padding: UiRect::all(px(3)),
                                        ..column(3.0)
                                    },
                                    BackgroundColor(Color::NONE),
                                ))
                                .with_children(|spot| {
                                    spot.spawn((
                                        f.glyph(Glyph::Craft, CRAFT, GOOD),
                                        CraftIcon(craft.id),
                                    ));
                                    spot.spawn((
                                        Node {
                                            width: px(CRAFT),
                                            height: px(4),
                                            ..default()
                                        },
                                        BackgroundColor(TRACK),
                                        children![(
                                            CraftBar(craft.id),
                                            Node {
                                                width: percent(100),
                                                height: percent(100),
                                                ..default()
                                            },
                                            BackgroundColor(GOOD),
                                        )],
                                    ));
                                });
                            }
                        });
                    });
                    plate.spawn(row(7.0)).with_children(|line| {
                        line.spawn((f.glyph(Glyph::Hangar, 15.0, DIM), FlightMark(flight)));
                        line.spawn((f.text("", 15.0, DIM), FlightOrder(flight)));
                    });
                });
        }
        for keys in [
            [("5", "trocar"), ("6", "um a um"), ("O", "ver dele")],
            [("Clique", "enviar"), ("U", "recolher"), ("", "")],
        ] {
            panel
                .spawn(Node {
                    margin: UiRect::axes(px(8), px(3)),
                    ..row(5.0)
                })
                .with_children(|line| {
                    for (key, action) in keys.into_iter().filter(|(key, _)| !key.is_empty()) {
                        line.spawn(f.key(key));
                        line.spawn((
                            Node {
                                margin: UiRect::right(px(8)),
                                ..default()
                            },
                            children![f.text(action, 14.0, DIM)],
                        ));
                    }
                });
        }
    });
}

/// The one craft of a flight that takes orders by itself right now, if there is one.
fn picked<'a>(battle: &'a Battle, me: &Ship, helm: &Helm, flight: usize) -> Option<&'a Ship> {
    let place = helm.craft.filter(|_| helm.flight == flight)?;
    crew_of(battle, me.id, flight)
        .find(|craft| craft.berth.is_some_and(|berth| berth.place == place))
}

/// Pictogram, words and colour of what a flight is doing.
fn errand(battle: &Battle, me: &Ship, helm: &Helm, flight: usize) -> (Glyph, String, Color) {
    let one = picked(battle, me, helm, flight);
    let number =
        one.and_then(|craft| crew_of(battle, me.id, flight).position(|other| other.id == craft.id));
    let about = |mark: ShipId| {
        let ship = battle.ship(mark);
        let nearest = crew_of(battle, me.id, flight)
            .filter(|craft| one.is_none_or(|one| one.id == craft.id))
            .filter(|craft| craft.berth.is_some_and(|berth| !berth.docked) && craft.is_effective())
            .map(|craft| craft.pos.distance(ship.pos))
            .fold(f64::INFINITY, f64::min);
        let gap = if nearest.is_finite() {
            nearest
        } else {
            me.pos.distance(ship.pos)
        };
        format!("{}, {}", ship.name, distance(gap))
    };
    let muster = battle.muster(me.id, flight);
    let out = one.map_or(muster.out > 0, |craft| !craft.is_docked());
    let order = one.and_then(|craft| craft.berth).map_or_else(
        || battle.errand(me.id, flight as u8),
        |berth| battle.duty(berth),
    );
    let (glyph, words, tint) = match order {
        _ if muster.ready + muster.out + muster.turning == 0 => {
            (Glyph::Skull, "perdida".into(), BAD)
        }
        Sortie::Strike(mark) => (Glyph::Operations, about(mark), TEXT),
        Sortie::Escort(mark) if mark == me.id => (Glyph::Escort, "cobre nossa nave".into(), FRIEND),
        Sortie::Escort(mark) => (Glyph::Escort, about(mark), FRIEND),
        Sortie::Hold if out => (Glyph::Escape, "voltando".into(), WARN),
        Sortie::Hold => (Glyph::Hangar, "no hangar".into(), DIM),
    };
    let words = number.map_or(words.clone(), |number| format!("{}: {words}", number + 1));
    (glyph, words, tint)
}

/// Colour of a craft and how full its bar is: fuel outside, service in the hangar.
fn condition(craft: &Ship) -> (Color, f64) {
    let Some(berth) = craft.berth else {
        return (Color::NONE, 0.0);
    };
    if craft.destroyed || craft.withdrawn || craft.alive_crew() == 0 {
        (BAD.with_alpha(0.4), 0.0)
    } else if !berth.docked {
        (FRIEND, craft.delta_v / craft.spec.delta_v)
    } else if berth.turnaround > 0.0 {
        (
            WARN,
            1.0 - berth.turnaround / TURNAROUND.max(berth.turnaround),
        )
    } else {
        (GOOD, 1.0)
    }
}

fn update(
    game: Res<Game>,
    helm: Res<Helm>,
    style: Res<Style>,
    mut plates: Query<
        (&FlightPlate, &mut BackgroundColor),
        (Without<CraftBar>, Without<CraftSpot>),
    >,
    mut spots: Query<(&CraftSpot, &mut BackgroundColor), (Without<CraftBar>, Without<FlightPlate>)>,
    mut words: Query<(&FlightOrder, &mut Text, &mut TextColor)>,
    mut marks: Query<(&FlightMark, &mut ImageNode), Without<CraftIcon>>,
    mut icons: Query<(&CraftIcon, &mut ImageNode), Without<FlightMark>>,
    mut bars: Query<
        (&CraftBar, &mut Node, &mut BackgroundColor),
        (Without<FlightPlate>, Without<CraftSpot>),
    >,
) {
    let (battle, me) = (&game.battle, game.me());
    let held = |on: bool| BackgroundColor(if on { HELD } else { Color::NONE });
    for (plate, mut fill) in &mut plates {
        let whole = helm.craft.is_none() && helm.flight == plate.0;
        fill.set_if_neq(held(whole && helm.trigger == Trigger::Wing));
    }
    for (spot, mut fill) in &mut spots {
        fill.set_if_neq(held(
            helm.flight == spot.flight && helm.craft == Some(spot.place),
        ));
    }
    for (flight, mut text, mut color) in &mut words {
        let (_, content, tint) = errand(battle, me, &helm, flight.0);
        set_text(&mut text, content);
        color.set_if_neq(TextColor(tint));
    }
    for (flight, mut image) in &mut marks {
        let (glyph, _, tint) = errand(battle, me, &helm, flight.0);
        let picture = style.glyph_image(glyph);
        if image.image != picture || image.color != tint {
            (image.image, image.color) = (picture, tint);
        }
    }
    for (icon, mut image) in &mut icons {
        let (tint, _) = condition(battle.ship(icon.0));
        if image.color != tint {
            image.color = tint;
        }
    }
    for (bar, mut node, mut fill) in &mut bars {
        let (tint, share) = condition(battle.ship(bar.0));
        let width = percent((share.clamp(0.0, 1.0) * 100.0).round() as f32);
        if node.width != width {
            node.width = width;
        }
        fill.set_if_neq(BackgroundColor(tint));
    }
}
