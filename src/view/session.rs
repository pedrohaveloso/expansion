//! What surrounds a battle: pausing, the flow of time, and the report when it ends.

use super::camera::grab;
use super::game::{Game, Mode, Plan, Screen, Setup, launch, step_battle};
use super::glyphs::Glyph;
use super::menu::Page;
use super::munitions::Bench;
use super::online::{Companion, Online, spawn_companions};
use super::portraits::close_up;
use super::settings::spawn_form;
use super::tree::Errand;
use super::ui::{
    BAD, Clickable, GOOD, Style, TEXT, Tone, WARN, clickable, column, row, side_color,
};
use crate::sim::damage::Weapon;
use crate::sim::hangar::FLIGHTS;
use crate::sim::mission::{Fate, Tally};
use crate::sim::scenario::OPERATIONS;
use crate::sim::ship::{Health, Ship};
use crate::sim::spec::Faction;
use crate::sim::{Battle, ShipId, Verdict};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};
use bevy::window::{CursorOptions, PrimaryWindow};

/// Real seconds between the end of a battle and its report.
const REPORT_DELAY: f32 = 4.0;
const RATES: [f64; 5] = [0.25, 0.5, 1.0, 2.0, 4.0];

#[derive(Component)]
struct PauseMenu(Vec<Companion>);

#[derive(Component)]
struct ReportScreen;

pub struct SessionPlugin;

impl Plugin for SessionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (session_keys, toggle_pause_menu, open_report, hold_cursor)
                .chain()
                .after(step_battle)
                .run_if(in_state(Screen::Battle)),
        );
    }
}

fn session_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut board: ResMut<super::damage::Board>,
    mut chart: ResMut<super::chart::Chart>,
    mut helm: ResMut<super::camera::Helm>,
    mut game: ResMut<Game>,
) {
    if game.reported || game.hold.loading {
        return;
    }
    if keys.just_pressed(KeyCode::Escape) {
        // It closes what is open, the topmost first, and only then opens the menu.
        if game.hold.menu {
            game.hold.menu = false;
        } else if helm.help {
            helm.help = false;
        } else if board.open {
            board.open = false;
        } else if chart.open {
            chart.close(&mut game.hold);
        } else if game.is_aside() {
            helm.come_back(&mut game);
        } else {
            game.hold.menu = true;
        }
    }
    if game.hold.menu {
        return;
    }
    if game.online {
        // Time belongs to everybody.
        return;
    }
    if keys.any_just_pressed([KeyCode::KeyQ, KeyCode::Enter]) {
        if game.is_out() && !game.replay {
            // Nothing left to command: skip to the outcome.
            game.conclude();
        } else {
            game.hold.tactical = !game.hold.tactical;
        }
    }
    let shift =
        i8::from(keys.just_pressed(KeyCode::Period)) - i8::from(keys.just_pressed(KeyCode::Comma));
    if shift != 0 {
        game.rate = shifted_rate(game.rate, shift);
    }
}

fn shifted_rate(rate: f64, shift: i8) -> f64 {
    let at = RATES
        .iter()
        .position(|step| (step - rate).abs() < 1e-9)
        .unwrap_or(2);
    RATES[at
        .saturating_add_signed(isize::from(shift))
        .min(RATES.len() - 1)]
}

fn hold_cursor(
    game: Res<Game>,
    options: Res<super::Options>,
    chart: Res<super::chart::Chart>,
    board: Res<super::damage::Board>,
    window: Single<(&Window, &mut CursorOptions), With<PrimaryWindow>>,
) {
    let (window, mut cursor) = window.into_inner();
    let held = window.focused
        && !options.demo
        && !options.tour
        && !game.hold.menu
        && !game.reported
        && !chart.open
        && !board.open;
    if cursor.visible == held {
        grab(&mut cursor, held);
    }
}

/// Sheet of metal in the middle of the screen.
fn sheet(f: &Style, width: f32) -> impl Bundle {
    (
        Node {
            width: px(width),
            padding: UiRect::axes(px(44), px(34)),
            ..column(14.0)
        },
        f.plate(),
    )
}

