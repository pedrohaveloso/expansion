//! Which key does what. The rest of the game asks for the keys it was written with; this
//! module stands before it, and turns whatever is pressed into the key that was meant. The
//! same goes for a game controller. Texts name a key between braces, and `say` writes the one
//! in use.

use super::game::Screen;
use super::menu::{CONTENT, Page, page_title_to};
use super::ui::{Style, Tone, clickable, column, row};
use crate::store;
use bevy::ecs::message::MessageMutator;
use bevy::input::InputSystems;
use bevy::input::gamepad::{Gamepad, GamepadAxis, GamepadButton};
use bevy::input::keyboard::{Key, KeyboardInput, NativeKeyCode};
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};
use serde::{Deserialize, Serialize};
use std::sync::RwLock;

const FILE: &str = "keys.json";

/// One thing a key does: the key the game was written with, its name and what it is for.
type Action = (KeyCode, &'static str, &'static str);

/// Everything that can be given another key, in the columns of the page.
const COLUMNS: [&[Action]; 3] = [
    &[
        (KeyCode::KeyW, "W", "Virar e acelerar"),
        (KeyCode::KeyS, "S", "Acelerar para trás"),
        (KeyCode::KeyA, "A", "Deslizar para a esquerda"),
        (KeyCode::KeyD, "D", "Deslizar para a direita"),
        (KeyCode::Space, "Espaço", "Subir"),
        (KeyCode::ControlLeft, "Ctrl", "Descer"),
        (KeyCode::ShiftLeft, "Shift", "Mais potência"),
        (KeyCode::KeyZ, "Z", "Menos potência"),
        (KeyCode::KeyX, "X", "Parar"),
        (KeyCode::KeyC, "C", "Olhar em volta"),
        (KeyCode::KeyE, "E", "Ir até a mira"),
        (KeyCode::KeyF, "F", "Nariz na solução de tiro"),
        (KeyCode::KeyY, "Y", "Igualar velocidade"),
        (KeyCode::KeyJ, "J", "Recuar da batalha"),
        (KeyCode::KeyP, "P", "Piloto automático"),
    ],
    &[
        (KeyCode::Digit1, "1", "Railgun"),
        (KeyCode::Digit2, "2", "Canhões de defesa"),
        (KeyCode::Digit3, "3", "Mísseis"),
        (KeyCode::Digit4, "4", "Arma especial"),
        (KeyCode::KeyG, "G", "Lançar mísseis direto"),
        (KeyCode::Digit8, "8", "Voo do míssil"),
        (KeyCode::KeyH, "H", "Sistema a atingir"),
        (KeyCode::KeyR, "R", "Modo dos canhões"),
        (KeyCode::KeyV, "V", "Soltar iscas"),
        (KeyCode::KeyT, "T", "Próximo alvo"),
        (KeyCode::Tab, "Tab", "Alvo na mira"),
        (KeyCode::KeyN, "N", "Quadro de avarias"),
        (KeyCode::KeyL, "L", "Radiadores"),
        (KeyCode::KeyK, "K", "Ar da cabine"),
        (KeyCode::KeyB, "B", "Ejetar o reator"),
        (KeyCode::KeyI, "I", "Energia do reator"),
        (KeyCode::Digit7, "7", "Baia de serviço"),
    ],
    &[
        (KeyCode::F5, "F5", "Esquadra livre"),
        (KeyCode::F6, "F6", "Atacar o alvo"),
        (KeyCode::F7, "F7", "Cobrir a nossa nave"),
        (KeyCode::F8, "F8", "Esquadra recua"),
        (KeyCode::F4, "F4", "Quem recebe a ordem"),
        (KeyCode::F3, "F3", "Distância da esquadra"),
        (KeyCode::F2, "F2", "Formação"),
        (KeyCode::Digit5, "5", "Esquadrilhas"),
        (KeyCode::Digit6, "6", "Um caça de cada vez"),
        (KeyCode::KeyU, "U", "Recolher caças"),
        (KeyCode::KeyO, "O", "Ver pelo caça"),
        (KeyCode::KeyM, "M", "Mapa"),
        (KeyCode::KeyQ, "Q", "Pausa tática"),
        (KeyCode::Comma, ",", "Tempo mais lento"),
        (KeyCode::Period, ".", "Tempo mais rápido"),
        (KeyCode::F1, "F1", "Lista de teclas"),
        (KeyCode::AltLeft, "Alt", "Nomes na tela"),
    ],
];

