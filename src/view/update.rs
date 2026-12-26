//! The curtain over the menu while a new version arrives. Nobody plays behind it.

use super::Options;
use super::game::Screen;
use super::ui::{DIM, Fonts, LINE, PANEL, TEXT, Tone, WARN, clickable, ink, set_text};
use crate::update::{Fault, Stage, Updater, is_wanted};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};

#[derive(Resource)]
struct Delivery(Updater);

#[derive(Component)]
struct Curtain;

#[derive(Component)]
enum Reading {
    Headline,
    Detail,
    Bar,
}

/// Present only after something went wrong.
#[derive(Component)]
struct WayOut;

pub struct UpdatePlugin;

impl Plugin for UpdatePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, ask).add_systems(
            Update,
            (raise_curtain, read_out, restart)
                .chain()
                .run_if(in_state(Screen::Menu).and_then(resource_exists::<Delivery>)),
        );
    }
}

fn ask(mut commands: Commands, options: Res<Options>) {
    let rehearsing = options.demo || options.tour;
    if is_wanted() && !rehearsing {
        commands.insert_resource(Delivery(Updater::start()));
    }
}

/// Title and explanation of a stage worth interrupting the player for.
fn words(stage: Stage) -> Option<(String, String)> {
    let megabytes = |bytes: u64| bytes as f64 / 1e6;
    match stage {
        Stage::Checking | Stage::Settled => None,
        Stage::Downloading {
            version,
            done,
            total,
        } => Some((
            format!("Baixando a versão {version}"),
            format!("{:.0} de {:.0} MB", megabytes(done), megabytes(total)),
        )),
        Stage::Installing => Some((
            "Instalando".into(),
            "O jogo abre de novo sozinho em instantes.".into(),
        )),
        Stage::Installed(version) => Some((
            format!("Versão {version} instalada"),
            "Abrindo de novo. Se nada acontecer, feche e abra o jogo.".into(),
        )),
        Stage::Failed(fault) => Some((
            "Não deu para atualizar".into(),
            match fault {
                Fault::Interrupted => "A conexão caiu durante o download.",
                Fault::Tampered => "O arquivo chegou com defeito e foi descartado.",
                Fault::ReadOnly => {
                    "O jogo não consegue gravar na pasta em que está. Mova-o para outra, \
                     como a Área de Trabalho, e abra de novo."
                }
            }
            .into(),
        )),
    }
}

fn raise_curtain(
    mut commands: Commands,
    delivery: Res<Delivery>,
    fonts: Res<Fonts>,
    curtains: Query<Entity, With<Curtain>>,
    exits: Query<(), With<WayOut>>,
) {
    let stage = delivery.0.stage();
    let failed = matches!(stage, Stage::Failed(_));
    let wanted = words(stage).is_some();
    if wanted != curtains.is_empty() && (!wanted || failed != exits.is_empty()) {
        return;
    }
    for curtain in &curtains {
        commands.entity(curtain).despawn();
    }
    if !wanted {
        return;
    }
    let f = &*fonts;
    commands
        .spawn((
            Curtain,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.004, 0.007, 0.012, 0.92)),
            GlobalZIndex(50),
        ))
        .with_children(|screen| {
            screen
                .spawn(Node {
                    width: px(520),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(14),
                    ..default()
                })
                .with_children(|page| {
                    page.spawn((f.bold("", 30.0, TEXT), Reading::Headline));
                    if failed {
                        page.spawn((f.paragraph("", 15.0, DIM), Reading::Detail));
                        page.spawn((
                            WayOut,
                            Node {
                                column_gap: px(10),
                                ..default()
                            },
                        ))
                        .with_children(|line| spawn_ways_out(line, f));
                    } else {
                        page.spawn((
                            Node {
                                width: percent(100),
                                height: px(10),
                                border: UiRect::all(px(1)),
                                ..default()
                            },
                            BorderColor::all(LINE),
                            BackgroundColor(PANEL),
                            children![(
                                Node {
                                    width: percent(0),
                                    height: percent(100),
                                    ..default()
                                },
                                BackgroundColor(WARN),
                                Reading::Bar,
                            )],
                        ));
                        page.spawn((f.text("", 15.0, DIM), Reading::Detail));
                    }
                });
        });
}

fn spawn_ways_out(line: &mut ChildSpawnerCommands, f: &Fonts) {
    let node = || Node {
        height: px(42),
        padding: UiRect::horizontal(px(20)),
        ..default()
    };
    line.spawn((
        clickable(Tone::Primary, node()),
        children![f.bold("Tentar de novo", 15.0, ink(Tone::Primary))],
        observe(|_: On<Activate>, mut commands: Commands| {
            commands.insert_resource(Delivery(Updater::start()));
        }),
    ));
    line.spawn((
        clickable(Tone::Plain, node()),
        children![f.bold("Jogar nesta versão", 15.0, TEXT)],
        observe(
            |_: On<Activate>, mut commands: Commands, curtains: Query<Entity, With<Curtain>>| {
                commands.remove_resource::<Delivery>();
                for curtain in &curtains {
                    commands.entity(curtain).despawn();
                }
            },
        ),
    ));
}

fn read_out(
    delivery: Res<Delivery>,
    mut readings: Query<(&Reading, Option<&mut Text>, &mut Node)>,
) {
    let stage = delivery.0.stage();
    let Some((headline, detail)) = words(stage) else {
        return;
    };
    let filled = match stage {
        Stage::Downloading { done, total, .. } => done as f32 / total.max(1) as f32,
        _ => 1.0,
    };
    for (reading, text, mut node) in &mut readings {
        match (reading, text) {
            (Reading::Headline, Some(mut text)) => set_text(&mut text, headline.clone()),
            (Reading::Detail, Some(mut text)) => set_text(&mut text, detail.clone()),
            (Reading::Bar, _) => node.width = percent(filled * 100.0),
            _ => {}
        }
    }
}

fn restart(delivery: Res<Delivery>, mut tried: Local<bool>, mut exit: MessageWriter<AppExit>) {
    if let Stage::Installed(version) = delivery.0.stage()
        && !std::mem::replace(&mut *tried, true)
        && delivery.0.restart(version).is_ok()
    {
        exit.write(AppExit::Success);
    }
}