fn curtain() -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
        GlobalZIndex(20),
        DespawnOnExit(Screen::Battle),
    )
}

fn toggle_pause_menu(
    mut commands: Commands,
    game: Res<Game>,
    style: Res<Style>,
    online: Res<Online>,
    menus: Query<(Entity, &PauseMenu)>,
) {
    let players = online.players(game.me().spec.class);
    let mut open = false;
    for (entity, menu) in &menus {
        // Somebody may come or go while it is open.
        if game.hold.menu && menu.0 == players {
            open = true;
        } else {
            commands.entity(entity).despawn();
        }
    }
    if open || !game.hold.menu {
        return;
    }
    let f = &*style;
    let guest = game.battle.is_replica();
    let campaign = game.mode == Mode::Campaign && !guest;
    commands
        .spawn((PauseMenu(players.clone()), curtain()))
        .with_children(|screen| {
            screen.spawn(sheet(f, 800.0)).with_children(|page| {
                let title = if game.online { "Menu" } else { "Pausa" };
                page.spawn(f.bold(title, 56.0, f.livery.pale));
                if game.online {
                    spawn_companions(page, f, &players);
                }
                spawn_form(page, f, 712.0, 44.0);
                page.spawn(row(8.0)).with_children(|line| {
                    line.spawn((
                        f.action(Tone::Primary, None, "Continuar", Some("Esc")),
                        observe(|_: On<Activate>, mut game: ResMut<Game>| game.hold.menu = false),
                    ));
                    if !campaign && !guest {
                        line.spawn((
                            f.action(Tone::Plain, Some(Glyph::Reload), "Recomeçar", None),
                            observe(replay),
                        ));
                    }
                    let leave = if game.replay {
                        "Sair"
                    } else if campaign {
                        "Bater em retirada"
                    } else {
                        "Abandonar batalha"
                    };
                    line.spawn((
                        f.action(Tone::Danger, Some(Glyph::Exit), leave, None),
                        observe(abandon),
                    ));
                });
            });
        });
}

/// Shows the battle that has just ended once more, from any point of view.
fn rerun(
    _: On<Activate>,
    mut commands: Commands,
    plan: Res<Plan>,
    mut game: ResMut<Game>,
    mut next: ResMut<NextState<Screen>>,
) {
    let tape = std::mem::take(&mut game.tape).rewind();
    commands.insert_resource(Game::again(&plan, tape));
    next.set(Screen::Battle);
}

fn replay(
    _: On<Activate>,
    commands: Commands,
    plan: Res<Plan>,
    setup: Res<Setup>,
    game: Res<Game>,
    next: ResMut<NextState<Screen>>,
) {
    // People may have come, gone or changed ships since.
    let mut plan = plan.clone();
    plan.setup.guests.clone_from(&setup.guests);
    plan.setup.captain.clone_from(&setup.captain);
    launch(commands, &plan, game.demo, next);
}

/// In a campaign, leaving means the squadron breaks off, with everything that costs.
fn abandon(_: On<Activate>, mut game: ResMut<Game>, mut next: ResMut<NextState<Screen>>) {
    if game.mode == Mode::Campaign && !game.battle.is_replica() && !game.replay {
        game.hold.menu = false;
        game.conclude();
    } else {
        next.set(Screen::Menu);
    }
}

fn open_report(
    mut commands: Commands,
    time: Res<Time>,
    style: Res<Style>,
    progress: Res<super::tree::Progress>,
    mut log: ResMut<super::chronicle::Chronicle>,
    mut game: ResMut<Game>,
) {
    let Some(verdict) = game.verdict else {
        return;
    };
    if game.reported {
        return;
    }
    game.over_for += time.delta_secs();
    if game.over_for < REPORT_DELAY {
        return;
    }
    game.reported = true;
    let f = &*style;
    let game = &*game;
    let lost = game.battle.tallies[game.player.0].fate.is_some();
    commands
        .spawn((ReportScreen, curtain()))
        .with_children(|screen| {
            screen.spawn(sheet(f, REPORT)).with_children(|page| {
                spawn_heading(page, f, game, verdict, progress.0.last, !log.is_blank());
                if !log.is_blank() {
                    page.spawn((Body(Tab::Hits), column(12.0)))
                        .with_children(|hits| {
                            super::chronicle::spawn(hits, f, &mut log, lost, game.battle.time);
                        });
                }
                let shown = if log.is_blank() {
                    Display::Flex
                } else {
                    Display::None
                };
                page.spawn((
                    Body(Tab::Ships),
                    Node {
                        display: shown,
                        min_height: px(300),
                        ..column(12.0)
                    },
                ))
                .with_children(|ships| {
                    spawn_scoreboard(ships, f, &game.battle, game.me().team);
                });
                spawn_ways_out(page, f, game);
            });
        });
}

