//! Who is on each side, who is still fighting and what each ship did: held open over the
//! battle with a key, and again on the report.

use super::game::{Game, Screen, step_battle};
use super::glyphs::Glyph;
use super::portraits::close_up;
use super::ui::{BAD, DIM, FOE, FRIEND, Style, TEXT, TRACK, WARN, column, row, side_color};
use crate::sim::Battle;
use crate::sim::hangar::FLIGHTS;
use crate::sim::mission::Fate;
use crate::sim::sense::Known;
use crate::sim::ship::Ship;
use crate::sim::spec::Faction;
use bevy::prelude::*;

#[derive(Component)]
struct Overlay;

pub struct ScoresPlugin;

impl Plugin for ScoresPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            show.after(step_battle).run_if(in_state(Screen::Battle)),
        );
    }
}

fn show(
    mut commands: Commands,
    time: Res<Time<Real>>,
    keys: Res<ButtonInput<KeyCode>>,
    options: Res<super::Options>,
    style: Res<Style>,
    game: Res<Game>,
    open: Query<Entity, With<Overlay>>,
    mut age: Local<f32>,
) {
    /// Seconds between one count and the next while it stays open.
    const PACE: f32 = 0.5;
    let asked = keys.pressed(KeyCode::Tab) || options.scores;
    let wanted = asked && !game.reported && !game.hold.menu;
    *age += time.delta_secs();
    if wanted && !open.is_empty() && *age < PACE {
        return;
    }
    for entity in &open {
        commands.entity(entity).despawn();
    }
    if !wanted {
        return;
    }
    *age = 0.0;
    let f = &*style;
    commands
        .spawn((
            Overlay,
            DespawnOnExit(Screen::Battle),
            GlobalZIndex(9),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|screen| {
            screen
                .spawn((
                    Node {
                        padding: UiRect::axes(px(30), px(24)),
                        ..default()
                    },
                    f.plate(),
                ))
                .with_children(|plate| spawn(plate, f, &game, 1640.0));
        });
}

/// Ships of one side, whoever did the most first.
fn lineup(battle: &Battle, team: u8) -> Vec<usize> {
    let mut order: Vec<usize> = (0..battle.ships.len())
        // What craft did is written beside their carrier.
        .filter(|&index| battle.ships[index].berth.is_none() && battle.ships[index].team == team)
        .collect();
    order.sort_by_key(|&index| {
        let tally = &battle.tallies[index];
        let deeds = tally.kills.len() * 100 + (tally.slugs_hit + tally.torpedoes_hit) as usize;
        std::cmp::Reverse(deeds)
    });
    order
}

/// Sides that brought anybody, ours first.
fn sides(battle: &Battle, ours: u8) -> Vec<u8> {
    let mut teams: Vec<u8> = Vec::new();
    for ship in battle.ships.iter().filter(|ship| ship.berth.is_none()) {
        if !teams.contains(&ship.team) {
            teams.push(ship.team);
        }
    }
    teams.sort_by_key(|team| (*team != ours, *team));
    teams
}

/// Columns of figures, with the pictogram that heads each one.
const FIGURES: [Glyph; 4] = [Glyph::Skull, Glyph::Railgun, Glyph::Missiles, Glyph::Turret];
const FIGURE: f32 = 64.0;

/// One table for each side, in columns that share `width`.
pub fn spawn(page: &mut ChildSpawnerCommands, f: &Style, game: &Game, width: f32) {
    const GAP: f32 = 34.0;
    let battle = &game.battle;
    let ours = game.me().team;
    let teams = sides(battle, ours);
    let each = (width - GAP * (teams.len().max(2) - 1) as f32) / teams.len().max(2) as f32;
    let longest = teams.iter().map(|team| lineup(battle, *team).len()).max();
    // Large fleets get lower lines, so that everybody still fits.
    let height = match longest.unwrap_or(0) {
        0..=10 => 42.0,
        11..=16 => 34.0,
        _ => 24.0,
    };
    page.spawn(Node {
        column_gap: px(GAP),
        align_items: AlignItems::FlexStart,
        ..default()
    })
    .with_children(|tables| {
        for team in teams {
            tables
                .spawn(Node {
                    width: px(each),
                    ..column(1.0)
                })
                .with_children(|table| {
                    spawn_head(table, f, battle, team, ours);
                    for index in lineup(battle, team) {
                        spawn_line(table, f, game, index, height);
                    }
                });
        }
    });
}

/// Flags of the side, how many still fight and how many ships it took.
fn spawn_head(table: &mut ChildSpawnerCommands, f: &Style, battle: &Battle, team: u8, ours: u8) {
    let members = lineup(battle, team);
    let standing = members
        .iter()
        .filter(|index| battle.ships[**index].holds_field())
        .count();
    let friendly = team == ours;
    let (word, tint) = if friendly {
        ("Nosso lado", FRIEND)
    } else if battle.ships[members[0]].is_foe_of(ours) {
        ("Inimigos", FOE)
    } else {
        ("Neutros", TEXT)
    };
    table
        .spawn(Node {
            height: px(48),
            ..row(12.0)
        })
        .with_children(|head| {
            for nation in Faction::ALL {
                let here = |index: &usize| battle.ships[*index].spec.faction == nation;
                if members.iter().any(here) {
                    head.spawn(f.flag(nation, 36.0));
                }
            }
            head.spawn(f.bold(word, 23.0, tint));
            head.spawn((
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
                children![f.text(
                    &format!("{standing} de {} em combate", members.len()),
                    19.0,
                    f.livery.soft
                )],
            ));
            for glyph in FIGURES {
                head.spawn(Node {
                    width: px(FIGURE),
                    justify_content: JustifyContent::FlexEnd,
                    ..default()
                })
                .with_child(f.glyph(glyph, 19.0, f.livery.soft));
            }
        });
}

/// How a ship is: a pictogram and its colour, or nothing while there is nothing to say.
fn state(ship: &Ship, fate: Option<Fate>, told: bool) -> Option<(Glyph, Color)> {
    match fate {
        Some(Fate::Withdrew) => Some((Glyph::Escape, WARN)),
        Some(Fate::Disabled) => Some((Glyph::Drive, BAD)),
        Some(_) => Some((Glyph::Skull, BAD)),
        None => {
            let hurt = ship.modules.iter().any(|module| module.integrity < 0.3);
            (told && hurt).then_some((Glyph::Wrench, WARN))
        }
    }
}

fn spawn_line(table: &mut ChildSpawnerCommands, f: &Style, game: &Game, index: usize, height: f32) {
    let (ship, tally) = (&game.battle.ships[index], &game.battle.tallies[index]);
    let me = game.me();
    let known = if ship.team == me.team {
        Known::Name
    } else {
        game.track(ship.id).known
    };
    let fate = tally.fate.map(|(fate, _)| fate);
    let tint = match fate {
        Some(_) => DIM.with_alpha(0.6),
        None if ship.id == me.id => TEXT,
        None => side_color(ship, me.team),
    };
    let fill = if ship.id == me.id {
        f.livery.pale.with_alpha(0.14)
    } else {
        f.livery.deep
    };
    table
        .spawn((
            Node {
                height: px(height),
                padding: UiRect::horizontal(px(8)),
                ..row(9.0)
            },
            BackgroundColor(fill),
        ))
        .with_children(|line| {
            line.spawn(Node {
                width: px(20),
                ..default()
            })
            .with_children(|spot| {
                if let Some((glyph, tint)) = state(ship, fate, known == Known::Name) {
                    spot.spawn(f.glyph(glyph, 18.0, tint));
                }
            });
            line.spawn(Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                overflow: Overflow::clip(),
                ..row(10.0)
            })
            .with_children(|who| {
                if known != Known::Contact && height > 30.0 {
                    who.spawn(close_up(f, ship.spec.class, height * 1.5));
                }
                who.spawn(f.bold(&game.call(ship.id), 19.0, tint));
                if known != Known::Contact {
                    who.spawn(f.text(ship.spec.name, 18.0, DIM));
                }
                if ship.spec.wing > 0 && known == Known::Name {
                    let lost: usize = (0..FLIGHTS.len())
                        .map(|flight| game.battle.muster(ship.id, flight).lost)
                        .sum();
                    let left = ship.spec.wing - lost.min(ship.spec.wing);
                    who.spawn(f.glyph(Glyph::Craft, 15.0, DIM));
                    who.spawn(f.text(&format!("{left}/{}", ship.spec.wing), 18.0, DIM));
                }
            });
            let share = |hit: u32, fired: u32| {
                if fired == 0 {
                    String::new()
                } else {
                    format!("{hit}/{fired}")
                }
            };
            let count = |count: usize| {
                if count == 0 {
                    String::new()
                } else {
                    count.to_string()
                }
            };
            for words in [
                count(tally.kills.len()),
                share(tally.slugs_hit, tally.slugs_fired),
                share(tally.torpedoes_hit, tally.torpedoes_fired),
                count(tally.torpedoes_stopped as usize),
            ] {
                line.spawn(Node {
                    width: px(FIGURE),
                    justify_content: JustifyContent::FlexEnd,
                    ..default()
                })
                .with_child(f.bold(&words, 18.0, TEXT));
            }
        });
    table.spawn((
        Node {
            height: px(1),
            ..default()
        },
        BackgroundColor(TRACK.with_alpha(0.04)),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::ShipId;
    use crate::sim::spec::ShipClass;

    #[test]
    fn our_side_comes_first_and_whoever_did_the_most_leads_it() {
        let fleets: [&[ShipClass]; 2] = [
            &[ShipClass::Gibraltar, ShipClass::Bering, ShipClass::Palk],
            &[ShipClass::Akna],
        ];
        let mut battle = Battle::skirmish(1, &fleets, 9000.0, 0.5);
        battle.tallies[2].kills.push(ShipId(3));
        battle.tallies[1].slugs_hit = 4;
        assert_eq!(sides(&battle, 1), [1, 0]);
        assert_eq!(lineup(&battle, 0), [2, 1, 0]);
        assert_eq!(lineup(&battle, 1), [3]);
    }
}
