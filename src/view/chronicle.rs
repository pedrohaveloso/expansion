//! What hit us and what we hit, kept for the report: when it happened, the state it left the
//! ship in, and which one settled the matter.

use super::game::{Game, Screen, step_battle};
use super::glyphs::Glyph;
use super::hitcam::{HologramAssets, damage_lines, outcome_words, weight};
use super::ui::{
    BAD, FOE, FRIEND, Style, TEXT, Tone, WARN, clickable, column, photo, row, set_text,
};
use crate::sim::damage::{Impact, Outcome, Weapon};
use crate::sim::ship::Ship;
use crate::sim::{Event, ShipId};
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};

/// Hits kept; past this the lightest ones go.
const KEPT: usize = 48;
/// Hits listed on the report.
const LISTED: usize = 7;
/// Lines about the hit on display.
const LINES: usize = 5;
/// A shot weighs at least this much to be worth telling.
const GRAVE: f32 = 3.0;

pub struct Hit {
    pub time: f64,
    /// We were the ones hit.
    pub ours: bool,
    /// Name of whoever fired, or of whoever we hit.
    pub other: String,
    pub weight: f32,
    /// The ship was out of the fight right after it.
    pub ended: bool,
    pub impact: Impact,
    /// The ship as the hit left it.
    pub ship: Box<Ship>,
}

#[derive(Resource, Default)]
pub struct Chronicle {
    hits: Vec<Hit>,
    /// The one being replayed on the report.
    shown: Option<usize>,
}

impl Chronicle {
    pub fn on_display(&self) -> Option<&Hit> {
        self.hits.get(self.shown?)
    }

    pub fn is_blank(&self) -> bool {
        self.hits.is_empty()
    }

    fn note(&mut self, hit: Hit) {
        self.hits.push(hit);
        if self.hits.len() > KEPT {
            let light = |hit: &Hit| (hit.ended, hit.weight);
            let least = (0..self.hits.len()).min_by(|a, b| {
                let (a, b) = (light(&self.hits[*a]), light(&self.hits[*b]));
                a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
            });
            if let Some(least) = least {
                self.hits.remove(least);
            }
        }
    }

    /// The shot that explains the outcome: what ended us, or the best one we fired.
    fn decisive(&self, lost: bool) -> Option<usize> {
        let best = |ours: bool| {
            (0..self.hits.len())
                .filter(|&index| self.hits[index].ours == ours)
                .max_by(|a, b| {
                    let (a, b) = (&self.hits[*a], &self.hits[*b]);
                    a.ended.cmp(&b.ended).then(a.weight.total_cmp(&b.weight))
                })
        };
        best(lost).or_else(|| best(!lost))
    }

    /// The hits worth a line, in the order they happened.
    fn listed(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.hits.len()).collect();
        order.sort_by(|a, b| {
            let (a, b) = (&self.hits[*a], &self.hits[*b]);
            b.ended.cmp(&a.ended).then(b.weight.total_cmp(&a.weight))
        });
        order.truncate(LISTED);
        order.sort_unstable();
        order
    }

    /// What our wounds have in common, if they do: something to do better next time.
    fn lesson(&self) -> Option<String> {
        let wounds: Vec<&Hit> = self
            .hits
            .iter()
            .filter(|hit| hit.ours && pierced(hit.impact.outcome))
            .collect();
        let all = wounds.len();
        if all < 3 {
            return None;
        }
        let mut sides: Vec<(&str, usize)> = Vec::new();
        for hit in &wounds {
            let side = side_of(hit.impact.dir);
            match sides.iter_mut().find(|(name, _)| *name == side) {
                Some((_, count)) => *count += 1,
                None => sides.push((side, 1)),
            }
        }
        let (side, count) = sides.into_iter().max_by_key(|(_, count)| *count)?;
        if count * 2 > all {
            return Some(format!("{count} de {all} acertos graves entraram {side}."));
        }
        let missiles = wounds
            .iter()
            .filter(|hit| hit.impact.weapon == Weapon::Torpedo)
            .count();
        (missiles * 2 > all)
            .then(|| format!("{missiles} de {all} acertos graves foram de mísseis."))
    }
}

fn pierced(outcome: Outcome) -> bool {
    match outcome {
        Outcome::Penetrated | Outcome::ThroughAndThrough => true,
        Outcome::Ricochet | Outcome::Stopped => false,
    }
}

/// Side of the ship a shot flying along `dir`, in ship space, came in by.
fn side_of(dir: DVec3) -> &'static str {
    let from = -dir;
    let size = from.abs();
    if size.z >= size.x && size.z >= size.y {
        if from.z < 0.0 {
            "pela proa"
        } else {
            "pela popa"
        }
    } else if size.x >= size.y {
        if from.x > 0.0 {
            "por boreste"
        } else {
            "por bombordo"
        }
    } else if from.y > 0.0 {
        "por cima"
    } else {
        "por baixo"
    }
}