/// Width of the report, margins included.
const REPORT: f32 = super::chronicle::WIDTH + 88.0;

/// The two halves of the report: what the shots did, and how each ship ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Hits,
    Ships,
}

#[derive(Component)]
struct Body(Tab);

#[derive(Component)]
struct TabButton(Tab);

#[derive(Component)]
struct TabInk(Tab);

fn turn_to(tab: Tab) -> impl Bundle {
    observe(
        move |_: On<Activate>,
              mut bodies: Query<(&Body, &mut Node)>,
              mut buttons: Query<(&TabButton, &mut Clickable)>,
              mut inks: Query<(&TabInk, &mut TextColor)>,
              style: Res<Style>| {
            for (body, mut node) in &mut bodies {
                node.display = if body.0 == tab {
                    Display::Flex
                } else {
                    Display::None
                };
            }
            let tone = |other: Tab| {
                if other == tab {
                    Tone::Chosen
                } else {
                    Tone::Plain
                }
            };
            for (button, mut paint) in &mut buttons {
                paint.0 = tone(button.0);
            }
            for (ink, mut color) in &mut inks {
                color.0 = style.ink(tone(ink.0));
            }
        },
    )
}

fn spawn_heading(
    page: &mut ChildSpawnerCommands,
    f: &Style,
    game: &Game,
    verdict: Verdict,
    earned: Option<(Faction, u32)>,
    tabs: bool,
) {
    page.spawn(Node {
        justify_content: JustifyContent::SpaceBetween,
        ..row(30.0)
    })
    .with_children(|head| {
        let (title, tint) = headline(game, verdict);
        head.spawn(f.bold(&title, 52.0, tint));
        head.spawn(row(30.0)).with_children(|facts| {
            let mut fact = |glyph: Glyph, value: &str| {
                facts.spawn(row(9.0)).with_children(|fact| {
                    fact.spawn(f.glyph(glyph, 23.0, f.livery.soft));
                    fact.spawn(f.bold(value, 22.0, f.livery.pale));
                });
            };
            let time = game.battle.time as u32;
            fact(Glyph::Clock, &format!("{}:{:02}", time / 60, time % 60));
            let (saved, aboard) = survivors(game.me());
            fact(Glyph::Crew, &format!("{saved} de {aboard}"));
            if let Some((faction, amount)) = earned {
                facts.spawn(row(9.0)).with_children(|fact| {
                    fact.spawn(f.flag(faction, 30.0));
                    fact.spawn(f.glyph(Glyph::Research, 23.0, f.livery.mark));
                    fact.spawn(f.bold(&format!("+{amount}"), 22.0, f.livery.mark));
                });
            }
            if tabs {
                facts.spawn(row(2.0)).with_children(|pair| {
                    for (tab, name) in [(Tab::Hits, "Acertos"), (Tab::Ships, "Naves")] {
                        let tone = if tab == Tab::Hits {
                            Tone::Chosen
                        } else {
                            Tone::Plain
                        };
                        let node = Node {
                            height: px(42),
                            padding: UiRect::horizontal(px(16)),
                            ..default()
                        };
                        pair.spawn((TabButton(tab), clickable(tone, node), turn_to(tab)))
                            .with_child((f.bold(name, 19.0, f.ink(tone)), TabInk(tab)));
                    }
                });
            }
        });
    });
    for line in summary(game, verdict) {
        page.spawn(f.paragraph(&line, 21.0, f.livery.soft));
    }
}

