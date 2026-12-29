//! The rest of the squadron. During the battle, a square for each ship and what they were
//! told. With the map open, the table where orders are given: who listens, what to do, from
//! how far and in which shape.

use super::camera::{Helm, Standing, Trigger, give};
use super::chart::Chart;
use super::console::tag;
use super::flights;
use super::game::{Game, Mode, Screen, step_battle};
use super::glyphs::Glyph;
use super::keys::relabel;
use super::online::Online;
use super::portraits::close_up;
use super::ui::{
    BAD, CONSOLE, FRIEND, Style, TEXT, Tone, WARN, clickable, column, row, set_text, tone_of,
};
use crate::sim::ShipId;
use crate::sim::ai::{Formation, Order, Stance, Word};
use crate::sim::ship::Ship;
use crate::sim::spec::ModuleKind;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};

/// Width of the table over the map.
pub const TABLE: f32 = 440.0;
const TILE: Vec2 = Vec2::new(46.0, 38.0);
/// Ships past which the table says less about each.
const MANY: usize = 9;
/// Squares in a line of the corner.
const ACROSS: f32 = 7.0;

/// The systems a ship cannot fight without, and its people.
const VITALS: [(Glyph, Option<ModuleKind>); 5] = [
    (Glyph::Drive, Some(ModuleKind::Drive)),
    (Glyph::Railgun, Some(ModuleKind::Railgun)),
    (Glyph::Sensors, Some(ModuleKind::Sensors)),
    (Glyph::Reactor, Some(ModuleKind::Reactor)),
    (Glyph::Crew, None),
];

/// Squares in the corner, made again whenever somebody joins or leaves.
#[derive(Component)]
struct Corner;

#[derive(Component)]
struct Tiles(Vec<ShipId>);

#[derive(Component)]
struct Tile(ShipId);

#[derive(Component)]
struct TileBar(ShipId);

/// What the squadron was told; missing when there is no squadron.
#[derive(Component)]
struct StandingLine;

#[derive(Component)]
struct StandingMark;

#[derive(Component)]
struct StandingWord;

/// The table over the map, with everything on it that calls for writing it again.
#[derive(Component)]
pub struct Table(String);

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
            (forget_lost, list, paint, lay_table)
                .chain()
                .after(step_battle)
                .run_if(in_state(Screen::Battle)),
        );
    }
}

/// Whoever follows our orders, in the order of the fleet.
pub fn followers(game: &Game) -> Vec<ShipId> {
    let me = game.me();
    let ships = game.battle.ships.iter().filter(|ship| {
        ship.team == me.team
            && ship.id != me.id
            && ship.berth.is_none()
            && ship.holds_field()
            && !ship.spec.is_civilian()
    });
    ships.map(|ship| ship.id).collect()
}

/// Nobody gives orders to a wreck.
fn forget_lost(game: Res<Game>, mut helm: ResMut<Helm>) {
    let gone = |id: &ShipId| !game.battle.ship(*id).holds_field();
    if helm.wing.chosen.iter().any(gone) {
        helm.wing.chosen.retain(|id| !gone(id));
    }
}

pub fn spawn(root: &mut ChildSpawnerCommands, f: &Style, me: &Ship) {
    root.spawn((
        Corner,
        Node {
            position_type: PositionType::Absolute,
            right: px(22),
            top: px(22),
            width: px(ACROSS * (TILE.x + 3.0)),
            align_items: AlignItems::FlexEnd,
            display: Display::None,
            ..column(8.0)
        },
    ))
    .with_children(|corner| {
        corner.spawn((
            Tiles(Vec::new()),
            Node {
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::FlexEnd,
                column_gap: px(3),
                row_gap: px(3),
                ..default()
            },
        ));
        corner
            .spawn((StandingLine, row(9.0)))
            .with_children(|line| {
                line.spawn((f.glyph(Glyph::Decoy, 20.0, TEXT), StandingMark));
                line.spawn((f.bold("", 20.0, TEXT), TextShadow::default(), StandingWord));
            });
        flights::spawn_tiles(corner, f, me);
        for (index, (key, _, name)) in ORDERS.into_iter().enumerate() {
            let words = format!("{{{key}}} {name}");
            corner.spawn(tag(f, -20.0 + index as f32 * 90.0, 190.0, &words));
        }
        corner.spawn(tag(f, -20.0, 221.0, "{M} Comandar no mapa"));
    });
}

