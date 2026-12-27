//! The look of every screen: type, paint, pictures and the few parts they are built from.
//! `DESIGN.md` explains the choices.

use super::game::Setup;
use super::glyphs::Glyph;
use super::keys::relabel;
use super::splash::Drafts;
use super::world::{Palette, faction_index};
use crate::sim::arms::{Belt, Cannon, Missile, Rail, Slug, Special};
use crate::sim::field::Place;
use crate::sim::fit::{Bay, Cooling, Plating};
use crate::sim::ship::Ship;
use crate::sim::spec::{Faction, ShipClass, spec};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::FontFeatureTag;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button;

/// Text over space and over the dark plates of the battle.
pub const TEXT: Color = Color::srgb(0.93, 0.95, 0.97);
pub const DIM: Color = Color::srgb(0.66, 0.71, 0.76);
/// Plate behind the readings of the battle.
pub const PLATE: Color = Color::srgba(0.022, 0.030, 0.042, 0.86);
/// Hollow of a gauge, and thin marks on a plate.
pub const TRACK: Color = Color::srgba(1.0, 1.0, 1.0, 0.13);
pub const GOOD: Color = Color::srgb(0.42, 0.84, 0.60);
pub const WARN: Color = Color::srgb(1.0, 0.76, 0.28);
pub const BAD: Color = Color::srgb(1.0, 0.41, 0.33);
pub const FRIEND: Color = Color::srgb(0.45, 0.76, 1.0);
pub const FOE: Color = Color::srgb(1.0, 0.46, 0.38);
/// Dark ink on anything bright.
pub const INK: Color = Color::srgb(0.04, 0.05, 0.07);

/// Hull paint of a nation, worn by the menus while one of its ships is in use.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Livery {
    /// Large areas.
    pub field: Color,
    /// Parts raised from the field: rows, cards, plain buttons.
    pub lift: Color,
    /// Parts sunk into it.
    pub deep: Color,
    /// The one bright band: main action and progress.
    pub stripe: Color,
    /// Main text, and the fill of whatever is chosen.
    pub pale: Color,
    /// Secondary text.
    pub soft: Color,
}

impl Livery {
    pub fn of(faction: Faction) -> Self {
        let hex = |value: u32| {
            let [_, r, g, b] = value.to_be_bytes();
            Color::srgb_u8(r, g, b)
        };
        let [field, lift, deep, stripe, pale, soft] = match faction {
            Faction::Earth => [0x13294F, 0x21407A, 0x0B1933, 0xE3AE45, 0xEEF2F6, 0xAFC0DA],
            Faction::Venus => [0x4E1424, 0x79253A, 0x2F0A16, 0xF09A38, 0xF8EEDA, 0xE3BCB2],
            Faction::Saturn => [0x0E3B38, 0x1A5B56, 0x072422, 0xE3C48B, 0xF3EEDF, 0xA9CFC8],
        }
        .map(hex);
        Self {
            field,
            lift,
            deep,
            stripe,
            pale,
            soft,
        }
    }
}

/// Everything needed to draw a screen, handed to whoever spawns one.
#[derive(Resource)]
pub struct Style {
    body: Handle<Font>,
    label: Handle<Font>,
    display: Handle<Font>,
    glyphs: Vec<Handle<Image>>,
    flags: [Handle<Image>; 3],
    places: Vec<Handle<Image>>,
    ships: Vec<Handle<Image>>,
    crops: Vec<Rect>,
    missiles: Vec<Handle<Image>>,
    interceptors: Vec<Handle<Image>>,
    rails: Vec<Handle<Image>>,
    cannons: Vec<Handle<Image>>,
    specials: Vec<Handle<Image>>,
    slugs: Vec<Handle<Image>>,
    belts: Vec<Handle<Image>>,
    platings: Vec<Handle<Image>>,
    coolings: Vec<Handle<Image>>,
    bays: Vec<Handle<Image>>,
    pub livery: Livery,
}