fn spawn_ways_out(page: &mut ChildSpawnerCommands, f: &Style, game: &Game) {
    page.spawn(Node {
        margin: UiRect::top(px(8)),
        justify_content: JustifyContent::FlexEnd,
        ..row(3.0)
    })
    .with_children(|line| {
        if game.can_replay() {
            line.spawn((
                f.action(Tone::Plain, Some(Glyph::Hunter), "Rever", None),
                observe(rerun),
            ));
        }
        let guest = game.battle.is_replica();
        let label = match (guest, game.mode) {
            (true, _) => "Voltar à sala",
            (false, Mode::Campaign) => "Voltar ao mapa",
            (false, _) => {
                line.spawn((
                    f.action(Tone::Plain, Some(Glyph::Reload), "Jogar de novo", None),
                    observe(replay),
                ));
                if !game.online {
                    line.spawn((
                        f.action(Tone::Plain, Some(Glyph::Wrench), "Oficina", None),
                        observe(
                            |_: On<Activate>,
                             mut page: ResMut<Page>,
                             mut next: ResMut<NextState<Screen>>| {
                                *page = Page::Munitions(Bench::Ship(Errand::Browse));
                                next.set(Screen::Menu);
                            },
                        ),
                    ));
                }
                "Continuar"
            }
        };
        line.spawn((f.action(Tone::Primary, None, label, None), observe(leave)));
    });
}

fn leave(_: On<Activate>, mut next: ResMut<NextState<Screen>>) {
    next.set(Screen::Menu);
}

fn headline(game: &Game, verdict: Verdict) -> (String, Color) {
    if game.mode == Mode::Survival {
        return (
            format!("Você chegou à onda {}", game.battle.director.wave),
            WARN,
        );
    }
    match verdict {
        Verdict::Won(team) if team == game.me().team => ("Vitória".into(), GOOD),
        Verdict::Won(_) => ("Derrota".into(), BAD),
        Verdict::Draw | Verdict::Ongoing => ("Ninguém venceu".into(), WARN),
    }
}

/// How it ended for us, and advice after a defeat. The numbers are on the table below.
fn summary(game: &Game, verdict: Verdict) -> Vec<String> {
    let mut lines = vec![ending(&game.battle, game.player)];
    if let Mode::Operation(index) = game.mode
        && verdict != Verdict::Won(game.me().team)
    {
        lines.push(OPERATIONS[index].advice.to_string());
    }
    lines
}

/// People who came back, and how many had left.
fn survivors(ship: &Ship) -> (usize, usize) {
    let alive = ship
        .crew
        .iter()
        .filter(|c| c.health != Health::Dead)
        .count();
    (if ship.destroyed { 0 } else { alive }, ship.crew.len())
}

/// One sentence on how a ship ended and by whose hand.
pub fn ending(battle: &Battle, id: ShipId) -> String {
    let ship = battle.ship(id);
    let name = &ship.name;
    let Some((fate, by)) = battle.tallies[id.0].fate else {
        let broken = ship.modules.iter().filter(|m| m.integrity <= 0.0).count();
        return match broken {
            0 => format!("{name} terminou inteira."),
            1 => format!("{name} terminou com um sistema destruído."),
            _ => format!("{name} terminou com {broken} sistemas destruídos."),
        };
    };
    let hand = by.map_or(String::new(), |(killer, weapon)| {
        let tool = match weapon {
            Weapon::Slug => "um tiro de railgun",
            Weapon::Torpedo | Weapon::Fragment => "um míssil",
            Weapon::Pdc => "os canhões",
            Weapon::Shell => "um obus",
            Weapon::Coil => "um projétil guiado",
            Weapon::Rocket => "uma salva de foguetes",
            Weapon::Laser => "o laser",
        };
        format!(", depois de {tool} de {}", battle.ship(killer).name)
    });
    match fate {
        Fate::ReactorExploded => format!("O reator de {name} explodiu{hand}."),
        Fate::MagazineExploded => format!("O paiol de {name} detonou{hand}."),
        Fate::Collision => format!("{name} se partiu numa colisão."),
        Fate::CargoExploded => format!("A carga de {name} explodiu{hand}."),
        Fate::CrewLost => format!("{name} perdeu toda a tripulação{hand}."),
        Fate::Disabled => format!("{name} ficou à deriva, sem motor nem armas{hand}."),
        Fate::Withdrew => format!("{name} deixou a batalha."),
    }
}

