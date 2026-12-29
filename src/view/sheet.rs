//! A ship at a glance: name, hull and weapons, with pictures and bars before the figures.

use super::glyphs::{Glyph, of_branch};
use super::portraits::close_up;
use super::ui::{BAD, DIM, GOOD, Style, TEXT, TRACK, column, meter, row};
use crate::sim::arms::Method;
use crate::sim::spec::{ShipClass, ShipSpec, spec};
use bevy::prelude::*;

pub const ROMAN: [&str; 10] = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"];

/// Width of everything about a ship, on every page that shows one.
pub const WIDTH: f32 = 684.0;

/// Number with a decimal comma.
pub fn figure(value: f64, decimals: usize) -> String {
    format!("{value:.decimals$}").replace('.', ",")
}

/// Whole number with a point between the thousands.
pub fn thousands(value: f64) -> String {
    let whole = value.round() as u64;
    if whole >= 1_000 {
        format!("{}.{:03}", whole / 1_000, whole % 1_000)
    } else {
        whole.to_string()
    }
}

/// Six qualities of a class, each a share of the best there is: acceleration, turning,
/// armour, railguns, missiles and defence.
fn ratings(ship: &ShipSpec) -> [f32; 6] {
    static BEST: std::sync::OnceLock<[f64; 6]> = std::sync::OnceLock::new();
    let qualities = |ship: &ShipSpec| {
        let arms = ship.arms;
        let (rail, cannon, missile) = (arms.rail.spec(), arms.cannon.spec(), arms.missile.spec());
        let shots = ship.railguns.len() as f64 / ship.rail_reload;
        let volley = rail.damage * rail.pellets as f64 * rail.penetration.sqrt();
        let salvo = missile.damage + missile.fragments as f64;
        [
            ship.max_g,
            ship.turn_rate,
            thickest(ship),
            shots * volley,
            salvo * f64::from(ship.torpedoes).sqrt() * missile.reach(0.0, 0.0).sqrt(),
            ship.pdcs.len() as f64 * cannon.stopping_power() / cannon.interval,
        ]
    };
    let best = BEST.get_or_init(|| {
        ShipClass::ALL.iter().fold([0.0; 6], |best, class| {
            let own = qualities(spec(*class));
            std::array::from_fn(|index| best[index].max(own[index]))
        })
    });
    let own = qualities(ship);
    std::array::from_fn(|index| (own[index] / best[index]) as f32)
}

pub fn thickest(ship: &ShipSpec) -> f64 {
    ship.hull
        .iter()
        .map(|volume| volume.armor_mm)
        .fold(0.0, f64::max)
}

type Figures = Vec<(Glyph, String)>;

/// Figures of the railguns, missiles and cannons, in that order.
fn figures(ship: &ShipSpec) -> [Figures; 3] {
    let arms = ship.arms;
    let (rail, cannon, missile) = (arms.rail.spec(), arms.cannon.spec(), arms.missile.spec());
    [
        vec![
            (
                Glyph::Speed,
                format!("{} km/s", figure(rail.speed / 1000.0, 0)),
            ),
            (Glyph::Pierce, format!("{} mm", figure(rail.penetration, 0))),
            (Glyph::Reload, format!("{} s", figure(ship.rail_reload, 1))),
            (Glyph::Ammo, ship.rail_slugs.to_string()),
        ],
        vec![
            (
                Glyph::Range,
                format!("{} km", figure(missile.reach(0.0, 0.0) / 1000.0, 0)),
            ),
            (
                Glyph::Pierce,
                format!("{} mm", figure(missile.penetration, 0)),
            ),
            (Glyph::Tube, ship.tubes.len().to_string()),
            (Glyph::Ammo, ship.torpedoes.to_string()),
        ],
        vec![
            (
                Glyph::Range,
                format!("{} km", figure(cannon.range / 1000.0, 1)),
            ),
            (
                Glyph::Pierce,
                format!("{} mm", figure(cannon.penetration, 0)),
            ),
        ],
    ]
}

/// Name, rank and calling of a ship, in hull lettering.
pub fn spawn_name(parent: &mut ChildSpawnerCommands, f: &Style, class: ShipClass) {
    let ship = spec(class);
    parent.spawn(row(18.0)).with_children(|line| {
        line.spawn(f.flag(ship.faction, 72.0));
        line.spawn(column(0.0)).with_children(|words| {
            words.spawn(row(14.0)).with_children(|name| {
                name.spawn(f.bold(ship.name, 46.0, TEXT));
                name.spawn(f.bold(ROMAN[class.rank() - 1], 30.0, f.livery.mark));
            });
            words.spawn(row(8.0)).with_children(|calling| {
                calling.spawn(f.glyph(of_branch(class.branch()), 18.0, DIM));
                calling.spawn(f.text(ship.role, 18.0, DIM));
            });
        });
    });
}

