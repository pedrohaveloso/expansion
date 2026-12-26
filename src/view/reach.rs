//! Whether our missiles would get there: a band under the reticle with the distance at which
//! a hit is certain, the farthest one possible, and where the target is right now.

use super::chart::Chart;
use super::game::{Game, Screen, step_battle};
use super::ui::{BAD, DIM, Fonts, GOOD, LINE, PANEL, TEXT, WARN, distance, set_text};
use crate::sim::arms::Envelope;
use crate::sim::ordnance::{Reach, missile_reach};
use crate::sim::spec::ModuleKind;
use bevy::prelude::*;

const WIDTH: f32 = 380.0;

#[derive(Component)]
struct Band;

#[derive(Component, Clone, Copy)]
enum Part {
    Sure,
    Marginal,
    Target,
}

#[derive(Component, Clone, Copy)]
enum Line {
    Advice,
    Scale,
}

pub struct ReachPlugin;

impl Plugin for ReachPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::Battle), spawn).add_systems(
            Update,
            update.after(step_battle).run_if(in_state(Screen::Battle)),
        );
    }
}

/// Reach of the player's missiles against the selected target, if there is anything to fire.
pub fn current(game: &Game) -> Option<Reach> {
    let me = game.me();
    let target = game.battle.ship(game.target?);
    let armed = me.torpedoes > 0 && me.output(ModuleKind::Tube) > 0.0;
    (armed && target.team != me.team && target.is_effective()).then(|| missile_reach(me, target))
}

pub fn color(envelope: Envelope) -> Color {
    match envelope {
        Envelope::Sure => GOOD,
        Envelope::Marginal => WARN,
        Envelope::Beyond => BAD,
    }
}

fn advice(reach: &Reach) -> String {
    match reach.envelope {
        Envelope::Sure => "Alcança, mesmo que o alvo fuja".into(),
        Envelope::Marginal => "Só alcança se o alvo não fugir".into(),
        Envelope::Beyond => format!(
            "Fora de alcance: aproxime-se {}",
            distance(reach.distance - reach.most)
        ),
    }
}

fn spawn(mut commands: Commands, fonts: Res<Fonts>, game: Res<Game>) {
    let f = &*fonts;
    let missile = game.me().spec.arms.missile.spec();
    let block = |part: Part, tint: Color, width: f32| {
        (
            part,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                height: percent(100),
                width: px(width),
                ..default()
            },
            BackgroundColor(tint),
        )
    };
    commands
        .spawn((
            Band,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                bottom: px(178),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
            Visibility::Hidden,
            DespawnOnExit(Screen::Battle),
        ))
        .with_children(|row| {
            row.spawn((
                Node {
                    box_sizing: BoxSizing::ContentBox,
                    width: px(WIDTH),
                    padding: UiRect::axes(px(12), px(6)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4),
                    ..default()
                },
                BackgroundColor(PANEL),
            ))
            .with_children(|column| {
                column
                    .spawn(Node {
                        justify_content: JustifyContent::SpaceBetween,
                        ..default()
                    })
                    .with_children(|line| {
                        line.spawn(f.bold(&format!("Míssil {}", missile.name), 13.0, TEXT));
                        line.spawn((f.bold("", 13.0, GOOD), Line::Advice));
                    });
                column.spawn((
                    Node {
                        width: percent(100),
                        height: px(9),
                        border: UiRect::all(px(1)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BorderColor::all(LINE),
                    BackgroundColor(PANEL),
                    children![
                        block(Part::Marginal, WARN.with_alpha(0.55), 0.0),
                        block(Part::Sure, GOOD.with_alpha(0.8), 0.0),
                        block(Part::Target, TEXT, 3.0),
                    ],
                ));
                column.spawn((f.text("", 12.0, DIM), Line::Scale));
            });
        });
}

fn update(
    game: Res<Game>,
    chart: Res<Chart>,
    mut band: Single<&mut Visibility, With<Band>>,
    mut parts: Query<(&Part, &mut Node)>,
    mut lines: Query<(&Line, &mut Text, &mut TextColor)>,
) {
    let reach = current(&game).filter(|_| !game.is_out());
    band.set_if_neq(if reach.is_some() && !chart.open {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    let Some(reach) = reach else {
        return;
    };
    // The band always holds both the whole reach and the target.
    let full = reach.most.max(reach.distance) * 1.08;
    let along = |metres: f64| (metres / full) as f32 * (WIDTH - 2.0);
    for (part, mut node) in &mut parts {
        let (left, width) = match part {
            Part::Sure => (0.0, along(reach.sure)),
            Part::Marginal => (0.0, along(reach.most)),
            Part::Target => (along(reach.distance) - 1.5, 3.0),
        };
        if node.left != px(left) || node.width != px(width) {
            node.left = px(left);
            node.width = px(width);
        }
    }
    for (line, mut text, mut tint) in &mut lines {
        match line {
            Line::Advice => {
                tint.set_if_neq(TextColor(color(reach.envelope)));
                set_text(&mut text, advice(&reach));
            }
            Line::Scale => set_text(
                &mut text,
                format!(
                    "Alvo a {}. Garantido até {}, máximo {}",
                    distance(reach.distance),
                    distance(reach.sure),
                    distance(reach.most)
                ),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_advice_says_how_much_closer_to_get() {
        let reach = Reach {
            envelope: Envelope::Beyond,
            distance: 31_000.0,
            most: 28_600.0,
            sure: 21_000.0,
        };
        assert_eq!(advice(&reach), "Fora de alcance: aproxime-se 2,4 km");
    }
}
