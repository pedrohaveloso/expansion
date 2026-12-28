//! Fleets of a custom battle: one column for each nation, with its side, its ships in order
//! and how many of each. A long list scrolls inside its column, so the page never grows.

use super::game::Setup;
use super::glyphs::{Glyph, of_branch};
use super::menu::{CONTENT, Page};
use super::portraits::close_up;
use super::quantity;
use super::sheet::ROMAN;
use super::tree::{Browsing, Errand};
use super::ui::{Style, Tone, clickable, column, row, tone_of};
use crate::sim::spec::{Branch, Faction, ShipClass, spec};
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use bevy::ui_widgets::{Activate, observe};
use bevy::window::PrimaryWindow;

const GAP: f32 = 14.0;
const WIDTH: f32 = (CONTENT - 2.0 * GAP) / 3.0;
const ROW: f32 = 42.0;

/// The list of one nation.
#[derive(Component)]
pub struct Roll(usize);

/// Shows which part of a list is on screen; hidden while all of it fits.
#[derive(Component)]
pub struct Thumb(usize);

/// How far down each list was, and the mark beside it. The page is drawn again after every
/// change, and a list only knows its own height once it is on screen.
#[derive(Resource, Default)]
pub struct Rolled {
    down: [f32; 3],
    marks: [Option<Node>; 3],
}

/// Ships of a nation with how many there are of each, line by line and from small to large.
fn lines(setup: &Setup, faction: Faction) -> Vec<(ShipClass, usize)> {
    let mut lines: Vec<(ShipClass, usize)> = Vec::new();
    for class in &setup.fleets[faction as usize].ships {
        if let Some(line) = lines.iter_mut().find(|(other, _)| other == class) {
            line.1 += 1;
        } else {
            lines.push((*class, 1));
        }
    }
    let order = |class: ShipClass| {
        let branch = Branch::ALL.iter().position(|b| *b == class.branch());
        (branch, class.rank())
    };
    lines.sort_by_key(|(class, _)| order(*class));
    lines
}

pub fn spawn(page: &mut ChildSpawnerCommands, f: &Style, setup: &Setup, rolled: &Rolled) {
    page.spawn(Node {
        // Far more than the spacer above the foot of the page.
        flex_grow: 100.0,
        // Without it the lists would push the rest of the page out of the window.
        flex_basis: px(0),
        min_height: px(0),
        column_gap: px(GAP),
        ..default()
    })
    .with_children(|fleets| {
        for faction in Faction::ALL {
            fleets
                .spawn((
                    Node {
                        width: px(WIDTH),
                        height: percent(100),
                        ..column(0.0)
                    },
                    BackgroundColor(f.livery.deep),
                ))
                .with_children(|fleet| {
                    spawn_head(fleet, f, setup, faction);
                    spawn_list(fleet, f, setup, faction, rolled);
                    spawn_more(fleet, f, faction);
                });
        }
    });
}

/// Flag, side and how many ships.
fn spawn_head(fleet: &mut ChildSpawnerCommands, f: &Style, setup: &Setup, faction: Faction) {
    let index = faction as usize;
    let mine = usize::from(setup.faction() == faction);
    let count = setup.fleets[index].ships.len() + mine;
    fleet
        .spawn((
            Node {
                width: percent(100),
                padding: UiRect::all(px(10)),
                ..row(10.0)
            },
            BackgroundColor(f.livery.pale.with_alpha(0.05)),
        ))
        .with_children(|head| {
            head.spawn(f.flag(faction, 57.0));
            head.spawn(Node {
                flex_grow: 1.0,
                ..column(0.0)
            })
            .with_children(|words| {
                words.spawn(f.bold(&count.to_string(), 30.0, f.livery.pale));
                let noun = if count == 1 { "nave" } else { "naves" };
                words.spawn(f.text(noun, 18.0, f.livery.soft));
            });
            head.spawn(f.text("Lado", 18.0, f.livery.soft));
            head.spawn(row(2.0)).with_children(|sides| {
                for (side, label) in ["A", "B", "C"].into_iter().enumerate() {
                    let tone = tone_of(usize::from(setup.fleets[index].side) == side);
                    sides.spawn((
                        clickable(tone, square(36.0)),
                        children![f.bold(label, 18.0, f.ink(tone))],
                        observe(
                            move |_: On<Activate>,
                                  mut setup: ResMut<Setup>,
                                  mut page: ResMut<Page>| {
                                setup.fleets[index].side = side as u8;
                                page.set_changed();
                            },
                        ),
                    ));
                }
            });
        });
}