/// The weapons as pictures with how many there are, for screens that only introduce the ship.
pub fn spawn_arms(parent: &mut ChildSpawnerCommands, f: &Style, ship: &ShipSpec) {
    let arms = ship.arms;
    parent.spawn(row(14.0)).with_children(|line| {
        for (picture, count) in [
            (f.rail(arms.rail, 168.0), ship.railguns.len() as u32),
            (f.missile(arms.missile, 168.0), ship.torpedoes),
            (f.cannon(arms.cannon, 168.0), ship.pdcs.len() as u32),
        ] {
            line.spawn((
                Node {
                    padding: UiRect::new(px(14), px(14), px(12), px(6)),
                    align_items: AlignItems::FlexEnd,
                    ..column(2.0)
                },
                BackgroundColor(f.livery.deep),
            ))
            .with_children(|well| {
                well.spawn(picture);
                well.spawn(f.bold(&count.to_string(), 22.0, f.livery.pale));
            });
        }
    });
}

/// One line about something the ship fights with.
struct Armament {
    picture: (ImageNode, Node),
    name: String,
    /// Said only when the figures do not tell it.
    role: &'static str,
    /// How it compares with the best there is.
    share: Option<f32>,
    facts: Figures,
}

const PICTURE: f32 = 112.0;

fn armament(f: &Style, ship: &ShipSpec, shares: &[f32; 6]) -> Vec<Armament> {
    let arms = ship.arms;
    // Turrets go without saying; a gun that needs the whole ship to aim does not.
    let gun_role = if ship.has_turrets() {
        ""
    } else {
        "Fixa na proa"
    };
    let [guns, missiles, defence] = figures(ship);
    let mut lines = vec![
        Armament {
            picture: f.rail(arms.rail, PICTURE),
            name: format!("{} × {}", ship.railguns.len(), arms.rail.spec().name),
            role: gun_role,
            share: Some(shares[3]),
            facts: guns,
        },
        Armament {
            picture: f.missile(arms.missile, PICTURE),
            name: format!("Míssil {}", arms.missile.spec().name),
            role: "",
            share: Some(shares[4]),
            facts: missiles,
        },
        Armament {
            picture: f.cannon(arms.cannon, PICTURE),
            name: format!("{} × {}", ship.pdcs.len(), arms.cannon.spec().name),
            role: "",
            share: Some(shares[5]),
            facts: defence,
        },
    ];
    if let Some(special) = arms.special {
        let weapon = special.spec();
        let count = ship.specials.len();
        let mut facts = vec![(
            Glyph::Range,
            format!("{} km", figure(weapon.range / 1000.0, 1)),
        )];
        match weapon.method {
            // Light pays in heat instead of ammunition.
            Method::Laser | Method::Jammer => {}
            Method::Mines(mine) => {
                facts[0].1 = format!("{} km", figure(mine.spec().ambush / 1000.0, 1));
                facts.push((Glyph::Frangible, mine.spec().fragments.to_string()));
            }
            Method::Howitzer | Method::Rockets | Method::Coilgun => {
                facts.push((
                    Glyph::Pierce,
                    format!("{} mm", figure(weapon.penetration, 0)),
                ));
                facts.push((Glyph::Reload, format!("{} s", figure(weapon.reload, 1))));
            }
        }
        if weapon.rounds > 0 {
            facts.push((Glyph::Ammo, (weapon.rounds * count as u32).to_string()));
        }
        lines.push(Armament {
            picture: f.special(special, PICTURE),
            name: format!("{count} × {}", weapon.name),
            role: weapon.role,
            share: None,
            facts,
        });
    }
    if ship.wing > 0 {
        lines.push(Armament {
            picture: close_up(f, ShipClass::craft(ship.faction)[0], PICTURE),
            name: format!("{} caças", ship.wing),
            role: "",
            share: None,
            facts: Vec::new(),
        });
    }
    lines
}

fn spawn_armament(parent: &mut ChildSpawnerCommands, f: &Style, arm: Armament) {
    parent
        .spawn(Node {
            width: px(WIDTH),
            ..row(16.0)
        })
        .with_children(|line| {
            line.spawn(arm.picture);
            line.spawn(Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                ..column(1.0)
            })
            .with_children(|words| {
                words
                    .spawn(Node {
                        justify_content: JustifyContent::SpaceBetween,
                        ..row(12.0)
                    })
                    .with_children(|head| {
                        head.spawn(f.bold(&arm.name, 21.0, TEXT));
                        if let Some(share) = arm.share {
                            head.spawn(meter(120.0, 4.0, share, f.livery.mark, TRACK));
                        }
                    });
                if !arm.role.is_empty() {
                    words.spawn(f.paragraph(arm.role, 18.0, DIM));
                }
                words
                    .spawn(Node {
                        flex_wrap: FlexWrap::Wrap,
                        ..row(20.0)
                    })
                    .with_children(|facts| {
                        for (glyph, value) in arm.facts {
                            facts.spawn(row(6.0)).with_children(|fact| {
                                fact.spawn(f.glyph(glyph, 16.0, DIM));
                                fact.spawn(f.text(&value, 19.0, TEXT));
                            });
                        }
                    });
            });
        });
}