pub fn load_style(
    mut commands: Commands,
    mut fonts: ResMut<Assets<Font>>,
    mut images: ResMut<Assets<Image>>,
    palette: Res<Palette>,
    setup: Res<Setup>,
    mut drafts: ResMut<Drafts>,
) {
    let body = include_bytes!("../../assets/fonts/BarlowSemiCondensed-Medium.ttf");
    let label = include_bytes!("../../assets/fonts/BarlowCondensed-SemiBold.ttf");
    let display = include_bytes!("../../assets/fonts/BarlowCondensed-Bold.ttf");
    let Drafts {
        glyphs,
        gear,
        ships,
        views,
        ..
    } = std::mem::take(&mut *drafts);
    let gear = gear.unwrap_or_default();
    commands.remove_resource::<Drafts>();
    let mut hang = |pictures: Vec<Image>| -> Vec<Handle<Image>> {
        pictures
            .into_iter()
            .map(|image| images.add(image))
            .collect()
    };
    commands.insert_resource(Style {
        body: fonts.add(Font::from_bytes(body.to_vec())),
        label: fonts.add(Font::from_bytes(label.to_vec())),
        display: fonts.add(Font::from_bytes(display.to_vec())),
        glyphs: hang(glyphs),
        flags: palette.flags.clone(),
        places: hang(views),
        crops: super::portraits::crops(&ships),
        ships: hang(ships),
        missiles: hang(gear.missiles),
        interceptors: hang(gear.interceptors),
        rails: hang(gear.rails),
        cannons: hang(gear.cannons),
        specials: hang(gear.specials),
        slugs: hang(gear.slugs),
        belts: hang(gear.belts),
        platings: hang(gear.platings),
        coolings: hang(gear.coolings),
        bays: hang(gear.bays),
        livery: Livery::of(spec(setup.player).faction),
    });
}

impl Style {
    /// Running text and small readings.
    pub fn text(&self, content: &str, size: f32, color: Color) -> impl Bundle + use<> {
        styled(self.body.clone(), content.to_string(), size, color)
    }

    /// Paragraph that breaks into lines at the width of its container.
    pub fn paragraph(&self, content: &str, size: f32, color: Color) -> impl Bundle + use<> {
        (
            Text::new(content),
            face(self.body.clone(), size),
            TextColor(color),
        )
    }

    /// Names, labels of controls and numbers that matter.
    pub fn bold(&self, content: &str, size: f32, color: Color) -> impl Bundle + use<> {
        styled(self.label.clone(), content.to_string(), size, color)
    }

    /// Hull lettering: titles and the largest numbers.
    pub fn title(&self, content: &str, size: f32, color: Color) -> impl Bundle + use<> {
        styled(self.display.clone(), content.to_string(), size, color)
    }

    pub fn glyph(&self, glyph: Glyph, size: f32, color: Color) -> impl Bundle + use<> {
        (
            ImageNode::new(self.glyph_image(glyph)).with_color(color),
            Node {
                width: px(size),
                height: px(size),
                flex_shrink: 0.0,
                ..default()
            },
        )
    }

    pub fn glyph_image(&self, glyph: Glyph) -> Handle<Image> {
        self.glyphs[glyph as usize].clone()
    }

    pub fn flag(&self, faction: Faction, width: f32) -> impl Bundle + use<> {
        photo(
            self.flags[faction_index(faction)].clone(),
            width,
            width / 1.5,
        )
    }

    /// View of a place, twice as wide as it is tall.
    pub fn place(&self, place: Place) -> Handle<Image> {
        let index = Place::ALL.iter().position(|other| *other == place);
        self.places[index.unwrap_or(0)].clone()
    }

    /// Card of a class, over nothing.
    pub fn ship(&self, class: ShipClass) -> Handle<Image> {
        self.ships[class as usize].clone()
    }

    /// Part of the card of a class that its ship takes up.
    pub fn crop(&self, class: ShipClass) -> Rect {
        self.crops[class as usize]
    }

    pub fn missile(&self, model: Missile, width: f32) -> (ImageNode, Node) {
        let image = if model == Missile::Aurora {
            self.interceptors.last()
        } else {
            self.missiles.get(model as usize)
        };
        photo(image.cloned().unwrap_or_default(), width, width * 0.3)
    }

    pub fn interceptor(&self, nation: Faction, width: f32) -> (ImageNode, Node) {
        photo(
            self.interceptors[nation as usize].clone(),
            width,
            width * 0.3,
        )
    }

    pub fn rail(&self, model: Rail, width: f32) -> (ImageNode, Node) {
        photo(self.rails[model as usize].clone(), width, width * 0.3)
    }

