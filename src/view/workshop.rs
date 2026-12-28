//! The workshop. A column lists what the ship leaves with, one place at a time. The table
//! below the ship compares what fits in the place chosen, always with what is there now.
//! Pointing at a line tries it on, on the ship and on its figures; clicking keeps it. The
//! rules are in `sim::fit`, and the magazine is `munitions.rs`.

use super::campaign::Journey;
use super::game::Setup;
use super::glyphs::Glyph;
use super::hulls::swatch;
use super::menu::{Below, Page, go_back};
use super::munitions::{Bench, change_stock, restock};
use super::sheet::{ROMAN, figure, thickest, thousands};
use super::tree::{Browsing, OnStage, Progress, Tried};
use super::ui::{BAD, GOOD, Style, TRACK, Tone, clickable, column, meter, row};
use crate::sim::damage::Weapon;
use crate::sim::fit::{Bay, COATS, Choices, Cooling, Fit, Plating, choices, resistance};
use crate::sim::spec::{ModuleKind, ShipClass, ShipSpec, spec};
use crate::sim::stores::Loadout;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};

/// Width of the column.
pub const COLUMN: f32 = 424.0;
/// Between the sheets of the page, and around them.
const GAP: f32 = 20.0;
pub const FIGURES: f32 = 312.0;

/// Places of a ship where something can be chosen.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Slot {
    #[default]
    Rail,
    Cannon,
    Special,
    Plating,
    Cooling,
    Bay,
    Magazine,
}

impl Slot {
    const ALL: [Self; 7] = [
        Self::Rail,
        Self::Cannon,
        Self::Special,
        Self::Plating,
        Self::Cooling,
        Self::Bay,
        Self::Magazine,
    ];

    pub fn numbered(number: usize) -> Self {
        Self::ALL[number % Self::ALL.len()]
    }

    fn name(self) -> &'static str {
        match self {
            Self::Rail => "Railgun",
            Self::Cannon => "Canhões",
            Self::Special => "Arma especial",
            Self::Plating => "Casco",
            Self::Cooling => "Radiadores",
            Self::Bay => "Baia",
            Self::Magazine => "Paiol",
        }
    }

    /// Places where this class has more than one thing to choose from.
    fn offered(class: ShipClass) -> Vec<Self> {
        let choice = choices(class);
        let plain = choice.rails.len() == 1;
        let open = |slot: &Self| match slot {
            Self::Magazine => true,
            _ if plain => false,
            Self::Rail => choice.rails.len() > 1,
            Self::Cannon => choice.cannons.len() > 1,
            Self::Special => choice.specials.len() > 1,
            Self::Plating | Self::Cooling | Self::Bay => true,
        };
        Self::ALL.into_iter().filter(open).collect()
    }

    /// The one on display: what was chosen, or the first that this class has.
    pub fn on(self, class: ShipClass) -> Self {
        let offered = Self::offered(class);
        if offered.contains(&self) {
            self
        } else {
            offered.first().copied().unwrap_or(Self::Magazine)
        }
    }
}

