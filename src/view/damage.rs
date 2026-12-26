//! Damage control: the plan of our own ship on the side of the screen, and the board that
//! shows it large, with the name of every part, who is working on it and how far they got.
//! A click on the board tells the engineers where to go first.

use super::chart::Chart;
use super::game::{Game, Screen, step_battle};
use super::glyphs::{Glyph, of_module};
use super::ui::{
    BAD, DIM, FRIEND, GOOD, INK, PLATE, SIDE_INNER, Style, TEXT, TRACK, Tone, WARN, clickable,
    column, row, set_text,
};
use crate::sim::ship::{Health, ModuleState, RepairFocus, Ship};
use crate::sim::spec::{HullVolume, Role};
use bevy::math::DVec3;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};

/// Plan on the side of the screen, and the one on the board.
pub const SMALL: Vec2 = Vec2::new(SIDE_INNER, 126.0);
const LARGE: Vec2 = Vec2::new(1130.0, 430.0);
/// Broken parts listed under the plan, in two columns.
const JOBS: usize = 10;
/// Workers drawn on each line.
const HANDS: usize = 4;

#[derive(Resource, Default)]
pub struct Board {
    pub open: bool,
    /// Parts on the list, line by line.
    listed: Vec<usize>,
}

#[derive(Component)]
struct BoardRoot;

#[derive(Component)]
struct ModuleBox(usize);

/// Pictogram on a part, painted against whatever fills it.
#[derive(Component)]
struct ModuleInk(usize);

/// How whole a part of the large plan is.
#[derive(Component)]
struct ModuleBar(usize);

/// Somebody aboard, where they are.
#[derive(Component)]
struct CrewMark {
    member: usize,
    sheet: Vec2,
    size: f32,
}

#[derive(Component)]
struct CrewFigure(usize);

#[derive(Component)]
struct Job(usize);

#[derive(Component)]
struct JobMark(usize);

#[derive(Component)]
struct JobBar(usize);

#[derive(Component)]
struct JobHand(usize, usize);

#[derive(Component)]
enum Words {
    /// What the part under the pointer is, or what to do with the board.
    Hint,
    JobName(usize),
    JobShare(usize),
    /// First job under way, on the side of the screen.
    Working,
}

#[derive(Component)]
struct FocusButton(RepairFocus);

#[derive(Component)]
struct FocusInk(RepairFocus);

pub struct DamagePlugin;

impl Plugin for DamagePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Board>()
            .add_systems(OnEnter(Screen::Battle), close)
            .add_systems(
                Update,
                (
                    toggle,
                    list_jobs,
                    paint_plan,
                    move_crew,
                    paint_jobs,
                    paint_focus,
                    write_words,
                )
                    .chain()
                    .after(step_battle)
                    .run_if(in_state(Screen::Battle)),
            );
    }
}

fn close(mut board: ResMut<Board>) {
    *board = Board::default();
}

fn toggle(
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<Game>,
    mut chart: ResMut<Chart>,
    mut board: ResMut<Board>,
    mut root: Single<&mut Visibility, With<BoardRoot>>,
) {
    let blocked = game.hold.menu || game.reported || game.is_out();
    if keys.just_pressed(KeyCode::KeyN) && !blocked {
        board.open = !board.open;
        if chart.open {
            chart.close(&mut game.hold);
        }
    } else if blocked || chart.open {
        board.open = false;
    }
    root.set_if_neq(if board.open {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
}

/// How a ship is drawn from above on a sheet.
struct Plan {
    /// Pixels per metre.
    scale: f32,
    /// What falls on the middle of the sheet, in metres along the ship and across it.
    middle: Vec2,
    sheet: Vec2,
}

/// How much of the height shows as width.
const LEAN: f32 = 0.55;

/// Along the ship and across it. A little of the height keeps dorsal and ventral parts apart.
fn flat(point: Vec3) -> Vec2 {
    Vec2::new(-point.z, point.x - point.y * LEAN)
}

impl Plan {
    /// Fits everything there is, radiators included.
    fn of(ship: &Ship, sheet: Vec2) -> Self {
        let hull = ship.spec.hull.iter().map(|volume| volume.shape);
        let modules = ship.spec.modules.iter().map(|module| module.shape);
        let (mut low, mut high) = (Vec2::INFINITY, Vec2::NEG_INFINITY);
        for shape in hull.chain(modules) {
            let (at, half) = (flat(shape.center.as_vec3()), shape.half.as_vec3().zx());
            (low, high) = (low.min(at - half), high.max(at + half));
        }
        // Both sides get the same room, so the keel stays in the middle.
        let beam = low.y.abs().max(high.y.abs());
        (low.y, high.y) = (-beam, beam);
        Self {
            scale: ((sheet - 4.0) / (high - low)).min_element(),
            middle: low.midpoint(high),
            sheet,
        }
    }

    fn at(&self, point: DVec3) -> Vec2 {
        (flat(point.as_vec3()) - self.middle) * self.scale + self.sheet / 2.0
    }
}

fn block(at: Vec2, size: Vec2) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(at.x),
        top: px(at.y),
        width: px(size.x),
        height: px(size.y),
        ..default()
    }
}

