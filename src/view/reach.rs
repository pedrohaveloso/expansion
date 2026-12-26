//! Whether our missiles would get there: a band on the target panel with the distance at
//! which a hit is certain, the farthest one possible, and where the target is right now.

use super::game::{Game, Screen, step_battle};
use super::ui::{
    BAD, DIM, GOOD, SIDE_INNER, Style, TEXT, TRACK, WARN, column, distance, row, set_text,
};
use crate::sim::arms::{Envelope, Missile};
use crate::sim::ordnance::{Reach, missile_reach};
use crate::sim::spec::ModuleKind;
use bevy::prelude::*;

/// As wide as the picture of the target.
const WIDTH: f32 = SIDE_INNER;

#[derive(Component)]
struct Band;

/// The missile the band is about.
#[derive(Component)]
struct Picture;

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
        Envelope::Sure => "Alcança mesmo que fuja".into(),
        Envelope::Marginal => "Só alcança se não fugir".into(),
        Envelope::Beyond => format!(
            "Longe demais: faltam {}",
            distance(reach.distance - reach.most)
        ),
    }
}

pub fn spawn_band(panel: &mut ChildSpawnerCommands, f: &Style, missile: Missile) {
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
    panel
        .spawn((
            Band,
            Node {
                width: px(WIDTH),
                display: Display::None,
                ..column(5.0)
            },
        ))
        .with_children(|band| {
            band.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                ..row(10.0)
            })
            .with_children(|line| {
                line.spawn((Picture, f.missile(missile, 92.0)));
                line.spawn((f.bold("", 15.0, GOOD), Line::Advice));
            });
            band.spawn((
                Node {
                    width: percent(100),
                    height: px(7),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(TRACK),
                children![
                    block(Part::Marginal, WARN.with_alpha(0.55), 0.0),
                    block(Part::Sure, GOOD.with_alpha(0.8), 0.0),
                    block(Part::Target, TEXT, 3.0),
                ],
            ));
            band.spawn((f.text("", 14.0, DIM), Line::Scale));
        });
}

fn update(
    game: Res<Game>,
    style: Res<Style>,
    mut picture: Single<&mut ImageNode, With<Picture>>,
    mut band: Single<&mut Node, (With<Band>, Without<Part>)>,
    mut parts: Query<(&Part, &mut Node), Without<Band>>,
    mut lines: Query<(&Line, &mut Text, &mut TextColor)>,
) {
    let reach = current(&game);
    let display = if reach.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    if band.display != display {
        band.display = display;
    }
    let Some(reach) = reach else {
        return;
    };
    let (wanted, _) = style.missile(game.me().missile(), 1.0);
    if picture.image != wanted.image {
        picture.image = wanted.image;
    }
    // The band always holds both the whole reach and the target.
    let full = reach.most.max(reach.distance) * 1.08;
    let along = |metres: f64| (metres / full) as f32 * WIDTH;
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
                    "Garantido até {}, máximo {}",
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
        assert_eq!(advice(&reach), "Longe demais: faltam 2,4 km");
    }
}
