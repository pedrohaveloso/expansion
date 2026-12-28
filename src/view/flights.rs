//! The craft of a carrier: who listens, what they were told, and the ways to tell them. During
//! the battle a square for each flight and, with the key held, four orders around the
//! crosshair. On the map, two lines of the command table.

use super::camera::{Errand, Hand, Helm, Trigger};
use super::console::tag;
use super::game::{Game, Screen, step_battle};
use super::glyphs::Glyph;
use super::portraits::close_up;
use super::ui::{
    BAD, DIM, FRIEND, INK, PLATE, Style, TEXT, TRACK, Tone, WARN, clickable, distance, row,
    set_text, tone_of,
};
use crate::sim::hangar::{FLIGHTS, Sortie, TURNAROUND};
use crate::sim::ship::Ship;
use crate::sim::{Battle, ShipId};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};

/// Square of a flight in the corner.
#[derive(Component)]
struct Tile(usize);

/// Picture of what the flight is doing.
#[derive(Component)]
struct TileMark(usize);

/// How many it has left.
#[derive(Component)]
struct TileCount(usize);

#[derive(Component)]
struct TileBar(usize);

/// Who listens and what they were told, while the craft are in hand.
#[derive(Component)]
struct HandWord;

/// The orders around the crosshair, and one of them.
#[derive(Component)]
struct Wheel;

#[derive(Component)]
struct Spoke(Errand);

pub struct FlightsPlugin;

impl Plugin for FlightsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (paint_tiles, turn_wheel)
                .after(step_battle)
                .run_if(in_state(Screen::Battle)),
        );
    }
}

/// Whether there is anybody to send.
pub fn has_wing(game: &Game) -> bool {
    game.me().spec.wing > 0 && !game.is_out()
}

fn crew_of(battle: &Battle, carrier: ShipId, flight: usize) -> impl Iterator<Item = &Ship> {
    battle.ships.iter().filter(move |ship| {
        ship.berth
            .is_some_and(|berth| berth.carrier == carrier && usize::from(berth.flight) == flight)
    })
}

/// "Alfa e Bravo", "Alfa" or "Alfa 2".
pub fn call_hand(game: &Game, hand: Hand) -> String {
    match hand {
        Hand::Everybody => FLIGHTS.join(" e "),
        Hand::Flight(flight) => FLIGHTS[flight.min(1)].into(),
        Hand::One { flight, place } => {
            let mut crew = crew_of(&game.battle, game.player, flight);
            let number =
                crew.position(|craft| craft.berth.is_some_and(|berth| berth.place == place));
            format!("{} {}", FLIGHTS[flight.min(1)], number.unwrap_or(0) + 1)
        }
    }
}

/// The squares, for the corner where the squadron has its own.
pub fn spawn_tiles(corner: &mut ChildSpawnerCommands, f: &Style, me: &Ship) {
    let Some(classes) = me.loadout.flights.filter(|_| me.spec.wing > 0) else {
        return;
    };
    corner
        .spawn((super::console::Commanding, row(3.0)))
        .with_children(|line| {
            for (flight, class) in classes.into_iter().enumerate() {
                line.spawn((
                    Tile(flight),
                    Node {
                        width: px(116),
                        height: px(40),
                        padding: UiRect::horizontal(px(6)),
                        border: UiRect::all(px(2)),
                        justify_content: JustifyContent::SpaceBetween,
                        ..row(5.0)
                    },
                    BorderColor::all(Color::NONE),
                    BackgroundColor(f.livery.field),
                ))
                .with_children(|tile| {
                    tile.spawn(close_up(f, class, 44.0));
                    tile.spawn((f.glyph(Glyph::Hangar, 18.0, DIM), TileMark(flight)));
                    tile.spawn((f.bold("", 20.0, TEXT), TileCount(flight)));
                    tile.spawn((
                        TileBar(flight),
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(0),
                            bottom: px(0),
                            width: percent(100),
                            height: px(4),
                            ..default()
                        },
                        BackgroundColor(FRIEND),
                    ));
                });
            }
        });
    corner.spawn((
        super::console::Commanding,
        f.bold("", 20.0, TEXT),
        TextShadow::default(),
        HandWord,
    ));
    for (index, words) in [
        "{5} Quem ouve",
        "{5} segurar: ordens",
        "{6} Um a um",
        "{U} Recolher",
    ]
    .into_iter()
    .enumerate()
    {
        corner.spawn(tag(f, -20.0, 260.0 + index as f32 * 31.0, words));
    }
}

