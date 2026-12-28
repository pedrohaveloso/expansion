//! The look of every screen: type, paint, pictures and the few parts they are built from.
//! `DESIGN.md` explains the choices.

use super::game::{Game, Screen};
use super::glyphs::Glyph;
use super::keys::relabel;
use super::splash::Drafts;
use super::world::{Palette, faction_index};
use crate::sim::arms::{Belt, Cannon, Missile, Rail, Slug, Special};
use crate::sim::field::Place;
use crate::sim::fit::{Bay, Cooling, Plating};
use crate::sim::ship::Ship;
use crate::sim::spec::{Faction, ShipClass};
use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::text::FontFeatureTag;
use bevy::ui::{Pressed, UiGlobalTransform, UiSystems};
use bevy::ui_widgets::Button;
use bevy::window::PrimaryWindow;

/// Text over space and over the metal of the battle.
pub const TEXT: Color = Color::srgb(0.902, 0.898, 0.855);
pub const DIM: Color = Color::srgb(0.64, 0.68, 0.67);
/// Well behind the readings of the battle that do not sit on metal.
pub const PLATE: Color = Color::srgba(0.045, 0.058, 0.063, 0.88);
/// Hollow of a gauge, and thin marks on a plate.
pub const TRACK: Color = Color::srgba(1.0, 1.0, 1.0, 0.13);
/// Better than what it is compared with.
pub const GOOD: Color = Color::srgb(0.55, 0.78, 0.58);
/// Damaged, or close to a limit.
pub const WARN: Color = Color::srgb(0.914, 0.678, 0.247);
/// Words about something lost or worse.
pub const BAD: Color = Color::srgb(0.94, 0.45, 0.36);
/// Fill of a part about to fail; words on it are pale.
pub const HARM: Color = Color::srgb(0.70, 0.19, 0.13);
pub const FRIEND: Color = Color::srgb(0.55, 0.733, 0.878);
pub const FOE: Color = Color::srgb(0.941, 0.40, 0.31);
/// Dark ink on anything bright.
pub const INK: Color = Color::srgb(0.055, 0.072, 0.078);

/// The metal a nation builds with, worn by the interface while one of its ships is in use.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Livery {
    /// Sheet of a page, in the middle.
    pub field: Color,
    /// Parts raised from the sheet: rows, cards, plain buttons.
    pub lift: Color,
    /// Parts sunk into it.
    pub deep: Color,
    /// Rim of the metal, and thin lines on it.
    pub edge: Color,
    /// Ranks, progress and prizes.
    pub mark: Color,
    /// Main text, and the fill of whatever is chosen.
    pub pale: Color,
    /// Secondary text.
    pub soft: Color,
    /// The two bands of the hulls.
    pub paint: Color,
    pub band: Color,
}

impl Livery {
    pub fn of(faction: Faction) -> Self {
        let hex = |value: u32| {
            let [_, r, g, b] = value.to_be_bytes();
            Color::srgb_u8(r, g, b)
        };
        let [field, lift, deep, edge, mark, paint, band] = match faction {
            // Steel, iron and bronze.
            Faction::Earth => [
                0x283235, 0x3A474C, 0x12181A, 0x5B696C, 0xCFAE69, 0x4A6B9C, 0xD9B25C,
            ],
            Faction::Venus => [
                0x352829, 0x4A393B, 0x181112, 0x77605F, 0xE39A5C, 0x8E3040, 0xDD8C4D,
            ],
            Faction::Saturn => [
                0x2B3125, 0x3E4535, 0x13160F, 0x667052, 0x7FC3B1, 0x2F8579, 0xD3A765,
            ],
        }
        .map(hex);
        Self {
            field,
            lift,
            deep,
            edge,
            mark,
            pale: hex(0xE6_E5DA),
            soft: hex(0xB0_BAB6),
            paint,
            band,
        }
    }
}

