//! Protection analysis: any ship seen through, and what a shot along the line under the
//! pointer would do to it. The numbers come from `sim::trial`, which is the battle itself.

use super::camera::MainCamera;
use super::chronicle::{damage_lines, outcome_words};
use super::game::Screen;
use super::ghost::{HologramAssets, Inside, health_at, seats, spawn_ghost};
use super::menu::{CONTENT, Page, group_title, page_title, spawn_sheet};
use super::sheet;
use super::ships::Shipyard;
use super::tree::{Browsing, Turntable};
use super::ui::{
    BAD, DIM, GOOD, Style, TEXT, TRACK, WARN, clickable, column, distance, row, set_text, tone_of,
};
use crate::sim::ShipId;
use crate::sim::arms::{Belt, Cannon, Method, Missile, Rail, Slug, Special};
use crate::sim::crew::Health;
use crate::sim::ship::Ship;
use crate::sim::spec::{Faction, ShipClass, ShipSpec, spec};
use crate::sim::trial::{Threat, Trial, shoot};
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};
use bevy::window::PrimaryWindow;
use std::sync::Arc;

/// Distances to choose from, in metres.
const RANGES: [f64; 4] = [1_000.0, 4_000.0, 8_000.0, 15_000.0];
/// Lines about what was hit, in two columns.
const LINES: usize = 8;

/// The gun on the stand, and the last shot tried with it.
#[derive(Resource)]
pub struct Stand {
    threat: Threat,
    range: f64,
    /// Class, gun and line of the last trial.
    asked: Option<(ShipClass, Threat, Ray3d)>,
    trial: Option<Trial>,
    /// Drawing of the class on display.
    target: Option<Arc<ShipSpec>>,
}

impl Default for Stand {
    fn default() -> Self {
        Self {
            threat: Threat::Rail(Rail::Florete, Slug::Dart),
            range: RANGES[1],
            asked: None,
            trial: None,
            target: None,
        }
    }
}

impl Stand {
    fn nation(&self) -> Faction {
        match self.threat {
            Threat::Rail(rail, _) => rail.spec().faction,
            Threat::Cannon(cannon, _) => cannon.spec().faction,
            Threat::Missile(missile) => missile.spec().faction,
            Threat::Special(special) => special.spec().faction,
        }
    }

    /// First gun of a nation.
    fn arm(&mut self, faction: Faction) {
        let rail = Rail::ALL.into_iter().find(|r| r.spec().faction == faction);
        if let Some(rail) = rail {
            self.threat = Threat::Rail(rail, Slug::Dart);
        }
    }
}

/// The see-through ship.
#[derive(Component)]
struct Ghost(ShipClass);

#[derive(Component, Clone, Copy)]
enum Reading {
    Outcome,
    Plate,
    Lost,
    Failing,
    Hurt,
    Line(usize),
}

/// Bar of a share of the shots.
#[derive(Component, Clone, Copy)]
enum Bar {
    Lost,
    Failing,
}

/// Lines of the path of the shot, thicker than the ones on the chart.
#[derive(Default, Reflect, GizmoConfigGroup)]
struct Path;

pub struct AnalysisPlugin;

impl Plugin for AnalysisPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Stand>()
            .init_gizmo_group::<Path>()
            .add_systems(Startup, |mut store: ResMut<GizmoConfigStore>| {
                let (config, _) = store.config_mut::<Path>();
                config.line.width = 4.0;
                config.depth_bias = -1.0;
            })
            .add_systems(
                Update,
                (show_ghost, take_aim, paint_parts, write_readings, draw_path)
                    .chain()
                    .after(super::menu::show_page)
                    .run_if(in_state(Screen::Menu)),
            );
    }
}

/// Whether the page shows the inside of the ship instead of the ship.
pub fn is_open(page: Page) -> bool {
    matches!(page, Page::Analysis(_))
}