fn square(size: f32) -> Node {
    Node {
        width: px(size),
        height: px(size),
        flex_shrink: 0.0,
        ..default()
    }
}

fn spawn_list(
    fleet: &mut ChildSpawnerCommands,
    f: &Style,
    setup: &Setup,
    faction: Faction,
    rolled: &Rolled,
) {
    let frame = Node {
        width: percent(100),
        flex_grow: 1.0,
        flex_basis: px(0),
        min_height: px(0),
        ..column(0.0)
    };
    fleet.spawn(frame).with_children(|frame| {
        frame
            .spawn((
                Roll(faction as usize),
                ScrollPosition(Vec2::new(0.0, rolled.down[faction as usize])),
                Node {
                    width: percent(100),
                    // A list as tall as its lines would push the foot of the page out of sight.
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    min_height: px(0),
                    overflow: Overflow::scroll_y(),
                    padding: UiRect::vertical(px(6)),
                    ..column(2.0)
                },
            ))
            .with_children(|list| {
                if setup.faction() == faction {
                    spawn_line(list, f, setup.player, None);
                }
                for (class, count) in lines(setup, faction) {
                    spawn_line(list, f, class, Some(count));
                }
            });
        frame.spawn((
            Thumb(faction as usize),
            rolled.marks[faction as usize].clone().unwrap_or(Node {
                position_type: PositionType::Absolute,
                right: px(0),
                width: px(3),
                display: Display::None,
                ..default()
            }),
            BackgroundColor(f.livery.soft),
        ));
    });
}

/// One class; the ship of the player has no count, because it can only be one.
fn spawn_line(list: &mut ChildSpawnerCommands, f: &Style, class: ShipClass, count: Option<usize>) {
    let (fill, ink, faint) = if count.is_some() {
        (Color::NONE, f.livery.pale, f.livery.soft)
    } else {
        (f.livery.pale, f.ink(Tone::Chosen), f.ink(Tone::Chosen))
    };
    list.spawn((
        Node {
            width: percent(100),
            height: px(ROW),
            flex_shrink: 0.0,
            padding: UiRect::horizontal(px(10)),
            ..row(8.0)
        },
        BackgroundColor(fill),
    ))
    .with_children(|line| {
        line.spawn(f.glyph(of_branch(class.branch()), 16.0, faint));
        line.spawn(close_up(f, class, 72.0));
        line.spawn(Node {
            flex_grow: 1.0,
            align_items: AlignItems::Baseline,
            ..row(6.0)
        })
        .with_children(|name| {
            name.spawn(f.bold(spec(class).name, 18.0, ink));
            name.spawn(f.text(ROMAN[class.rank() - 1], 18.0, faint));
        });
        let Some(count) = count else {
            line.spawn(f.bold("sua nave", 18.0, ink));
            return;
        };
        let size = quantity::Size {
            button: Vec2::splat(30.0),
            glyph: 13.0,
            field: 36.0,
            text: 19.0,
        };
        spawn_count(line, f, class, count, size);
    });
}

/// How many of a class there are.
pub fn spawn_count(
    line: &mut ChildSpawnerCommands,
    f: &Style,
    class: ShipClass,
    count: usize,
    size: quantity::Size,
) {
    let step = |sign: i8| {
        observe(
            move |_: On<Activate>, mut setup: ResMut<Setup>, mut page: ResMut<Page>| {
                setup.change_count(class, sign);
                page.set_changed();
            },
        )
    };
    quantity::spawn(line, f, count, size, step, move |world, wanted| {
        world.resource_mut::<Setup>().set_count(class, wanted);
        world.resource_mut::<Page>().set_changed();
    });
}