impl Livery {
    /// Graphite, for everything that is not a battle: the menus belong to no nation. The
    /// accent is the light on the planet of the icon.
    pub fn house() -> Self {
        let hex = |value: u32| {
            let [_, r, g, b] = value.to_be_bytes();
            Color::srgb_u8(r, g, b)
        };
        Self {
            field: hex(0x26_282B),
            lift: hex(0x39_3C41),
            deep: hex(0x10_1113),
            edge: hex(0x5E_6267),
            mark: hex(0xF0_A05A),
            pale: hex(0xE6_E5DA),
            soft: hex(0xB3_B6B7),
            paint: hex(0x7D_2420),
            band: hex(0xF0_A05A),
        }
    }
}

/// Console of the battle: how tall it is, and the bay left open for the ship.
pub const CONSOLE: f32 = 238.0;
const BAY: Vec4 = Vec4::new(CONSOLE, 136.0, 394.0, 336.0);
/// How much of the console covers what is behind it. The bands and the rim stay solid.
const GLASS: f32 = 0.76;

/// Sheet of metal, drawn by `metal.wesl`.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct Metal {
    #[uniform(0)]
    sheet: Sheet,
}

#[derive(ShaderType, Debug, Clone)]
struct Sheet {
    high: Vec4,
    middle: Vec4,
    low: Vec4,
    edge: Vec4,
    paint: Vec4,
    band: Vec4,
    bay: Vec4,
}

impl Metal {
    fn new(livery: &Livery, bay: Vec4) -> Self {
        let ink = |color: Color| color.to_linear().to_vec4();
        let cover = if bay == Vec4::ZERO { 1.0 } else { GLASS };
        Self {
            sheet: Sheet {
                high: ink(livery.field.mix(&livery.lift, 0.45)).with_w(cover),
                middle: ink(livery.field),
                low: ink(livery.field.mix(&livery.deep, 0.42)),
                edge: ink(livery.edge),
                paint: ink(livery.paint),
                band: ink(livery.band),
                bay,
            },
        }
    }
}

impl UiMaterial for Metal {
    fn fragment_shader() -> ShaderRef {
        "embedded://expansion/view/metal.wesl".into()
    }
}

/// A page of the menu reaches the screen whole: it is built and filled in the same frame, and
/// painted once its layout is known.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Drawing {
    /// Spawns what is missing.
    Build,
    /// Writes the texts that follow something else.
    Fill,
}

/// Whether the pointer is over something. What was spawned in this frame has not been told yet.
pub fn is_under(
    fresh: bool,
    hovered: Hovered,
    (node, place): (&ComputedNode, &UiGlobalTransform),
    window: &Window,
) -> bool {
    if fresh {
        let cursor = window.physical_cursor_position();
        cursor.is_some_and(|at| node.contains_point(*place, at))
    } else {
        hovered.get()
    }
}

pub struct UiKitPlugin;

impl Plugin for UiKitPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "metal.wesl");
        app.add_plugins(UiMaterialPlugin::<Metal>::default())
            .add_systems(OnExit(Screen::Menu), dress_for_battle)
            .add_systems(OnEnter(Screen::Menu), dress_for_menu)
            .configure_sets(Update, (Drawing::Build, Drawing::Fill).chain())
            .add_systems(
                PostUpdate,
                paint_buttons
                    .after(UiSystems::PostLayout)
                    .run_if(resource_exists::<Style>),
            )
            .add_systems(
                Update,
                (paint_metal, super::plan::paint, super::plan::grow_traces),
            );
    }
}

/// In a battle everything is made of the metal of our nation, and outside of it, of the
/// graphite of the game.
fn dress_for_battle(mut style: ResMut<Style>, game: Res<Game>) {
    style.livery = Livery::of(game.me().spec.faction);
}

fn dress_for_menu(mut style: ResMut<Style>) {
    style.livery = Livery::house();
}