/// Hull, parts and people. On the board every part has its pictogram and can be clicked.
pub fn spawn_plan(parent: &mut ChildSpawnerCommands, f: &Style, me: &Ship, sheet: Vec2) {
    let large = sheet == LARGE;
    let plan = Plan::of(me, sheet);
    let scale = plan.scale;
    parent
        .spawn(Node {
            width: px(sheet.x),
            height: px(sheet.y),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|page| {
            for volume in &me.spec.hull {
                let half = volume.shape.half.as_vec3() * scale;
                let at = plan.at(volume.shape.center) - Vec2::new(half.z, half.x);
                page.spawn((
                    block(at, Vec2::new(half.z, half.x) * 2.0),
                    BackgroundColor(Color::srgba(
                        0.72,
                        0.80,
                        0.90,
                        if large { 0.10 } else { 0.16 },
                    )),
                ));
            }
            for tube in me.spec.passages.tubes() {
                let half = tube.half.as_vec3() * scale;
                let half = Vec2::new(half.z, half.x + half.y * LEAN).max(Vec2::splat(2.0));
                page.spawn((
                    block(plan.at(tube.center) - half, half * 2.0),
                    BackgroundColor(Color::srgba(0.72, 0.80, 0.90, 0.22)),
                ));
            }
            for index in 0..me.spec.modules.len() {
                spawn_pylon(page, me, &plan, index);
            }
            // Small parts sit on top of large ones, so they can be seen and clicked.
            let mut order: Vec<usize> = (0..me.spec.modules.len()).collect();
            let area = |index: usize| {
                let half = me.spec.modules[index].shape.half;
                half.x * half.z
            };
            order.sort_by(|a, b| area(*b).total_cmp(&area(*a)));
            for index in order {
                spawn_module(page, f, me, &plan, index);
            }
            for (member, person) in me.spec.crew.iter().enumerate() {
                let engineer = person.role == Role::Engineer;
                let size = match (large, engineer) {
                    (true, true) => 20.0,
                    (true, false) => 6.0,
                    (false, _) => 4.0,
                };
                let at = plan.at(person.position) - size / 2.0;
                let mark = CrewMark {
                    member,
                    sheet,
                    size,
                };
                let node = Node {
                    border_radius: BorderRadius::MAX,
                    ..block(at, Vec2::splat(size))
                };
                if large && engineer {
                    page.spawn((
                        mark,
                        ImageNode::new(f.glyph_image(Glyph::Crew)),
                        node,
                        ZIndex(3),
                        Pickable::IGNORE,
                    ));
                } else {
                    page.spawn((
                        mark,
                        node,
                        BackgroundColor(TEXT),
                        ZIndex(2),
                        Pickable::IGNORE,
                    ));
                }
            }
        });
}

/// Arm between the hull and a part that hangs outside it, so nothing seems to float.
fn spawn_pylon(page: &mut ChildSpawnerCommands, me: &Ship, plan: &Plan, index: usize) {
    let shape = me.spec.modules[index].shape;
    let (at, reach) = (
        plan.at(shape.center),
        shape.half.as_vec3().zx() * plan.scale,
    );
    let hold = |volume: &HullVolume| {
        let half = volume.shape.half.as_vec3().zx() * plan.scale;
        let middle = plan.at(volume.shape.center);
        at.clamp(middle - half, middle + half)
    };
    let gap = |point: &Vec2| ((at - *point).abs() - reach).max(Vec2::ZERO);
    // A part belongs to what is ahead or behind it before what is beside it.
    let bond = |point: &Vec2| (gap(point) * Vec2::new(1.0, 2.5)).length();
    let nearest = me
        .spec
        .hull
        .iter()
        .map(hold)
        .min_by(|a, b| bond(a).total_cmp(&bond(b)));
    let Some(root) = nearest.filter(|root| gap(root).max_element() > 0.5) else {
        return;
    };
    let thick = (plan.scale * 1.2).clamp(2.0, 8.0);
    let edge = root.clamp(at - reach, at + reach);
    let corner = Vec2::new(root.x, edge.y);
    for (from, to) in [(edge, corner), (corner, root)] {
        if from.distance(to) < 0.5 {
            continue;
        }
        let low = from.min(to) - thick / 2.0;
        page.spawn((
            block(low, (from - to).abs() + thick),
            BackgroundColor(Color::srgba(0.72, 0.80, 0.90, 0.22)),
        ));
    }
}

fn spawn_module(page: &mut ChildSpawnerCommands, f: &Style, me: &Ship, plan: &Plan, index: usize) {
    let large = plan.sheet == LARGE;
    let module = &me.spec.modules[index];
    let least = if large { 9.0 } else { 2.0 };
    let half = (module.shape.half.as_vec3() * plan.scale).max(Vec3::splat(least));
    let size = Vec2::new(half.z, half.x) * 2.0;
    let at = plan.at(module.shape.center) - size / 2.0;
    let narrow = size.min_element();
    let icon = if large {
        (narrow * 0.6).clamp(13.0, 34.0)
    } else {
        (narrow * 0.86).min(14.0)
    };
    let mut part = page.spawn((
        ModuleBox(index),
        Node {
            border: UiRect::all(px(if large { 2.0 } else { 1.0 })),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..block(at, size)
        },
        BorderColor::all(GOOD),
        BackgroundColor(Color::NONE),
    ));
    part.with_children(|part| {
        if icon >= 10.0 {
            part.spawn((
                f.glyph(of_module(module.kind), icon, TEXT),
                ModuleInk(index),
                Pickable::IGNORE,
            ));
        }
        let words = module.kind.name();
        if large && size.x > words.chars().count() as f32 * 7.0 + 8.0 && size.y > icon + 26.0 {
            part.spawn((f.bold(words, 14.0, TEXT), Pickable::IGNORE));
        }
        if large {
            part.spawn((
                ModuleBar(index),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    bottom: px(0),
                    height: px(5),
                    width: percent(0),
                    ..default()
                },
                BackgroundColor(FRIEND),
                Pickable::IGNORE,
            ));
        }
    });
    if large {
        part.insert((
            Button,
            Hovered::default(),
            observe(move |_: On<Activate>, mut game: ResMut<Game>| ask_for(&mut game, index)),
        ));
    }
}

