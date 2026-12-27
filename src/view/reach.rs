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

#[derive(Component, Clone, Copy)]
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
const LABEL: f32 = 130.0;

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

fn label(reach: &Reach, which: Label) -> (String, f64) {
    let far = reach.distance > reach.most;
    let km = |metres: f64| format!("{:.0} km", metres / 1000.0);
    match which {
        Label::Sure if far => (String::new(), 0.0),
        Label::Sure => (km(reach.sure), reach.sure),
        // Too close to the other one to be told apart.
        Label::Most if !far && reach.most - reach.sure < full(reach) * 0.14 => (String::new(), 0.0),
        Label::Most => (km(reach.most), reach.most),
        Label::Short if reach.envelope == Envelope::Beyond => (
            format!("faltam {}", distance(reach.distance - reach.most)),
            reach.distance,
        ),
        Label::Short => (String::new(), 0.0),
    }
}

fn update(
    game: Res<Game>,
    mut ruler: Single<&mut Visibility, With<Ruler>>,
    mut dashes: Query<(&Dash, &mut Node, &mut BackgroundColor), (Without<Pin>, Without<Label>)>,
    mut pin: Single<(&mut Node, &mut BackgroundColor), (With<Pin>, Without<Label>)>,
    mut labels: Query<(&Label, &mut Node), Without<Pin>>,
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
    for (which, mut node) in &mut labels {
        let middle = along(label(&reach, *which).1);
        let left = px((middle - LABEL / 2.0).clamp(-LABEL * 0.3, WIDTH - LABEL * 0.8));
        if node.left != left {
            node.left = left;
        }
    }
    for (which, mut text, mut color) in &mut texts {
        set_text(&mut text, label(&reach, which.0).0);
        if matches!(which.0, Label::Short) {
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
        let far = reach(31_000.0, Envelope::Beyond);
        assert_eq!(label(&far, Label::Short).0, "faltam 2,4 km");
        assert_eq!(label(&far, Label::Sure).0, "");
        let near = reach(12_000.0, Envelope::Sure);
        assert_eq!(label(&near, Label::Short).0, "");
        assert_eq!(label(&near, Label::Sure).0, "21 km");
        assert!(full(&near) >= near.most && full(&far) >= far.distance);
    }
}