#[derive(Component)]
enum Caption {
    Title,
    Outcome,
    Line(usize),
}

pub struct ChroniclePlugin;

impl Plugin for ChroniclePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Chronicle>()
            .add_systems(OnEnter(Screen::Battle), |mut log: ResMut<Chronicle>| {
                *log = Chronicle::default();
            })
            .add_systems(
                Update,
                (record, write_captions)
                    .chain()
                    .after(step_battle)
                    .run_if(in_state(Screen::Battle)),
            );
    }
}

fn record(game: Res<Game>, mut log: ResMut<Chronicle>) {
    if game.events.is_empty() || game.reported {
        return;
    }
    let me = game.player;
    for event in &game.events {
        match event {
            Event::Impact { ship, by, impact } => {
                let value = weight(me, *ship, *by, impact);
                if value < GRAVE {
                    continue;
                }
                let ours = *ship == me;
                let other = game.battle.ship(if ours { *by } else { *ship });
                log.note(Hit {
                    time: game.battle.time,
                    ours,
                    other: other.name.clone(),
                    weight: value,
                    ended: false,
                    impact: (**impact).clone(),
                    ship: Box::new(game.battle.ship(*ship).clone()),
                });
            }
            Event::ShipDestroyed { ship, .. } | Event::Defeated { ship, .. } => {
                mark_end(&mut log, &game, *ship);
            }
            _ => {}
        }
    }
}

/// The last hit on a ship that just left the fight is what ended it.
fn mark_end(log: &mut Chronicle, game: &Game, ship: ShipId) {
    let last = log.hits.iter_mut().rev().find(|hit| hit.ship.id == ship);
    // A ship may also succumb to its fires, long after the last hit.
    if let Some(hit) = last.filter(|hit| game.battle.time - hit.time < 25.0) {
        hit.ended = true;
    }
}