/// The four orders, hidden until the key is held.
pub fn spawn_wheel(root: &mut ChildSpawnerCommands, f: &Style) {
    const SIZE: Vec2 = Vec2::new(150.0, 62.0);
    root.spawn((
        Wheel,
        Visibility::Hidden,
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            left: percent(50),
            top: percent(50),
            ..default()
        },
    ))
    .with_children(|wheel| {
        for errand in Errand::ALL {
            let way = errand.way() * Vec2::new(150.0, 92.0);
            wheel
                .spawn((
                    Spoke(errand),
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(way.x - SIZE.x / 2.0),
                        top: px(way.y - SIZE.y / 2.0),
                        width: px(SIZE.x),
                        height: px(SIZE.y),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        row_gap: px(2),
                        ..default()
                    },
                    BackgroundColor(PLATE),
                ))
                .with_children(|spoke| {
                    let (glyph, name) = face(errand);
                    spoke.spawn(f.glyph(glyph, 22.0, TEXT));
                    spoke.spawn(f.bold(name, 19.0, TEXT));
                });
        }
    });
}

/// Pictogram and name of an order.
fn face(errand: Errand) -> (Glyph, &'static str) {
    match errand {
        Errand::Attack => (Glyph::Operations, "Atacar"),
        Errand::Guard => (Glyph::Escort, "Me proteger"),
        Errand::Patrol => (Glyph::Anchor, "Patrulhar"),
        Errand::Return => (Glyph::Escape, "Voltar"),
    }
}

fn turn_wheel(
    helm: Res<Helm>,
    mut wheel: Single<&mut Visibility, With<Wheel>>,
    mut spokes: Query<(&Spoke, &mut BackgroundColor, &Children)>,
    mut words: Query<&mut TextColor>,
    mut marks: Query<&mut ImageNode>,
) {
    let open = helm.wheel_lean();
    wheel.set_if_neq(if open.is_some() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    let picked = open.and_then(Errand::toward);
    for (spoke, mut fill, children) in &mut spokes {
        let lit = picked == Some(spoke.0);
        let (ground, ink) = if lit { (TEXT, INK) } else { (PLATE, TEXT) };
        fill.set_if_neq(BackgroundColor(ground));
        for child in children {
            if let Ok(mut color) = words.get_mut(*child) {
                color.set_if_neq(TextColor(ink));
            }
            if let Ok(mut image) = marks.get_mut(*child)
                && image.color != ink
            {
                image.color = ink;
            }
        }
    }
}

/// Pictogram, words and colour of what a flight, or one of its craft, is doing.
fn doing(battle: &Battle, me: &Ship, flight: usize, one: Option<u8>) -> (Glyph, String, Color) {
    let named = |craft: &&Ship| {
        let place = craft.berth.map(|berth| berth.place);
        one.is_none() || place == one
    };
    let crew = || crew_of(battle, me.id, flight).filter(named);
    let gap = |place: bevy::math::DVec3| {
        let out = crew().filter(|craft| craft.is_effective() && !craft.is_docked());
        let nearest = out.map(|craft| craft.pos.distance(place)).reduce(f64::min);
        distance(nearest.unwrap_or_else(|| me.pos.distance(place)))
    };
    let about = |mark: ShipId| {
        let ship = battle.ship(mark);
        format!("{}, {}", ship.name, gap(ship.pos))
    };
    let alive = |craft: &&Ship| !craft.destroyed && !craft.withdrawn && craft.alive_crew() > 0;
    if !crew().any(|craft| alive(&craft)) {
        return (Glyph::Skull, "Perdida".into(), BAD);
    }
    let out = crew().filter(alive).any(|craft| !craft.is_docked());
    let single = one
        .and_then(|_| crew().next())
        .and_then(|craft| craft.berth);
    let order = single.map_or_else(
        || battle.errand(me.id, flight as u8),
        |berth| battle.duty(berth),
    );
    match order {
        Sortie::Strike(mark) => (Glyph::Operations, format!("Ataca {}", about(mark)), TEXT),
        Sortie::Escort(mark) if mark == me.id => (Glyph::Escort, "Protege você".into(), FRIEND),
        Sortie::Escort(mark) => (Glyph::Escort, format!("Protege {}", about(mark)), FRIEND),
        Sortie::Patrol(place) => (
            Glyph::Anchor,
            format!("Patrulha um ponto, {}", gap(place)),
            TEXT,
        ),
        Sortie::Hold if out => (Glyph::Escape, "Volta".into(), WARN),
        Sortie::Hold => (Glyph::Hangar, "No hangar".into(), DIM),
    }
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
        (TEXT.with_alpha(0.6), 1.0)
    }
}

