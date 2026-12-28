//! Radar: the battlefield seen from above, turned with the camera. Height shows as a stem.

use super::camera::Helm;
use super::game::{Game, Screen, step_battle};
use super::glyphs::Glyph;
use super::ui::{DIM, Style, TEXT, TRACK, WARN, set_text, side_color};
use bevy::prelude::*;

const SIZE: f32 = 184.0;
const BLIPS: usize = 112;

#[derive(Component)]
struct Blip(usize);

#[derive(Component)]
struct Stem(usize);

#[derive(Component)]
struct Reach;

pub struct RadarPlugin;

impl Plugin for RadarPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            sweep.after(step_battle).run_if(in_state(Screen::Battle)),
        );
    }
}

pub fn spawn(root: &mut ChildSpawnerCommands, f: &Style, at: Vec2) {
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(at.x),
            top: px(at.y),
            width: px(SIZE),
            height: px(SIZE),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(f.livery.deep),
    ))
    .with_children(|dish| {
        for share in [0.33, 0.66, 1.0] {
            let inset = SIZE * (1.0 - share) / 2.0;
            dish.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(inset - 1.0),
                    top: px(inset - 1.0),
                    width: px(SIZE * share),
                    height: px(SIZE * share),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BorderColor::all(f.livery.edge.with_alpha(0.55)),
            ));
        }
        // We are in the middle, looking up the dish.
        dish.spawn((f.glyph(Glyph::Interceptor, 15.0, TEXT), ZIndex(1)))
            .insert(Node {
                position_type: PositionType::Absolute,
                left: px(SIZE / 2.0 - 7.5),
                top: px(SIZE / 2.0 - 8.0),
                width: px(15),
                height: px(15),
                ..default()
            });
        // The slice in front of the camera.
        dish.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(SIZE / 2.0 - 1.5),
                top: px(4),
                width: px(1),
                height: px(SIZE / 2.0 - 10.0),
                ..default()
            },
            BackgroundColor(TRACK),
        ));
        for index in 0..BLIPS {
            dish.spawn((
                Stem(index),
                Node {
                    position_type: PositionType::Absolute,
                    width: px(1),
                    ..default()
                },
                BackgroundColor(DIM),
                Visibility::Hidden,
            ));
            dish.spawn((
                Blip(index),
                Node {
                    position_type: PositionType::Absolute,
                    ..default()
                },
                BackgroundColor(TEXT),
                Visibility::Hidden,
            ));
        }
        dish.spawn((
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                bottom: px(4),
                justify_content: JustifyContent::Center,
                ..default()
            },
            children![(f.text("", 18.0, f.livery.soft), Reach)],
        ));
    });
}

struct Contact {
    offset: Vec3,
    size: f32,
    color: Color,
}

/// Range on the rim, metres: just enough for the farthest ship that matters.
fn rim(farthest: f32) -> f32 {
    [6_000.0, 12_000.0, 24_000.0]
        .into_iter()
        .find(|reach| farthest <= *reach)
        .unwrap_or(48_000.0)
}

/// Farthest from the middle that anything is drawn.
const EDGE: f32 = SIZE / 2.0 - 8.0;

/// Where a contact is drawn: position on the dish and length of its stem, in pixels. What is
/// past the rim shrinks towards the middle whole, so that neither end of it leaves the dish.
fn project(offset: Vec3, reach: f32) -> (Vec2, f32) {
    let scale = EDGE / reach;
    let foot = Vec2::new(offset.x, offset.z) * scale;
    let height = offset.y * scale;
    let tip = foot - Vec2::Y * height;
    let far = foot.length().max(tip.length());
    let fit = (EDGE / far.max(1e-3)).min(1.0);
    (tip * fit, height * fit)
}