pub fn spawn_page(page: &mut ChildSpawnerCommands, f: &Style, stand: &Stand) {
    page_title(page, f, "Análise de proteção");
    let nation = stand.nation();
    page.spawn(row(2.0)).with_children(|tabs| {
        for faction in Faction::ALL {
            let tone = tone_of(faction == nation);
            tabs.spawn((
                clickable(
                    tone,
                    Node {
                        height: px(52),
                        padding: UiRect::horizontal(px(14)),
                        column_gap: px(12),
                        ..default()
                    },
                ),
                change(move |stand| stand.arm(faction)),
            ))
            .with_children(|tab| {
                tab.spawn(f.flag(faction, 54.0));
                tab.spawn(f.bold(faction.name(), 20.0, f.ink(tone)));
            });
        }
    });
    spawn_guns(page, f, stand, nation);
    page.spawn(row(28.0)).with_children(|line| {
        spawn_rounds(line, f, stand);
        line.spawn(column(7.0)).with_children(|block| {
            group_title(block, f, "Distância");
            block.spawn(row(2.0)).with_children(|line| {
                for range in RANGES {
                    spawn_word(
                        line,
                        f,
                        &distance(range),
                        (stand.range - range).abs() < 1.0,
                        move |stand| stand.range = range,
                    );
                }
            });
        });
    });
    let words = stand.threat.flight(stand.range).map_or_else(
        || "O míssil corrige o rumo até o alvo".into(),
        |(spread, time)| {
            format!(
                "Chega em {} s, e a maioria dos tiros cai num círculo de {} em volta da mira",
                format!("{time:.1}").replace('.', ","),
                distance(spread.max(1.0) * 2.0)
            )
        },
    );
    page.spawn(f.text(&words, 18.0, f.livery.soft));
}

/// Changes the stand and draws the page again.
fn change(act: impl Fn(&mut Stand) + Send + Sync + 'static) -> impl Bundle {
    observe(
        move |_: On<Activate>, mut stand: ResMut<Stand>, mut page: ResMut<Page>| {
            act(&mut stand);
            page.set_changed();
        },
    )
}

fn spawn_word(
    line: &mut ChildSpawnerCommands,
    f: &Style,
    word: &str,
    chosen: bool,
    act: impl Fn(&mut Stand) + Send + Sync + 'static,
) {
    let tone = tone_of(chosen);
    line.spawn((
        clickable(
            tone,
            Node {
                height: px(44),
                padding: UiRect::horizontal(px(14)),
                ..default()
            },
        ),
        change(act),
    ))
    .with_child(f.bold(word, 19.0, f.ink(tone)));
}

/// Width of a gun: seven across the page.
const PICTURE: f32 = (CONTENT - 6.0 * 6.0) / 7.0 - 24.0;

/// Every gun of a nation that can be tried, by kind.
fn spawn_guns(page: &mut ChildSpawnerCommands, f: &Style, stand: &Stand, nation: Faction) {
    let mut shelf = |title: &str, guns: Vec<(Threat, (ImageNode, Node), f64)>| {
        page.spawn(column(7.0)).with_children(|block| {
            group_title(block, f, title);
            let line = Node {
                width: px(CONTENT),
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(6),
                ..row(6.0)
            };
            block.spawn(line).with_children(|line| {
                for (threat, picture, bite) in guns {
                    let chosen = same_gun(stand.threat, threat);
                    let tone = tone_of(chosen);
                    line.spawn((
                        clickable(
                            tone,
                            Node {
                                width: px(PICTURE + 24.0),
                                height: px(106),
                                flex_direction: FlexDirection::Column,
                                ..default()
                            },
                        ),
                        change(move |stand| stand.threat = threat),
                    ))
                    .with_children(|card| {
                        card.spawn(picture);
                        card.spawn(f.bold(threat.name(), 18.0, f.ink(tone)));
                        card.spawn(f.text(&format!("{bite:.0} mm"), 18.0, f.ink(tone)));
                    });
                }
            });
        });
    };
    let picture = PICTURE;
    let rails = Rail::ALL.into_iter().filter(|r| r.spec().faction == nation);
    shelf(
        "Railguns",
        rails
            .map(|rail| {
                let threat = Threat::Rail(rail, Slug::Dart);
                (threat, f.rail(rail, picture), rail.spec().penetration)
            })
            .collect(),
    );
    let missiles = Missile::ALL
        .into_iter()
        .filter(|m| m.spec().faction == nation);
    shelf(
        "Mísseis",
        missiles
            .map(|missile| {
                let threat = Threat::Missile(missile);
                (
                    threat,
                    f.missile(missile, picture),
                    missile.spec().penetration,
                )
            })
            .collect(),
    );
    let cannons = Cannon::ALL
        .into_iter()
        .filter(|c| c.spec().faction == nation)
        .map(|cannon| {
            let threat = Threat::Cannon(cannon, Belt::Mixed);
            (threat, f.cannon(cannon, picture), cannon.spec().penetration)
        });
    let heavy = Special::ALL
        .into_iter()
        .filter(|s| {
            let meant_for_hulls = matches!(s.spec().method, Method::Howitzer | Method::Coilgun);
            s.spec().faction == nation && meant_for_hulls
        })
        .map(|special| {
            let threat = Threat::Special(special);
            (
                threat,
                f.special(special, picture),
                special.spec().penetration,
            )
        });
    shelf("Canhões e armas especiais", cannons.chain(heavy).collect());
}