fn actions() -> impl Iterator<Item = &'static Action> {
    COLUMNS.iter().copied().flatten()
}

/// Key somebody chose for an action, with the name their keyboard gives it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Choice {
    action: KeyCode,
    key: KeyCode,
    label: String,
}

#[derive(Resource, Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Keymap(Vec<Choice>);

impl Keymap {
    /// Key that does something, and its name.
    fn of(&self, action: KeyCode) -> (KeyCode, &str) {
        let chosen = self.0.iter().find(|choice| choice.action == action);
        chosen.map_or_else(
            || {
                let label = actions().find(|(key, ..)| *key == action);
                (action, label.map_or("", |(_, label, _)| *label))
            },
            |choice| (choice.key, choice.label.as_str()),
        )
    }

    /// What a pressed key means to the game; `None` for one whose meaning moved elsewhere.
    fn meant(&self, pressed: KeyCode) -> Option<KeyCode> {
        if let Some(choice) = self.0.iter().find(|choice| choice.key == pressed) {
            return Some(choice.action);
        }
        let moved = self.0.iter().any(|choice| choice.action == pressed);
        (!moved).then_some(pressed)
    }

    /// Gives an action another key. Whatever had that key takes the old one in exchange, so
    /// nothing is ever left without a key.
    fn choose(&mut self, action: KeyCode, key: KeyCode, label: &str) {
        let (old, old_label) = self.of(action);
        let old_label = old_label.to_owned();
        let other = actions()
            .map(|(other, ..)| *other)
            .find(|other| *other != action && self.of(*other).0 == key);
        self.put(action, key, label);
        if let Some(other) = other {
            self.put(other, old, &old_label);
        }
    }

    fn put(&mut self, action: KeyCode, key: KeyCode, label: &str) {
        self.0.retain(|choice| choice.action != action);
        if action != key {
            self.0.push(Choice {
                action,
                key,
                label: label.to_owned(),
            });
        }
    }

    /// Two actions on one key, or a key for nothing, can only come from a damaged file.
    fn is_sound(&self) -> bool {
        let known = |choice: &Choice| {
            actions().any(|(key, ..)| *key == choice.action)
                && (1..=12).contains(&choice.label.chars().count())
        };
        self.0.iter().all(known)
            && actions().enumerate().all(|(index, (action, ..))| {
                let key = self.of(*action).0;
                actions()
                    .skip(index + 1)
                    .all(|(other, ..)| self.of(*other).0 != key)
            })
    }
}

/// The keys in use, for texts written far from any resource.
static IN_USE: RwLock<Keymap> = RwLock::new(Keymap(Vec::new()));

/// A caption with the names of the keys in use: every word that is the name of a key.
pub fn relabel(caption: &str) -> String {
    let Ok(map) = IN_USE.read() else {
        return caption.to_owned();
    };
    let words = caption.split(' ').map(|word| {
        let action = actions().find(|(_, label, _)| *label == word);
        action.map_or(word, |(key, ..)| map.of(*key).1)
    });
    words.collect::<Vec<_>>().join(" ")
}

/// A sentence with the keys between braces written as they are in use.
pub fn say(sentence: &str) -> String {
    let mut out = String::with_capacity(sentence.len());
    let mut rest = sentence;
    while let Some((before, after)) = rest.split_once('{') {
        out.push_str(before);
        let Some((key, after)) = after.split_once('}') else {
            break;
        };
        out.push_str(&relabel(key));
        rest = after;
    }
    out.push_str(rest);
    out
}

/// Name of a key, from what it types or, when it types nothing, from what it is.
fn name_of(event: &KeyboardInput) -> Option<String> {
    let name = match (&event.logical_key, event.key_code) {
        (_, KeyCode::Escape | KeyCode::Enter | KeyCode::SuperLeft | KeyCode::SuperRight) => {
            return None;
        }
        (Key::Character(typed), _) => typed.to_uppercase(),
        (_, KeyCode::Space) => "Espaço".into(),
        (_, KeyCode::ControlLeft) => "Ctrl".into(),
        (_, KeyCode::ControlRight) => "Ctrl dir.".into(),
        (_, KeyCode::ShiftLeft) => "Shift".into(),
        (_, KeyCode::ShiftRight) => "Shift dir.".into(),
        (_, KeyCode::AltLeft) => "Alt".into(),
        (_, KeyCode::ArrowUp) => "Cima".into(),
        (_, KeyCode::ArrowDown) => "Baixo".into(),
        (_, KeyCode::ArrowLeft) => "Esquerda".into(),
        (_, KeyCode::ArrowRight) => "Direita".into(),
        (_, KeyCode::PageUp) => "PgUp".into(),
        (_, KeyCode::PageDown) => "PgDn".into(),
        (_, KeyCode::CapsLock) => "Caps".into(),
        (_, KeyCode::Backspace) => "Bksp".into(),
        // F1 to F12, Tab, Insert, Home and the like say their own name.
        (_, code) => format!("{code:?}"),
    };
    (1..=12).contains(&name.chars().count()).then_some(name)
}