/// The ship with the part of a line of the table on it.
#[derive(Component)]
pub struct Offer {
    fit: Fit,
    slot: Slot,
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

/// Figures of the ship, written again for each part tried on.
#[derive(Component)]
pub struct FitSheet;

/// What a column of the table tells.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Cell {
    /// A figure with this many decimals.
    Figure(f64, usize),
    Words(&'static str),
    Blank,
}

struct Heading {
    title: &'static str,
    unit: &'static str,
    /// Less of it is better.
    low: bool,
}

impl Heading {
    fn words(&self) -> String {
        if self.unit.is_empty() {
            self.title.into()
        } else {
            format!("{} ({})", self.title, self.unit)
        }
    }
}

const fn more(title: &'static str, unit: &'static str) -> Heading {
    Heading {
        title,
        unit,
        low: false,
    }
}

const fn less(title: &'static str, unit: &'static str) -> Heading {
    Heading {
        title,
        unit,
        low: true,
    }
}

/// One thing that fits in a slot.
struct Choice {
    picture: (ImageNode, Node),
    name: &'static str,
    fit: Fit,
    cells: Vec<Cell>,
}

/// Width of the pictures on the column and on the table.
const PICTURE: f32 = 118.0;

/// Everything that fits in a slot, and the columns that compare it.
fn table(f: &Style, class: ShipClass, slot: Slot, fit: Fit) -> (Vec<Heading>, Vec<Choice>) {
    let choice = choices(class);
    let options = fits(&choice, slot, fit);
    let headings = headings(slot);
    let lines = options
        .into_iter()
        .map(|option| {
            let ship = option.build(class);
            Choice {
                picture: picture(f, &choice, slot, option, 126.0),
                name: name(&choice, slot, option),
                fit: option,
                cells: cells(&choice, slot, option, &ship),
            }
        })
        .collect();
    (headings, lines)
}

fn headings(slot: Slot) -> Vec<Heading> {
    match slot {
        Slot::Rail => vec![
            more("Perfuração", "mm"),
            more("Dano", ""),
            less("Recarga", "s"),
            more("Munição", ""),
        ],
        Slot::Cannon => vec![
            more("Tiros por segundo", ""),
            more("Perfuração", "mm"),
            more("Alcance", "km"),
            more("Munição", ""),
        ],
        Slot::Special => vec![
            more("", ""),
            more("Perfuração", "mm"),
            more("Alcance", "km"),
        ],
        Slot::Plating => vec![
            more("Contra railgun", "mm"),
            more("Contra míssil", "mm"),
            more("Contra canhão", "mm"),
            less("Dano de laser", "%"),
        ],
        Slot::Cooling => vec![
            more("Esfria", "%"),
            less("Dano por acerto", "%"),
            less("Risco de quebrar", "%"),
        ],
        Slot::Bay | Slot::Magazine => vec![more("", "")],
    }
}

/// The ship as it is, with each of the parts that go in a slot.
fn fits(choice: &Choices, slot: Slot, fit: Fit) -> Vec<Fit> {
    let count = |count: usize| 0..u8::try_from(count).unwrap_or(u8::MAX);
    match slot {
        Slot::Rail => count(choice.rails.len())
            .map(|rail| Fit { rail, ..fit })
            .collect(),
        Slot::Cannon => count(choice.cannons.len())
            .map(|cannon| Fit { cannon, ..fit })
            .collect(),
        Slot::Special => count(choice.specials.len())
            .map(|special| Fit { special, ..fit })
            .collect(),
        Slot::Plating => Plating::ALL.map(|plating| Fit { plating, ..fit }).into(),
        Slot::Cooling => Cooling::ALL.map(|cooling| Fit { cooling, ..fit }).into(),
        Slot::Bay => Bay::ALL.map(|bay| Fit { bay, ..fit }).into(),
        Slot::Magazine => Vec::new(),
    }
}

fn name(choice: &Choices, slot: Slot, fit: Fit) -> &'static str {
    match slot {
        Slot::Rail => choice.rails[usize::from(fit.rail)].spec().name,
        Slot::Cannon => choice.cannons[usize::from(fit.cannon)].spec().name,
        Slot::Special => {
            choice.specials[usize::from(fit.special)].map_or("Mais canhões", |arm| arm.spec().name)
        }
        Slot::Plating => fit.plating.name(),
        Slot::Cooling => fit.cooling.name(),
        Slot::Bay => fit.bay.name(),
        Slot::Magazine => "",
    }
}

fn picture(f: &Style, choice: &Choices, slot: Slot, fit: Fit, width: f32) -> (ImageNode, Node) {
    let guns = choice.cannons[usize::from(fit.cannon)];
    match slot {
        Slot::Rail => f.rail(choice.rails[usize::from(fit.rail)], width),
        Slot::Special => choice.specials[usize::from(fit.special)]
            .map_or_else(|| f.cannon(guns, width), |arm| f.special(arm, width)),
        Slot::Plating => f.plating(fit.plating, width),
        Slot::Cooling => f.cooling(fit.cooling, width),
        Slot::Bay => f.bay(fit.bay, width),
        Slot::Cannon | Slot::Magazine => f.cannon(guns, width),
    }
}