/// Bar with a mark where the figure stood before, and by how much it changed.
fn spawn_change(block: &mut ChildSpawnerCommands, f: &Style, width: f32, share: f32, was: f32) {
    block
        .spawn(Node {
            width: px(width),
            height: px(6),
            ..default()
        })
        .with_children(|bar| {
            bar.spawn(meter(width, 6.0, share, f.livery.mark, TRACK));
            if (share - was).abs() > 0.004 {
                bar.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(was.clamp(0.0, 1.0) * width - 1.5),
                        top: px(-4),
                        width: px(3),
                        height: px(14),
                        ..default()
                    },
                    BackgroundColor(TEXT),
                ));
            }
        });
}

/// How much a figure changed, in words and colour; nothing when it did not.
fn difference(new: f64, old: f64, decimals: usize) -> Option<(String, Color)> {
    let change = figure((new - old).abs(), decimals);
    let zero = figure(0.0, decimals);
    (change != zero).then(|| {
        if new > old {
            (format!("+{change}"), GOOD)
        } else {
            (format!("\u{2212}{change}"), BAD)
        }
    })
}

/// Hull and weapons in full, compared with the same ship as it was.
pub fn spawn_details(
    parent: &mut ChildSpawnerCommands,
    f: &Style,
    ship: &ShipSpec,
    base: &ShipSpec,
) {
    let width = WIDTH;
    let (shares, was) = (ratings(ship), ratings(base));
    let hull = [
        (
            Glyph::Speed,
            "Aceleração",
            format!("{} g", figure(ship.max_g, 1)),
            0,
            difference(ship.max_g, base.max_g, 1),
        ),
        (
            Glyph::Reload,
            "Giro",
            format!("{}°/s", figure(ship.turn_rate.to_degrees(), 0)),
            1,
            difference(ship.turn_rate.to_degrees(), base.turn_rate.to_degrees(), 0),
        ),
        (
            Glyph::Armor,
            "Blindagem",
            format!("{} mm", figure(thickest(ship), 0)),
            2,
            difference(thickest(ship), thickest(base), 0),
        ),
    ];
    let cell = (width - 2.0 * 24.0) / 3.0;
    parent.spawn(row(24.0)).with_children(|line| {
        for (glyph, name, value, at, change) in hull {
            line.spawn(column(5.0)).with_children(|block| {
                block
                    .spawn(Node {
                        width: px(cell),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Baseline,
                        ..default()
                    })
                    .with_children(|words| {
                        words.spawn(row(7.0)).with_children(|title| {
                            title.spawn(f.glyph(glyph, 17.0, DIM));
                            title.spawn(f.text(name, 18.0, DIM));
                        });
                        words.spawn(row(8.0)).with_children(|figures| {
                            if let Some((change, tint)) = change {
                                figures.spawn(f.bold(&change, 18.0, tint));
                            }
                            figures.spawn(f.bold(&value, 20.0, TEXT));
                        });
                    });
                spawn_change(block, f, cell, shares[at], was[at]);
            });
        }
    });
    for line in armament(f, ship, &shares) {
        spawn_armament(parent, f, line);
    }
    parent.spawn(row(8.0)).with_children(|line| {
        for (glyph, value) in [
            (Glyph::Length, format!("{} m", figure(ship.length, 0))),
            (Glyph::Crate, format!("{} t", thousands(ship.mass))),
            (
                Glyph::Crew,
                format!(
                    "{} tripulantes, mínimo {}",
                    thousands(f64::from(ship.complement())),
                    ship.skeleton
                ),
            ),
            (Glyph::Decoy, format!("{} iscas", ship.decoys)),
        ] {
            line.spawn(f.glyph(glyph, 16.0, DIM));
            line.spawn((
                Node {
                    margin: UiRect::right(px(16)),
                    ..default()
                },
                children![f.text(&value, 18.0, DIM)],
            ));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_has_short_and_finite_figures() {
        for class in ShipClass::ALL {
            let ship = spec(class);
            for (_, value) in figures(ship).into_iter().flatten() {
                assert!(value.chars().count() <= 8, "{class:?}: {value}");
                assert!(!value.contains("NaN") && !value.contains("inf"), "{value}");
                assert!(!value.contains('.'), "{class:?}: {value}");
            }
            for share in ratings(ship) {
                assert!((0.0..=1.0).contains(&share), "{class:?}: {share}");
            }
        }
    }
}