/// Action waiting for its new key.
#[derive(Resource, Default, PartialEq)]
struct Listening(Option<KeyCode>);

pub struct KeysPlugin;

impl Plugin for KeysPlugin {
    fn build(&self, app: &mut App) {
        let kept = store::load_if(FILE, Keymap::is_sound).unwrap_or_default();
        app.insert_resource(kept)
            .init_resource::<Listening>()
            .add_systems(
                PreUpdate,
                (
                    (listen, translate.run_if(in_state(Screen::Battle)))
                        .chain()
                        .before(InputSystems),
                    fly_by_stick
                        .after(InputSystems)
                        .run_if(in_state(Screen::Battle)),
                ),
            )
            .add_systems(Update, keep.run_if(resource_changed::<Keymap>))
            .add_systems(OnExit(Screen::Battle), let_go);
    }
}

fn keep(map: Res<Keymap>, mut before: Local<Option<Keymap>>) {
    if let Ok(mut shared) = IN_USE.write() {
        shared.clone_from(&map);
    }
    // The first time is only what was read from the disk.
    if before.as_ref().is_some_and(|before| *before != *map)
        && let Err(error) = store::save(FILE, &*map)
    {
        warn!("keys not saved: {error}");
    }
    *before = Some(map.clone());
}

fn translate(map: Res<Keymap>, mut events: MessageMutator<KeyboardInput>) {
    for event in events.read() {
        event.key_code = map
            .meant(event.key_code)
            .unwrap_or(KeyCode::Unidentified(NativeKeyCode::Unidentified));
    }
}

/// The keys mean something else outside a battle, so none may stay down across the change.
fn let_go(mut keys: ResMut<ButtonInput<KeyCode>>) {
    keys.release_all();
}

/// Takes the next key pressed for the action that is waiting for one. Escape gives up.
fn listen(
    mut events: MessageMutator<KeyboardInput>,
    mut waiting: ResMut<Listening>,
    mut map: ResMut<Keymap>,
    mut page: ResMut<Page>,
) {
    let Some(action) = waiting.0 else {
        events.clear();
        return;
    };
    if *page != Page::Keys {
        waiting.0 = None;
        return;
    }
    for event in events.read().filter(|event| event.state.is_pressed()) {
        if let Some(label) = name_of(event) {
            map.choose(action, event.key_code, &label);
        } else if event.key_code != KeyCode::Escape {
            continue;
        }
        // It chose a key: it must not also leave the page.
        event.key_code = KeyCode::Unidentified(NativeKeyCode::Unidentified);
        waiting.0 = None;
        page.set_changed();
        return;
    }
}

/// Buttons of a controller and the keys they stand for. The triggers are the mouse buttons.
const BUTTONS: [(GamepadButton, KeyCode); 14] = [
    (GamepadButton::RightTrigger, KeyCode::KeyG),
    (GamepadButton::LeftTrigger, KeyCode::KeyV),
    (GamepadButton::South, KeyCode::KeyX),
    (GamepadButton::East, KeyCode::KeyF),
    (GamepadButton::West, KeyCode::KeyR),
    (GamepadButton::North, KeyCode::KeyT),
    (GamepadButton::DPadUp, KeyCode::Digit1),
    (GamepadButton::DPadRight, KeyCode::Digit2),
    (GamepadButton::DPadDown, KeyCode::Digit3),
    (GamepadButton::DPadLeft, KeyCode::Digit4),
    (GamepadButton::LeftThumb, KeyCode::ShiftLeft),
    (GamepadButton::RightThumb, KeyCode::Tab),
    (GamepadButton::Start, KeyCode::Escape),
    (GamepadButton::Select, KeyCode::KeyM),
];

/// How far a stick has to go to count as a key.
const PUSH: f32 = 0.45;

