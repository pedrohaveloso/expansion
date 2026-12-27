//! A number that can be typed instead of clicked up and down. Whatever is typed is accepted,
//! and whoever owns the number rounds it and keeps it within its limits.

use super::glyphs::Glyph;
use super::ui::{Style, Tone, clickable, row};
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};
use std::sync::Arc;

/// Digits accepted: more than any quantity in the game needs.
const DIGITS: usize = 5;

type Commit = Arc<dyn Fn(&mut World, usize) + Send + Sync>;

/// The number on screen and what to do with a new one.
#[derive(Component)]
pub struct Field {
    value: usize,
    commit: Commit,
}

/// The digits inside a field.
#[derive(Component)]
pub struct Digits(Entity);

/// The field being typed in, and what was typed so far.
#[derive(Resource, Default)]
pub struct Typing(Option<(Entity, String)>);

impl Typing {
    pub fn is_open(&self) -> bool {
        self.0.is_some()
    }
}

/// How large a control is: its buttons, the number between them and the letters.
#[derive(Debug, Clone, Copy)]
pub struct Size {
    pub button: Vec2,
    pub glyph: f32,
    pub field: f32,
    pub text: f32,
}

/// A number between − and +. `step` answers each button with -1 or 1; `commit` receives what
/// was typed, whatever it is.
pub fn spawn<B: Bundle>(
    line: &mut ChildSpawnerCommands,
    f: &Style,
    value: usize,
    size: Size,
    step: impl Fn(i8) -> B,
    commit: impl Fn(&mut World, usize) + Send + Sync + 'static,
) {
    let square = Node {
        width: px(size.button.x),
        height: px(size.button.y),
        flex_shrink: 0.0,
        ..default()
    };
    let button = |glyph: Glyph, sign: i8| {
        (
            clickable(Tone::Plain, square.clone()),
            children![f.glyph(glyph, size.glyph, f.livery.pale)],
            step(sign),
        )
    };
    line.spawn(row(0.0)).with_children(|control| {
        control.spawn(button(Glyph::Minus, -1));
        let field = Node {
            width: px(size.field),
            border: UiRect::bottom(px(2)),
            ..square.clone()
        };
        control
            .spawn((
                clickable(Tone::Quiet, field),
                BorderColor::all(f.livery.soft),
                Field {
                    value,
                    commit: Arc::new(commit),
                },
                observe(|click: On<Activate>, mut typing: ResMut<Typing>| {
                    typing.0 = Some((click.entity, String::new()));
                }),
            ))
            .with_children(|field| {
                let owner = field.target_entity();
                field.spawn((
                    f.bold(&value.to_string(), size.text, f.livery.pale),
                    Digits(owner),
                ));
            });
        control.spawn(button(Glyph::Plus, 1));
    });
}

/// Runs after everything else that listens to the keyboard, so the key that ends the typing
/// does nothing else.
pub fn type_digits(
    mut commands: Commands,
    mut keys: MessageReader<KeyboardInput>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut typing: ResMut<Typing>,
    fields: Query<&Field>,
) {
    let Some((entity, mut text)) = typing.0.clone() else {
        keys.clear();
        return;
    };
    // The page may have been drawn again meanwhile.
    let Ok(field) = fields.get(entity) else {
        typing.0 = None;
        return;
    };
    // Clicking anywhere else is as good as Enter: a battle never starts with the old number.
    let mut done = mouse.just_pressed(MouseButton::Left);
    for key in keys.read().filter(|key| key.state == ButtonState::Pressed) {
        match &key.logical_key {
            Key::Enter | Key::Tab => done = true,
            Key::Escape => {
                typing.0 = None;
                return;
            }
            Key::Backspace => {
                text.pop();
            }
            _ => {
                let typed = key.text.as_deref().unwrap_or_default();
                let digits = typed.chars().filter(char::is_ascii_digit);
                text.extend(digits.take(DIGITS.saturating_sub(text.len())));
            }
        }
    }
    if !done {
        typing.0 = Some((entity, text));
        return;
    }
    typing.0 = None;
    if let Ok(value) = text.parse::<usize>()
        && value != field.value
    {
        let commit = field.commit.clone();
        commands.queue(move |world: &mut World| commit(world, value));
    }
}