fn paint_tiles(
    game: Res<Game>,
    helm: Res<Helm>,
    style: Res<Style>,
    mut tiles: Query<(&Tile, &mut BorderColor)>,
    mut marks: Query<(&TileMark, &mut ImageNode)>,
    mut counts: Query<(&TileCount, &mut Text, &mut TextColor), Without<HandWord>>,
    mut bars: Query<(&TileBar, &mut BackgroundColor)>,
    mut word: Query<&mut Text, With<HandWord>>,
) {
    if tiles.is_empty() {
        return;
    }
    let (battle, me) = (&game.battle, game.me());
    let held = helm.trigger == Trigger::Wing;
    for (tile, mut edge) in &mut tiles {
        let listens = held && helm.hand.holds(tile.0);
        edge.set_if_neq(BorderColor::all(if listens { TEXT } else { Color::NONE }));
    }
    for (mark, mut image) in &mut marks {
        let (glyph, _, tint) = doing(battle, me, mark.0, None);
        let picture = style.glyph_image(glyph);
        if image.image != picture || image.color != tint {
            (image.image, image.color) = (picture, tint);
        }
    }
    for (count, mut text, mut color) in &mut counts {
        let muster = battle.muster(me.id, count.0);
        let left = muster.ready + muster.out + muster.turning;
        set_text(&mut text, left.to_string());
        color.set_if_neq(TextColor(if left == 0 { BAD } else { TEXT }));
    }
    for (bar, mut fill) in &mut bars {
        let muster = battle.muster(me.id, bar.0);
        fill.set_if_neq(BackgroundColor(match muster {
            now if now.out > 0 => FRIEND,
            now if now.turning > 0 => WARN,
            now if now.ready > 0 => DIM,
            _ => BAD,
        }));
    }
    for mut text in &mut word {
        let content = if held {
            say_hand(&game, helm.hand)
        } else {
            String::new()
        };
        set_text(&mut text, content);
    }
}

/// Who listens and what they are doing, in one line.
fn say_hand(game: &Game, hand: Hand) -> String {
    let (battle, me) = (&game.battle, game.me());
    let name = call_hand(game, hand);
    let words = match hand {
        Hand::Flight(flight) => doing(battle, me, flight, None).1,
        Hand::One { flight, place } => doing(battle, me, flight, Some(place)).1,
        Hand::Everybody => {
            let each = [0, 1].map(|flight| doing(battle, me, flight, None).1);
            if each[0] != each[1] {
                return name;
            }
            each[0].clone()
        }
    };
    format!("{name}: {words}")
}

/// Everything about the craft that the table shows.
pub fn look(game: &Game, helm: &Helm) -> String {
    let (battle, me) = (&game.battle, game.me());
    let flights = (0..FLIGHTS.len()).map(|flight| {
        let crew = crew_of(battle, me.id, flight).map(|craft| {
            let (tint, share) = condition(craft);
            (tint, (share * 10.0).round() as i32)
        });
        let crew: Vec<_> = crew.collect();
        (doing(battle, me, flight, None).1, crew)
    });
    let flights: Vec<_> = flights.collect();
    format!(
        "{:?}{:?}{flights:?}",
        helm.trigger == Trigger::Wing,
        helm.hand
    )
}

