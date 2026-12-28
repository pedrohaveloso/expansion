//! What a ship takes into battle: how many of each missile and slug, and the belt of its
//! defence cannons. The rules are in `sim::stores`.

use super::campaign::Journey;
use super::game::Setup;
use super::glyphs::Glyph;
use super::menu::Page;
use super::portraits::close_up;
use super::quantity;
use super::tree::{Browsing, Errand, Progress};
use super::ui::{Style, TRACK, Tone, clickable, column, meter, row, tone_of};
use super::workshop;
use crate::campaign::ShipRecord;
use crate::sim::arms::{Belt, Missile, Slug};
use crate::sim::hangar::FLIGHTS;
use crate::sim::spec::{ShipClass, spec};
use crate::sim::stores::{Loadout, options};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};

/// Whose magazines are open, and where to go back to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bench {
    /// The ship in use, opened from the page of a battle.
    Ship(Errand),
    /// The one being looked at on the tree.
    Tree(Errand),
    /// One of the squadron, on the campaign.
    Squadron(usize),
}

impl Bench {
    pub fn origin(self) -> Page {
        match self {
            Self::Ship(errand) => errand.origin(),
            Self::Tree(errand) => Page::Tree(errand),
            Self::Squadron(_) => Page::Campaign,
        }
    }

    pub fn class(self, setup: &Setup, browsing: &Browsing, journey: &Journey) -> ShipClass {
        match self {
            Self::Ship(_) => setup.player,
            Self::Tree(_) => browsing.0,
            Self::Squadron(index) => journey
                .0
                .as_ref()
                .and_then(|campaign| campaign.squadron.get(index))
                .map_or(setup.player, |ship| ship.class),
        }
    }

    pub fn loadout(self, class: ShipClass, progress: &Progress, journey: &Journey) -> Loadout {
        let ship = match (self, &journey.0) {
            (Self::Squadron(index), Some(campaign)) => campaign.squadron.get(index),
            _ => None,
        };
        ship.map_or_else(|| progress.0.loadout(class), ShipRecord::loadout)
    }
}

/// The player's ship leaves with what was chosen for its class.
pub fn fill_magazines(progress: Res<Progress>, mut setup: ResMut<Setup>) {
    if progress.is_changed() || setup.is_changed() {
        let chosen = progress.0.loadout(setup.player);
        if setup.loadout != chosen {
            setup.loadout = chosen;
        }
    }
}

/// Button that opens the workshop of a ship.
pub fn spawn_opener(line: &mut ChildSpawnerCommands, f: &Style, bench: Bench) {
    line.spawn((
        f.action(Tone::Plain, Some(Glyph::Wrench), "Oficina", None),
        observe(move |_: On<Activate>, mut page: ResMut<Page>| *page = Page::Munitions(bench)),
    ));
}

/// Changes the magazines, saves them and redraws the page.
pub fn change_stock(
    bench: Bench,
    class: ShipClass,
    change: impl Fn(&mut Loadout),
    progress: &mut Progress,
    journey: &mut Journey,
    page: &mut Mut<Page>,
) {
    let mut loadout = bench.loadout(class, progress, journey);
    change(&mut loadout);
    if let Bench::Squadron(index) = bench {
        let ship = journey
            .0
            .as_mut()
            .and_then(|campaign| campaign.squadron.get_mut(index));
        if let Some(ship) = ship {
            ship.stow(loadout);
        }
        journey.store();
    } else {
        progress.0.set_loadout(class, loadout);
        progress.store();
    }
    page.set_changed();
}

/// The same, when a button is pressed.
pub fn restock(
    bench: Bench,
    class: ShipClass,
    change: impl Fn(&mut Loadout) + Send + Sync + 'static,
) -> impl Bundle {
    observe(
        move |_: On<Activate>,
              mut progress: ResMut<Progress>,
              mut journey: ResMut<Journey>,
              page: ResMut<Page>| {
            let page = &mut Mut::from(page);
            change_stock(bench, class, &change, &mut progress, &mut journey, page);
        },
    )
}

