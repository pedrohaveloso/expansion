//! Damage control: the plan of our own ship over the battle, with how whole each broken part
//! is and who works on it. A click on one tells the engineers where to go first.

use super::chart::Chart;
use super::chronicle::ROLES;
use super::game::{Game, Screen, step_battle};
use super::glyphs::Glyph;
use super::keys::relabel;
use super::plan::{self, Layout, Looks, PartBox, PartInk, Piece, Seat};
use super::ui::{
    BAD, Clickable, GOOD, INK, Style, TEXT, Tone, WARN, clickable, column, photo, row, set_text,
};
use crate::sim::ship::{ModuleState, RepairFocus, Ship};
use crate::sim::spec::{ModuleKind, Role};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};

const BOARD: Vec2 = Vec2::new(1620.0, 836.0);
const PLAN: Vec2 = Vec2::new(1440.0, 520.0);
const CHIP: f32 = 44.0;
/// Workers drawn on a part.
const HANDS: usize = 3;

#[derive(Resource, Default)]
pub struct Board {
    pub open: bool,
}

#[derive(Component)]
struct BoardRoot;

/// The plan on the board.
#[derive(Component)]
struct Large;

/// How whole a part is, once it is not.
#[derive(Component)]
struct ShareBar(usize);

#[derive(Component)]
struct ShareLine(usize);

#[derive(Component)]
struct ShareText(usize);

#[derive(Component)]
struct Hand(usize, usize);

/// People of a trade still standing.
#[derive(Component)]
struct TradeText(Role);

#[derive(Component)]
struct Tip;

#[derive(Component, Clone, Copy)]
enum TipText {
    Name,
    Why,
}

#[derive(Component)]
struct FocusButton(RepairFocus);

#[derive(Component)]
struct FocusInk(RepairFocus);

pub struct DamagePlugin;

impl Plugin for DamagePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Board>()
            .add_systems(OnEnter(Screen::Battle), close)
            .add_systems(
                Update,
                (toggle, paint_parts, count_people, paint_focus, explain)
                    .chain()
                    .after(step_battle)
                    .run_if(in_state(Screen::Battle)),
            );
    }
}

fn close(mut board: ResMut<Board>) {
    *board = Board::default();
}

fn toggle(
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<Game>,
    mut chart: ResMut<Chart>,
    mut board: ResMut<Board>,
    mut root: Single<&mut Visibility, With<BoardRoot>>,
) {
    let blocked = game.hold.menu || game.reported || game.is_out();
    if keys.just_pressed(KeyCode::KeyN) && !blocked {
        board.open = !board.open;
        if chart.open {
            chart.close(&mut game.hold);
        }
    } else if blocked || chart.open {
        board.open = false;
    }
    root.set_if_neq(if board.open {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
}

/// Colour of the words about a part in some state.
pub fn state_color(state: ModuleState) -> Color {
    match state {
        ModuleState::Working => GOOD,
        ModuleState::Damaged => WARN,
        ModuleState::Critical | ModuleState::Destroyed => BAD,
    }
}

/// Name of a part, short enough for its box.
fn short(kind: ModuleKind, width: f32) -> &'static str {
    let fits = |words: &str| words.chars().count() as f32 * 10.2 < width - 8.0;
    let name = match kind {
        ModuleKind::Tank => "Tanque",
        ModuleKind::Engineering => "Avarias",
        ModuleKind::Magazine => "Paiol",
        ModuleKind::Quarters if !fits(kind.name()) => "Suporte",
        kind => kind.name(),
    };
    if fits(name) { name } else { "" }
}

/// What the ship loses with a part.
fn why(kind: ModuleKind) -> &'static str {
    match kind {
        ModuleKind::Bridge => "Sem ela, a nave fica sem leme até outra equipe assumir.",
        ModuleKind::Engineering => "Sem ele, os consertos e o combate a incêndio ficam lentos.",
        ModuleKind::Quarters => "Mantém o ar da cabine e ajuda a tripulação a se recuperar.",
        ModuleKind::Reactor => "Alimenta o motor e as armas. Se falhar, pode explodir.",
        ModuleKind::Drive => "Empurra a nave.",
        ModuleKind::Tank => "Leva o propelente. Furado, perde o que tem dentro.",
        ModuleKind::Magazine => "Guarda os mísseis e os projéteis. Pode explodir.",
        ModuleKind::Sensors => "Sem eles, os canhões e a railgun perdem precisão.",
        ModuleKind::Thrusters => "Viram a nave e a empurram de lado.",
        ModuleKind::Radiator => "Joga o calor fora.",
        ModuleKind::Pdc => "Derruba mísseis e atira em quem chega perto.",
        ModuleKind::Railgun => "A arma principal contra naves.",
        ModuleKind::Tube => "Lança os mísseis.",
        ModuleKind::Special => "Leva a arma especial da nave.",
        ModuleKind::Hangar => "Lança e recolhe os caças.",
    }
}