fn cells(choice: &Choices, slot: Slot, fit: Fit, ship: &ShipSpec) -> Vec<Cell> {
    match slot {
        Slot::Rail => {
            let rail = ship.arms.rail.spec();
            vec![
                Cell::Figure(rail.penetration, 0),
                Cell::Figure(rail.damage * rail.pellets as f64, 0),
                Cell::Figure(ship.rail_reload, 1),
                Cell::Figure(f64::from(ship.rail_slugs), 0),
            ]
        }
        Slot::Cannon => {
            let cannon = ship.arms.cannon.spec();
            vec![
                Cell::Figure(1.0 / cannon.interval, 0),
                Cell::Figure(cannon.penetration, 0),
                Cell::Figure(cannon.range / 1000.0, 1),
                Cell::Figure(f64::from(ship.pdc_rounds), 0),
            ]
        }
        Slot::Special => {
            let cannon = ship.arms.cannon.spec();
            choice.specials[usize::from(fit.special)].map_or_else(
                || {
                    vec![
                        Cell::Words("Ocupam o lugar da arma"),
                        Cell::Figure(cannon.penetration, 0),
                        Cell::Figure(cannon.range / 1000.0, 1),
                    ]
                },
                |arm| {
                    let arm = arm.spec();
                    let pierce = if arm.penetration > 0.0 {
                        Cell::Figure(arm.penetration, 0)
                    } else {
                        Cell::Blank
                    };
                    vec![
                        Cell::Words(arm.role),
                        pierce,
                        Cell::Figure(arm.range / 1000.0, 1),
                    ]
                },
            )
        }
        Slot::Plating => {
            let against =
                |weapon: Weapon| Cell::Figure(thickest(ship) * resistance(fit.plating, weapon), 0);
            vec![
                against(Weapon::Slug),
                against(Weapon::Torpedo),
                against(Weapon::Pdc),
                Cell::Figure(fit.plating.light() * 100.0, 0),
            ]
        }
        Slot::Cooling => vec![
            Cell::Figure(fit.cooling.output() * 100.0, 0),
            Cell::Figure(fit.cooling.harm() * 100.0, 0),
            Cell::Figure(fit.cooling.frailty() * 100.0, 0),
        ],
        Slot::Bay => vec![Cell::Words(fit.bay.role())],
        Slot::Magazine => Vec::new(),
    }
}

/// The column: the ship, what is in each place, its paint, and the way to try it out.
pub fn spawn_column(
    page: &mut ChildSpawnerCommands,
    f: &Style,
    bench: Bench,
    class: ShipClass,
    loadout: &Loadout,
    open: Slot,
) {
    let ship = spec(class);
    page.spawn(Node {
        width: px(COLUMN),
        height: px(118),
        padding: UiRect::horizontal(px(18)),
        ..row(14.0)
    })
    .with_children(|head| {
        head.spawn((
            clickable(
                Tone::Quiet,
                Node {
                    width: px(46),
                    height: px(46),
                    ..default()
                },
            ),
            children![f.glyph(Glyph::Back, 26.0, f.livery.pale)],
            go_back(),
        ));
        head.spawn(column(0.0)).with_children(|words| {
            words
                .spawn(Node {
                    align_items: AlignItems::Baseline,
                    ..row(10.0)
                })
                .with_children(|line| {
                    line.spawn(f.bold(ship.name, 34.0, f.livery.pale));
                    line.spawn(f.bold(ROMAN[class.rank() - 1], 22.0, f.livery.mark));
                });
            words.spawn(f.text(ship.role, 19.0, f.livery.soft));
        });
    });
    let choice = choices(class);
    page.spawn(Node {
        width: px(COLUMN),
        ..column(1.0)
    })
    .with_children(|list| {
        for slot in Slot::offered(class) {
            spawn_slot(list, f, &choice, loadout, slot, slot == open);
        }
        spawn_coats(list, f, bench, class, loadout.fit);
    });
    page.spawn(Node {
        flex_grow: 1.0,
        ..default()
    });
    page.spawn(Node {
        width: px(COLUMN),
        padding: UiRect::all(px(24)),
        ..row(3.0)
    })
    .with_children(|line| spawn_foot(line, f, bench, class, loadout));
}