/// The icon of the game.
fn badge() -> Image {
    let bytes = include_bytes!("../../assets/icon.png");
    Image::from_buffer(
        bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        RenderAssetUsages::RENDER_WORLD,
    )
    .unwrap_or_default()
}

/// Every sheet on screen wears the metal of the nation in use.
fn paint_metal(
    style: Res<Style>,
    mut metals: ResMut<Assets<Metal>>,
    mut worn: Local<Option<Livery>>,
) {
    if *worn == Some(style.livery) {
        return;
    }
    *worn = Some(style.livery);
    for (handle, bay) in [(&style.sheet, Vec4::ZERO), (&style.console, BAY)] {
        if let Some(mut metal) = metals.get_mut(handle) {
            *metal = Metal::new(&style.livery, bay);
        }
    }
}

/// Everything needed to draw a screen, handed to whoever spawns one.
#[derive(Resource)]
pub struct Style {
    body: Handle<Font>,
    label: Handle<Font>,
    badge: Handle<Image>,
    sheet: Handle<Metal>,
    console: Handle<Metal>,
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
    mut metals: ResMut<Assets<Metal>>,
    palette: Res<Palette>,
    mut drafts: ResMut<Drafts>,
) {
    let body = include_bytes!("../../assets/fonts/IBMPlexSansCondensed-Medium.ttf");
    let label = include_bytes!("../../assets/fonts/IBMPlexSansCondensed-SemiBold.ttf");
    let Drafts {
        glyphs,
        gear,
        ships,
        views,
        ..
    } = std::mem::take(&mut *drafts);
    let gear = gear.unwrap_or_default();
    commands.remove_resource::<Drafts>();
    let badge = images.add(badge());
    let mut hang = |pictures: Vec<Image>| -> Vec<Handle<Image>> {
        pictures
            .into_iter()
            .map(|image| images.add(image))
            .collect()
    };
    let livery = Livery::house();
    commands.insert_resource(Style {
        body: fonts.add(Font::from_bytes(body.to_vec())),
        label: fonts.add(Font::from_bytes(label.to_vec())),
        badge,
        sheet: metals.add(Metal::new(&livery, Vec4::ZERO)),
        console: metals.add(Metal::new(&livery, BAY)),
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
        livery,
    });
}

#[cfg(test)]
impl Style {
    /// A look without a single picture, for checks of what is on a page.
    pub fn bare() -> Self {
        let none = || vec![Handle::default(); 256];
        Self {
            body: Handle::default(),
            label: Handle::default(),
            badge: Handle::default(),
            sheet: Handle::default(),
            console: Handle::default(),
            glyphs: none(),
            flags: Default::default(),
            places: none(),
            ships: none(),
            crops: vec![Rect::default(); 256],
            missiles: none(),
            interceptors: none(),
            rails: none(),
            cannons: none(),
            specials: none(),
            slugs: none(),
            belts: none(),
            platings: none(),
            coolings: none(),
            bays: none(),
            livery: Livery::house(),
        }
    }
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

    /// Fills a node with the metal of the nation in use.
    pub fn plate(&self) -> impl Bundle + use<> {
        MaterialNode(self.sheet.clone())
    }