/// Sends the engineers to a part first, or lets them choose again.
fn ask_for(game: &mut Game, module: usize) {
    let player = game.player.0;
    let ship = &mut game.battle.ships[player];
    let again = ship.controls.repair_first == Some(module);
    if again {
        ship.controls.repair_first = None;
    } else if needs_work(ship, module) {
        ship.controls.repair_first = Some(module);
    }
}

fn needs_work(ship: &Ship, module: usize) -> bool {
    ship.is_repairable(module) || ship.modules[module].integrity < 0.995 && !is_gone(ship, module)
}

fn is_gone(ship: &Ship, module: usize) -> bool {
    ship.modules[module].integrity <= 0.0 && !ship.is_repairable(module)
}

const FOCUSES: [(RepairFocus, Glyph, &str); 4] = [
    (RepairFocus::Balanced, Glyph::Clock, "O mais urgente"),
    (RepairFocus::Mobility, Glyph::Drive, "Motor e manobra"),
    (RepairFocus::Weapons, Glyph::Railgun, "Armas e sensores"),
    (RepairFocus::Survival, Glyph::Reactor, "Reator e tripulação"),
];

pub fn spawn_board(root: &mut ChildSpawnerCommands, f: &Style, me: &Ship) {
    root.spawn((
        BoardRoot,
        Visibility::Hidden,
        GlobalZIndex(6),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|center| {
        center
            .spawn((
                Node {
                    width: px(BOARD.x),
                    height: px(BOARD.y),
                    padding: UiRect::axes(px(46), px(28)),
                    ..column(20.0)
                },
                f.plate(),
            ))
            .with_children(|board| {
                board
                    .spawn(Node {
                        justify_content: JustifyContent::SpaceBetween,
                        ..row(20.0)
                    })
                    .with_children(|head| {
                        head.spawn(Node {
                            align_items: AlignItems::Baseline,
                            ..row(18.0)
                        })
                        .with_children(|name| {
                            name.spawn(f.bold(&me.name, 36.0, TEXT));
                            name.spawn(f.text(me.spec.name, 22.0, f.livery.soft));
                        });
                        head.spawn(row(30.0)).with_children(|people| {
                            for (role, glyph) in ROLES {
                                people.spawn(row(8.0)).with_children(|trade| {
                                    trade.spawn(f.glyph(glyph, 22.0, f.livery.soft));
                                    trade.spawn((f.bold("", 21.0, TEXT), TradeText(role)));
                                });
                            }
                            people.spawn(f.key(&relabel("N")));
                        });
                    });
                board
                    .spawn((
                        Node {
                            height: px(604),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(f.livery.deep),
                    ))
                    .with_children(|well| {
                        let layout = Layout::of(&me.spec, PLAN, CHIP);
                        let looks = Looks::whole(&me.spec);
                        let plan =
                            plan::spawn(well, f, &layout, looks, 34.0, |part, plan, piece| {
                                dress(part, f, plan, piece);
                            });
                        well.commands_mut().entity(plan).insert(Large);
                        // Under the plan, where it hides none of the parts.
                        well.spawn((
                            Tip,
                            Visibility::Hidden,
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(18),
                                bottom: px(7),
                                align_items: AlignItems::Baseline,
                                ..row(12.0)
                            },
                            Pickable::IGNORE,
                        ))
                        .with_children(|tip| {
                            tip.spawn((f.bold("", 20.0, TEXT), TipText::Name));
                            tip.spawn((f.text("", 19.0, f.livery.soft), TipText::Why));
                        });
                    });
                board.spawn(row(2.0)).with_children(|choices| {
                    for (focus, glyph, name) in FOCUSES {
                        spawn_focus(choices, f, focus, glyph, name);
                    }
                });
            });
    });
}

fn spawn_focus(
    choices: &mut ChildSpawnerCommands,
    f: &Style,
    focus: RepairFocus,
    glyph: Glyph,
    name: &str,
) {
    choices
        .spawn((
            FocusButton(focus),
            clickable(
                Tone::Plain,
                Node {
                    height: px(70),
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    column_gap: px(12),
                    ..default()
                },
            ),
            observe(move |_: On<Activate>, mut game: ResMut<Game>| {
                let player = game.player.0;
                let controls = &mut game.battle.ships[player].controls;
                controls.repair_focus = focus;
                controls.repair_first = None;
            }),
        ))
        .with_children(|button| {
            button.spawn((f.glyph(glyph, 26.0, TEXT), FocusInk(focus)));
            button.spawn((f.bold(name, 21.0, TEXT), FocusInk(focus)));
        });
}

/// Height that a pictogram, a name and a number need one under the other.
const STACK: f32 = 92.0;

/// Workers there is room for beside the percentage of a part.
fn hands_that_fit(wide: f32) -> usize {
    (((wide - 50.0) / 23.0) as usize).clamp(1, HANDS)
}

/// Name, state and workers of a part, inside its own box.
fn dress(part: &mut EntityCommands, f: &Style, plan: Entity, piece: &Piece) {
    let module = piece.module;
    let (wide, tall) = (piece.area.width(), piece.area.height());
    let ink = || PartInk::on(plan, module);
    part.insert((
        Button,
        Hovered::default(),
        observe(move |_: On<Activate>, mut game: ResMut<Game>| ask_for(&mut game, module)),
    ));
    // The bar along the bottom keeps its own room.
    part.entry::<Node>().and_modify(|mut node| {
        node.padding.bottom = px(8);
    });
    // Wide and low parts are read in one line, the others from top to bottom.
    let low = tall < STACK && wide > 170.0;
    if low {
        part.entry::<Node>().and_modify(|mut node| {
            node.flex_direction = FlexDirection::Row;
            node.column_gap = px(10);
        });
    }
    part.with_children(|part| {
        if piece.seat == Seat::Inside && wide > 56.0 && tall > 56.0 {
            let name = if low {
                short(piece.kind, wide - 130.0)
            } else {
                short(piece.kind, wide)
            };
            let room = low || tall > STACK;
            if !name.is_empty() && room {
                part.spawn((f.bold(name, 19.0, TEXT), ink(), Pickable::IGNORE));
            }
            part.spawn((
                ShareLine(module),
                Pickable::IGNORE,
                Node {
                    display: Display::None,
                    ..row(5.0)
                },
            ))
            .with_children(|line| {
                line.spawn((
                    f.bold("", 19.0, TEXT),
                    ShareText(module),
                    ink(),
                    Pickable::IGNORE,
                ));
                for hand in 0..hands_that_fit(wide) {
                    let (image, _) = photo(f.glyph_image(Glyph::Crew), 18.0, 18.0);
                    line.spawn((
                        Hand(module, hand),
                        image,
                        Node {
                            width: px(18),
                            height: px(18),
                            display: Display::None,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ));
                }
            });
        }
        part.spawn((
            ShareBar(module),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                bottom: px(0),
                height: px(6),
                width: percent(0),
                ..default()
            },
            BackgroundColor(INK),
            Pickable::IGNORE,
        ));
    });
}

fn paint_parts(
    game: Res<Game>,
    board: Res<Board>,
    boxes: Query<(&PartBox, &Hovered)>,
    mut looks: Single<&mut Looks, With<Large>>,
    mut bars: Query<(&ShareBar, &mut Node, &mut BackgroundColor), Without<ShareLine>>,
    mut lines: Query<(&ShareLine, &mut Node), (Without<ShareBar>, Without<Hand>)>,
    mut texts: Query<(&ShareText, &mut Text)>,
    mut hands: Query<(&Hand, &mut Node, &mut ImageNode), Without<ShareBar>>,
) {
    if !board.open {
        return;
    }
    let me = game.me();
    let under = boxes.iter().find(|(_, hovered)| hovered.get());
    let under = under.map(|(part, _)| part.module);
    looks.set_if_neq(Looks::of(me, |module| {
        me.controls.repair_first == Some(module) || under == Some(module)
    }));
    let whole = |module: usize| me.modules[module].integrity;
    // Pale on a dark box, dark on a bright one.
    let ink = |module: usize| match me.modules[module].state() {
        ModuleState::Damaged => INK,
        ModuleState::Working | ModuleState::Critical | ModuleState::Destroyed => TEXT,
    };
    for (bar, mut node, mut fill) in &mut bars {
        // Whole parts have nothing to tell.
        let width = percent(if whole(bar.0) < 0.995 {
            whole(bar.0) as f32 * 100.0
        } else {
            0.0
        });
        if node.width != width {
            node.width = width;
        }
        fill.set_if_neq(BackgroundColor(ink(bar.0)));
    }
    for (line, mut node) in &mut lines {
        let display = if whole(line.0) < 0.995 {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    for (share, mut text) in &mut texts {
        set_text(&mut text, share_of(me, share.0));
    }
    let works = me.works();
    for (hand, mut node, mut image) in &mut hands {
        let work = works.iter().find(|work| work.module == hand.0);
        // Solid for whoever is there, faint for whoever is on the way.
        let light = work.and_then(|work| match hand.1 {
            at if at < work.present => Some(1.0),
            at if at < work.present + work.coming => Some(0.4),
            _ => None,
        });
        let display = if light.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        let tint = ink(hand.0).with_alpha(light.unwrap_or(1.0));
        if image.color != tint {
            image.color = tint;
        }
    }
}

/// Fit people of each trade out of all there were.
fn count_people(
    game: Res<Game>,
    board: Res<Board>,
    mut texts: Query<(&TradeText, &mut Text, &mut TextColor)>,
) {
    if !board.open {
        return;
    }
    let me = game.me();
    for (trade, mut text, mut color) in &mut texts {
        let squads = me.crew.iter().filter(|squad| squad.role == trade.0);
        let (fit, all) = squads.fold((0, 0), |(fit, all), squad| {
            (fit + u32::from(squad.fit), all + squad.aboard())
        });
        set_text(&mut text, format!("{fit}/{all}"));
        color.set_if_neq(TextColor(match me.role_share(trade.0) {
            share if share > 0.85 => TEXT,
            share if share > 0.4 => WARN,
            _ => BAD,
        }));
    }
}

fn share_of(ship: &Ship, module: usize) -> String {
    if is_gone(ship, module) {
        "perdido".into()
    } else {
        format!("{:.0}%", ship.modules[module].integrity * 100.0)
    }
}

fn paint_focus(
    game: Res<Game>,
    mut buttons: Query<(&FocusButton, &mut Clickable)>,
    mut inks: Query<(&FocusInk, &mut TextColor)>,
    mut marks: Query<(&FocusInk, &mut ImageNode)>,
) {
    let controls = &game.me().controls;
    let chosen =
        |focus: RepairFocus| controls.repair_first.is_none() && controls.repair_focus == focus;
    for (button, mut tone) in &mut buttons {
        let wanted = if chosen(button.0) {
            Tone::Chosen
        } else {
            Tone::Plain
        };
        if tone.0 != wanted {
            tone.0 = wanted;
        }
    }
    let ink = |focus: RepairFocus| if chosen(focus) { INK } else { TEXT };
    for (mark, mut color) in &mut inks {
        color.set_if_neq(TextColor(ink(mark.0)));
    }
    for (mark, mut image) in &mut marks {
        if image.color != ink(mark.0) {
            image.color = ink(mark.0);
        }
    }
}

/// What the part under the pointer is for.
fn explain(
    game: Res<Game>,
    board: Res<Board>,
    boxes: Query<(&PartBox, &Hovered)>,
    mut tip: Single<&mut Visibility, With<Tip>>,
    mut texts: Query<(&TipText, &mut Text)>,
) {
    let under = boxes.iter().find(|(_, hovered)| hovered.get());
    let (Some((part, _)), true) = (under, board.open) else {
        tip.set_if_neq(Visibility::Hidden);
        return;
    };
    tip.set_if_neq(Visibility::Inherited);
    let me = game.me();
    let kind = me.modules[part.module].kind;
    let share = share_of(me, part.module);
    for (which, mut text) in &mut texts {
        let content = match which {
            TipText::Name if me.modules[part.module].integrity < 0.995 => {
                format!("{}, {share}", kind.name())
            }
            TipText::Name => kind.name().into(),
            TipText::Why => why(kind).into(),
        };
        set_text(&mut text, content);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::spec::ShipClass;
    use crate::view::game::{Mode, Setup};

    fn game(class: ShipClass) -> Game {
        let setup = Setup {
            player: class,
            ..default()
        };
        Game::new(setup.battle(5), Mode::Custom, crate::sim::ShipId(0), false)
    }

    #[test]
    fn asking_twice_gives_the_choice_back_to_the_engineers() {
        let mut game = game(ShipClass::Adriatic);
        for module in [3, 5] {
            game.battle.ships[0].modules[module].integrity = 0.4;
        }
        ask_for(&mut game, 3);
        assert_eq!(game.me().controls.repair_first, Some(3));
        ask_for(&mut game, 5);
        assert_eq!(game.me().controls.repair_first, Some(5));
        ask_for(&mut game, 5);
        assert_eq!(game.me().controls.repair_first, None);
    }

    #[test]
    fn nobody_is_sent_to_a_whole_part() {
        let mut game = game(ShipClass::Adriatic);
        ask_for(&mut game, 3);
        assert_eq!(game.me().controls.repair_first, None);
    }

    #[test]
    fn a_narrow_part_shows_fewer_workers() {
        for (wide, hands) in [(57.0, 1), (98.0, 2), (120.0, 3), (400.0, 3)] {
            assert_eq!(hands_that_fit(wide), hands);
        }
    }

    #[test]
    fn a_name_always_fits_its_box() {
        assert_eq!(short(ModuleKind::Quarters, 200.0), "Suporte de vida");
        assert_eq!(short(ModuleKind::Quarters, 90.0), "Suporte");
        assert_eq!(short(ModuleKind::Quarters, 40.0), "");
    }
}