fn spawn_slot(
    list: &mut ChildSpawnerCommands,
    f: &Style,
    choice: &Choices,
    loadout: &Loadout,
    slot: Slot,
    open: bool,
) {
    let tone = if open { Tone::Chosen } else { Tone::Quiet };
    let ink = f.ink(tone);
    let (image, words) = if slot == Slot::Magazine {
        let missiles = loadout.missiles.total() + loadout.interceptors;
        let slugs = loadout.slugs.total();
        let lots = [(missiles, "mísseis"), (slugs, "projéteis")];
        let told = lots.iter().filter(|(count, _)| *count > 0);
        let told: Vec<String> = told
            .map(|(count, name)| format!("{count} {name}"))
            .collect();
        let lead = loadout.missiles.lots.first().map(|lot| lot.0);
        let picture = lead.map_or_else(
            || f.belt(loadout.belt, PICTURE),
            |missile| f.missile(missile, PICTURE),
        );
        (picture, told.join(", "))
    } else {
        let picture = picture(f, choice, slot, loadout.fit, PICTURE);
        (picture, name(choice, slot, loadout.fit).to_string())
    };
    list.spawn((
        clickable(
            tone,
            Node {
                width: percent(100),
                height: px(84),
                padding: UiRect::horizontal(px(18)),
                column_gap: px(16),
                justify_content: JustifyContent::FlexStart,
                ..default()
            },
        ),
        observe(
            move |_: On<Activate>, mut open: ResMut<Slot>, mut page: ResMut<Page>| {
                *open = slot;
                page.set_changed();
            },
        ),
    ))
    .with_children(|line| {
        line.spawn(image);
        line.spawn(column(1.0)).with_children(|pair| {
            let soft = if open {
                ink.with_alpha(0.72)
            } else {
                f.livery.soft
            };
            pair.spawn(f.text(slot.name(), 18.0, soft));
            pair.spawn(f.bold(&words, 20.0, ink));
        });
    });
}