    /// The sheet along the bottom of a battle, with the bay for the ship.
    pub fn console(&self) -> impl Bundle + use<> {
        MaterialNode(self.console.clone())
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

    /// The icon of the game, square.
    pub fn badge(&self, size: f32) -> impl Bundle + use<> {
        photo(self.badge.clone(), size, size)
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

/// What is written over the battle stays this far from the edges.
pub const RIM: f32 = 20.0;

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

/// Picture of a given size.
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

/// Of one option among others: whether it is the one in force.
pub fn tone_of(chosen: bool) -> Tone {
    if chosen { Tone::Chosen } else { Tone::Plain }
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

fn paint_buttons(
    style: Res<Style>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut buttons: Query<(
        Ref<Clickable>,
        &Hovered,
        (&ComputedNode, &UiGlobalTransform),
        Has<Pressed>,
        &mut BackgroundColor,
    )>,
) {
    let livery = &style.livery;
    for (button, hovered, place, pressed, mut fill) in &mut buttons {
        let lit = is_under(button.is_added(), *hovered, place, &window);
        let paint = match button.0 {
            Tone::Primary if pressed => livery.pale.darker(0.12),
            Tone::Primary if lit => Color::WHITE,
            Tone::Primary | Tone::Chosen => livery.pale,
            Tone::Plain if pressed => livery.lift.darker(0.05),
            Tone::Plain if lit => livery.lift.lighter(0.08),
            Tone::Plain => livery.lift,
            Tone::Quiet if pressed => livery.deep,
            Tone::Quiet if lit => livery.pale.with_alpha(0.08),
            Tone::Danger if pressed => BAD.with_alpha(0.42),
            Tone::Danger if lit => BAD.with_alpha(0.28),
            Tone::Quiet | Tone::Danger => Color::NONE,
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

/// Width of a line of text as the interface draws it, for checks of what fits where.
#[cfg(test)]
pub fn measure(words: &str, size: f32) -> f32 {
    use ab_glyph::{Font as _, FontRef, PxScale, ScaleFont};
    let bytes = include_bytes!("../../assets/fonts/IBMPlexSansCondensed-SemiBold.ttf");
    let font = FontRef::try_from_slice(bytes).expect("a font");
    // `ab_glyph` measures a font by its height, and the engine by its em.
    let em = font.units_per_em().expect("an em");
    let scaled = font.as_scaled(PxScale::from(size * font.height_unscaled() / em));
    words
        .chars()
        .map(|letter| scaled.h_advance(font.glyph_id(letter)))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_weights_have_every_letter_in_use() {
        use ab_glyph::{Font as _, FontRef};
        let fonts: [&[u8]; 2] = [
            include_bytes!("../../assets/fonts/IBMPlexSansCondensed-Medium.ttf"),
            include_bytes!("../../assets/fonts/IBMPlexSansCondensed-SemiBold.ttf"),
        ];
        for bytes in fonts {
            let font = FontRef::try_from_slice(bytes).expect("a font");
            for letter in "áàâãéêíóôõúçÁÂÃÉÍÓÔÚÇ0123456789\u{2206}\u{2212}×°~%+/,.:_".chars()
            {
                assert_ne!(font.glyph_id(letter).0, 0, "{letter}");
            }
        }
    }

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
        let nations = Faction::ALL.map(Livery::of);
        for paint in nations.into_iter().chain([Livery::house()]) {
            for ground in [paint.field, paint.lift, paint.deep] {
                for ink in [paint.pale, paint.soft] {
                    assert!(contrast(ink, ground) >= 4.5, "{ink:?} on {ground:?}");
                }
            }
            assert!(contrast(INK, paint.pale) >= 7.0, "{paint:?}");
            assert!(contrast(paint.mark, paint.lift) >= 4.5, "{paint:?}");
        }
        for ink in [TEXT, DIM, GOOD, WARN, BAD, FRIEND, FOE] {
            assert!(contrast(ink, PLATE.with_alpha(1.0)) >= 4.5, "{ink:?}");
        }
        assert!(contrast(INK, WARN) >= 4.5 && contrast(TEXT, HARM) >= 4.5);
    }

    #[test]
    fn the_console_can_be_read_in_front_of_a_planet() {
        // Lit cloud and sand are the brightest things that stay behind it for long.
        let planet = Color::linear_rgb(0.35, 0.35, 0.35);
        for paint in Faction::ALL.map(Livery::of) {
            let seen = LinearRgba::from(planet).mix(&paint.field.to_linear(), GLASS);
            for (ink, least) in [(TEXT, 4.5), (paint.soft, 3.0)] {
                let found = contrast(ink, seen.into());
                assert!(found >= least, "{ink:?}: {found:.1}");
            }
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