/// The hits of the battle beside the table of the report, with the decisive one replayed.
pub fn spawn(
    page: &mut ChildSpawnerCommands,
    f: &Style,
    log: &mut Chronicle,
    assets: &HologramAssets,
    lost: bool,
) {
    const WIDTH: f32 = 440.0;
    log.shown = log.decisive(lost);
    if log.shown.is_none() {
        return;
    }
    let paint = &f.livery;
    page.spawn(Node {
        width: px(WIDTH),
        flex_shrink: 0.0,
        ..column(10.0)
    })
    .with_children(|side| {
        side.spawn((f.bold("", 22.0, paint.pale), Caption::Title));
        side.spawn(photo(assets.picture(), WIDTH, WIDTH * 330.0 / 520.0));
        side.spawn((f.text("", 18.0, paint.pale), Caption::Outcome));
        for line in 0..LINES {
            side.spawn((f.text("", 18.0, TEXT), Caption::Line(line)));
        }
        if let Some(lesson) = log.lesson() {
            side.spawn(f.paragraph(&lesson, 20.0, paint.stripe));
        }
        side.spawn(Node {
            margin: UiRect::top(px(6)),
            ..column(2.0)
        })
        .with_children(|list| {
            for index in log.listed() {
                let hit = &log.hits[index];
                let minutes = hit.time as u32 / 60;
                let when = format!("{minutes}:{:02}", hit.time as u32 % 60);
                list.spawn((
                    HitLine(index),
                    clickable(
                        Tone::Plain,
                        Node {
                            width: px(WIDTH),
                            height: px(38),
                            padding: UiRect::horizontal(px(12)),
                            justify_content: JustifyContent::FlexStart,
                            ..row(10.0)
                        },
                    ),
                    observe(move |_: On<Activate>, mut log: ResMut<Chronicle>| {
                        log.shown = Some(index);
                    }),
                ))
                .with_children(|line| {
                    line.spawn(f.text(&when, 18.0, paint.soft));
                    line.spawn(f.glyph(
                        weapon_glyph(hit.impact.weapon),
                        20.0,
                        if hit.ours { FOE } else { FRIEND },
                    ));
                    let words = if hit.ours {
                        format!("de {}", hit.other)
                    } else {
                        format!("em {}", hit.other)
                    };
                    line.spawn((
                        Node {
                            flex_grow: 1.0,
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        children![f.bold(&words, 18.0, paint.pale)],
                    ));
                    if hit.ended {
                        line.spawn(f.glyph(Glyph::Skull, 18.0, if hit.ours { BAD } else { WARN }));
                    }
                });
            }
        });
    });
}

/// A hit on the list, by its place in the chronicle.
#[derive(Component)]
struct HitLine(usize);

fn weapon_glyph(weapon: Weapon) -> Glyph {
    match weapon {
        Weapon::Slug => Glyph::Railgun,
        Weapon::Torpedo | Weapon::Fragment => Glyph::Missiles,
        Weapon::Pdc => Glyph::Turret,
        Weapon::Shell | Weapon::Rocket | Weapon::Laser | Weapon::Coil => Glyph::Special,
    }
}

fn write_captions(
    log: Res<Chronicle>,
    game: Res<Game>,
    mut captions: Query<(&Caption, &mut Text, &mut TextColor)>,
    mut lines: Query<(&HitLine, &mut super::ui::Clickable)>,
) {
    if !game.reported {
        return;
    }
    let Some(hit) = log.on_display() else {
        return;
    };
    let decisive = log.decisive(game.battle.tallies[game.player.0].fate.is_some());
    let damage = damage_lines(&hit.ship, &hit.impact);
    for (caption, mut text, mut color) in &mut captions {
        let (words, tint) = match caption {
            Caption::Title if log.shown == decisive && hit.ended => {
                ("O tiro que decidiu".to_string(), color.0)
            }
            Caption::Title if hit.ours => (format!("Acerto de {}", hit.other), color.0),
            Caption::Title => (format!("Acerto em {}", hit.other), color.0),
            Caption::Outcome => {
                let (weapon, end) = (hit.impact.weapon.name(), outcome_words(hit.impact.outcome));
                (format!("{weapon} {end}"), color.0)
            }
            Caption::Line(line) => {
                let rest = damage.len().saturating_sub(LINES);
                match damage.get(*line) {
                    Some(_) if line + 1 == LINES && rest > 0 => {
                        (format!("e mais {}", rest + 1), TEXT)
                    }
                    Some((words, tint)) => (words.clone(), *tint),
                    None => (String::new(), TEXT),
                }
            }
        };
        set_text(&mut text, words);
        color.set_if_neq(TextColor(tint));
    }
    for (line, mut button) in &mut lines {
        let tone = if log.shown == Some(line.0) {
            Tone::Quiet
        } else {
            Tone::Plain
        };
        if button.0 != tone {
            button.0 = tone;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::spec::{ShipClass, spec};
    use std::sync::Arc;

    fn hit(ours: bool, weight: f32, ended: bool, dir: DVec3) -> Hit {
        let class = Arc::new(spec(ShipClass::Gibraltar).clone());
        let ship = Ship::new(ShipId(0), class, "Alfa".into(), 0, DVec3::ZERO);
        Hit {
            time: f64::from(weight),
            ours,
            other: "Beta".into(),
            weight,
            ended,
            impact: Impact {
                weapon: Weapon::Slug,
                outcome: Outcome::Penetrated,
                entry: DVec3::ZERO,
                normal: DVec3::Y,
                dir,
                exit: None,
                path_end: DVec3::ZERO,
                spall: Vec::new(),
                modules: Vec::new(),
                crew: Vec::new(),
            },
            ship: Box::new(ship),
        }
    }

    #[test]
    fn the_hit_that_ended_the_ship_explains_the_loss() {
        let mut log = Chronicle::default();
        for (ours, weight, ended) in [(true, 9.0, false), (true, 4.0, true), (false, 12.0, true)] {
            log.note(hit(ours, weight, ended, DVec3::X));
        }
        assert_eq!(log.decisive(true), Some(1));
        assert_eq!(log.decisive(false), Some(2));
        assert_eq!(Chronicle::default().decisive(true), None);
    }

    #[test]
    fn wounds_on_one_side_become_advice() {
        let mut log = Chronicle::default();
        for dir in [DVec3::NEG_X, DVec3::NEG_X, DVec3::Z, DVec3::NEG_X] {
            log.note(hit(true, 4.0, false, dir));
        }
        let lesson = log.lesson().expect("three of four agree");
        assert_eq!(lesson, "3 de 4 acertos graves entraram por boreste.");
        assert_eq!(side_of(DVec3::Z), "pela proa");
        assert_eq!(side_of(DVec3::NEG_Y), "por cima");
    }

    #[test]
    fn a_long_battle_keeps_the_hits_that_matter() {
        let mut log = Chronicle::default();
        log.note(hit(true, 3.0, true, DVec3::X));
        for index in 0..100 {
            log.note(hit(true, 4.0 + index as f32, false, DVec3::X));
        }
        assert_eq!(log.hits.len(), KEPT);
        assert!(log.hits.iter().any(|hit| hit.ended));
        assert!(log.listed().is_sorted() && log.listed().len() == LISTED);
    }
}