/// The magazine, in the place of the table of parts.
pub fn spawn_magazine(
    root: &mut ChildSpawnerCommands,
    f: &Style,
    bench: Bench,
    class: ShipClass,
    loadout: &Loadout,
) {
    let (choice, ship) = (options(class), loadout.fit.build(class));
    let room = Loadout::room(class);
    root.spawn(workshop::table_sheet(f)).with_children(|sheet| {
        if ship.torpedoes > 0 {
            let share = (loadout.bulk() / room) as f32;
            spawn_head(sheet, f, "Mísseis", &MISSILE_HEADS, share);
            let step = (ship.torpedoes / 16).max(1) as i32;
            for (slot, kind) in choice.missiles.iter().enumerate() {
                let count = loadout.missiles.lots.get(slot).map_or(0, |lot| lot.1);
                let model = kind.spec();
                let lot = Lot {
                    picture: f.missile(*kind, PICTURE),
                    name: model.name,
                    role: model.role,
                    facts: missile_facts(*kind),
                };
                spawn_lot(sheet, f, lot, |line| {
                    spawn_counter(
                        line,
                        f,
                        (bench, class),
                        (count, step),
                        move |stock, change| stock.change_missile(class, slot, change),
                    );
                });
            }
            if Loadout::most_interceptors(class) > 0 {
                // They share the magazine, so there is no second bar.
                let model = Missile::interceptor(class.faction()).spec();
                let lot = Lot {
                    picture: f.interceptor(class.faction(), PICTURE),
                    name: model.name,
                    role: model.role,
                    facts: Default::default(),
                };
                spawn_lot(sheet, f, lot, |line| {
                    spawn_counter(
                        line,
                        f,
                        (bench, class),
                        (loadout.interceptors, 1),
                        move |stock, change| stock.change_interceptors(class, change),
                    );
                });
            }
        }
        if ship.rail_slugs > 0 {
            let share = loadout.slugs.total() as f32 / ship.rail_slugs as f32;
            spawn_head(sheet, f, "Railgun", &SLUG_HEADS, share);
            let step = (ship.rail_slugs / 20).max(1) as i32;
            for (slot, kind) in choice.slugs.iter().enumerate() {
                let count = loadout.slugs.lots.get(slot).map_or(0, |lot| lot.1);
                let lot = Lot {
                    picture: f.slug(*kind, PICTURE),
                    name: kind.spec().name,
                    role: kind.spec().role,
                    facts: slug_facts(*kind),
                };
                spawn_lot(sheet, f, lot, |line| {
                    spawn_counter(
                        line,
                        f,
                        (bench, class),
                        (count, step),
                        move |stock, change| stock.change_slug(class, slot, change),
                    );
                });
            }
        }
        let title = |sheet: &mut ChildSpawnerCommands, words: &str| {
            sheet
                .spawn(Node {
                    margin: UiRect::new(px(0), px(0), px(12), px(8)),
                    ..default()
                })
                .with_child(f.bold(words, 22.0, f.livery.pale));
        };
        title(sheet, "Munição dos canhões");
        sheet
            .spawn(row(3.0))
            .with_children(|line| spawn_belts(line, f, bench, class, loadout.belt));
        if let Some(flights) = loadout.flights {
            title(sheet, "Esquadrilhas");
            for flight in 0..flights.len() {
                sheet
                    .spawn(Node {
                        margin: UiRect::bottom(px(3)),
                        ..row(3.0)
                    })
                    .with_children(|line| spawn_hangar(line, f, bench, class, (flight, flights)));
            }
        }
    });
}

