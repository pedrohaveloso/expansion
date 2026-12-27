//! What a ship takes into battle: how many of each missile and slug, and the belt of its
//! defence cannons. The rules are in `sim::stores`.

use super::campaign::Journey;
use super::game::Setup;
use super::glyphs::Glyph;
use super::menu::{CONTENT, Page, group_title, page_title_to};
use super::portraits::close_up;
use super::quantity;
use super::tree::{Browsing, Errand, Progress};
use super::ui::{Style, Tone, clickable, column, meter, row};
use super::workshop::{self, Shelf};
use crate::campaign::ShipRecord;
use crate::sim::arms::{Belt, Missile, Slug};
use crate::sim::fit::choices;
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

pub fn spawn_page(
    page: &mut ChildSpawnerCommands,
    f: &Style,
    bench: Bench,
    class: ShipClass,
    loadout: &Loadout,
    shelf: Shelf,
) {
    page_title_to(page, f, "Oficina", bench.origin());
    let plain = choices(class).rails.len() == 1;
    if !plain {
        workshop::spawn_tabs(page, f, shelf, (bench, class), loadout.fit);
    }
    if shelf == Shelf::Parts && !plain {
        workshop::spawn_parts(page, f, bench, class, loadout);
        page.spawn(Node {
            margin: UiRect::top(auto()),
            ..row(8.0)
        })
        .with_children(|foot| workshop::spawn_foot(foot, f, bench, class, loadout));
        return;
    }
    let (choice, ship) = (options(class), loadout.fit.build(class));
    let room = Loadout::room(class);
    if ship.torpedoes > 0 {
        spawn_store(page, f, "Mísseis", (loadout.bulk() / room) as f32, |list| {
            let step = (ship.torpedoes / 16).max(1) as i32;
            for (slot, kind) in choice.missiles.iter().enumerate() {
                let count = loadout.missiles.lots.get(slot).map_or(0, |lot| lot.1);
                let (picture, name, role) =
                    (f.missile(*kind, 176.0), kind.spec().name, kind.spec().role);
                spawn_lot(
                    list,
                    f,
                    picture,
                    name,
                    role,
                    &missile_facts(*kind),
                    |line| {
                        spawn_counter(
                            line,
                            f,
                            (bench, class),
                            (count, step),
                            move |stock, change| stock.change_missile(class, slot, change),
                        );
                    },
                );
            }
        });
    }
    let most = Loadout::most_interceptors(class) > 0 && ship.torpedoes > 0;
    if most {
        // They share the magazine above, so there is no second bar.
        let model = Missile::interceptor(class.faction()).spec();
        let facts = vec![(
            Glyph::Speed,
            format!("{:.1} km/s", model.closing / 1_000.0).replace('.', ","),
        )];
        let picture = f.interceptor(class.faction(), 176.0);
        page.spawn(column(4.0)).with_children(|list| {
            spawn_lot(list, f, picture, model.name, model.role, &facts, |line| {
                spawn_counter(
                    line,
                    f,
                    (bench, class),
                    (loadout.interceptors, 1),
                    move |stock, change| stock.change_interceptors(class, change),
                );
            });
        });
    }
    if ship.rail_slugs > 0 {
        let share = loadout.slugs.total() as f32 / ship.rail_slugs as f32;
        spawn_store(page, f, "Railgun", share, |list| {
            let step = (ship.rail_slugs / 20).max(1) as i32;
            for (slot, kind) in choice.slugs.iter().enumerate() {
                let count = loadout.slugs.lots.get(slot).map_or(0, |lot| lot.1);
                let (picture, name, role) =
                    (f.slug(*kind, 176.0), kind.spec().name, kind.spec().role);
                spawn_lot(list, f, picture, name, role, &slug_facts(*kind), |line| {
                    spawn_counter(
                        line,
                        f,
                        (bench, class),
                        (count, step),
                        move |stock, change| stock.change_slug(class, slot, change),
                    );
                });
            }
        });
    }
    page.spawn(column(8.0)).with_children(|block| {
        group_title(block, f, "Fita dos canhões automáticos");
        block
            .spawn(row(6.0))
            .with_children(|line| spawn_belts(line, f, bench, class, loadout.belt));
    });
    if let Some(flights) = loadout.flights {
        page.spawn(column(8.0)).with_children(|block| {
            group_title(block, f, "Esquadrilhas");
            for flight in 0..flights.len() {
                block
                    .spawn(row(6.0))
                    .with_children(|line| spawn_hangar(line, f, bench, class, (flight, flights)));
            }
        });
    }
    let mut standard = Loadout::standard(class);
    standard.set_fit(class, loadout.fit);
    if *loadout != standard {
        page.spawn((
            f.action(Tone::Plain, Some(Glyph::Reload), "Voltar ao padrão", None),
            restock(bench, class, move |loadout| loadout.clone_from(&standard)),
        ));
    }
}

