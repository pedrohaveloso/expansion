//! Whether our missiles would get there: a ruler under the picture of the target. It is solid
//! as far as a hit is certain, broken up to the farthest one possible, and a pin shows where
//! the target is.

use super::game::{Game, Screen, step_battle};
use super::ui::{FOE, Style, TEXT, TRACK, distance, set_text};
use crate::sim::arms::Envelope;
use crate::sim::ordnance::{Reach, missile_reach};
use crate::sim::spec::ModuleKind;
use bevy::prelude::*;

const WIDTH: f32 = 500.0;
/// Marks the ruler is made of.
const DASHES: usize = 50;

#[derive(Component)]
struct Ruler;

#[derive(Component)]
struct Dash(usize);

#[derive(Component)]
struct Pin;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Label {
    Sure,
    Most,
    /// How much closer to get.
    Short,
}

pub struct ReachPlugin;

impl Plugin for ReachPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            update.after(step_battle).run_if(in_state(Screen::Battle)),
        );
    }
}

/// Reach of the player's missiles against the selected target, if there is anything to fire.
pub fn current(game: &Game) -> Option<Reach> {
    let me = game.me();
    let target = game.battle.ship(game.target?);
    let armed = me.torpedoes.total() > 0 && me.output(ModuleKind::Tube) > 0.0;
    let fires = armed && !game.is_out();
    (fires && target.team != me.team && target.is_effective()).then(|| missile_reach(me, target))
}

fn place(left: f32, top: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(left),
        top: px(top),
        ..default()
    }
}

pub fn spawn(wing: &mut ChildSpawnerCommands, f: &Style, at: Vec2) {
    wing.spawn((
        Ruler,
        Visibility::Hidden,
        Node {
            width: px(WIDTH),
            height: px(40),
            ..place(at.x, at.y)
        },
    ))
    .with_children(|ruler| {
        for dash in 0..DASHES {
            ruler.spawn((
                Dash(dash),
                Node {
                    height: px(5),
                    ..place(dash as f32 * WIDTH / DASHES as f32, 6.0)
                },
                BackgroundColor(TRACK),
            ));
        }
        ruler.spawn((
            Pin,
            Node {
                width: px(4),
                height: px(17),
                ..place(0.0, 0.0)
            },
            BackgroundColor(TEXT),
        ));
        for label in [Label::Sure, Label::Most, Label::Short] {
            // The words are centred on a point that moves.
            ruler
                .spawn((
                    label,
                    Node {
                        width: px(LABEL),
                        justify_content: JustifyContent::Center,
                        ..place(0.0, 16.0)
                    },
                ))
                .with_child((f.text("", 18.0, f.livery.soft), LabelText(label)));
        }
    });
}

/// Room for the words of one label.
const LABEL: f32 = 160.0;

#[derive(Component)]
struct LabelText(Label);

/// Metres at the end of the ruler: a whole number of kilometres past both ends.
fn full(reach: &Reach) -> f64 {
    let end = reach.most.max(reach.distance) * 1.06;
    [6e3, 9e3, 12e3, 16e3, 20e3, 26e3, 34e3, 45e3, 60e3]
        .into_iter()
        .find(|step| end <= *step)
        .unwrap_or(end)
}

/// Words of the labels and the middle of each one along the ruler, in pixels. When two of
/// them would touch, the one that matters less is left out.
fn labels(reach: &Reach) -> Vec<(Label, String, f32)> {
    /// Room between two labels.
    const GAP: f32 = 14.0;
    let along = |metres: f64| (metres / full(reach)).min(1.0) as f32 * WIDTH;
    let km = |metres: f64| format!("{:.0} km", metres / 1000.0);
    let mut wanted = Vec::new();
    if reach.envelope == Envelope::Beyond {
        let words = format!("faltam {}", distance(reach.distance - reach.most));
        wanted.push((Label::Short, words, reach.distance));
        wanted.push((Label::Most, km(reach.most), reach.most));
    } else {
        wanted.push((Label::Sure, km(reach.sure), reach.sure));
        wanted.push((Label::Most, km(reach.most), reach.most));
    }
    let mut placed: Vec<(Label, String, f32)> = Vec::new();
    for (label, words, metres) in wanted {
        let half = wide(&words) / 2.0;
        let middle = along(metres).clamp(half, WIDTH - half);
        let clear = placed
            .iter()
            .all(|(_, other, at)| (at - middle).abs() >= half + wide(other) / 2.0 + GAP);
        if clear {
            placed.push((label, words, middle));
        }
    }
    placed
}