/// The same gun, whatever it is loaded with.
fn same_gun(a: Threat, b: Threat) -> bool {
    match (a, b) {
        (Threat::Rail(a, _), Threat::Rail(b, _)) => a == b,
        (Threat::Cannon(a, _), Threat::Cannon(b, _)) => a == b,
        (a, b) => a == b,
    }
}

/// What the gun is loaded with, when there is a choice.
fn spawn_rounds(line: &mut ChildSpawnerCommands, f: &Style, stand: &Stand) {
    let mut choices: Vec<(&str, Threat)> = Vec::new();
    match stand.threat {
        Threat::Rail(rail, _) => {
            choices.extend(Slug::ALL.map(|slug| (slug.spec().name, Threat::Rail(rail, slug))));
        }
        Threat::Cannon(cannon, _) => {
            let belts = Belt::ALL.map(|belt| (belt.spec().name, Threat::Cannon(cannon, belt)));
            choices.extend(belts);
        }
        Threat::Missile(_) | Threat::Special(_) => return,
    }
    line.spawn(column(7.0)).with_children(|block| {
        group_title(block, f, "Projétil");
        block.spawn(row(2.0)).with_children(|line| {
            for (name, threat) in choices {
                let chosen = stand.threat == threat;
                spawn_word(line, f, name, chosen, move |stand| stand.threat = threat);
            }
        });
    });
}

/// Readings under the ship.
pub fn spawn_results(root: &mut ChildSpawnerCommands, f: &Style, class: ShipClass) {
    spawn_sheet(root, f).with_children(|notes| {
        sheet::spawn_name(notes, f, class);
        notes.spawn((f.bold("", 24.0, TEXT), Reading::Outcome));
        notes.spawn((f.text("", 18.0, DIM), Reading::Plate));
        notes.spawn(row(24.0)).with_children(|line| {
            let cell = (sheet::WIDTH - 2.0 * 24.0) / 3.0;
            for (name, reading, bar) in [
                ("Destrói a nave", Reading::Lost, Some(Bar::Lost)),
                ("Reator em falha", Reading::Failing, Some(Bar::Failing)),
                ("Baixas", Reading::Hurt, None),
            ] {
                line.spawn(Node {
                    width: px(cell),
                    align_self: AlignSelf::FlexStart,
                    ..column(5.0)
                })
                .with_children(|block| {
                    block
                        .spawn(Node {
                            justify_content: JustifyContent::SpaceBetween,
                            ..row(0.0)
                        })
                        .with_children(|words| {
                            words.spawn(f.text(name, 18.0, DIM));
                            words.spawn((f.bold("", 20.0, TEXT), reading));
                        });
                    if let Some(bar) = bar {
                        block.spawn((
                            Node {
                                width: percent(100),
                                height: px(6),
                                ..default()
                            },
                            BackgroundColor(TRACK),
                            children![(
                                bar,
                                Node {
                                    width: percent(0),
                                    height: percent(100),
                                    ..default()
                                },
                                BackgroundColor(BAD),
                            )],
                        ));
                    }
                });
            }
        });
        notes
            .spawn(Node {
                width: px(sheet::WIDTH),
                height: px(LINES as f32 / 2.0 * 26.0),
                flex_direction: FlexDirection::Column,
                flex_wrap: FlexWrap::Wrap,
                align_content: AlignContent::SpaceBetween,
                ..default()
            })
            .with_children(|list| {
                for index in 0..LINES {
                    list.spawn((
                        Node {
                            width: percent(48),
                            height: px(26),
                            ..default()
                        },
                        children![(f.text("", 18.0, TEXT), Reading::Line(index))],
                    ));
                }
            });
    });
}