/// A controller flies the ship by pressing the same keys: the left stick is W, A, S and D, the
/// right one is the mouse.
fn fly_by_stick(
    time: Res<Time<Real>>,
    pads: Query<&Gamepad>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut motion: ResMut<AccumulatedMouseMotion>,
    mut held: Local<Vec<KeyCode>>,
    mut triggers: Local<[bool; 2]>,
) {
    let mut down: Vec<KeyCode> = Vec::new();
    let mut pulled = [false; 2];
    for pad in &pads {
        for (button, key) in BUTTONS {
            if pad.pressed(button) {
                down.push(key);
            }
        }
        let axis = |axis| pad.get(axis).unwrap_or_default();
        let (x, y) = (axis(GamepadAxis::LeftStickX), axis(GamepadAxis::LeftStickY));
        for (push, key) in [
            (y, KeyCode::KeyW),
            (-y, KeyCode::KeyS),
            (x, KeyCode::KeyD),
            (-x, KeyCode::KeyA),
        ] {
            if push > PUSH {
                down.push(key);
            }
        }
        pulled[0] |= pad.pressed(GamepadButton::RightTrigger2);
        pulled[1] |= pad.pressed(GamepadButton::LeftTrigger2);
        let look = Vec2::new(
            axis(GamepadAxis::RightStickX),
            -axis(GamepadAxis::RightStickY),
        );
        // Slow near the middle, for aiming, and fast at the rim, for turning around.
        let pace = look.length().min(1.0).powi(2) * 1_300.0;
        motion.delta += look.normalize_or_zero() * pace * time.delta_secs();
    }
    // Only what the controller did changes, so the keyboard goes on working beside it.
    for key in held.iter().filter(|key| !down.contains(key)) {
        keys.release(*key);
    }
    for key in down.iter().filter(|key| !held.contains(key)) {
        keys.press(*key);
    }
    *held = down;
    for (index, button) in [MouseButton::Left, MouseButton::Right]
        .into_iter()
        .enumerate()
    {
        match (triggers[index], pulled[index]) {
            (false, true) => mouse.press(button),
            (true, false) => mouse.release(button),
            _ => {}
        }
    }
    *triggers = pulled;
}

/// Every action with its key. Clicking one waits for the next key pressed.
pub fn spawn_page(page: &mut ChildSpawnerCommands, f: &Style, map: &Keymap, waiting: Waiting) {
    page_title_to(page, f, "Teclas", Page::Settings);
    let width = (CONTENT - 2.0 * 26.0) / 3.0;
    page.spawn(Node {
        column_gap: px(26),
        align_items: AlignItems::FlexStart,
        ..default()
    })
    .with_children(|columns| {
        for actions in COLUMNS {
            columns.spawn(column(6.0)).with_children(|list| {
                for (action, _, about) in actions {
                    let action = *action;
                    let open = waiting.0 == Some(action);
                    let changed = map.of(action).0 != action;
                    list.spawn(Node {
                        width: px(width),
                        height: px(44),
                        justify_content: JustifyContent::SpaceBetween,
                        ..row(8.0)
                    })
                    .with_children(|line| {
                        line.spawn(f.text(about, 18.0, f.livery.pale));
                        let tone = match (open, changed) {
                            (true, _) => Tone::Primary,
                            (false, true) => Tone::Chosen,
                            (false, false) => Tone::Plain,
                        };
                        let label = if open { "aperte…" } else { map.of(action).1 };
                        line.spawn((
                            clickable(
                                tone,
                                Node {
                                    min_width: px(84),
                                    height: px(40),
                                    padding: UiRect::horizontal(px(12)),
                                    ..default()
                                },
                            ),
                            children![f.bold(label, 19.0, f.ink(tone))],
                            observe(
                                move |_: On<Activate>,
                                      mut waiting: ResMut<Listening>,
                                      mut page: ResMut<Page>| {
                                    waiting.0 = Some(action);
                                    page.set_changed();
                                },
                            ),
                        ));
                    });
                }
            });
        }
    });
    page.spawn(Node {
        margin: UiRect::top(auto()),
        ..row(24.0)
    })
    .with_children(|foot| {
        if *map != Keymap::default() {
            foot.spawn((
                f.action(Tone::Plain, None, "Voltar às originais", None),
                observe(
                    |_: On<Activate>, mut map: ResMut<Keymap>, mut page: ResMut<Page>| {
                        *map = Keymap::default();
                        page.set_changed();
                    },
                ),
            ));
        }
        foot.spawn(f.text(
            "Um controle conectado também voa a nave. Os menus continuam com o mouse.",
            18.0,
            f.livery.soft,
        ));
    });
}