fn outcome(ship: &Ship, tally: &Tally) -> (&'static str, Color) {
    match tally.fate {
        Some((Fate::ReactorExploded, _)) => ("Reator explodiu", BAD),
        Some((Fate::MagazineExploded, _)) => ("Paiol detonou", BAD),
        Some((Fate::Collision, _)) => ("Colisão", BAD),
        Some((Fate::CargoExploded, _)) => ("Carga explodiu", BAD),
        Some((Fate::CrewLost, _)) => ("Sem tripulação", BAD),
        Some((Fate::Disabled, _)) => ("À deriva", BAD),
        Some((Fate::Withdrew, _)) => ("Recuou", WARN),
        None if ship.modules.iter().any(|m| m.integrity < 0.3) => ("Avariada", WARN),
        None => ("Em condições", GOOD),
    }
}

const COLUMNS: [(Option<Glyph>, &str, f32); 7] = [
    (None, "", 86.0),
    (None, "Nave", 330.0),
    (None, "Situação", 190.0),
    (Some(Glyph::Skull), "Abates", 110.0),
    (Some(Glyph::Railgun), "Railgun", 120.0),
    (Some(Glyph::Missiles), "Mísseis", 120.0),
    (Some(Glyph::Turret), "Interceptados", 130.0),
];