/// A magazine: its name, how full it is, and what is in it.
fn spawn_store(
    page: &mut ChildSpawnerCommands,
    f: &Style,
    name: &str,
    share: f32,
    fill: impl FnOnce(&mut ChildSpawnerCommands),
) {
    page.spawn(Node {
        width: px(CONTENT),
        ..column(4.0)
    })
    .with_children(|block| {
        block
            .spawn(Node {
                margin: UiRect::bottom(px(3)),
                justify_content: JustifyContent::SpaceBetween,
                ..row(16.0)
            })
            .with_children(|head| {
                group_title(head, f, name);
                head.spawn(meter(400.0, 8.0, share, f.livery.stripe, f.livery.deep));
            });
        fill(block);
    });
}

type Facts = Vec<(Glyph, String)>;

/// One munition: picture, name, what it is for and what it does.
fn spawn_lot(
    list: &mut ChildSpawnerCommands,
    f: &Style,
    picture: (ImageNode, Node),
    name: &str,
    role: &str,
    facts: &Facts,
    control: impl FnOnce(&mut ChildSpawnerCommands),
) {
    list.spawn((
        Node {
            width: px(CONTENT),
            height: px(70),
            padding: UiRect::horizontal(px(12)),
            ..row(16.0)
        },
        BackgroundColor(f.livery.deep),
    ))
    .with_children(|line| {
        line.spawn(picture);
        line.spawn(Node {
            flex_grow: 1.0,
            ..column(0.0)
        })
        .with_children(|words| {
            words.spawn(f.bold(name, 22.0, f.livery.pale));
            words.spawn(f.text(role, 18.0, f.livery.soft));
        });
        for (glyph, value) in facts {
            line.spawn(Node {
                width: px(68),
                ..column(2.0)
            })
            .with_children(|fact| {
                fact.spawn(f.glyph(*glyph, 16.0, f.livery.soft));
                fact.spawn(f.bold(value, 18.0, f.livery.pale));
            });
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
        button: Vec2::splat(46.0),
        glyph: 20.0,
        field: 76.0,
        text: 28.0,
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
        let tone = if belt == loaded {
            Tone::Chosen
        } else {
            Tone::Plain
        };
        let ink = f.ink(tone);
        let node = Node {
            width: px((CONTENT - 12.0) / 3.0),
            height: px(82),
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
                width: px(190),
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
        width: px(76),
        ..column(0.0)
    })
    .with_children(|words| {
        words.spawn(f.bold(FLIGHTS[flight], 22.0, f.livery.pale));
        // An odd wing leaves the extra craft with the first flight.
        let count = (spec(class).wing + 1 - flight) / 2;
        words.spawn(f.text(&format!("{count} naves"), 18.0, f.livery.soft));
    });
    for craft in ShipClass::craft(class.faction()) {
        let tone = if craft == flights[flight] {
            Tone::Chosen
        } else {
            Tone::Plain
        };
        let ink = f.ink(tone);
        let ship = spec(craft);
        let node = Node {
            width: px((CONTENT - 76.0 - 18.0) / 3.0),
            height: px(82),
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

fn missile_facts(kind: Missile) -> Facts {
    let spec = kind.spec();
    vec![
        (
            Glyph::Range,
            format!("{:.0} km", spec.reach(0.0, 0.0) / 1000.0),
        ),
        (Glyph::Pierce, format!("{:.0} mm", spec.penetration)),
        (Glyph::Frangible, spec.fragments.to_string()),
    ]
}

/// Only what sets a slug apart from a plain dart.
fn slug_facts(kind: Slug) -> Facts {
    let spec = kind.spec();
    let change = |value: f64| {
        let sign = if value < 1.0 { "\u{2212}" } else { "+" };
        format!("{sign}{:.0}%", ((value - 1.0) * 100.0).abs())
    };
    let mut facts = Vec::new();
    for (glyph, value) in [
        (Glyph::Pierce, spec.penetration),
        (Glyph::Frangible, spec.spall),
    ] {
        if (value - 1.0).abs() > 0.05 {
            facts.push((glyph, change(value)));
        }
    }
    if spec.fire > 0.0 {
        facts.push((Glyph::Fire, format!("{:.0}%", spec.fire * 100.0)));
    }
    facts
}