/// Puts the inside of the chosen ship on display while the page is open.
fn show_ghost(
    mut commands: Commands,
    page: Res<Page>,
    browsing: Res<Browsing>,
    yard: Res<Shipyard>,
    assets: Res<HologramAssets>,
    ghosts: Query<(Entity, &Ghost)>,
    mut stand: ResMut<Stand>,
) {
    let wanted = is_open(*page).then_some(browsing.0);
    let mut shown = false;
    for (entity, ghost) in &ghosts {
        if Some(ghost.0) == wanted {
            shown = true;
        } else {
            commands.entity(entity).despawn();
        }
    }
    let Some(class) = wanted.filter(|_| !shown) else {
        return;
    };
    let Some(entry) = yard.hull(spec(class)) else {
        return;
    };
    let target = Arc::new(spec(class).clone());
    let ship = Ship::new(ShipId(0), target.clone(), String::new(), 1, DVec3::ZERO);
    *stand = Stand {
        asked: None,
        trial: None,
        target: Some(target),
        ..*stand
    };
    commands
        .spawn((
            Ghost(class),
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(Screen::Menu),
        ))
        .with_children(|root| spawn_ghost(root, &assets, entry, &ship, 0));
}

/// Fires along the line under the pointer, once for each new line.
fn take_aim(
    page: Res<Page>,
    browsing: Res<Browsing>,
    table: Res<Turntable>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    scale: Res<UiScale>,
    options: Res<super::Options>,
    mut stand: ResMut<Stand>,
) {
    if !is_open(*page) || table.is_held() {
        return;
    }
    let (camera, view) = *camera;
    // A capture has no pointer: it aims at the middle of the ship.
    let middle = || camera.world_to_viewport(view, Vec3::ZERO).ok();
    let pointer = window
        .cursor_position()
        .filter(|at| at.x > super::tree::viewer(&scale));
    let pointer = pointer.or_else(|| options.is_capture().then(middle)?);
    let Some(ray) = pointer.and_then(|at| camera.viewport_to_world(view, at).ok()) else {
        return;
    };
    let question = (browsing.0, stand.threat, ray);
    if stand.asked == Some(question) {
        return;
    }
    let Some(target) = stand.target.clone() else {
        return;
    };
    stand.asked = Some(question);
    let (origin, dir) = (ray.origin.as_dvec3(), ray.direction.as_dvec3().normalize());
    // The last answer stays while the pointer is off the ship.
    if let Some(trial) = shoot(&target, stand.threat, origin, dir) {
        stand.trial = Some(trial);
    }
}

fn paint_parts(
    stand: Res<Stand>,
    assets: Res<HologramAssets>,
    ghosts: Query<&Children, With<Ghost>>,
    mut parts: Query<(&Inside, &mut MeshMaterial3d<super::world::GlowMaterial>)>,
) {
    let Some(trial) = stand.trial.as_ref().filter(|_| stand.is_changed()) else {
        return;
    };
    for child in ghosts.iter().flatten() {
        let Ok((part, mut material)) = parts.get_mut(*child) else {
            continue;
        };
        let wanted = match *part {
            Inside::Module(index) => assets.part(trial.ship.modules[index].state()),
            Inside::Person(squad, seat) => assets.person(health_at(&trial.ship.crew[squad], seat)),
        };
        if material.0 != wanted {
            material.0 = wanted;
        }
    }
}