fn spawn_coats(
    list: &mut ChildSpawnerCommands,
    f: &Style,
    bench: Bench,
    class: ShipClass,
    fit: Fit,
) {
    list.spawn(Node {
        height: px(74),
        padding: UiRect::horizontal(px(18)),
        ..row(4.0)
    })
    .with_children(|line| {
        line.spawn(Node {
            width: px(PICTURE + 12.0),
            ..default()
        })
        .with_child(f.text("Pintura", 18.0, f.livery.soft));
        for paint in 0..COATS {
            let node = Node {
                width: px(60),
                height: px(42),
                padding: UiRect::all(px(4)),
                ..default()
            };
            let tone = if paint == fit.paint {
                Tone::Chosen
            } else {
                Tone::Quiet
            };
            line.spawn((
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
}

/// The colours of a coat as they look in sunlight.
fn swatch_of(class: ShipClass, paint: u8) -> [Color; 3] {
    swatch(class.faction(), paint).map(|[r, g, b]| Color::linear_rgb(r, g, b).lighter(0.03))
}

/// Tries the ship against a target, or puts every part back as the yard delivered it.
fn spawn_foot(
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
    let standard = Loadout::standard(class);
    if *loadout != standard {
        line.spawn((
            f.action(Tone::Plain, Some(Glyph::Reload), "Restaurar", None),
            observe(
                move |_: On<Activate>,
                      mut progress: ResMut<Progress>,
                      mut journey: ResMut<Journey>,
                      page: ResMut<Page>| {
                    let page = &mut Mut::from(page);
                    let plain = |loadout: &mut Loadout| loadout.clone_from(&standard);
                    change_stock(bench, class, plain, &mut progress, &mut journey, page);
                },
            ),
        ));
    }
}

/// A sheet of metal in the lower part of the page, beside the column.
pub fn table_sheet(f: &Style) -> impl Bundle + use<> {
    (
        Below,
        Node {
            position_type: PositionType::Absolute,
            left: px(COLUMN + GAP),
            right: px(GAP),
            bottom: px(GAP),
            padding: UiRect::axes(px(26), px(20)),
            ..column(0.0)
        },
        f.plate(),
    )
}

/// Width of the first column of the table: picture and name.
const WHO: f32 = 390.0;
/// Width of a figure, and what is left empty of it on the right.
const FIGURE: f32 = 186.0;
const PAD: f32 = 20.0;

/// What fits in the slot chosen, side by side with what is there.
pub fn spawn_table(
    root: &mut ChildSpawnerCommands,
    f: &Style,
    bench: Bench,
    class: ShipClass,
    loadout: &Loadout,
    slot: Slot,
) {
    let now = loadout.fit;
    let (headings, lines) = table(f, class, slot, now);
    let kept = lines.iter().find(|line| line.fit == now);
    let installed: Vec<Cell> = kept.map_or(Vec::new(), |line| line.cells.clone());
    let mass = now.build(class).mass;
    // The longest bar of each column is its largest figure.
    let largest: Vec<f64> = (0..headings.len())
        .map(|column| {
            let figures = lines.iter().map(|line| match line.cells.get(column) {
                Some(Cell::Figure(value, _)) => value.abs(),
                _ => 0.0,
            });
            figures.fold(1e-9, f64::max)
        })
        .collect();
    root.spawn(table_sheet(f)).with_children(|sheet| {
        sheet
            .spawn(Node {
                height: px(40),
                ..row(0.0)
            })
            .with_children(|head| {
                head.spawn(Node {
                    width: px(WHO),
                    ..default()
                })
                .with_child(f.bold(slot.name(), 24.0, f.livery.pale));
                for (column, heading) in headings.iter().enumerate() {
                    let worded = matches!(installed.get(column), Some(Cell::Words(_)));
                    head.spawn(cell_node(worded)).with_child(f.text(
                        &heading.words(),
                        18.0,
                        f.livery.soft,
                    ));
                }
                head.spawn(cell_node(false))
                    .with_child(f.text("Peso (t)", 18.0, f.livery.soft));
            });
        for line in lines {
            let chosen = line.fit == now;
            let fit = line.fit;
            let heavier = fit.build(class).mass - mass;
            sheet
                .spawn((
                    Offer { fit, slot },
                    clickable(
                        Tone::Quiet,
                        Node {
                            height: px(74),
                            border: UiRect::left(px(4)),
                            justify_content: JustifyContent::FlexStart,
                            ..default()
                        },
                    ),
                    BorderColor::all(if chosen { f.livery.pale } else { Color::NONE }),
                    restock(bench, class, move |loadout| loadout.set_fit(class, fit)),
                ))
                .with_children(|cells| {
                    cells
                        .spawn(Node {
                            width: px(WHO - 4.0),
                            padding: UiRect::left(px(10)),
                            ..row(16.0)
                        })
                        .with_children(|who| {
                            who.spawn(line.picture);
                            who.spawn(f.bold(line.name, 22.0, f.livery.pale));
                        });
                    for (column, cell) in line.cells.iter().enumerate() {
                        let low = headings[column].low;
                        let was = installed.get(column).copied().unwrap_or(Cell::Blank);
                        spawn_cell(cells, f, *cell, was, low, largest[column]);
                    }
                    let words = match heavier {
                        change if change.abs() < 0.5 => "0".into(),
                        change if change > 0.0 => format!("+{}", thousands(change)),
                        change => format!("\u{2212}{}", thousands(-change)),
                    };
                    let tint = if heavier.abs() < 0.5 {
                        f.livery.soft
                    } else if heavier > 0.0 {
                        BAD
                    } else {
                        GOOD
                    };
                    cells
                        .spawn(cell_node(false))
                        .with_child(f.bold(&words, 22.0, tint));
                });
        }
    });
}

fn cell_node(worded: bool) -> Node {
    Node {
        width: if worded { auto() } else { px(FIGURE) },
        flex_grow: if worded { 1.0 } else { 0.0 },
        flex_basis: if worded { px(0) } else { auto() },
        padding: UiRect::right(px(PAD)),
        flex_direction: FlexDirection::Column,
        row_gap: px(6),
        ..default()
    }
}

/// A figure over a thin bar, green or red when it differs from what is installed.
fn spawn_cell(
    line: &mut ChildSpawnerCommands,
    f: &Style,
    cell: Cell,
    installed: Cell,
    low: bool,
    largest: f64,
) {
    line.spawn(cell_node(matches!(cell, Cell::Words(_))))
        .with_children(|block| match cell {
            Cell::Blank => {}
            Cell::Words(words) => {
                block.spawn(f.text(words, 20.0, f.livery.pale));
            }
            Cell::Figure(value, decimals) => {
                let tint = match installed {
                    Cell::Figure(was, _) if better(value, was, decimals, low) => GOOD,
                    Cell::Figure(was, _) if better(was, value, decimals, low) => BAD,
                    _ => f.livery.pale,
                };
                block.spawn(f.bold(&figure(value, decimals), 22.0, tint));
                let share = (value / largest) as f32;
                block.spawn(meter(130.0, 4.0, share, f.livery.pale, TRACK));
            }
        });
}

/// Whether one figure beats another by enough to show.
fn better(one: f64, other: f64, decimals: usize, low: bool) -> bool {
    let differs = figure(one, decimals) != figure(other, decimals);
    differs && (one < other) == low
}

/// Tries on the part under the pointer.
pub fn try_on(
    page: Res<Page>,
    offers: Query<(&Offer, &Hovered)>,
    mut tried: ResMut<Tried>,
    mut aiming: ResMut<Aiming>,
) {
    let under = offers
        .iter()
        .find(|(_, hovered)| hovered.get())
        .map(|(offer, _)| offer)
        .filter(|_| matches!(*page, Page::Munitions(_)));
    aiming.0 = under.and_then(|offer| match offer.slot {
        Slot::Rail => Some(Aimed::Rail),
        Slot::Cannon => Some(Aimed::Cannon),
        Slot::Special => Some(Aimed::Special),
        Slot::Plating | Slot::Cooling | Slot::Bay | Slot::Magazine => None,
    });
    tried.set_if_neq(Tried(under.map(|offer| offer.fit)));
}

pub fn spawn_figures(root: &mut ChildSpawnerCommands, f: &Style) {
    root.spawn((
        FitSheet,
        Node {
            position_type: PositionType::Absolute,
            right: px(0),
            top: px(0),
            width: px(FIGURES),
            padding: UiRect::axes(px(26), px(14)),
            ..column(0.0)
        },
        f.plate(),
    ));
}

/// Figures of the whole ship: pictogram, name, unit, decimals, whether less is better, and how to read it.
type Figure = (
    Glyph,
    &'static str,
    &'static str,
    usize,
    bool,
    fn(&ShipSpec) -> f64,
);

const SHIP: [Figure; 5] = [
    (Glyph::Speed, "Aceleração", "g", 1, false, |ship| {
        ship.max_g
    }),
    (Glyph::Reload, "Giro", "°/s", 0, false, |ship| {
        ship.turn_rate.to_degrees()
    }),
    (Glyph::Armor, "Blindagem", "mm", 0, false, thickest),
    (Glyph::Crate, "Peso", "t", 0, true, |ship| ship.mass),
    (Glyph::Fuel, "∆v", "km/s", 1, false, |ship| {
        ship.delta_v / 1000.0
    }),
];

/// Writes the figures of the ship again when the one on stage changes, with how much each one
/// moved.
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
    let (ship, base) = (stage.spec(), kept.build(class));
    commands
        .entity(sheet)
        .despawn_children()
        .with_children(|sheet| {
            for (glyph, name, unit, decimals, low, read) in SHIP {
                let (value, was) = (read(&ship), read(&base));
                sheet
                    .spawn(Node {
                        height: px(80),
                        justify_content: JustifyContent::Center,
                        ..column(0.0)
                    })
                    .with_children(|block| {
                        let line = || Node {
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Baseline,
                            ..default()
                        };
                        block.spawn(line()).with_children(|line| {
                            line.spawn(row(9.0)).with_children(|title| {
                                title.spawn(f.glyph(glyph, 19.0, f.livery.soft));
                                title.spawn(f.text(name, 19.0, f.livery.soft));
                            });
                            line.spawn(Node {
                                align_items: AlignItems::Baseline,
                                ..row(6.0)
                            })
                            .with_children(|pair| {
                                let words = if value >= 1_000.0 {
                                    thousands(value)
                                } else {
                                    figure(value, decimals)
                                };
                                pair.spawn(f.bold(&words, 26.0, f.livery.pale));
                                pair.spawn(f.text(unit, 18.0, f.livery.soft));
                            });
                        });
                        let change = (value - was).abs();
                        let tint = if better(value, was, decimals, low) {
                            GOOD
                        } else {
                            BAD
                        };
                        let words = if figure(value, decimals) == figure(was, decimals) {
                            String::new()
                        } else {
                            let sign = if value > was { "+" } else { "\u{2212}" };
                            // A change smaller than the last digit still moved it.
                            let least = 10f64.powi(-(decimals as i32));
                            let change = change.max(least);
                            let words = if change >= 1_000.0 {
                                thousands(change)
                            } else {
                                figure(change, decimals)
                            };
                            format!("{sign}{words}")
                        };
                        block
                            .spawn(Node {
                                height: px(23),
                                justify_content: JustifyContent::FlexEnd,
                                ..default()
                            })
                            .with_child(f.bold(&words, 18.0, tint));
                    });
            }
        });
}

/// Part of the line from the slot in the column to the place on the ship.
#[derive(Component)]
pub struct Leader(usize);

/// Slot the line starts from.
#[derive(Component)]
pub struct LeaderFrom(Slot, ShipClass);

pub fn spawn_leader(root: &mut ChildSpawnerCommands, f: &Style, class: ShipClass, slot: Slot) {
    root.spawn((
        LeaderFrom(slot, class),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|lines| {
        for leg in 0..5 {
            lines.spawn((
                Leader(leg),
                Node {
                    position_type: PositionType::Absolute,
                    border_radius: if leg == 4 {
                        BorderRadius::MAX
                    } else {
                        BorderRadius::ZERO
                    },
                    ..default()
                },
                BackgroundColor(f.livery.pale),
                Visibility::Hidden,
                Pickable::IGNORE,
            ));
        }
    });
}

/// Kind of part that a slot is about.
fn part_of(slot: Slot) -> ModuleKind {
    match slot {
        Slot::Rail => ModuleKind::Railgun,
        Slot::Cannon => ModuleKind::Pdc,
        Slot::Special => ModuleKind::Special,
        Slot::Plating => ModuleKind::Bridge,
        Slot::Cooling => ModuleKind::Radiator,
        Slot::Bay => ModuleKind::Engineering,
        Slot::Magazine => ModuleKind::Magazine,
    }
}

/// Keeps the line on the part while the ship turns: across to the edge of the column, up over
/// the ship, and down onto it.
pub fn point_out(
    stage: Res<OnStage>,
    scale: Res<UiScale>,
    window: Single<&Window>,
    camera: Single<(&Camera, &GlobalTransform), With<super::camera::MainCamera>>,
    from: Query<&LeaderFrom>,
    mut legs: Query<(&Leader, &mut Node, &mut Visibility)>,
) {
    const THICK: f32 = 2.0;
    const TOP: f32 = 34.0;
    let Ok(LeaderFrom(slot, class)) = from.single() else {
        return;
    };
    let ship = stage.spec();
    let (camera, view) = *camera;
    let seen = |at: Vec3| {
        let at = camera.world_to_viewport(view, at).ok()?;
        Some(at / scale.0)
    };
    let kind = part_of(*slot);
    let spots = ship.modules.iter().filter(|module| module.kind == kind);
    // Of the parts of a kind, the one nearest to whoever looks.
    let eye = view.translation();
    let nearest = spots
        .map(|module| module.shape.center.as_vec3())
        .min_by(|a, b| a.distance(eye).total_cmp(&b.distance(eye)));
    let place = Slot::offered(*class).iter().position(|other| other == slot);
    let room = window.width() / scale.0 - FIGURES - 30.0;
    let spot = nearest
        .and_then(seen)
        .filter(|at| at.x > COLUMN + 40.0 && at.x < room && at.y > TOP + 20.0);
    let line = spot.zip(place).map(|(at, place)| {
        let start = 118.0 + place as f32 * 85.0 + 42.0;
        let bend = COLUMN + 26.0;
        let rect = |a: Vec2, b: Vec2| {
            let low = a.min(b) - THICK / 2.0;
            Rect::from_corners(low, a.max(b) + THICK / 2.0)
        };
        [
            rect(Vec2::new(COLUMN, start), Vec2::new(bend, start)),
            rect(Vec2::new(bend, start), Vec2::new(bend, TOP)),
            rect(Vec2::new(bend, TOP), Vec2::new(at.x, TOP)),
            rect(Vec2::new(at.x, TOP), at),
            Rect::from_center_size(at, Vec2::splat(11.0)),
        ]
    });
    for (leg, mut node, mut visibility) in &mut legs {
        visibility.set_if_neq(if line.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some(area) = line.as_ref().and_then(|line| line.get(leg.0)) {
            (node.left, node.top) = (px(area.min.x), px(area.min.y));
            (node.width, node.height) = (px(area.width()), px(area.height()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_line_of_every_table_is_what_the_yard_delivers() {
        for class in ShipClass::ALL {
            let choice = choices(class);
            for slot in Slot::offered(class) {
                let options = fits(&choice, slot, Fit::default());
                if slot != Slot::Magazine {
                    assert!(options.len() > 1, "{class:?} {slot:?}");
                    assert_eq!(options[0], Fit::default());
                }
                for fit in options {
                    assert!(fit.suits(class), "{class:?} {slot:?}");
                    assert_ne!(name(&choice, slot, fit), "");
                    let cells = cells(&choice, slot, fit, &fit.build(class));
                    for cell in cells {
                        if let Cell::Figure(value, _) = cell {
                            assert!(value.is_finite() && value >= 0.0, "{class:?} {slot:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn every_heading_fits_its_column() {
        use crate::view::ui::measure;
        for slot in Slot::ALL {
            for heading in headings(slot) {
                let wide = measure(&heading.words(), 18.0);
                assert!(
                    wide <= FIGURE - PAD,
                    "{slot:?}: {} is {wide}",
                    heading.words()
                );
            }
        }
        // The name and the picture of whatever goes on a line.
        for class in ShipClass::ALL {
            let choice = choices(class);
            for slot in Slot::offered(class) {
                for fit in fits(&choice, slot, Fit::default()) {
                    let wide = measure(name(&choice, slot, fit), 22.0);
                    assert!(wide <= WHO - 126.0 - 30.0, "{}", name(&choice, slot, fit));
                }
            }
        }
    }

    #[test]
    fn green_and_red_follow_what_is_good_for_the_ship() {
        assert!(better(12.0, 10.0, 0, false));
        assert!(!better(12.0, 10.0, 0, true));
        assert!(better(8.0, 10.0, 0, true));
        // The same number on screen is not a difference.
        assert!(!better(10.2, 10.0, 0, false) && !better(10.0, 10.2, 0, false));
    }

    #[test]
    fn a_class_without_choices_opens_on_its_magazine() {
        let craft = ShipClass::craft(crate::sim::spec::Faction::Earth)[0];
        assert_eq!(Slot::Rail.on(craft), Slot::Magazine);
        assert_eq!(Slot::Plating.on(ShipClass::Gibraltar), Slot::Plating);
    }
}