/// The action being changed, for whoever draws the page.
#[derive(Clone, Copy)]
pub struct Waiting(Option<KeyCode>);

/// What the page needs to know, in one parameter.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Keyboard<'w> {
    pub map: Res<'w, Keymap>,
    waiting: Res<'w, Listening>,
}

impl Keyboard<'_> {
    pub fn waiting(&self) -> Waiting {
        Waiting(self.waiting.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::published;

    #[test]
    fn a_key_taken_from_another_action_is_exchanged() {
        let mut map = Keymap::default();
        map.choose(KeyCode::KeyF, KeyCode::KeyG, "G");
        assert_eq!(map.of(KeyCode::KeyF), (KeyCode::KeyG, "G"));
        assert_eq!(map.of(KeyCode::KeyG), (KeyCode::KeyF, "F"));
        assert_eq!(map.meant(KeyCode::KeyG), Some(KeyCode::KeyF));
        assert_eq!(map.meant(KeyCode::KeyF), Some(KeyCode::KeyG));
        assert!(map.is_sound());
        // Back where they were, nothing is left to remember.
        map.choose(KeyCode::KeyF, KeyCode::KeyF, "F");
        assert_eq!(map, Keymap::default());
    }

    #[test]
    fn a_key_nobody_used_leaves_the_old_one_dead() {
        let mut map = Keymap::default();
        map.choose(KeyCode::KeyX, KeyCode::Backspace, "Backspace");
        assert_eq!(map.meant(KeyCode::Backspace), Some(KeyCode::KeyX));
        assert_eq!(map.meant(KeyCode::KeyX), None);
        // Keys that are not on the page mean themselves.
        assert_eq!(map.meant(KeyCode::Escape), Some(KeyCode::Escape));
        assert!(map.is_sound());
    }

    #[test]
    fn files_that_make_no_sense_are_refused() {
        let choice = |action, key, label: &str| Choice {
            action,
            key,
            label: label.into(),
        };
        for wrong in [
            vec![choice(KeyCode::KeyF, KeyCode::KeyG, "G")],
            vec![choice(KeyCode::Escape, KeyCode::Backspace, "Back")],
            vec![choice(KeyCode::KeyF, KeyCode::Backspace, "")],
        ] {
            assert!(!Keymap(wrong.clone()).is_sound(), "{wrong:?}");
        }
    }

    #[test]
    fn published_saves_still_load() {
        for (version, text) in published::saves_since(FILE, "0.4.0") {
            published::read::<Keymap>(&version, &text, &[]);
        }
    }

    /// One of the files `scripts/publish.sh` keeps in `tests/saves`.
    #[test]
    #[ignore = "writes a save file"]
    fn sample_save() {
        let mut sample = Keymap::default();
        sample.choose(KeyCode::KeyF, KeyCode::KeyG, "G");
        sample.choose(KeyCode::KeyX, KeyCode::Backspace, "Bksp");
        published::write(FILE, &sample);
    }

    #[test]
    fn no_two_actions_start_on_the_same_key() {
        assert!(Keymap::default().is_sound());
        for (key, label, about) in actions() {
            assert!(!label.is_empty() && about.chars().count() <= 32, "{key:?}");
        }
    }

    #[test]
    fn only_what_is_between_braces_is_a_key() {
        assert_eq!(
            say("Segure {W}. A nave acelera."),
            "Segure W. A nave acelera."
        );
        assert_eq!(say("sem teclas"), "sem teclas");
        assert_eq!(relabel("A D Espaço Ctrl"), "A D Espaço Ctrl");
    }

    #[test]
    fn a_stick_presses_the_keys_and_lets_go_of_them() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(ButtonInput::<KeyCode>::default());
        world.insert_resource(ButtonInput::<MouseButton>::default());
        world.insert_resource(AccumulatedMouseMotion::default());
        world.insert_resource(Time::<Real>::default());
        world.spawn(Gamepad::default());
        // Nothing touched: nothing pressed, and nothing taken from the keyboard.
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyW);
        world.run_system_once(fly_by_stick).expect("runs");
        let keys = world.resource::<ButtonInput<KeyCode>>();
        assert!(keys.pressed(KeyCode::KeyW) && !keys.pressed(KeyCode::KeyG));
        let buttons = BUTTONS.map(|(_, key)| key);
        for key in buttons {
            let known = actions().any(|(action, ..)| *action == key);
            assert!(known || key == KeyCode::Escape, "{key:?}");
        }
    }
}