/// The craft on the table: both flights, with every craft of each to be picked alone. Beside a
/// large fleet there is only room for who listens and what they do.
pub fn spawn_rows(
    table: &mut ChildSpawnerCommands,
    f: &Style,
    game: &Game,
    helm: &Helm,
    short: bool,
) {
    let (battle, me) = (&game.battle, game.me());
    let Some(classes) = me.loadout.flights else {
        return;
    };
    let hand = (helm.trigger == Trigger::Wing).then_some(helm.hand);
    let pick = |to: Hand| {
        observe(move |_: On<Activate>, mut helm: ResMut<Helm>| {
            helm.hand = to;
            helm.trigger = Trigger::Wing;
            helm.wing.chosen.clear();
        })
    };
    let everybody = tone_of(hand == Some(Hand::Everybody));
    if short {
        let whole = [Hand::Everybody, Hand::Flight(0), Hand::Flight(1)];
        table.spawn(row(3.0)).with_children(|line| {
            for to in whole {
                let tone = tone_of(hand == Some(to));
                let (glyph, name) = match to {
                    Hand::Everybody => (Glyph::Craft, "Todos"),
                    Hand::Flight(flight) | Hand::One { flight, .. } => {
                        (doing(battle, me, flight, None).0, FLIGHTS[flight])
                    }
                };
                line.spawn((
                    clickable(
                        tone,
                        Node {
                            flex_grow: 1.0,
                            flex_basis: px(0),
                            height: px(34),
                            column_gap: px(8),
                            ..default()
                        },
                    ),
                    children![
                        f.glyph(glyph, 16.0, f.ink(tone)),
                        f.bold(name, 18.0, f.ink(tone))
                    ],
                    pick(to),
                ));
            }
        });
        return;
    }
    table
        .spawn(Node {
            height: px(36),
            justify_content: JustifyContent::SpaceBetween,
            ..row(10.0)
        })
        .with_children(|head| {
            head.spawn(f.text("Caças", 18.0, f.livery.soft));
            head.spawn((
                clickable(
                    everybody,
                    Node {
                        height: px(34),
                        padding: UiRect::horizontal(px(12)),
                        ..default()
                    },
                ),
                children![f.bold("Todos os caças", 18.0, f.ink(everybody))],
                pick(Hand::Everybody),
            ));
        });
    for (flight, class) in classes.into_iter().enumerate() {
        let tone = tone_of(matches!(hand, Some(Hand::Flight(one)) if one == flight));
        let ink = f.ink(tone);
        let (glyph, words, _) = doing(battle, me, flight, None);
        table
            .spawn((
                clickable(
                    tone,
                    Node {
                        width: percent(100),
                        height: px(50),
                        padding: UiRect::horizontal(px(8)),
                        column_gap: px(9),
                        justify_content: JustifyContent::FlexStart,
                        overflow: Overflow::clip(),
                        ..default()
                    },
                ),
                pick(Hand::Flight(flight)),
            ))
            .with_children(|line| {
                line.spawn(close_up(f, class, 64.0));
                line.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    overflow: Overflow::clip(),
                    ..super::ui::column(0.0)
                })
                .with_children(|pair| {
                    pair.spawn(f.bold(FLIGHTS[flight], 19.0, ink));
                    pair.spawn(row(6.0)).with_children(|now| {
                        now.spawn(f.glyph(glyph, 15.0, ink));
                        now.spawn(f.text(&words, 18.0, ink));
                    });
                });
            });
        table.spawn(row(3.0)).with_children(|deck| {
            for (index, craft) in crew_of(battle, me.id, flight).enumerate() {
                let place = craft.berth.map_or(0, |berth| berth.place);
                let one = Hand::One { flight, place };
                spawn_craft(deck, f, craft, index + 1, hand == Some(one)).insert(pick(one));
            }
        });
    }
}

/// One craft on the table: its number, and what is left of its fuel or of the wait aboard.
fn spawn_craft<'a>(
    deck: &'a mut ChildSpawnerCommands,
    f: &Style,
    craft: &Ship,
    number: usize,
    chosen: bool,
) -> EntityCommands<'a> {
    let tone = tone_of(chosen);
    let (tint, share) = condition(craft);
    let mut spot = deck.spawn(clickable(
        tone,
        Node {
            width: px(46),
            height: px(34),
            column_gap: px(4),
            ..default()
        },
    ));
    spot.with_children(|spot| {
        spot.spawn(f.glyph(Glyph::Craft, 16.0, if chosen { INK } else { tint }));
        spot.spawn(f.bold(&number.to_string(), 18.0, f.ink(tone)));
        spot.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                bottom: px(0),
                width: percent(100),
                height: px(4),
                ..default()
            },
            BackgroundColor(TRACK),
            children![(
                Node {
                    width: percent((share.clamp(0.0, 1.0) * 100.0) as f32),
                    height: percent(100),
                    ..default()
                },
                BackgroundColor(tint),
            )],
        ));
    });
    spot
}

/// The four orders as buttons of the table. A place to patrol is a click on the map.
pub fn spawn_orders(table: &mut ChildSpawnerCommands, f: &Style) {
    table
        .spawn(Node {
            margin: UiRect::top(px(4)),
            ..row(3.0)
        })
        .with_children(|line| {
            for errand in Errand::ALL {
                let (glyph, name) = face(errand);
                line.spawn((
                    clickable(
                        Tone::Plain,
                        Node {
                            flex_grow: 1.0,
                            flex_basis: px(0),
                            height: px(76),
                            flex_direction: FlexDirection::Column,
                            row_gap: px(3),
                            ..default()
                        },
                    ),
                    children![f.glyph(glyph, 22.0, TEXT), f.bold(name, 18.0, TEXT)],
                    observe(
                        move |_: On<Activate>, mut game: ResMut<Game>, helm: Res<Helm>| {
                            // From the table there is no view to patrol along: around us it is.
                            let ahead = bevy::math::DVec3::ZERO;
                            super::camera::send_on(&mut game, helm.hand, errand, ahead);
                        },
                    ),
                ));
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::ui::measure;

    #[test]
    fn the_orders_fit_their_buttons() {
        for errand in Errand::ALL {
            let wide = measure(face(errand).1, 19.0);
            assert!(wide < (super::super::squad::TABLE - 49.0) / 4.0, "{wide}");
        }
    }
}
