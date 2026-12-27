//! The workshop: which gun, cannon, armour, radiator and bay a ship leaves with. Pointing at
//! a part tries it on, on the ship and on its figures; clicking keeps it. The rules are in
//! `sim::fit`, and the munitions are the other half of the page.

use super::campaign::Journey;
use super::game::Setup;
use super::glyphs::Glyph;
use super::hulls::swatch;
use super::menu::{CONTENT, Page, group_title, sheet_node};
use super::munitions::{Bench, change_stock, restock};
use super::sheet;
use super::tree::{Browsing, OnStage, Progress, Tried};
use super::ui::{Style, Tone, clickable, column, row};
use crate::sim::fit::{Bay, COATS, Cooling, Fit, Plating, choices};
use crate::sim::spec::ShipClass;
use crate::sim::stores::Loadout;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};

/// Half of the page on display.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Shelf {
    #[default]
    Parts,
    Munitions,
}

/// The ship with the part of a card on it.
#[derive(Component)]
pub struct Offer {
    fit: Fit,
    /// Line it is on, and what it does.
    title: &'static str,
    role: &'static str,
}

/// Weapons whose arcs of fire can be shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aimed {
    Rail,
    Cannon,
    Special,
}

/// The one under the pointer.
#[derive(Resource, Default)]
pub struct Aiming(pub Option<Aimed>);

const RAILGUN: &str = "Railgun";
const CANNONS: &str = "Canhões de defesa";
const SPECIAL: &str = "Arma especial";

/// What the part of a line does.
#[derive(Component)]
pub struct Role {
    title: &'static str,
    kept: &'static str,
}

/// Figures of the ship beside the page, written again for each part tried on.
#[derive(Component)]
pub struct FitSheet;

/// Width of a card: five of them go across the page.
const CARD: f32 = (CONTENT - 4.0 * 6.0) / 5.0;

/// The two halves of the page, joined like one switch, and the coats of paint across from
/// them.
pub fn spawn_tabs(
    page: &mut ChildSpawnerCommands,
    f: &Style,
    open: Shelf,
    (bench, class): (Bench, ShipClass),
    fit: Fit,
) {
    page.spawn(Node {
        width: px(CONTENT),
        justify_content: JustifyContent::SpaceBetween,
        ..row(0.0)
    })
    .with_children(|line| {
        spawn_switch(line, f, open);
        line.spawn(row(6.0)).with_children(|coats| {
            coats.spawn(f.text("Pintura", 18.0, f.livery.soft));
            for paint in 0..COATS {
                let tone = if paint == fit.paint {
                    Tone::Chosen
                } else {
                    Tone::Plain
                };
                let node = Node {
                    width: px(84),
                    height: px(46),
                    padding: UiRect::all(px(6)),
                    ..default()
                };
                coats
                    .spawn((
                        clickable(tone, node),
                        restock(bench, class, move |loadout| {
                            let fit = Fit {
                                paint,
                                ..loadout.fit
                            };
                            loadout.set_fit(class, fit);
                        }),
                    ))
                    .with_children(|swatch| {
                        let tones = swatch_of(class, paint);
                        for (tone, share) in tones.into_iter().zip([56.0, 30.0, 14.0]) {
                            swatch.spawn((
                                Node {
                                    width: percent(share),
                                    height: percent(100),
                                    ..default()
                                },
                                BackgroundColor(tone),
                            ));
                        }
                    });
            }
        });
    });
}

/// The colours of a coat as they look in sunlight.
fn swatch_of(class: ShipClass, paint: u8) -> [Color; 3] {
    swatch(class.faction(), paint).map(|[r, g, b]| Color::linear_rgb(r, g, b).lighter(0.03))
}

fn spawn_switch(page: &mut ChildSpawnerCommands, f: &Style, open: Shelf) {
    page.spawn(row(2.0)).with_children(|tabs| {
        for (shelf, glyph, name) in [
            (Shelf::Parts, Glyph::Wrench, "Peças"),
            (Shelf::Munitions, Glyph::Ammo, "Munição"),
        ] {
            let tone = if shelf == open {
                Tone::Chosen
            } else {
                Tone::Plain
            };
            tabs.spawn((
                clickable(
                    tone,
                    Node {
                        height: px(46),
                        padding: UiRect::horizontal(px(18)),
                        column_gap: px(10),
                        ..default()
                    },
                ),
                children![
                    f.glyph(glyph, 20.0, f.ink(tone)),
                    f.bold(name, 21.0, f.ink(tone))
                ],
                observe(
                    move |_: On<Activate>, mut open: ResMut<Shelf>, mut page: ResMut<Page>| {
                        *open = shelf;
                        page.set_changed();
                    },
                ),
            ));
        }
    });
}