fn write_readings(
    page: Res<Page>,
    stand: Res<Stand>,
    mut texts: Query<(&Reading, &mut Text, &mut TextColor)>,
    mut bars: Query<(&Bar, &mut Node)>,
) {
    if !is_open(*page) {
        return;
    }
    let trial = stand.trial.as_ref();
    let lines = trial.map_or(Vec::new(), |trial| damage_lines(&trial.ship, &trial.impact));
    let percent_of = |share: f64| format!("{:.0}%", share * 100.0);
    for (reading, mut text, mut color) in &mut texts {
        let (words, tint) = match (*reading, trial) {
            (Reading::Outcome, None) => ("Aponte para a nave".into(), TEXT),
            (_, None) => (String::new(), DIM),
            (Reading::Outcome, Some(trial)) => {
                let words = outcome_words(trial.impact.outcome);
                (format!("{} {words}", stand.threat.name()), TEXT)
            }
            (Reading::Plate, Some(trial)) => {
                let words =
                    trial
                        .plate
                        .map_or("Sem blindagem neste ponto".into(), |(plate, along)| {
                            format!(
                                "Blindagem de {plate:.0} mm, que neste ângulo vale {along:.0} mm"
                            )
                        });
                (words, DIM)
            }
            (Reading::Lost, Some(trial)) => (percent_of(trial.odds.lost), ink(trial.odds.lost)),
            (Reading::Failing, Some(trial)) => {
                (percent_of(trial.odds.failing), ink(trial.odds.failing))
            }
            (Reading::Hurt, Some(trial)) => {
                let aboard = trial.ship.spec.complement();
                let hurt = format!("{:.1}", trial.odds.hurt).replace('.', ",");
                let share = trial.odds.hurt / f64::from(aboard);
                (
                    format!("{hurt} de {}", sheet::thousands(f64::from(aboard))),
                    ink(share),
                )
            }
            (Reading::Line(index), Some(_)) => {
                let rest = lines.len().saturating_sub(LINES);
                match lines.get(index) {
                    Some(_) if index + 1 == LINES && rest > 0 => {
                        (format!("e mais {}", rest + 1), DIM)
                    }
                    Some((words, tint)) => (words.clone(), *tint),
                    None => (String::new(), DIM),
                }
            }
        };
        set_text(&mut text, words);
        color.set_if_neq(TextColor(tint));
    }
    for (bar, mut node) in &mut bars {
        let share = trial.map_or(0.0, |trial| match bar {
            Bar::Lost => trial.odds.lost,
            Bar::Failing => trial.odds.failing,
        });
        let width = percent((share * 100.0) as f32);
        if node.width != width {
            node.width = width;
        }
    }
}

fn ink(share: f64) -> Color {
    match share {
        share if share < 0.05 => GOOD,
        share if share < 0.35 => WARN,
        _ => BAD,
    }
}

fn draw_path(page: Res<Page>, stand: Res<Stand>, mut gizmos: Gizmos<Path>) {
    let Some(trial) = stand.trial.as_ref().filter(|_| is_open(*page)) else {
        return;
    };
    let impact = &trial.impact;
    let (entry, dir) = (impact.entry.as_vec3(), impact.dir.as_vec3());
    let length = trial.ship.spec.length as f32;
    let end = impact.exit.map_or(impact.path_end.as_vec3(), |exit| {
        exit.as_vec3() + dir * length * 0.12
    });
    let hot = Color::linear_rgb(4.0, 3.4, 2.4);
    gizmos.line(entry - dir * length * 0.3, entry, hot);
    gizmos.line(entry, end, hot);
    for (from, to) in impact.spall.iter().take(90) {
        let ember = Color::linear_rgba(1.5, 0.62, 0.18, 0.7);
        gizmos.line(from.as_vec3(), to.as_vec3(), ember);
    }
    if let Some((spread, _)) = stand.threat.flight(stand.range) {
        let facing = Quat::from_rotation_arc(Vec3::Z, dir);
        let ring = Isometry3d::new(entry - dir * 0.5, facing);
        gizmos
            .circle(ring, (spread as f32).max(1.0), TEXT.with_alpha(0.55))
            .resolution(64);
    }
    for (index, squad) in trial.ship.crew.iter().enumerate() {
        for (seat, place) in seats(&trial.ship.spec, index).enumerate() {
            if health_at(squad, seat) == Health::Dead {
                gizmos.sphere(Isometry3d::from_translation(place), length / 90.0, BAD);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::ui::measure;

    #[test]
    fn every_gun_fits_its_place() {
        let rails = Rail::ALL.map(|rail| rail.spec().name);
        let missiles = Missile::ALL.map(|missile| missile.spec().name);
        let cannons = Cannon::ALL.map(|cannon| cannon.spec().name);
        let specials = Special::ALL.map(|special| special.spec().name);
        let names = [&rails[..], &missiles, &cannons, &specials].concat();
        for name in names {
            let wide = measure(name, 18.0);
            assert!(wide <= PICTURE + 24.0, "{name} is {wide:.0} wide");
        }
    }
}