    pub fn cannon(&self, model: Cannon, width: f32) -> (ImageNode, Node) {
        photo(self.cannons[model as usize].clone(), width, width * 0.3)
    }

    pub fn special(&self, model: Special, width: f32) -> (ImageNode, Node) {
        photo(self.specials[model as usize].clone(), width, width * 0.3)
    }

    pub fn slug(&self, kind: Slug, width: f32) -> (ImageNode, Node) {
        photo(self.slugs[kind as usize].clone(), width, width * 0.3)
    }

    pub fn belt(&self, kind: Belt, width: f32) -> (ImageNode, Node) {
        photo(self.belts[kind as usize].clone(), width, width * 0.3)
    }

    pub fn plating(&self, kind: Plating, width: f32) -> (ImageNode, Node) {
        photo(self.platings[kind as usize].clone(), width, width * 0.3)
    }

    pub fn cooling(&self, kind: Cooling, width: f32) -> (ImageNode, Node) {
        photo(self.coolings[kind as usize].clone(), width, width * 0.3)
    }

    pub fn bay(&self, kind: Bay, width: f32) -> (ImageNode, Node) {
        photo(self.bays[kind as usize].clone(), width, width * 0.3)
    }

    /// Text colour that reads on a button of this tone.
    pub fn ink(&self, tone: Tone) -> Color {
        match tone {
            Tone::Primary | Tone::Chosen => INK,
            Tone::Plain | Tone::Quiet => self.livery.pale,
            Tone::Danger => BAD.lighter(0.12),
        }
    }

    /// Button with a pictogram, a name and the key that does the same.
    pub fn action(
        &self,
        tone: Tone,
        glyph: Option<Glyph>,
        label: &str,
        key: Option<&str>,
    ) -> impl Bundle + use<> {
        let ink = self.ink(tone);
        let image = glyph.map(|glyph| photo(self.glyph_image(glyph), 22.0, 22.0));
        let label = styled(self.label.clone(), label.to_string(), 22.0, ink);
        let key = key.map(|key| {
            styled(
                self.label.clone(),
                key.to_string(),
                18.0,
                ink.with_alpha(0.7),
            )
        });
        (
            clickable(
                tone,
                Node {
                    height: px(52),
                    padding: UiRect::horizontal(px(22)),
                    column_gap: px(12),
                    ..default()
                },
            ),
            Children::spawn(SpawnWith(move |button: &mut ChildSpawner| {
                if let Some((image, node)) = image {
                    button.spawn((image.with_color(ink), node));
                }
                button.spawn(label);
                if let Some(key) = key {
                    button.spawn(key);
                }
            })),
        )
    }

    /// The key that does something, as printed on it.
    pub fn key(&self, key: &str) -> impl Bundle + use<> {
        (
            Node {
                min_width: px(24),
                height: px(24),
                padding: UiRect::horizontal(px(5)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(TRACK),
            children![styled(self.label.clone(), relabel(key), 18.0, TEXT)],
        )
    }
}

/// Panels of the battle stand in two columns of one width, this far from the edges.
pub const SIDE: f32 = 352.0;
pub const SIDE_PAD: f32 = 12.0;
pub const SIDE_INNER: f32 = SIDE - 2.0 * SIDE_PAD;
pub const RIM: f32 = 20.0;

/// Picture of a given size.
/// Colour of a ship on every map and marker, seen by the side `mine`.
pub fn side_color(ship: &Ship, mine: u8) -> Color {
    if ship.team == mine {
        FRIEND
    } else if ship.is_foe_of(mine) {
        FOE
    } else {
        TEXT
    }
}

pub fn photo(image: Handle<Image>, width: f32, height: f32) -> (ImageNode, Node) {
    (
        ImageNode::new(image),
        Node {
            width: px(width),
            height: px(height),
            flex_shrink: 0.0,
            ..default()
        },
    )
}

fn styled(font: Handle<Font>, content: String, size: f32, color: Color) -> impl Bundle + use<> {
    (
        Text::new(content),
        face(font, size),
        TextColor(color),
        TextLayout::no_wrap(),
    )
}

/// Smallest text anywhere, in pixels at 1080 lines: what is comfortable at arm's length.
const LEAST: f32 = 18.0;

/// Fixed-width digits, so readings do not jitter.
fn face(font: Handle<Font>, size: f32) -> TextFont {
    debug_assert!(size >= LEAST, "{size} px is too small to read");
    TextFont {
        font: font.into(),
        font_size: FontSize::Px(size),
        font_features: [FontFeatureTag::TABULAR_FIGURES].into(),
        ..default()
    }
}

pub fn row(gap: f32) -> Node {
    Node {
        column_gap: px(gap),
        align_items: AlignItems::Center,
        ..default()
    }
}

pub fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(gap),
        ..default()
    }
}