fn sweep(
    game: Res<Game>,
    helm: Res<Helm>,
    mut blips: Query<(&Blip, &mut Node, &mut BackgroundColor, &mut Visibility), Without<Stem>>,
    mut stems: Query<(&Stem, &mut Node, &mut BackgroundColor, &mut Visibility), Without<Blip>>,
    mut label: Single<&mut Text, With<Reach>>,
) {
    let me = game.watched();
    let view = Transform::IDENTITY
        .looking_to(helm.look, helm.up())
        .rotation
        .inverse();
    let relative = |pos: bevy::math::DVec3| view * (pos - me.pos).as_vec3();
    let mut contacts = Vec::new();
    let mut farthest = 0.0f32;
    for ship in &game.battle.ships {
        if ship.id == me.id || !ship.is_effective() {
            continue;
        }
        let offset = relative(ship.pos);
        farthest = farthest.max(offset.length());
        let color = side_color(ship, me.team);
        let size = if game.target == Some(ship.id) {
            8.0
        } else {
            6.0
        };
        contacts.push(Contact {
            offset,
            size,
            color,
        });
    }
    let reach = rim(farthest);
    for torpedo in game.battle.torpedoes.iter().filter(|t| t.team != me.team) {
        let offset = relative(torpedo.pos);
        if offset.length() < reach {
            contacts.push(Contact {
                offset,
                size: 3.0,
                color: WARN,
            });
        }
    }
    for rock in &game.battle.rocks {
        let offset = relative(rock.center);
        if offset.length() < reach {
            let size = (rock.radius as f32 / reach * SIZE).max(3.0);
            contacts.push(Contact {
                offset,
                size,
                color: DIM.with_alpha(0.35),
            });
        }
    }
    let middle = SIZE / 2.0 - 1.0;
    for (blip, mut node, mut color, mut visibility) in &mut blips {
        let Some(contact) = contacts.get(blip.0) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let (at, _) = project(contact.offset, reach);
        node.left = px(middle + at.x - contact.size / 2.0);
        node.top = px(middle + at.y - contact.size / 2.0);
        node.width = px(contact.size);
        node.height = px(contact.size);
        color.set_if_neq(BackgroundColor(contact.color));
        visibility.set_if_neq(Visibility::Inherited);
    }
    for (stem, mut node, mut color, mut visibility) in &mut stems {
        // Rocks and torpedoes would only add clutter.
        let contact = contacts
            .get(stem.0)
            .filter(|contact| contact.size >= 6.0 && contact.color != DIM.with_alpha(0.35));
        let Some(contact) = contact else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let (at, height) = project(contact.offset, reach);
        node.left = px(middle + at.x);
        node.top = px(middle + at.y + height.min(0.0));
        node.height = px(height.abs());
        color.set_if_neq(BackgroundColor(contact.color.with_alpha(0.5)));
        visibility.set_if_neq(Visibility::Inherited);
    }
    set_text(&mut label, format!("{:.0} km", reach / 1000.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ahead_is_up_and_right_is_right() {
        let (ahead, _) = project(Vec3::NEG_Z * 5000.0, 6000.0);
        assert!(ahead.y < -50.0 && ahead.x.abs() < 0.01);
        let (right, _) = project(Vec3::X * 5000.0, 6000.0);
        assert!(right.x > 50.0 && right.y.abs() < 0.01);
    }

    #[test]
    fn far_contacts_stay_on_the_dish() {
        let sides = [-1.0f32, -0.3, 0.0, 0.3, 1.0];
        for size in [5.0e3, 7.0e3, 9.0e5] {
            for (x, y) in sides.iter().flat_map(|x| sides.map(|y| (*x, y))) {
                for z in sides {
                    let (tip, height) = project(Vec3::new(x, y, z) * size, 6000.0);
                    let foot = tip + Vec2::Y * height;
                    assert!(tip.length() <= EDGE + 0.01, "{x} {y} {z}: {tip}");
                    assert!(foot.length() <= EDGE + 0.01, "{x} {y} {z}: {foot}");
                }
            }
        }
    }
}