/// Opens the tree of the nation to pick a class that is not on the list yet.
fn spawn_more(fleet: &mut ChildSpawnerCommands, f: &Style, faction: Faction) {
    fleet.spawn((
        clickable(
            Tone::Plain,
            Node {
                width: percent(100),
                height: px(42),
                column_gap: px(9),
                ..default()
            },
        ),
        children![
            f.glyph(Glyph::Plus, 15.0, f.livery.pale),
            f.bold("Adicionar nave", 18.0, f.livery.pale)
        ],
        observe(
            move |_: On<Activate>, mut browsing: ResMut<Browsing>, mut page: ResMut<Page>| {
                if browsing.0.faction() != faction {
                    browsing.0 = crate::career::first_ship(faction);
                }
                *page = Page::Tree(Errand::Fleet);
            },
        ),
    ));
}

/// The wheel moves the list under the pointer.
pub fn roll(
    wheel: Res<AccumulatedMouseScroll>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut rolled: ResMut<Rolled>,
    mut lists: Query<(
        &Roll,
        &mut ScrollPosition,
        &ComputedNode,
        &UiGlobalTransform,
    )>,
) {
    let step = match wheel.unit {
        MouseScrollUnit::Line => ROW * 1.5,
        MouseScrollUnit::Pixel => 1.0,
    };
    if wheel.delta.y == 0.0 {
        return;
    }
    let Some(cursor) = window.physical_cursor_position() else {
        return;
    };
    for (list, mut position, node, place) in &mut lists {
        let away = (cursor - place.translation).abs() - node.size() / 2.0;
        if away.max_element() > 0.0 {
            continue;
        }
        let scale = node.inverse_scale_factor();
        let most = ((node.content_size().y - node.size().y) * scale).max(0.0);
        position.y = (position.y - wheel.delta.y * step).clamp(0.0, most);
        rolled.down[list.0] = position.y;
    }
}

pub fn show_thumbs(
    lists: Query<(&Roll, &ScrollPosition, &ComputedNode)>,
    mut thumbs: Query<(&Thumb, &mut Node)>,
    mut rolled: ResMut<Rolled>,
) {
    for (thumb, mut node) in &mut thumbs {
        let Some((_, position, list)) = lists.iter().find(|(list, ..)| list.0 == thumb.0) else {
            continue;
        };
        if list.size().y <= 0.0 {
            // Just drawn; it still has the mark of the last one.
            continue;
        }
        let whole = list.content_size().y;
        let part = if whole > 0.0 {
            list.size().y / whole
        } else {
            1.0
        };
        let (display, top) = if part < 1.0 {
            let above = position.y / list.inverse_scale_factor() / whole;
            (Display::Flex, above.min(1.0 - part))
        } else {
            (Display::None, 0.0)
        };
        let next = Node {
            display,
            top: percent(top * 100.0),
            height: percent(part * 100.0),
            ..node.clone()
        };
        if *node != next {
            rolled.marks[thumb.0] = Some(next.clone());
            *node = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fleet_is_listed_once_per_class_and_in_order() {
        let mut setup = Setup {
            player: ShipClass::Atlantic,
            ..default()
        };
        setup.apply_even(2, 64);
        for faction in Faction::ALL {
            let lines = lines(&setup, faction);
            let total: usize = lines.iter().map(|(_, count)| count).sum();
            assert_eq!(total, setup.fleets[faction as usize].ships.len());
            for pair in lines.windows(2) {
                let key = |class: ShipClass| {
                    let branch = Branch::ALL.iter().position(|b| *b == class.branch());
                    (branch, class.rank())
                };
                assert!(key(pair[0].0) < key(pair[1].0), "{pair:?}");
            }
        }
    }
}