/// Sends the engineers to a part first, or lets them choose again.
fn ask_for(game: &mut Game, module: usize) {
    let player = game.player.0;
    let ship = &mut game.battle.ships[player];
    let again = ship.controls.repair_first == Some(module);
    ship.controls.repair_first = (!again).then_some(module);
}

/// What the side of the screen says about the people aboard and their work.
pub fn spawn_crew(column: &mut ChildSpawnerCommands, f: &Style, me: &Ship) {
    column
        .spawn(Node {
            width: px(SMALL.x),
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(3),
            row_gap: px(3),
            ..default()
        })
        .with_children(|people| {
            for index in 0..me.spec.crew.len() {
                people.spawn((f.glyph(Glyph::Crew, 14.0, TEXT), CrewFigure(index)));
            }
        });
    column.spawn(row(8.0)).with_children(|line| {
        line.spawn(f.key("N"));
        line.spawn(f.glyph(Glyph::Wrench, 15.0, DIM));
        line.spawn((f.text("", 15.0, TEXT), Words::Working));
    });
}

const FOCUSES: [(RepairFocus, &str); 4] = [
    (RepairFocus::Balanced, "O mais urgente"),
    (RepairFocus::Mobility, "Motor e manobra"),
    (RepairFocus::Weapons, "Armas e sensores"),
    (RepairFocus::Survival, "Reator e tripulação"),
];