/// One choice: its picture, its name and the ship as it would be.
struct Card {
    picture: (ImageNode, Node),
    name: &'static str,
    /// What the part does, written beside the name of the line.
    role: &'static str,
    fit: Fit,
}

pub fn spawn_parts(
    page: &mut ChildSpawnerCommands,
    f: &Style,
    bench: Bench,
    class: ShipClass,
    loadout: &Loadout,
) {
    let (fit, offers) = (loadout.fit, choices(class));
    let width = CARD - 24.0;
    let rails = offers.rails.iter().enumerate().map(|(at, rail)| Card {
        picture: f.rail(*rail, width),
        name: rail.spec().name,
        role: rail.spec().role,
        fit: Fit {
            rail: at as u8,
            ..fit
        },
    });
    let cannons = offers.cannons.iter().enumerate().map(|(at, cannon)| Card {
        picture: f.cannon(*cannon, width),
        name: cannon.spec().name,
        role: cannon.spec().role,
        fit: Fit {
            cannon: at as u8,
            ..fit
        },
    });
    let guns = offers.cannons[usize::from(fit.cannon)];
    let specials = offers
        .specials
        .iter()
        .enumerate()
        .map(|(at, special)| Card {
            picture: special.map_or_else(|| f.cannon(guns, width), |arm| f.special(arm, width)),
            name: special.map_or("Canhões", |arm| arm.spec().name),
            role: special.map_or("Mais defesa no lugar da arma", |arm| arm.spec().role),
            fit: Fit {
                special: at as u8,
                ..fit
            },
        });
    let platings = Plating::ALL.map(|plating| Card {
        picture: f.plating(plating, width),
        name: plating.name(),
        role: plating.role(),
        fit: Fit { plating, ..fit },
    });
    let coolings = Cooling::ALL.map(|cooling| Card {
        picture: f.cooling(cooling, width),
        name: cooling.name(),
        role: cooling.role(),
        fit: Fit { cooling, ..fit },
    });
    let bays = Bay::ALL.map(|bay| Card {
        picture: f.bay(bay, width),
        name: bay.name(),
        role: bay.role(),
        fit: Fit { bay, ..fit },
    });
    let lines: [(&str, Vec<Card>); 6] = [
        (RAILGUN, rails.collect()),
        (CANNONS, cannons.collect()),
        (SPECIAL, specials.collect()),
        ("Casco", platings.into()),
        ("Radiadores", coolings.into()),
        ("Baia de serviço", bays.into()),
    ];
    for (title, cards) in lines {
        // A line with a single part offers nothing to decide.
        if cards.len() > 1 {
            spawn_line(page, f, (bench, class), title, cards, fit);
        }
    }
}

/// A line of choices, with what the one in use, or under the pointer, does beside its name.
fn spawn_line(
    page: &mut ChildSpawnerCommands,
    f: &Style,
    (bench, class): (Bench, ShipClass),
    title: &'static str,
    cards: Vec<Card>,
    now: Fit,
) {
    let kept = cards.iter().find(|card| card.fit == now);
    let kept = kept.map_or("", |card| card.role);
    page.spawn(column(5.0)).with_children(|block| {
        block.spawn(row(14.0)).with_children(|head| {
            group_title(head, f, title);
            head.spawn((Role { title, kept }, f.text(kept, 18.0, f.livery.pale)));
        });
        block.spawn(row(6.0)).with_children(|line| {
            for card in cards {
                let tone = if card.fit == now {
                    Tone::Chosen
                } else {
                    Tone::Plain
                };
                let (fit, role) = (card.fit, card.role);
                line.spawn((
                    Offer { fit, title, role },
                    clickable(
                        tone,
                        Node {
                            width: px(CARD),
                            height: px(84),
                            flex_direction: FlexDirection::Column,
                            ..default()
                        },
                    ),
                    restock(bench, class, move |loadout| loadout.set_fit(class, fit)),
                ))
                .with_children(|button| {
                    button.spawn(card.picture);
                    button.spawn(f.bold(card.name, 18.0, f.ink(tone)));
                });
            }
        });
    });
}