fn list(
    mut commands: Commands,
    style: Res<Style>,
    game: Res<Game>,
    chart: Res<Chart>,
    mut corner: Single<&mut Node, (With<Corner>, Without<StandingLine>)>,
    mut line: Single<&mut Node, With<StandingLine>>,
    mut tiles: Single<(Entity, &mut Tiles)>,
) {
    let f = &*style;
    let here = if game.is_out() {
        Vec::new()
    } else {
        followers(&game)
    };
    let idle = here.is_empty() && !flights::has_wing(&game);
    let display = if idle || chart.open {
        Display::None
    } else {
        Display::Flex
    };
    if corner.display != display {
        corner.display = display;
    }
    let told = if here.is_empty() {
        Display::None
    } else {
        Display::Flex
    };
    if line.display != told {
        line.display = told;
    }
    let (entity, tiles) = &mut *tiles;
    if tiles.0 == here {
        return;
    }
    commands
        .entity(*entity)
        .despawn_children()
        .with_children(|list| {
            for id in &here {
                let class = game.battle.ship(*id).spec.class;
                list.spawn((
                    Tile(*id),
                    Node {
                        width: px(TILE.x),
                        height: px(TILE.y),
                        border: UiRect::all(px(2)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BorderColor::all(Color::NONE),
                    BackgroundColor(f.livery.field),
                ))
                .with_children(|tile| {
                    tile.spawn(close_up(f, class, TILE.x - 6.0));
                    tile.spawn((
                        TileBar(*id),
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
    tiles.0 = here;
}

/// How much is left of one of the vitals, or nothing for a ship built without it.
fn vital(ship: &Ship, vital: usize) -> Option<f64> {
    let people = || {
        // Empty is the point where nobody can run the ship any more.
        let least = f64::from(ship.spec.skeleton);
        let room = (f64::from(ship.spec.complement()) - least).max(1.0);
        ((ship.hands() - least) / room).clamp(0.0, 1.0)
    };
    let Some(kind) = VITALS[vital].1 else {
        return Some(people());
    };
    let built = ship.spec.modules.iter().any(|module| module.kind == kind);
    built.then(|| ship.output(kind))
}

/// Colour of a ship by the worst of its vitals.
fn worst(ship: &Ship) -> Color {
    let left = (0..VITALS.len()).filter_map(|index| vital(ship, index));
    match left.fold(1.0, f64::min) {
        left if left > 0.9 => FRIEND,
        left if left > 0.35 => WARN,
        _ => BAD,
    }
}

/// What a ship or the whole squadron was told: pictogram and words.
fn told(game: &Game, standing: Standing) -> (Glyph, String) {
    match standing.order {
        Order::Free | Order::Transit(_) => (Glyph::Decoy, "Livre".into()),
        Order::Focus(id) => (Glyph::Operations, format!("Ataca {}", game.call(id))),
        Order::Cover(id) if id == game.player => (Glyph::Escort, "Cobre você".into()),
        Order::Cover(id) => (Glyph::Escort, format!("Cobre {}", game.call(id))),
        Order::Hold(_) => (Glyph::Anchor, "Defende um ponto".into()),
        Order::Withdraw => (Glyph::Escape, "Recua".into()),
    }
}

fn paint(
    game: Res<Game>,
    helm: Res<Helm>,
    style: Res<Style>,
    mut tiles: Query<(&Tile, &mut BorderColor)>,
    mut bars: Query<(&TileBar, &mut BackgroundColor)>,
    mut mark: Single<&mut ImageNode, With<StandingMark>>,
    mut word: Single<&mut Text, With<StandingWord>>,
) {
    for (tile, mut edge) in &mut tiles {
        let listens = helm.wing.chosen.contains(&tile.0);
        edge.set_if_neq(BorderColor::all(if listens { TEXT } else { Color::NONE }));
    }
    for (bar, mut fill) in &mut bars {
        fill.set_if_neq(BackgroundColor(worst(game.battle.ship(bar.0))));
    }
    let (glyph, words) = told(&game, helm.wing.standing());
    let picture = style.glyph_image(glyph);
    if mark.image != picture {
        mark.image = picture;
    }
    set_text(&mut word, words);
}

/// Everything the table shows, to write it again only when something changes.
fn look(game: &Game, helm: &Helm, ships: &[ShipId]) -> String {
    let rows = ships.iter().map(|id| {
        let ship = game.battle.ship(*id);
        let (_, words) = told(game, helm.wing.standing_of(*id));
        let vitals: Vec<u8> = (0..VITALS.len())
            .map(|index| vital(ship, index).map_or(9, grade))
            .collect();
        (id.0, words, vitals)
    });
    let rows: Vec<_> = rows.collect();
    format!("{:?}{:?}{rows:?}", helm.wing.chosen, helm.wing.standing())
}

/// Whole, hurt or lost.
fn grade(left: f64) -> u8 {
    match left {
        left if left > 0.95 => 0,
        left if left > 0.35 => 1,
        _ => 2,
    }
}

fn lay_table(
    mut commands: Commands,
    style: Res<Style>,
    game: Res<Game>,
    chart: Res<Chart>,
    helm: Res<Helm>,
    tables: Query<(Entity, &Table)>,
) {
    let ships = followers(&game);
    let winged = flights::has_wing(&game);
    let wanted = chart.open && !game.is_out() && (winged || !ships.is_empty());
    let look = if wanted && winged {
        look(&game, &helm, &ships) + &flights::look(&game, &helm)
    } else if wanted {
        look(&game, &helm, &ships)
    } else {
        String::new()
    };
    for (entity, table) in &tables {
        if wanted && table.0 == look {
            return;
        }
        commands.entity(entity).despawn();
    }
    if !wanted {
        return;
    }
    let f = &*style;
    // The coach of a lesson speaks from the top of the screen.
    let top = if matches!(game.mode, Mode::Lesson(_)) {
        180.0
    } else {
        20.0
    };
    commands
        .spawn((
            Table(look),
            Hovered::default(),
            DespawnOnExit(Screen::Battle),
            // Under the names shown with Alt.
            GlobalZIndex(2),
            Node {
                position_type: PositionType::Absolute,
                right: px(20),
                top: px(top),
                width: px(TABLE),
                max_height: px(1080.0 - CONSOLE - 20.0 - top),
                padding: UiRect::axes(px(20), px(16)),
                overflow: Overflow::clip(),
                ..column(10.0)
            },
            f.plate(),
        ))
        .with_children(|table| {
            spawn_listeners(table, f, &game, &helm, &ships);
            if winged {
                flights::spawn_rows(table, f, &game, &helm, ships.len() > MANY);
            }
            if to_craft(&game, &helm, &ships) {
                flights::spawn_orders(table, f);
            } else {
                spawn_orders(table, f, helm.wing.standing());
            }
        });
}

/// Whether the next order of the table is for the craft and not for the ships.
pub fn to_craft(game: &Game, helm: &Helm, ships: &[ShipId]) -> bool {
    flights::has_wing(game) && (helm.trigger == Trigger::Wing || ships.is_empty())
}

/// Who listens, on top of the list to choose them from.
fn spawn_listeners(
    table: &mut ChildSpawnerCommands,
    f: &Style,
    game: &Game,
    helm: &Helm,
    ships: &[ShipId],
) {
    let chosen = &helm.wing.chosen;
    let craft = to_craft(game, helm, ships);
    let title = match chosen.as_slice() {
        _ if craft => format!("Ordens para {}", flights::call_hand(game, helm.hand)),
        [] => "Ordens para todas".to_string(),
        [one] => format!("Ordens para {}", game.battle.ship(*one).name),
        many => format!("Ordens para {} naves", many.len()),
    };
    table
        .spawn(Node {
            height: px(40),
            justify_content: JustifyContent::SpaceBetween,
            ..row(10.0)
        })
        .with_children(|head| {
            head.spawn(f.bold(&title, 22.0, TEXT));
            if !ships.is_empty() && (craft || !chosen.is_empty()) {
                head.spawn((
                    clickable(
                        Tone::Plain,
                        Node {
                            height: px(36),
                            padding: UiRect::horizontal(px(12)),
                            ..default()
                        },
                    ),
                    children![f.bold("Todas", 19.0, TEXT)],
                    observe(|_: On<Activate>, mut helm: ResMut<Helm>| {
                        helm.address_ships();
                        helm.wing.chosen.clear();
                    }),
                ));
            }
        });
    // A large fleet goes in two columns, with less about each ship.
    let short = ships.len() > MANY;
    table
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(3),
            row_gap: px(3),
            ..default()
        })
        .with_children(|list| {
            for id in ships {
                spawn_ship(list, f, game, helm, *id, short);
            }
        });
}

fn spawn_ship(
    list: &mut ChildSpawnerCommands,
    f: &Style,
    game: &Game,
    helm: &Helm,
    id: ShipId,
    short: bool,
) {
    const INNER: f32 = TABLE - 40.0;
    let ship = game.battle.ship(id);
    let tone = tone_of(helm.wing.chosen.contains(&id));
    let ink = f.ink(tone);
    let size = if short {
        Vec2::new((INNER - 3.0) / 2.0, 25.0)
    } else {
        Vec2::new(INNER, 50.0)
    };
    let (glyph, words) = told(game, helm.wing.standing_of(id));
    list.spawn((
        clickable(
            tone,
            Node {
                width: px(size.x),
                height: px(size.y),
                padding: UiRect::horizontal(px(8)),
                column_gap: px(9),
                justify_content: JustifyContent::FlexStart,
                overflow: Overflow::clip(),
                ..default()
            },
        ),
        observe(
            move |_: On<Activate>, keys: Res<ButtonInput<KeyCode>>, mut helm: ResMut<Helm>| {
                helm.address_ships();
                helm.wing.pick(id, keys.pressed(KeyCode::ShiftLeft));
            },
        ),
    ))
    .with_children(|line| {
        if short {
            line.spawn((
                Node {
                    width: px(4),
                    height: px(17),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(worst(ship)),
            ));
            line.spawn(f.glyph(glyph, 16.0, ink));
            line.spawn(f.bold(&ship.name, 18.0, ink));
            return;
        }
        line.spawn(close_up(f, ship.spec.class, 64.0));
        line.spawn(Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            overflow: Overflow::clip(),
            ..column(0.0)
        })
        .with_children(|pair| {
            pair.spawn(f.bold(&ship.name, 19.0, ink));
            pair.spawn(row(6.0)).with_children(|now| {
                now.spawn(f.glyph(glyph, 15.0, ink));
                now.spawn(f.text(&words, 18.0, ink));
            });
        });
        for (index, (mark, _)) in VITALS.into_iter().enumerate() {
            // Only what is wrong.
            let tint = match vital(ship, index).map_or(0, grade) {
                0 => continue,
                1 => WARN,
                _ => BAD,
            };
            line.spawn(f.glyph(mark, 18.0, if tone == Tone::Chosen { ink } else { tint }));
        }
    });
}

/// Gives an order from a button of the table.
fn tells(word: impl Fn(&Game) -> Option<Word> + Send + Sync + 'static) -> impl Bundle {
    observe(
        move |_: On<Activate>,
              mut game: ResMut<Game>,
              mut helm: ResMut<Helm>,
              online: Res<Online>| {
            if let Some(word) = word(&game) {
                give(word, &mut game, &mut helm.wing, &online);
            }
        },
    )
}

/// What to do, from how far and in which shape.
fn spawn_orders(table: &mut ChildSpawnerCommands, f: &Style, now: Standing) {
    let standing = match now.order {
        Order::Free | Order::Transit(_) => Some(0),
        Order::Focus(_) => Some(1),
        Order::Cover(_) => Some(2),
        Order::Withdraw => Some(3),
        Order::Hold(_) => None,
    };
    table
        .spawn(Node {
            margin: UiRect::top(px(4)),
            ..row(3.0)
        })
        .with_children(|line| {
            for (index, (key, glyph, name)) in ORDERS.into_iter().enumerate() {
                let tone = tone_of(standing == Some(index));
                let ink = f.ink(tone);
                line.spawn((
                    clickable(
                        tone,
                        Node {
                            flex_grow: 1.0,
                            flex_basis: px(0),
                            height: px(76),
                            flex_direction: FlexDirection::Column,
                            row_gap: px(3),
                            ..default()
                        },
                    ),
                    tells(move |game| {
                        let order = match index {
                            0 => Order::Free,
                            1 => Order::Focus(game.target?),
                            2 => Order::Cover(game.player),
                            _ => Order::Withdraw,
                        };
                        Some(Word::Go(order))
                    }),
                ))
                .with_children(|button| {
                    button.spawn(f.glyph(glyph, 22.0, ink));
                    button.spawn(f.bold(name, 18.0, ink));
                    button.spawn(tag(f, 4.0, 4.0, &relabel(key)));
                });
            }
        });
    spawn_choice(table, f, "Distância", &Stance::ALL, now.stance, |stance| {
        (stance.name(), Word::Keep(stance))
    });
    spawn_choice(table, f, "Formação", &Formation::ALL, now.shape, |shape| {
        (shape.name(), Word::Form(shape))
    });
}

/// A row of options under its name, with the one in force lit.
fn spawn_choice<T: Copy + PartialEq>(
    table: &mut ChildSpawnerCommands,
    f: &Style,
    title: &str,
    options: &[T],
    now: T,
    word: impl Fn(T) -> (&'static str, Word),
) {
    table.spawn(column(4.0)).with_children(|block| {
        block.spawn(f.text(title, 18.0, f.livery.soft));
        block.spawn(row(2.0)).with_children(|line| {
            for option in options {
                let (name, word) = word(*option);
                let tone = tone_of(*option == now);
                line.spawn((
                    clickable(
                        tone,
                        Node {
                            flex_grow: 1.0,
                            height: px(36),
                            padding: UiRect::horizontal(px(6)),
                            ..default()
                        },
                    ),
                    tells(move |_| Some(word)),
                    children![f.bold(name, 18.0, f.ink(tone))],
                ));
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::game::Setup;
    use crate::view::ui::measure;

    #[test]
    fn choosing_ships_one_by_one_and_together() {
        let mut wing = Helm::default().wing;
        wing.pick(ShipId(2), false);
        assert_eq!(wing.chosen, [ShipId(2)]);
        wing.pick(ShipId(3), true);
        assert_eq!(wing.chosen, [ShipId(2), ShipId(3)]);
        wing.pick(ShipId(2), true);
        assert_eq!(wing.chosen, [ShipId(3)]);
        wing.pick(ShipId(4), false);
        assert_eq!(wing.chosen, [ShipId(4)]);
        // The only one again: everybody listens.
        wing.pick(ShipId(4), false);
        assert_eq!(wing.chosen, []);
    }

    #[test]
    fn an_order_reaches_only_who_was_chosen() {
        let mut setup = Setup::default();
        setup.apply_even(2, 8);
        let mut game = Game::new(setup.battle(3), Mode::Custom, ShipId(0), false);
        let mut helm = Helm::default();
        let online = Online::default();
        let ships = followers(&game);
        assert_eq!(ships.len(), 3);
        helm.wing.chosen = vec![ships[0], ships[1]];
        give(
            Word::Go(Order::Withdraw),
            &mut game,
            &mut helm.wing,
            &online,
        );
        let order = |id: ShipId| helm.wing.standing_of(id).order;
        assert_eq!(order(ships[0]), Order::Withdraw);
        assert_eq!(order(ships[1]), Order::Withdraw);
        assert_eq!(order(ships[2]), Order::Free);
    }

    #[test]
    fn every_option_of_the_table_fits() {
        let shapes: f32 = Formation::ALL
            .iter()
            .map(|shape| measure(shape.name(), 18.0) + 14.0)
            .sum();
        let stances: f32 = Stance::ALL
            .iter()
            .map(|stance| measure(stance.name(), 18.0) + 14.0)
            .sum();
        assert!(
            shapes <= TABLE - 40.0 && stances <= TABLE - 40.0,
            "{shapes} {stances}"
        );
        for (_, _, name) in ORDERS {
            assert!(measure(name, 18.0) < (TABLE - 40.0) / 4.0);
        }
    }
}