/// About how much room some words of 18 px take.
fn wide(words: &str) -> f32 {
    words.chars().count() as f32 * 10.2
}

fn update(
    game: Res<Game>,
    mut ruler: Single<&mut Visibility, With<Ruler>>,
    mut dashes: Query<(&Dash, &mut Node, &mut BackgroundColor), (Without<Pin>, Without<Label>)>,
    mut pin: Single<(&mut Node, &mut BackgroundColor), (With<Pin>, Without<Label>)>,
    mut places: Query<(&Label, &mut Node), Without<Pin>>,
    mut texts: Query<(&LabelText, &mut Text, &mut TextColor)>,
) {
    let reach = current(&game);
    ruler.set_if_neq(if reach.is_some() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    let Some(reach) = reach else {
        return;
    };
    let full = full(&reach);
    let along = |metres: f64| (metres / full).min(1.0) as f32 * WIDTH;
    let step = WIDTH / DASHES as f32;
    for (dash, mut node, mut fill) in &mut dashes {
        let middle = (dash.0 as f32 + 0.5) * step;
        let (width, tint) = if middle < along(reach.sure) {
            (step, TEXT)
        } else if middle < along(reach.most) {
            (step * 0.5, TEXT)
        } else {
            (step, TRACK)
        };
        if node.width != px(width) {
            node.width = px(width);
        }
        fill.set_if_neq(BackgroundColor(tint));
    }
    let far = reach.envelope == Envelope::Beyond;
    let (node, fill) = &mut *pin;
    let left = px(along(reach.distance) - 2.0);
    if node.left != left {
        node.left = left;
    }
    fill.set_if_neq(BackgroundColor(if far { FOE } else { TEXT }));
    let shown = labels(&reach);
    let find = |label: Label| shown.iter().find(|(other, ..)| *other == label);
    for (which, mut node) in &mut places {
        let Some((.., middle)) = find(*which) else {
            continue;
        };
        let left = px(middle - LABEL / 2.0);
        if node.left != left {
            node.left = left;
        }
    }
    for (which, mut text, mut color) in &mut texts {
        let words = find(which.0).map_or(String::new(), |(_, words, _)| words.clone());
        set_text(&mut text, words);
        if which.0 == Label::Short {
            color.set_if_neq(TextColor(FOE));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ruler_says_how_much_closer_to_get() {
        let reach = |distance: f64, envelope: Envelope| Reach {
            envelope,
            distance,
            most: 28_600.0,
            sure: 21_000.0,
        };
        let words = |reach: &Reach, label: Label| {
            let shown = labels(reach);
            let found = shown.into_iter().find(|(other, ..)| *other == label);
            found.map(|(_, words, _)| words)
        };
        let far = reach(31_000.0, Envelope::Beyond);
        assert_eq!(words(&far, Label::Short).as_deref(), Some("faltam 2,4 km"));
        assert_eq!(words(&far, Label::Sure), None);
        let near = reach(12_000.0, Envelope::Sure);
        assert_eq!(words(&near, Label::Short), None);
        assert_eq!(words(&near, Label::Sure).as_deref(), Some("21 km"));
        assert!(full(&near) >= near.most && full(&far) >= far.distance);
    }

    #[test]
    fn no_two_labels_of_the_ruler_touch() {
        for step in 1..400 {
            let distance = f64::from(step) * 500.0;
            for (sure, most) in [
                (10_800.0, 10_900.0),
                (21_000.0, 28_600.0),
                (3_000.0, 55_000.0),
            ] {
                let reach = Reach {
                    envelope: if distance > most {
                        Envelope::Beyond
                    } else {
                        Envelope::Sure
                    },
                    distance,
                    most,
                    sure,
                };
                let shown = labels(&reach);
                assert_ne!(shown.len(), 0, "{distance}: no words");
                for (index, (_, one, at)) in shown.iter().enumerate() {
                    let half = wide(one) / 2.0;
                    assert!(
                        at - half >= -0.1 && at + half <= WIDTH + 0.1,
                        "{distance}: {one}"
                    );
                    for (_, other, beside) in &shown[index + 1..] {
                        let gap = (at - beside).abs() - half - wide(other) / 2.0;
                        assert!(gap > 0.0, "{distance}: {one} and {other}");
                    }
                }
            }
        }
    }
}
