//! A ship at a glance: name, hull and weapons, with pictures and bars before the figures.

use super::glyphs::{Glyph, of_branch};
use super::ui::{DIM, Style, TEXT, TRACK, column, meter, row};
use crate::sim::spec::{ShipClass, ShipSpec, spec};
use bevy::prelude::*;

pub const ROMAN: [&str; 8] = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII"];

/// Number with a decimal comma.
fn figure(value: f64, decimals: usize) -> String {
    format!("{value:.decimals$}").replace('.', ",")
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

fn thickest(ship: &ShipSpec) -> f64 {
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
                name.spawn(f.title(ship.name, 46.0, TEXT));
                name.spawn(f.title(ROMAN[class.rank() - 1], 30.0, f.livery.stripe));
            });
            words.spawn(row(8.0)).with_children(|calling| {
                calling.spawn(f.glyph(of_branch(class.branch()), 18.0, DIM));
                calling.spawn(f.text(ship.role, 18.0, DIM));
            });
        });
    });
}

/// The weapons as pictures with their names, for screens that only introduce the ship.
pub fn spawn_arms(parent: &mut ChildSpawnerCommands, f: &Style, class: ShipClass) {
    let arms = spec(class).arms;
    parent.spawn(row(26.0)).with_children(|line| {
        let mut show = |picture: (ImageNode, Node), name: &str| {
            line.spawn(column(4.0)).with_children(|weapon| {
                weapon.spawn(picture);
                weapon.spawn(f.text(name, 16.0, DIM));
            });
        };
        show(f.rail(arms.rail, 200.0), arms.rail.spec().name);
        show(f.missile(arms.missile, 200.0), arms.missile.spec().name);
        show(f.cannon(arms.cannon, 200.0), arms.cannon.spec().name);
    });
}

/// Hull and weapons in full.
pub fn spawn_details(parent: &mut ChildSpawnerCommands, f: &Style, class: ShipClass, width: f32) {
    let ship = spec(class);
    let shares = ratings(ship);
    let bright = f.livery.stripe;
    let hull = [
        (
            "Aceleração",
            format!("{} g", figure(ship.max_g, 1)),
            shares[0],
        ),
        (
            "Giro",
            format!("{}°/s", figure(ship.turn_rate.to_degrees(), 0)),
            shares[1],
        ),
        (
            "Blindagem",
            format!("{} mm", figure(thickest(ship), 0)),
            shares[2],
        ),
    ];
    let cell = (width - 2.0 * 24.0) / 3.0;
    parent.spawn(row(24.0)).with_children(|line| {
        for (name, value, share) in hull {
            line.spawn(column(5.0)).with_children(|block| {
                block
                    .spawn(Node {
                        width: px(cell),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Baseline,
                        ..default()
                    })
                    .with_children(|words| {
                        words.spawn(f.text(name, 16.0, DIM));
                        words.spawn(f.bold(&value, 20.0, TEXT));
                    });
                block.spawn(meter(cell, 6.0, share, bright, TRACK));
            });
        }
    });
    let arms = ship.arms;
    let picture = width * 0.19;
    let mounting = if ship.has_turrets() {
        "em torre"
    } else {
        "fixa na proa"
    };
    let rows = [
        (
            f.rail(arms.rail, picture),
            format!("{} × {}", ship.railguns.len(), arms.rail.spec().name),
            format!("{}, {mounting}", arms.rail.spec().role),
        ),
        (
            f.missile(arms.missile, picture),
            format!("Míssil {}", arms.missile.spec().name),
            arms.missile.spec().role.to_string(),
        ),
        (
            f.cannon(arms.cannon, picture),
            format!("{} × {}", ship.pdcs.len(), arms.cannon.spec().name),
            arms.cannon.spec().role.to_string(),
        ),
    ];
    for ((weapon, facts), share) in rows.into_iter().zip(figures(ship)).zip(&shares[3..]) {
        let (image, name, role) = weapon;
        parent.spawn(row(16.0)).with_children(|line| {
            line.spawn(image);
            line.spawn(Node {
                width: px(width - picture - 32.0 - 4.0 * 82.0),
                ..column(3.0)
            })
            .with_children(|words| {
                words.spawn(f.bold(&name, 20.0, TEXT));
                words.spawn(f.text(&role, 15.0, DIM));
                words.spawn(meter(150.0, 4.0, *share, bright, TRACK));
            });
            for (glyph, value) in facts {
                line.spawn(Node {
                    width: px(66),
                    ..column(3.0)
                })
                .with_children(|fact| {
                    fact.spawn(f.glyph(glyph, 16.0, DIM));
                    fact.spawn(f.bold(&value, 17.0, TEXT));
                });
            }
        });
    }
    parent.spawn(row(8.0)).with_children(|line| {
        for (glyph, value) in [
            (Glyph::Length, format!("{} m", figure(ship.length, 0))),
            (Glyph::Crew, format!("{} tripulantes", ship.crew.len())),
            (Glyph::Decoy, format!("{} iscas", ship.decoys)),
        ] {
            line.spawn(f.glyph(glyph, 16.0, DIM));
            line.spawn((
                Node {
                    margin: UiRect::right(px(16)),
                    ..default()
                },
                children![f.text(&value, 16.0, DIM)],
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