/// Tries on the part under the pointer and says what it does.
pub fn try_on(
    page: Res<Page>,
    offers: Query<(&Offer, &Hovered)>,
    mut tried: ResMut<Tried>,
    mut aiming: ResMut<Aiming>,
    mut roles: Query<(&Role, &mut Text)>,
) {
    let under = offers
        .iter()
        .find(|(_, hovered)| hovered.get())
        .map(|(offer, _)| offer)
        .filter(|_| matches!(*page, Page::Munitions(_)));
    aiming.0 = under.and_then(|offer| match offer.title {
        RAILGUN => Some(Aimed::Rail),
        CANNONS => Some(Aimed::Cannon),
        SPECIAL => Some(Aimed::Special),
        _ => None,
    });
    if !tried.set_if_neq(Tried(under.map(|offer| offer.fit))) {
        return;
    }
    for (role, mut text) in &mut roles {
        let offer = under.filter(|offer| offer.title == role.title);
        text.set_if_neq(Text::new(offer.map_or(role.kept, |offer| offer.role)));
    }
}

/// Writes the figures beside the page again when the ship on stage changes, with a mark where
/// each one stood.
pub fn refresh_sheet(
    mut commands: Commands,
    page: Res<Page>,
    style: Res<Style>,
    stage: Res<OnStage>,
    setup: Res<Setup>,
    browsing: Res<Browsing>,
    progress: Res<Progress>,
    journey: Res<Journey>,
    sheets: Query<Entity, With<FitSheet>>,
    mut shown: Local<Option<OnStage>>,
) {
    let Page::Munitions(bench) = *page else {
        *shown = None;
        return;
    };
    if *shown == Some(*stage) && !page.is_changed() {
        return;
    }
    let Ok(sheet) = sheets.single() else {
        return;
    };
    *shown = Some(*stage);
    let class = bench.class(&setup, &browsing, &journey);
    let kept = bench.loadout(class, &progress, &journey).fit;
    let f = &*style;
    commands
        .entity(sheet)
        .despawn_children()
        .with_children(|notes| {
            sheet::spawn_name(notes, f, class);
            // While a part is only tried on, the marks show the ship as it is.
            let base = if stage.fit == kept {
                Fit::default()
            } else {
                kept
            };
            sheet::spawn_details(notes, f, &stage.spec(), &base.build(class));
        });
}

pub fn spawn_sheet(root: &mut ChildSpawnerCommands) {
    root.spawn((FitSheet, sheet_node()));
}

/// Puts every part back as the yard delivered it, or tries the ship against a target.
pub fn spawn_foot(
    line: &mut ChildSpawnerCommands,
    f: &Style,
    bench: Bench,
    class: ShipClass,
    loadout: &Loadout,
) {
    line.spawn((
        f.action(Tone::Primary, Some(Glyph::Operations), "Testar", None),
        observe(
            move |_: On<Activate>,
                  commands: Commands,
                  setup: Res<Setup>,
                  progress: Res<Progress>,
                  journey: Res<Journey>,
                  next: ResMut<NextState<super::game::Screen>>| {
                let mut setup = setup.clone();
                setup.player = class;
                setup.loadout = bench.loadout(class, &progress, &journey);
                setup.guests.clear();
                let plan = super::game::Plan::new(super::game::Mode::Range, &setup);
                super::game::launch(commands, &plan, false, next);
            },
        ),
    ));
    if loadout.fit != Fit::default() {
        line.spawn((
            f.action(Tone::Plain, Some(Glyph::Reload), "Tudo de fábrica", None),
            observe(
                move |_: On<Activate>,
                      mut progress: ResMut<Progress>,
                      mut journey: ResMut<Journey>,
                      page: ResMut<Page>| {
                    let page = &mut Mut::from(page);
                    let plain = |loadout: &mut Loadout| loadout.set_fit(class, Fit::default());
                    change_stock(bench, class, plain, &mut progress, &mut journey, page);
                },
            ),
        ));
    }
}
