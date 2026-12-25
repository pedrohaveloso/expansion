//! Fonts, colours and small building blocks shared by every screen.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::FontFeatureTag;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button;

pub const TEXT: Color = Color::srgb(0.88, 0.91, 0.94);
pub const DIM: Color = Color::srgb(0.55, 0.61, 0.67);
pub const PANEL: Color = Color::srgba(0.012, 0.018, 0.028, 0.86);
pub const LINE: Color = Color::srgba(0.45, 0.58, 0.70, 0.35);
pub const GOOD: Color = Color::srgb(0.42, 0.80, 0.62);
pub const WARN: Color = Color::srgb(0.98, 0.74, 0.26);
pub const BAD: Color = Color::srgb(1.0, 0.35, 0.26);
pub const FRIEND: Color = Color::srgb(0.42, 0.74, 1.0);
pub const FOE: Color = Color::srgb(1.0, 0.42, 0.34);

#[derive(Resource, Clone)]
pub struct Fonts {
    medium: Handle<Font>,
    bold: Handle<Font>,
}

pub fn load_fonts(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let medium = include_bytes!("../../assets/fonts/Inter-Medium.otf");
    let bold = include_bytes!("../../assets/fonts/Inter-Bold.otf");
    commands.insert_resource(Fonts {
        medium: fonts.add(Font::from_bytes(medium.to_vec())),
        bold: fonts.add(Font::from_bytes(bold.to_vec())),
    });
}

impl Fonts {
    /// Body text with fixed-width digits, so readouts do not jitter.
    pub fn text(&self, content: &str, size: f32, color: Color) -> impl Bundle + use<> {
        styled(self.medium.clone(), content.to_string(), size, color)
    }

    /// Paragraph that breaks into lines at the width of its container.
    pub fn paragraph(&self, content: &str, size: f32, color: Color) -> impl Bundle + use<> {
        (
            Text::new(content),
            face(self.medium.clone(), size),
            TextColor(color),
        )
    }

    pub fn bold(&self, content: &str, size: f32, color: Color) -> impl Bundle + use<> {
        styled(self.bold.clone(), content.to_string(), size, color)
    }
}

fn styled(font: Handle<Font>, content: String, size: f32, color: Color) -> impl Bundle + use<> {
    (
        Text::new(content),
        face(font, size),
        TextColor(color),
        TextLayout::no_wrap(),
    )
}

fn face(font: Handle<Font>, size: f32) -> TextFont {
    TextFont {
        font: font.into(),
        font_size: FontSize::Px(size),
        font_features: [FontFeatureTag::TABULAR_FIGURES].into(),
        ..default()
    }
}

/// How much a button should stand out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Primary,
    Plain,
    /// Leaves or discards something.
    Danger,
}

/// Button painted by `paint_buttons`; attach the action with `observe`.
#[derive(Component)]
pub struct Clickable(pub Tone);

pub fn clickable(tone: Tone, node: Node) -> impl Bundle {
    (
        Clickable(tone),
        Button,
        Hovered::default(),
        Node {
            border: UiRect::all(px(1)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..node
        },
        BorderColor::all(LINE),
        BackgroundColor(PANEL),
    )
}

/// Text colour that reads on a button of this tone.
pub fn ink(tone: Tone) -> Color {
    match tone {
        Tone::Primary => Color::srgb(0.06, 0.05, 0.03),
        Tone::Plain => TEXT,
        Tone::Danger => BAD,
    }
}

pub fn paint_buttons(
    mut buttons: Query<(
        &Clickable,
        &Hovered,
        Has<Pressed>,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
) {
    for (button, hovered, pressed, mut fill, mut border) in &mut buttons {
        let lit = hovered.get();
        let (back, line) = match button.0 {
            Tone::Primary if pressed => (WARN.darker(0.18), WARN),
            Tone::Primary if lit => (WARN.lighter(0.08), TEXT),
            Tone::Primary => (WARN, WARN),
            Tone::Plain | Tone::Danger if pressed => (Color::srgba(0.16, 0.22, 0.30, 0.95), TEXT),
            Tone::Plain | Tone::Danger if lit => (Color::srgba(0.08, 0.12, 0.17, 0.92), TEXT),
            Tone::Plain => (PANEL, LINE),
            Tone::Danger => (PANEL, BAD.with_alpha(0.45)),
        };
        fill.set_if_neq(BackgroundColor(back));
        border.set_if_neq(BorderColor::all(line));
    }
}

/// Replaces a text only when it changed, so layout is not redone every frame.
pub fn set_text(text: &mut Mut<Text>, content: String) {
    if text.0 != content {
        text.0 = content;
    }
}

/// "12,4 km" or "840 m".
pub fn distance(metres: f64) -> String {
    if metres >= 1000.0 {
        format!("{:.1} km", metres / 1000.0).replace('.', ",")
    } else {
        format!("{metres:.0} m")
    }
}

/// Signed speed with a true minus sign.
pub fn speed(metres_per_second: f64) -> String {
    let sign = if metres_per_second < -0.5 {
        "\u{2212}"
    } else {
        ""
    };
    format!("{sign}{:.0} m/s", metres_per_second.abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readouts_use_portuguese_separators() {
        assert_eq!(distance(12_440.0), "12,4 km");
        assert_eq!(distance(840.2), "840 m");
        assert_eq!(speed(-312.4), "\u{2212}312 m/s");
        assert_eq!(speed(-0.2), "0 m/s");
    }
}