/// Width of the pictures, of each figure and of the bar of a magazine.
const MISSILE_HEADS: [&str; 3] = ["Alcance (km)", "Perfuração (mm)", "Estilhaços"];
const SLUG_HEADS: [&str; 3] = ["Perfuração", "Dano por dentro", "Fogo"];
const PICTURE: f32 = 126.0;
const FACT: f32 = 150.0;
const BAR: f32 = 190.0;

/// Name of a magazine, what its columns mean and how full it is.
fn spawn_head(
    sheet: &mut ChildSpawnerCommands,
    f: &Style,
    name: &str,
    columns: &[&str; 3],
    share: f32,
) {
    sheet
        .spawn(Node {
            height: px(42),
            ..row(0.0)
        })
        .with_children(|head| {
            head.spawn(Node {
                flex_grow: 1.0,
                ..default()
            })
            .with_child(f.bold(name, 22.0, f.livery.pale));
            for title in columns {
                head.spawn(Node {
                    width: px(FACT),
                    ..default()
                })
                .with_child(f.text(title, 18.0, f.livery.soft));
            }
            head.spawn(meter(BAR, 6.0, share, f.livery.pale, f.livery.deep));
        });
}

/// One munition: picture, name, what it is for and the figures under each column.
struct Lot {
    picture: (ImageNode, Node),
    name: &'static str,
    role: &'static str,
    facts: [String; 3],
}

fn spawn_lot(
    sheet: &mut ChildSpawnerCommands,
    f: &Style,
    lot: Lot,
    control: impl FnOnce(&mut ChildSpawnerCommands),
) {
    sheet
        .spawn((
            Node {
                height: px(62),
                border: UiRect::top(px(1)),
                ..row(0.0)
            },
            BorderColor::all(TRACK),
        ))
        .with_children(|line| {
            line.spawn(Node {
                flex_grow: 1.0,
                ..row(16.0)
            })
            .with_children(|who| {
                who.spawn(lot.picture);
                who.spawn(column(0.0)).with_children(|words| {
                    words.spawn(f.bold(lot.name, 21.0, f.livery.pale));
                    words.spawn(f.text(lot.role, 18.0, f.livery.soft));
                });
            });
            for fact in lot.facts {
                line.spawn(Node {
                    width: px(FACT),
                    ..default()
                })
                .with_child(f.bold(&fact, 21.0, f.livery.pale));
            }
            control(line);
        });
}

/// How many of one munition there are; `change` adds or takes away as many as there is room.
fn spawn_counter(
    line: &mut ChildSpawnerCommands,
    f: &Style,
    (bench, class): (Bench, ShipClass),
    (count, step): (u32, i32),
    change: impl Fn(&mut Loadout, i32) + Copy + Send + Sync + 'static,
) {
    let size = quantity::Size {
        button: Vec2::splat(44.0),
        glyph: 20.0,
        field: 102.0,
        text: 26.0,
    };
    let button = |sign: i8| {
        restock(bench, class, move |loadout| {
            change(loadout, i32::from(sign) * step);
        })
    };
    quantity::spawn(
        line,
        f,
        count as usize,
        size,
        button,
        move |world, wanted| {
            let wanted = i32::try_from(wanted).unwrap_or(i32::MAX);
            let more = wanted.saturating_sub_unsigned(count);
            world.resource_scope(|world, mut progress: Mut<Progress>| {
                world.resource_scope(|world, mut journey: Mut<Journey>| {
                    let page = &mut world.resource_mut::<Page>();
                    let change = |loadout: &mut Loadout| change(loadout, more);
                    change_stock(bench, class, change, &mut progress, &mut journey, page);
                });
            });
        },
    );
}