/// Shows what is being typed, with the old number faint until the first digit.
pub fn show_digits(
    typing: Res<Typing>,
    style: Res<Style>,
    fields: Query<&Field>,
    mut digits: Query<(&Digits, &mut Text, &mut TextColor)>,
) {
    for (owner, mut text, mut color) in &mut digits {
        let Ok(field) = fields.get(owner.0) else {
            continue;
        };
        let typed = typing.0.as_ref().filter(|(entity, _)| *entity == owner.0);
        let (content, ink) = match typed {
            None => (field.value.to_string(), style.livery.pale),
            Some((_, typed)) if typed.is_empty() => {
                (format!("{}_", field.value), style.livery.soft)
            }
            Some((_, typed)) => (format!("{typed}_"), style.livery.stripe),
        };
        text.set_if_neq(Text(content));
        color.set_if_neq(TextColor(ink));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::input::keyboard::KeyCode;

    #[derive(Resource, Default)]
    struct Chosen(Vec<usize>);

    fn press(world: &mut World, key: Key, text: Option<&str>) {
        world.write_message(KeyboardInput {
            key_code: KeyCode::Digit0,
            logical_key: key,
            state: ButtonState::Pressed,
            text: text.map(Into::into),
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        world.run_system_once(type_digits).expect("system runs");
        world.resource_mut::<Messages<KeyboardInput>>().clear();
    }

    fn field() -> (World, Entity) {
        let mut world = World::new();
        world.init_resource::<Messages<KeyboardInput>>();
        world.init_resource::<ButtonInput<MouseButton>>();
        world.init_resource::<Chosen>();
        let commit: Commit = Arc::new(|world: &mut World, value| {
            world.resource_mut::<Chosen>().0.push(value);
        });
        let entity = world.spawn(Field { value: 8, commit }).id();
        world.insert_resource(Typing(Some((entity, String::new()))));
        (world, entity)
    }

    fn enter(world: &mut World, text: &str) {
        for digit in text.chars() {
            press(
                world,
                Key::Character(digit.to_string().into()),
                Some(&digit.to_string()),
            );
        }
    }

    #[test]
    fn what_is_typed_is_committed_with_enter() {
        let (mut world, _) = field();
        enter(&mut world, "3x4-");
        press(&mut world, Key::Backspace, None);
        enter(&mut world, "7");
        assert_eq!(world.resource::<Chosen>().0.len(), 0);
        press(&mut world, Key::Enter, None);
        assert_eq!(world.resource::<Chosen>().0, [37]);
        assert!(!world.resource::<Typing>().is_open());
    }

    #[test]
    fn a_click_elsewhere_commits_too() {
        let (mut world, _) = field();
        enter(&mut world, "123456789");
        world
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        world.run_system_once(type_digits).expect("system runs");
        assert_eq!(world.resource::<Chosen>().0, [12_345]);
    }

    #[test]
    fn nothing_changes_without_a_new_number() {
        for keys in [vec![Key::Escape], vec![Key::Enter]] {
            let (mut world, _) = field();
            for key in keys {
                press(&mut world, key, None);
            }
            assert_eq!(world.resource::<Chosen>().0.len(), 0);
            assert!(!world.resource::<Typing>().is_open());
        }
        let (mut world, entity) = field();
        enter(&mut world, "5");
        world.despawn(entity);
        press(&mut world, Key::Enter, None);
        assert_eq!(world.resource::<Chosen>().0.len(), 0);
        assert!(!world.resource::<Typing>().is_open());
    }
}