fn spawn_scoreboard(page: &mut ChildSpawnerCommands, f: &Style, battle: &Battle, ours: u8) {
    /// More would not fit on a 1080-line screen.
    const LIMIT: usize = 16;
    let paint = &f.livery;
    // Whoever did the most comes first, our side on top.
    let mut order: Vec<usize> = (0..battle.ships.len())
        // What craft did is written beside their carrier.
        .filter(|&index| battle.ships[index].berth.is_none())
        .collect();
    order.sort_by_key(|&index| {
        let tally = &battle.tallies[index];
        let deeds = tally.kills.len() * 100 + (tally.slugs_hit + tally.torpedoes_hit) as usize;
        (battle.ships[index].team != ours, std::cmp::Reverse(deeds))
    });
    let hidden = order.len().saturating_sub(LIMIT);
    // Large battles get lower rows, so the whole table still fits.
    let height = if order.len() > 8 { 30.0 } else { 44.0 };
    page.spawn(column(2.0)).with_children(|table| {
        table
            .spawn(Node {
                padding: UiRect::horizontal(px(10)),
                height: px(28),
                ..row(0.0)
            })
            .with_children(|head| {
                for (glyph, title, width) in COLUMNS {
                    head.spawn(Node {
                        width: px(width),
                        ..row(6.0)
                    })
                    .with_children(|cell| {
                        if let Some(glyph) = glyph {
                            cell.spawn(f.glyph(glyph, 17.0, paint.soft));
                        }
                        cell.spawn(f.text(title, 18.0, paint.soft));
                    });
                }
            });
        for index in order.into_iter().take(LIMIT) {
            let (ship, tally) = (&battle.ships[index], &battle.tallies[index]);
            let (state, tint) = outcome(ship, tally);
            let side = side_color(ship, ours);
            let share = |hit: u32, fired: u32| (format!("{hit}/{fired}"), TEXT);
            let cells = [
                (state.to_string(), tint),
                (tally.kills.len().to_string(), TEXT),
                share(tally.slugs_hit, tally.slugs_fired),
                share(tally.torpedoes_hit, tally.torpedoes_fired),
                (tally.torpedoes_stopped.to_string(), TEXT),
            ];
            table
                .spawn((
                    Node {
                        padding: UiRect::horizontal(px(10)),
                        height: px(height),
                        ..row(0.0)
                    },
                    BackgroundColor(paint.deep),
                ))
                .with_children(|line| {
                    line.spawn(Node {
                        width: px(COLUMNS[0].2),
                        ..default()
                    })
                    .with_child(close_up(f, ship.spec.class, height * 1.7));
                    line.spawn(Node {
                        width: px(COLUMNS[1].2),
                        ..row(10.0)
                    })
                    .with_children(|name| {
                        name.spawn(f.bold(&ship.name, 20.0, side));
                        name.spawn(f.text(ship.spec.name, 18.0, paint.soft));
                        if ship.spec.wing > 0 {
                            let lost: usize = (0..FLIGHTS.len())
                                .map(|flight| battle.muster(ship.id, flight).lost)
                                .sum();
                            let left = ship.spec.wing - lost.min(ship.spec.wing);
                            name.spawn(f.glyph(Glyph::Craft, 15.0, paint.soft));
                            let words = format!("{left}/{}", ship.spec.wing);
                            name.spawn(f.bold(&words, 18.0, paint.soft));
                        }
                    });
                    for ((text, tint), (_, _, width)) in cells.into_iter().zip(&COLUMNS[2..]) {
                        line.spawn(Node {
                            width: px(*width),
                            ..default()
                        })
                        .with_child(f.bold(&text, 19.0, tint));
                    }
                });
        }
        if hidden > 0 {
            table.spawn(f.text(&format!("e mais {hidden}"), 18.0, paint.soft));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::spec::ShipClass;

    #[test]
    fn escape_closes_what_is_open_before_opening_the_menu() {
        use crate::view::camera::Helm;
        use crate::view::chart::Chart;
        use crate::view::damage::Board;
        use crate::view::game::Setup;
        use bevy::ecs::system::RunSystemOnce;
        let battle = Setup::default().battle(3);
        let mut world = World::new();
        world.insert_resource(Game::new(battle, Mode::Custom, ShipId(0), false));
        world.insert_resource(Helm::default());
        world.resource_mut::<Helm>().help = true;
        world.insert_resource(Board::default());
        world.insert_resource(Chart::default());
        world.resource_mut::<Board>().open = true;
        world.resource_mut::<Chart>().open = true;
        let mut left = Vec::new();
        for _ in 0..5 {
            let mut keys = ButtonInput::<KeyCode>::default();
            keys.press(KeyCode::Escape);
            world.insert_resource(keys);
            world.run_system_once(session_keys).expect("system runs");
            let open = [
                world.resource::<Helm>().help,
                world.resource::<Board>().open,
                world.resource::<Chart>().open,
                world.resource::<Game>().hold.menu,
            ];
            left.push(open.map(u8::from));
        }
        assert_eq!(
            left,
            [
                [0, 1, 1, 0],
                [0, 0, 1, 0],
                [0, 0, 0, 0],
                [0, 0, 0, 1],
                [0, 0, 0, 0]
            ]
        );
    }

    #[test]
    fn time_rate_stops_at_both_ends() {
        let mut rate = 1.0;
        for _ in 0..9 {
            rate = shifted_rate(rate, 1);
        }
        assert!((rate - 4.0).abs() < 1e-9);
        for _ in 0..9 {
            rate = shifted_rate(rate, -1);
        }
        assert!((rate - 0.25).abs() < 1e-9);
    }

    #[test]
    fn endings_name_the_cause_and_the_author() {
        let sides: [&[ShipClass]; 2] = [&[ShipClass::Gibraltar], &[ShipClass::Akna]];
        let mut battle = Battle::skirmish(1, &sides, 9000.0, 0.5);
        battle.ships[0].name = "Alfa".into();
        battle.ships[1].name = "Beta".into();
        assert_eq!(ending(&battle, ShipId(0)), "Alfa terminou inteira.");
        battle.tallies[1].fate = Some((Fate::MagazineExploded, Some((ShipId(0), Weapon::Slug))));
        assert_eq!(
            ending(&battle, ShipId(1)),
            "O paiol de Beta detonou, depois de um tiro de railgun de Alfa."
        );
    }
}