pub fn spawn_board(root: &mut ChildSpawnerCommands, f: &Style, me: &Ship) {
    root.spawn((
        BoardRoot,
        Visibility::Hidden,
        GlobalZIndex(6),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|center| {
        center
            .spawn((
                Node {
                    padding: UiRect::axes(px(34), px(26)),
                    ..column(16.0)
                },
                BackgroundColor(PLATE.with_alpha(0.97)),
            ))
            .with_children(|board| {
                board
                    .spawn(Node {
                        width: px(LARGE.x),
                        justify_content: JustifyContent::SpaceBetween,
                        ..row(20.0)
                    })
                    .with_children(|head| {
                        head.spawn(row(14.0)).with_children(|name| {
                            name.spawn(f.glyph(Glyph::Wrench, 30.0, f.livery.stripe));
                            name.spawn(f.title("Avarias", 38.0, TEXT));
                        });
                        head.spawn(row(16.0)).with_children(|legend| {
                            for (state, word) in [
                                (ModuleState::Working, "funciona"),
                                (ModuleState::Damaged, "danificado"),
                                (ModuleState::Critical, "crítico"),
                                (ModuleState::Destroyed, "perdido"),
                            ] {
                                legend.spawn(row(6.0)).with_children(|pair| {
                                    let color = state_color(state);
                                    pair.spawn((
                                        Node {
                                            width: px(14),
                                            height: px(14),
                                            border: UiRect::all(px(2)),
                                            ..default()
                                        },
                                        BorderColor::all(color),
                                        BackgroundColor(color.with_alpha(0.45)),
                                    ));
                                    pair.spawn(f.text(word, 16.0, DIM));
                                });
                            }
                            legend.spawn(f.key("N"));
                        });
                    });
                spawn_plan(board, f, me, LARGE);
                board
                    .spawn(Node {
                        width: px(LARGE.x),
                        height: px(44),
                        justify_content: JustifyContent::SpaceBetween,
                        ..row(20.0)
                    })
                    .with_children(|line| {
                        line.spawn((f.bold("", 20.0, TEXT), Words::Hint));
                        line.spawn(row(2.0)).with_children(|choices| {
                            for (focus, name) in FOCUSES {
                                choices
                                    .spawn((
                                        FocusButton(focus),
                                        clickable(
                                            Tone::Plain,
                                            Node {
                                                height: px(42),
                                                padding: UiRect::horizontal(px(14)),
                                                ..default()
                                            },
                                        ),
                                        observe(move |_: On<Activate>, mut game: ResMut<Game>| {
                                            let player = game.player.0;
                                            let controls = &mut game.battle.ships[player].controls;
                                            controls.repair_focus = focus;
                                            controls.repair_first = None;
                                        }),
                                    ))
                                    .with_child((f.bold(name, 18.0, TEXT), FocusInk(focus)));
                            }
                        });
                    });
                board
                    .spawn(Node {
                        width: px(LARGE.x),
                        height: px((JOBS / 2) as f32 * 40.0),
                        flex_direction: FlexDirection::Column,
                        flex_wrap: FlexWrap::Wrap,
                        align_content: AlignContent::SpaceBetween,
                        ..default()
                    })
                    .with_children(|list| {
                        for line in 0..JOBS {
                            spawn_job(list, f, line);
                        }
                    });
            });
    });
}

fn spawn_job(list: &mut ChildSpawnerCommands, f: &Style, line: usize) {
    list.spawn((
        Job(line),
        Button,
        Hovered::default(),
        Node {
            width: px((LARGE.x - 16.0) / 2.0),
            height: px(36),
            margin: UiRect::bottom(px(4)),
            padding: UiRect::horizontal(px(12)),
            ..row(12.0)
        },
        BackgroundColor(TRACK),
        Visibility::Hidden,
        observe(
            move |_: On<Activate>, board: Res<Board>, mut game: ResMut<Game>| {
                if let Some(module) = board.listed.get(line) {
                    ask_for(&mut game, *module);
                }
            },
        ),
    ))
    .with_children(|job| {
        job.spawn((f.glyph(Glyph::Wrench, 20.0, TEXT), JobMark(line)));
        job.spawn((
            Node {
                width: px(170),
                ..default()
            },
            children![(f.bold("", 18.0, TEXT), Words::JobName(line))],
        ));
        job.spawn((
            Node {
                width: px(160),
                height: px(10),
                ..default()
            },
            BackgroundColor(TRACK),
            children![(
                JobBar(line),
                Node {
                    height: percent(100),
                    width: percent(0),
                    ..default()
                },
                BackgroundColor(GOOD),
            )],
        ));
        job.spawn((
            Node {
                width: px(50),
                ..default()
            },
            children![(f.bold("", 17.0, TEXT), Words::JobShare(line))],
        ));
        for hand in 0..HANDS {
            job.spawn((f.glyph(Glyph::Crew, 17.0, TEXT), JobHand(line, hand)));
        }
    });
}

pub fn state_color(state: ModuleState) -> Color {
    match state {
        ModuleState::Working => GOOD,
        ModuleState::Damaged => WARN,
        ModuleState::Critical => BAD,
        ModuleState::Destroyed => Color::srgb(0.34, 0.10, 0.08),
    }
}

/// Parts worth a line: where people are going, then what is broken, the worst first.
fn worklist(me: &Ship) -> Vec<usize> {
    let works = me.works();
    let busy = |index: usize| works.iter().any(|work| work.module == index);
    let mut list: Vec<usize> = (0..me.modules.len())
        .filter(|&index| {
            let module = &me.modules[index];
            busy(index) || module.fire > 0.0 || module.state() != ModuleState::Working
        })
        .collect();
    list.sort_by(|&a, &b| {
        let key = |index: usize| {
            (
                me.controls.repair_first != Some(index),
                !busy(index),
                !me.is_repairable(index),
            )
        };
        let whole = |index: usize| me.modules[index].integrity;
        key(a)
            .cmp(&key(b))
            .then(whole(a).total_cmp(&whole(b)))
            .then(a.cmp(&b))
    });
    list
}

fn list_jobs(game: Res<Game>, mut board: ResMut<Board>) {
    board.listed = worklist(game.me());
}

fn paint_plan(
    time: Res<Time>,
    game: Res<Game>,
    mut boxes: Query<(
        &ModuleBox,
        Option<&Hovered>,
        &mut BorderColor,
        &mut BackgroundColor,
    )>,
    mut inks: Query<(&ModuleInk, &mut ImageNode)>,
    mut bars: Query<(&ModuleBar, &mut Node)>,
) {
    let me = game.me();
    let blink = (time.elapsed_secs() * 9.0).sin() * 0.5 + 0.5;
    let state = |index: usize| {
        if me.destroyed {
            ModuleState::Destroyed
        } else {
            me.modules[index].state()
        }
    };
    for (part, hovered, mut border, mut fill) in &mut boxes {
        let module = &me.modules[part.0];
        let color = state_color(state(part.0));
        let asked = me.controls.repair_first == Some(part.0);
        let under = hovered.is_some_and(Hovered::get);
        border.set_if_neq(BorderColor::all(if asked || under {
            TEXT
        } else {
            color.with_alpha(0.9)
        }));
        let paint = if module.fire > 0.0 {
            Color::srgba(1.0, 0.45, 0.1, 0.35 + 0.5 * blink)
        } else {
            let alpha = if state(part.0) == ModuleState::Working {
                0.10
            } else {
                0.45
            };
            color.with_alpha(alpha + if under { 0.2 } else { 0.0 })
        };
        fill.set_if_neq(BackgroundColor(paint));
    }
    for (ink, mut image) in &mut inks {
        let tint = match state(ink.0) {
            ModuleState::Working => TEXT.with_alpha(0.62),
            ModuleState::Damaged | ModuleState::Critical => TEXT,
            ModuleState::Destroyed => BAD,
        };
        if image.color != tint {
            image.color = tint;
        }
    }
    for (bar, mut node) in &mut bars {
        // Whole parts have nothing to tell.
        let whole = me.modules[bar.0].integrity;
        let width = percent(if whole < 0.995 {
            whole as f32 * 100.0
        } else {
            0.0
        });
        if node.width != width {
            node.width = width;
        }
    }
}

fn move_crew(
    game: Res<Game>,
    mut marks: Query<(
        &CrewMark,
        &mut Node,
        Option<&mut ImageNode>,
        &mut BackgroundColor,
    )>,
    mut figures: Query<(&CrewFigure, &mut ImageNode), Without<CrewMark>>,
) {
    let me = game.me();
    let plans = [SMALL, LARGE].map(|sheet| Plan::of(me, sheet));
    let health = |index: usize| match me.crew[index].health {
        Health::Fit => TEXT,
        Health::Wounded => WARN,
        Health::Dead => BAD,
    };
    for (mark, mut node, image, mut fill) in &mut marks {
        let member = &me.crew[mark.member];
        let plan = &plans[usize::from(mark.sheet == LARGE)];
        // People at the same job stand side by side.
        let aside = (mark.member % 3) as f32 - 1.0;
        let at = plan.at(member.position) - mark.size / 2.0 + Vec2::X * aside * mark.size * 0.35;
        if node.left != px(at.x) || node.top != px(at.y) {
            (node.left, node.top) = (px(at.x), px(at.y));
        }
        let tint = if member.role == Role::Engineer && member.health == Health::Fit {
            FRIEND
        } else {
            health(mark.member)
        };
        if let Some(mut image) = image {
            if image.color != tint {
                image.color = tint;
            }
        } else {
            fill.set_if_neq(BackgroundColor(tint));
        }
    }
    for (figure, mut image) in &mut figures {
        let tint = health(figure.0);
        if image.color != tint {
            image.color = tint;
        }
    }
}

fn paint_jobs(
    game: Res<Game>,
    board: Res<Board>,
    style: Res<Style>,
    mut jobs: Query<(&Job, &Hovered, &mut Visibility, &mut BackgroundColor), Without<JobBar>>,
    mut marks: Query<(&JobMark, &mut ImageNode), Without<JobHand>>,
    mut bars: Query<(&JobBar, &mut Node, &mut BackgroundColor), Without<Job>>,
    mut hands: Query<(&JobHand, &mut ImageNode, &mut Visibility), (Without<JobMark>, Without<Job>)>,
) {
    if !board.open {
        return;
    }
    let me = game.me();
    let works = me.works();
    for (job, hovered, mut visibility, mut fill) in &mut jobs {
        let module = board.listed.get(job.0);
        visibility.set_if_neq(if module.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        let asked = module.is_some() && me.controls.repair_first == module.copied();
        let paint = match (asked, hovered.get()) {
            (true, _) => FRIEND.with_alpha(0.30),
            (false, true) => TEXT.with_alpha(0.20),
            (false, false) => TEXT.with_alpha(0.06),
        };
        fill.set_if_neq(BackgroundColor(paint));
    }
    for (mark, mut image) in &mut marks {
        if let Some(&module) = board.listed.get(mark.0) {
            let glyph = if me.modules[module].fire > 0.0 {
                Glyph::Fire
            } else {
                of_module(me.modules[module].kind)
            };
            let (picture, tint) = (style.glyph_image(glyph), job_color(me, module));
            if image.image != picture || image.color != tint {
                (image.image, image.color) = (picture, tint);
            }
        }
    }
    for (bar, mut node, mut fill) in &mut bars {
        if let Some(&module) = board.listed.get(bar.0) {
            let width = percent(me.modules[module].integrity as f32 * 100.0);
            if node.width != width {
                node.width = width;
            }
            fill.set_if_neq(BackgroundColor(job_color(me, module)));
        }
    }
    for (hand, mut image, mut visibility) in &mut hands {
        let work = board
            .listed
            .get(hand.0)
            .and_then(|module| works.iter().find(|work| work.module == *module));
        // Solid for whoever is there, faint for whoever is on the way.
        let tint = work.and_then(|work| match hand.1 {
            at if at < work.present => Some(FRIEND),
            at if at < work.present + work.coming => Some(FRIEND.with_alpha(0.35)),
            _ => None,
        });
        visibility.set_if_neq(if tint.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some(tint) = tint
            && image.color != tint
        {
            image.color = tint;
        }
    }
}

/// Colour a part has on the list, where the dark red of a lost one would not be seen.
fn job_color(me: &Ship, module: usize) -> Color {
    match me.modules[module].state() {
        _ if me.modules[module].fire > 0.0 => Color::srgb(1.0, 0.55, 0.2),
        ModuleState::Working => GOOD,
        ModuleState::Damaged => WARN,
        ModuleState::Critical | ModuleState::Destroyed => BAD,
    }
}

fn paint_focus(
    game: Res<Game>,
    mut buttons: Query<(&FocusButton, &mut super::ui::Clickable)>,
    mut inks: Query<(&FocusInk, &mut TextColor)>,
) {
    let controls = &game.me().controls;
    let chosen =
        |focus: RepairFocus| controls.repair_first.is_none() && controls.repair_focus == focus;
    for (button, mut tone) in &mut buttons {
        let wanted = if chosen(button.0) {
            Tone::Chosen
        } else {
            Tone::Plain
        };
        if tone.0 != wanted {
            tone.0 = wanted;
        }
    }
    for (ink, mut color) in &mut inks {
        color.set_if_neq(TextColor(if chosen(ink.0) { INK } else { TEXT }));
    }
}

fn write_words(
    game: Res<Game>,
    board: Res<Board>,
    parts: Query<(&ModuleBox, &Hovered)>,
    mut texts: Query<(&Words, &mut Text)>,
) {
    let me = game.me();
    let name = |index: usize| me.modules[index].kind.name();
    let share = |index: usize| {
        let module = &me.modules[index];
        if module.integrity <= 0.0 && !me.is_repairable(index) {
            "perdido".to_string()
        } else {
            format!("{:.0}%", module.integrity * 100.0)
        }
    };
    for (words, mut text) in &mut texts {
        let content = match words {
            Words::Hint => {
                let under = parts.iter().find(|(_, hovered)| hovered.get());
                match (under, me.controls.repair_first) {
                    (Some((part, _)), _) => format!("{}: {}", name(part.0), share(part.0)),
                    (None, Some(first)) => format!("{} primeiro", name(first)),
                    (None, None) => "Clique no que deve ser consertado primeiro".into(),
                }
            }
            Words::JobName(line) => board
                .listed
                .get(*line)
                .map_or(String::new(), |&index| name(index).into()),
            Words::JobShare(line) => board
                .listed
                .get(*line)
                .map_or(String::new(), |&index| share(index)),
            Words::Working => {
                let works = me.works();
                match (works.first(), works.len()) {
                    (None, _) => "Nada a consertar".into(),
                    (Some(work), 1) => format!("{}: {}", name(work.module), share(work.module)),
                    (Some(work), count) => format!(
                        "{}: {} e mais {}",
                        name(work.module),
                        share(work.module),
                        count - 1
                    ),
                }
            }
        };
        set_text(&mut text, content);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::spec::ShipClass;
    use crate::view::game::{Mode, Setup};

    fn game(class: ShipClass) -> Game {
        let setup = Setup {
            player: class,
            ..default()
        };
        Game::new(setup.battle(5), Mode::Custom, crate::sim::ShipId(0), false)
    }

    #[test]
    fn every_part_of_every_ship_is_on_the_plan() {
        for class in ShipClass::ALL {
            let game = game(class);
            let me = game.me();
            for sheet in [SMALL, LARGE] {
                let plan = Plan::of(me, sheet);
                for module in &me.spec.modules {
                    let at = plan.at(module.shape.center);
                    let half = module.shape.half.as_vec3() * plan.scale;
                    let (low, high) = (at - half.zx(), at + half.zx());
                    assert!(
                        low.cmpge(Vec2::splat(-2.0)).all() && high.cmple(sheet + 2.0).all(),
                        "{class:?}: {:?} at {low}..{high} of {sheet}",
                        module.kind
                    );
                }
            }
        }
    }

    #[test]
    fn asking_twice_gives_the_choice_back_to_the_engineers() {
        let mut game = game(ShipClass::Adriatic);
        ask_for(&mut game, 3);
        assert_eq!(game.me().controls.repair_first, Some(3));
        ask_for(&mut game, 5);
        assert_eq!(game.me().controls.repair_first, Some(5));
        ask_for(&mut game, 5);
        assert_eq!(game.me().controls.repair_first, None);
    }

    #[test]
    fn what_was_asked_for_leads_the_list() {
        let mut game = game(ShipClass::Adriatic);
        assert_eq!(worklist(game.me()).len(), 0);
        let ship = &mut game.battle.ships[0];
        (ship.modules[2].integrity, ship.modules[4].integrity) = (0.5, 0.2);
        assert_eq!(worklist(ship), [4, 2]);
        ship.controls.repair_first = Some(2);
        assert_eq!(worklist(ship), [2, 4]);
    }
}