/// How much a button should stand out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// The one thing to do next.
    Primary,
    Plain,
    /// Part of a list: bare until pointed at.
    Quiet,
    /// The option in force.
    Chosen,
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
            align_items: AlignItems::Center,
            justify_content: if node.justify_content == JustifyContent::Default {
                JustifyContent::Center
            } else {
                node.justify_content
            },
            flex_shrink: 0.0,
            ..node
        },
        BackgroundColor(Color::NONE),
    )
}

pub fn paint_buttons(
    style: Res<Style>,
    mut buttons: Query<(&Clickable, &Hovered, Has<Pressed>, &mut BackgroundColor)>,
) {
    let livery = &style.livery;
    for (button, hovered, pressed, mut fill) in &mut buttons {
        let lit = hovered.get();
        let paint = match button.0 {
            Tone::Primary if pressed => livery.stripe.darker(0.12),
            Tone::Primary if lit => livery.stripe.lighter(0.10),
            Tone::Primary => livery.stripe,
            Tone::Chosen => livery.pale,
            Tone::Plain if pressed => livery.lift.darker(0.05),
            Tone::Plain if lit => livery.lift.lighter(0.08),
            Tone::Plain => livery.lift,
            Tone::Quiet if pressed => livery.deep,
            Tone::Quiet if lit => livery.lift,
            Tone::Quiet => Color::NONE,
            Tone::Danger if pressed => BAD.with_alpha(0.42),
            Tone::Danger if lit => BAD.with_alpha(0.28),
            Tone::Danger => livery.deep.with_alpha(0.7),
        };
        fill.set_if_neq(BackgroundColor(paint));
    }
}

/// Bar filled from the left.
pub fn meter(width: f32, height: f32, share: f32, fill: Color, hollow: Color) -> impl Bundle {
    (
        Node {
            width: px(width),
            height: px(height),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(hollow),
        children![(
            Node {
                width: percent(share.clamp(0.0, 1.0) * 100.0),
                height: percent(100),
                ..default()
            },
            BackgroundColor(fill),
        )],
    )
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

    /// Relative luminance, as in WCAG 2.
    fn contrast(a: Color, b: Color) -> f32 {
        let light = |color: Color| {
            let linear = color.to_linear();
            0.2126 * linear.red + 0.7152 * linear.green + 0.0722 * linear.blue + 0.05
        };
        let (a, b) = (light(a), light(b));
        a.max(b) / a.min(b)
    }

    #[test]
    fn every_livery_can_be_read() {
        for faction in Faction::ALL {
            let paint = Livery::of(faction);
            for ground in [paint.field, paint.lift, paint.deep] {
                for ink in [paint.pale, paint.soft] {
                    assert!(
                        contrast(ink, ground) >= 4.5,
                        "{faction:?}: {ink:?} on {ground:?}"
                    );
                }
            }
            for ground in [paint.stripe, paint.pale] {
                assert!(contrast(INK, ground) >= 7.0, "{faction:?}: {ground:?}");
            }
            assert!(contrast(paint.stripe, paint.field) >= 4.5, "{faction:?}");
        }
        for ink in [TEXT, DIM, GOOD, WARN, BAD, FRIEND, FOE] {
            assert!(contrast(ink, PLATE.with_alpha(1.0)) >= 4.5, "{ink:?}");
        }
    }

    #[test]
    fn readouts_use_portuguese_separators() {
        assert_eq!(distance(12_440.0), "12,4 km");
        assert_eq!(distance(840.2), "840 m");
        assert_eq!(speed(-312.4), "\u{2212}312 m/s");
        assert_eq!(speed(-0.2), "0 m/s");
    }
}