fn spawn_belts(
    line: &mut ChildSpawnerCommands,
    f: &Style,
    bench: Bench,
    class: ShipClass,
    loaded: Belt,
) {
    for belt in Belt::ALL {
        let tone = tone_of(belt == loaded);
        let ink = f.ink(tone);
        let node = Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            height: px(76),
            padding: UiRect::horizontal(px(12)),
            column_gap: px(12),
            justify_content: JustifyContent::FlexStart,
            ..default()
        };
        line.spawn((
            clickable(tone, node),
            restock(bench, class, move |loadout| loadout.belt = belt),
        ))
        .with_children(|card| {
            card.spawn(f.belt(belt, 104.0));
            card.spawn(Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                ..column(0.0)
            })
            .with_children(|words| {
                words.spawn(f.bold(belt.spec().name, 20.0, ink));
                words.spawn(f.paragraph(belt.spec().role, 18.0, ink));
            });
        });
    }
}

/// What one flight could be made of, with the craft it has now marked.
fn spawn_hangar(
    line: &mut ChildSpawnerCommands,
    f: &Style,
    bench: Bench,
    class: ShipClass,
    (flight, flights): (usize, [ShipClass; 2]),
) {
    line.spawn(Node {
        width: px(110),
        ..column(0.0)
    })
    .with_children(|words| {
        words.spawn(f.bold(FLIGHTS[flight], 22.0, f.livery.pale));
        // An odd wing leaves the extra craft with the first flight.
        let count = (spec(class).wing + 1 - flight) / 2;
        words.spawn(f.text(&format!("{count} caças"), 18.0, f.livery.soft));
    });
    for craft in ShipClass::craft(class.faction()) {
        let tone = tone_of(craft == flights[flight]);
        let ink = f.ink(tone);
        let ship = spec(craft);
        let node = Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            height: px(76),
            padding: UiRect::horizontal(px(12)),
            column_gap: px(12),
            justify_content: JustifyContent::FlexStart,
            ..default()
        };
        line.spawn((
            clickable(tone, node),
            restock(bench, class, move |loadout| {
                let mut chosen = flights;
                chosen[flight] = craft;
                loadout.flights = Some(chosen);
            }),
        ))
        .with_children(|card| {
            card.spawn(close_up(f, craft, 136.0));
            card.spawn(column(1.0)).with_children(|words| {
                words.spawn(f.bold(ship.name, 20.0, ink));
                words.spawn(f.text(ship.role, 18.0, ink));
                words.spawn(row(5.0)).with_children(|facts| {
                    for (glyph, value) in [
                        (
                            Glyph::Strain,
                            format!("{:.1} g", ship.max_g).replace('.', ","),
                        ),
                        (Glyph::Turret, ship.pdcs.len().to_string()),
                        (Glyph::Tube, ship.torpedoes.to_string()),
                    ] {
                        facts.spawn(f.glyph(glyph, 14.0, ink));
                        facts.spawn(f.text(&value, 18.0, ink));
                    }
                });
            });
        });
    }
}

fn missile_facts(kind: Missile) -> [String; 3] {
    let spec = kind.spec();
    [
        format!("{:.0}", spec.reach(0.0, 0.0) / 1000.0),
        format!("{:.0}", spec.penetration),
        spec.fragments.to_string(),
    ]
}

/// Only what sets a slug apart from a plain dart.
fn slug_facts(kind: Slug) -> [String; 3] {
    let spec = kind.spec();
    let change = |value: f64| {
        let sign = if value < 1.0 { "\u{2212}" } else { "+" };
        if (value - 1.0).abs() > 0.05 {
            format!("{sign}{:.0}%", ((value - 1.0) * 100.0).abs())
        } else {
            String::new()
        }
    };
    let fire = if spec.fire > 0.0 {
        format!("{:.0}%", spec.fire * 100.0)
    } else {
        String::new()
    };
    [change(spec.penetration), change(spec.spall), fire]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::ui::measure;

    #[test]
    fn every_heading_fits_its_column() {
        for words in MISSILE_HEADS.into_iter().chain(SLUG_HEADS) {
            let wide = measure(words, 18.0);
            assert!(wide <= FACT - 10.0, "{words} is {wide:.0}");
        }
    }
}
