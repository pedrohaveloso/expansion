//! Campaign screens: sector map, signals and ports. The rules live in `crate::campaign`.

use super::game::{Game, Mode, Plan, Screen, Setup, launch, step_battle};
use super::menu::{Page, page_title, small};
use super::ui::{BAD, DIM, Fonts, GOOD, LINE, PANEL, TEXT, Tone, WARN, clickable, ink};
use crate::campaign::{
    Campaign, FILE, HUNTED, MAX_SQUADRON, Phase, REFIT_PRICE, SECTORS, SIGNALS, ShipRecord, Stop,
};
use crate::sim::Verdict;
use crate::sim::ship::Health;
use crate::sim::spec::{Faction, spec};
use crate::store;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};
use std::time::{SystemTime, UNIX_EPOCH};

/// The campaign under way, if any.
#[derive(Resource, Default)]
pub struct Journey(pub Option<Campaign>);

impl Journey {
    fn store(&self) {
        let result = match &self.0 {
            Some(campaign) => store::save(FILE, campaign),
            None => store::forget(FILE),
        };
        if let Err(error) = result {
            warn!("campaign not saved: {error}");
        }
    }
}

pub struct CampaignPlugin;

impl Plugin for CampaignPlugin {
    fn build(&self, app: &mut App) {
        let mut saved = store::load::<Campaign>(FILE).filter(Campaign::is_usable);
        if let Some(campaign) = &mut saved {
            campaign.resume();
        }
        app.insert_resource(Journey(saved)).add_systems(
            Update,
            bring_home
                .after(step_battle)
                .run_if(in_state(Screen::Battle)),
        );
    }
}

/// Books a finished campaign battle as soon as its report opens.
fn bring_home(game: Res<Game>, mut journey: ResMut<Journey>, mut done: Local<bool>) {
    if !game.reported {
        *done = false;
        return;
    }
    if *done || game.mode != Mode::Campaign || game.battle.is_replica() {
        return;
    }
    *done = true;
    if let Some(campaign) = &mut journey.0 {
        campaign.absorb(&game.battle, game.verdict == Some(Verdict::Won(0)));
        journey.store();
    }
}

fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(gap),
        ..default()
    }
}

fn card(width: f32) -> impl Bundle {
    (
        Node {
            width: px(width),
            padding: UiRect::axes(px(16), px(12)),
            border: UiRect::all(px(1)),
            ..column(6.0)
        },
        BackgroundColor(PANEL),
        BorderColor::all(LINE),
    )
}

/// Changes the campaign, saves it and redraws the page.
fn act(change: impl Fn(&mut Campaign) + Send + Sync + 'static) -> impl Bundle {
    observe(
        move |_: On<Activate>, mut journey: ResMut<Journey>, mut page: ResMut<Page>| {
            if let Some(campaign) = &mut journey.0 {
                change(campaign);
            }
            journey.store();
            page.set_changed();
        },
    )
}

pub fn spawn_page(page: &mut ChildSpawnerCommands, f: &Fonts, journey: &Journey) {
    let Some(campaign) = &journey.0 else {
        spawn_intro(page, f);
        return;
    };
    match campaign.phase {
        Phase::Won | Phase::Lost => spawn_epilogue(page, f, campaign),
        Phase::Map | Phase::Docked | Phase::Fighting => spawn_journey(page, f, campaign),
    }
}

fn spawn_intro(page: &mut ChildSpawnerCommands, f: &Fonts) {
    page_title(page, f, "Campanha");
    for line in [
        "Sua frota se dispersou longe de casa. Restaram duas naves, pouca munição e uma patrulha atrás de vocês.",
        "Atravesse quatro setores. Dano, munição e gente perdida continuam com você de uma batalha para outra.",
        "Entre as batalhas, escolha o caminho: carga para capturar, comboios para salvar, portos para reparar.",
    ] {
        page.spawn(f.paragraph(line, 16.0, TEXT));
    }
    page.spawn(f.text("Qual bandeira você defende?", 14.0, DIM));
    for (hardness, label) in [(0u8, "Tranquila"), (1, "Normal"), (2, "Implacável")] {
        page.spawn(Node {
            column_gap: px(10),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Node {
                    width: px(110),
                    ..default()
                },
                children![f.bold(label, 15.0, TEXT)],
            ));
            for faction in Faction::ALL {
                row.spawn((
                    clickable(Tone::Plain, small(210.0)),
                    children![f.bold(faction.name(), 14.0, TEXT)],
                    observe(
                        move |_: On<Activate>,
                              mut journey: ResMut<Journey>,
                              mut page: ResMut<Page>| {
                            let seed = SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .map_or(1, |now| now.as_nanos() as u64);
                            journey.0 = Some(Campaign::new(faction, hardness, seed));
                            journey.store();
                            page.set_changed();
                        },
                    ),
                ));
            }
        });
    }
}

fn spawn_epilogue(page: &mut ChildSpawnerCommands, f: &Fonts, campaign: &Campaign) {
    let won = campaign.phase == Phase::Won;
    page_title(page, f, if won { "Em casa" } else { "Fim da viagem" });
    let line = if won {
        format!(
            "A esquadra cruzou {SECTORS} setores e {} batalhas. {} naves chegaram ao porto.",
            campaign.battles,
            campaign.squadron.len()
        )
    } else {
        format!(
            "A última nave se perdeu no setor {}, depois de {} batalhas.",
            campaign.sector, campaign.battles
        )
    };
    page.spawn(f.text(&line, 17.0, TEXT));
    if !campaign.fallen.is_empty() {
        let names = campaign.fallen.join(", ");
        page.spawn(f.text(&format!("Não voltaram: {names}."), 15.0, DIM));
    }
    page.spawn((
        clickable(Tone::Primary, small(260.0)),
        children![f.bold("Nova campanha", 15.0, ink(Tone::Primary))],
        observe(
            |_: On<Activate>, mut journey: ResMut<Journey>, mut page: ResMut<Page>| {
                journey.0 = None;
                journey.store();
                page.set_changed();
            },
        ),
    ));
}

fn spawn_journey(page: &mut ChildSpawnerCommands, f: &Fonts, campaign: &Campaign) {
    page_title(page, f, &format!("Setor {} de {SECTORS}", campaign.sector));
    let hunted = campaign.pursuit >= HUNTED;
    page.spawn(Node {
        column_gap: px(28),
        ..default()
    })
    .with_children(|row| {
        row.spawn(f.bold(&format!("Suprimentos: {}", campaign.supplies), 17.0, WARN));
        let chase = campaign.pursuit.min(HUNTED);
        row.spawn(f.bold(
            &format!("Perseguição: {chase} de {HUNTED}"),
            17.0,
            if hunted { BAD } else { TEXT },
        ));
    });
    page.spawn(Node {
        column_gap: px(22),
        align_items: AlignItems::FlexStart,
        ..default()
    })
    .with_children(|row| {
        row.spawn(column(12.0)).with_children(|left| {
            spawn_map(left, f, campaign);
            left.spawn(card(860.0)).with_children(|news| {
                if campaign.news.is_empty() {
                    news.spawn(f.text("Nada a relatar.", 14.0, DIM));
                }
                for line in &campaign.news {
                    news.spawn(f.paragraph(line, 14.0, TEXT));
                }
            });
            if campaign.phase == Phase::Docked {
                spawn_stop(left, f, campaign);
            }
        });
        row.spawn(column(10.0)).with_children(|right| {
            for (index, ship) in campaign.squadron.iter().enumerate() {
                spawn_ship(right, f, campaign, index, ship);
            }
        });
    });
}

const MAP: Vec2 = Vec2::new(860.0, 330.0);
const DOT: Vec2 = Vec2::new(136.0, 46.0);

fn spawn_map(parent: &mut ChildSpawnerCommands, f: &Fonts, campaign: &Campaign) {
    let last = campaign
        .nodes
        .iter()
        .map(|node| node.column)
        .max()
        .unwrap_or(1)
        .max(1);
    let place = |index: usize| {
        let node = &campaign.nodes[index];
        let room = MAP - DOT - Vec2::new(24.0, 24.0);
        Vec2::new(
            12.0 + room.x * node.column as f32 / last as f32,
            12.0 + room.y * node.height,
        ) + DOT / 2.0
    };
    let open = campaign.reachable();
    parent
        .spawn((
            Node {
                width: px(MAP.x),
                height: px(MAP.y),
                border: UiRect::all(px(1)),
                ..default()
            },
            BackgroundColor(PANEL),
            BorderColor::all(LINE),
        ))
        .with_children(|map| {
            for (index, node) in campaign.nodes.iter().enumerate() {
                for &next in &node.next {
                    let (from, to) = (place(index), place(next));
                    let ahead = campaign.at == Some(index) && open.contains(&next);
                    spawn_line(map, from, to, if ahead { WARN } else { LINE });
                }
            }
            for (index, node) in campaign.nodes.iter().enumerate() {
                let at = place(index) - DOT / 2.0;
                let slot = Node {
                    position_type: PositionType::Absolute,
                    left: px(at.x),
                    top: px(at.y),
                    width: px(DOT.x),
                    height: px(DOT.y),
                    ..default()
                };
                let here = campaign.at == Some(index);
                if open.contains(&index) {
                    map.spawn((
                        clickable(Tone::Primary, slot),
                        children![f.bold(node.stop.name(), 13.0, ink(Tone::Primary))],
                        act(move |campaign| campaign.travel(index)),
                    ));
                } else {
                    let color = if here { WARN } else { LINE };
                    map.spawn((
                        Node {
                            border: UiRect::all(px(if here { 2.0 } else { 1.0 })),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..slot
                        },
                        BackgroundColor(Color::srgb(0.02, 0.03, 0.045)),
                        BorderColor::all(color),
                        children![f.text(node.stop.name(), 13.0, if here { TEXT } else { DIM })],
                    ));
                }
            }
        });
}

fn spawn_line(map: &mut ChildSpawnerCommands, from: Vec2, to: Vec2, color: Color) {
    let along = to - from;
    let middle = from.midpoint(to);
    let length = along.length();
    map.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(middle.x - length / 2.0),
            top: px(middle.y - 1.0),
            width: px(length),
            height: px(2),
            ..default()
        },
        UiTransform::from_rotation(Rot2::radians(along.y.atan2(along.x))),
        BackgroundColor(color),
    ));
}

/// What can be done at the current stop.
fn spawn_stop(parent: &mut ChildSpawnerCommands, f: &Fonts, campaign: &Campaign) {
    let Some(stop) = campaign.stop() else {
        return;
    };
    parent.spawn(card(860.0)).with_children(|panel| {
        panel.spawn(f.bold(stop.name(), 18.0, TEXT));
        if let (Stop::Signal, Some(signal)) = (stop, campaign.signal) {
            panel.spawn(f.paragraph(SIGNALS[signal].text, 15.0, TEXT));
            panel
                .spawn(Node {
                    column_gap: px(10),
                    ..default()
                })
                .with_children(|row| {
                    for (index, choice) in SIGNALS[signal].choices.iter().enumerate() {
                        row.spawn((
                            clickable(Tone::Plain, small(300.0)),
                            children![f.bold(choice.label, 14.0, TEXT)],
                            act(move |campaign| campaign.answer(index)),
                        ));
                    }
                });
            return;
        }
        panel.spawn(f.text(stop.about(), 15.0, TEXT));
        if stop.is_battle() {
            panel.spawn((
                clickable(Tone::Primary, small(260.0)),
                children![f.bold("Entrar em combate", 15.0, ink(Tone::Primary))],
                observe(engage),
            ));
            return;
        }
        spawn_port(panel, f, campaign);
    });
}

fn engage(
    _: On<Activate>,
    commands: Commands,
    setup: Res<Setup>,
    mut journey: ResMut<Journey>,
    next: ResMut<NextState<Screen>>,
) {
    let before = journey.0.clone();
    if journey.0.as_mut().and_then(Campaign::battle).is_none() {
        return;
    }
    // Saved as fighting, so closing the game does not undo the encounter.
    journey.store();
    let plan = Plan {
        campaign: before,
        ..Plan::new(Mode::Campaign, &setup)
    };
    launch(commands, &plan, false, next);
}

fn spawn_port(panel: &mut ChildSpawnerCommands, f: &Fonts, campaign: &Campaign) {
    if let Some(class) = campaign.market.ship {
        let price = Campaign::ship_price(class);
        let room = campaign.squadron.len() < MAX_SQUADRON;
        let offer = spec(class);
        let label = format!(
            "Contratar {} ({}): {price}",
            offer.name,
            offer.role.to_lowercase()
        );
        offer_button(
            panel,
            f,
            &label,
            room && campaign.supplies >= price,
            Campaign::buy_ship,
        );
    }
    let flagship = &campaign.squadron[0];
    for refit in &campaign.market.refits {
        if flagship.refits.contains(refit) {
            continue;
        }
        let refit = *refit;
        let label = format!(
            "{} na capitânia ({}): {REFIT_PRICE}",
            refit.name(),
            refit.effect()
        );
        offer_button(
            panel,
            f,
            &label,
            campaign.supplies >= REFIT_PRICE,
            move |campaign| {
                campaign.buy_refit(0, refit);
            },
        );
    }
    panel.spawn((
        clickable(Tone::Primary, small(260.0)),
        children![f.bold("Seguir viagem", 15.0, ink(Tone::Primary))],
        act(Campaign::leave),
    ));
}

/// Line that can be bought, or a dimmed one when it cannot.
fn offer_button(
    parent: &mut ChildSpawnerCommands,
    f: &Fonts,
    label: &str,
    available: bool,
    buy: impl Fn(&mut Campaign) + Send + Sync + 'static,
) {
    let node = Node {
        padding: UiRect::axes(px(12), px(7)),
        align_self: AlignSelf::FlexStart,
        ..default()
    };
    if available {
        parent.spawn((
            clickable(Tone::Plain, node),
            children![f.text(label, 14.0, TEXT)],
            act(buy),
        ));
    } else {
        parent.spawn((
            Node {
                border: UiRect::all(px(1)),
                ..node
            },
            BorderColor::all(LINE.with_alpha(0.12)),
            children![f.text(label, 14.0, DIM.with_alpha(0.55))],
        ));
    }
}

fn spawn_ship(
    parent: &mut ChildSpawnerCommands,
    f: &Fonts,
    campaign: &Campaign,
    index: usize,
    ship: &ShipRecord,
) {
    let layout = ship.spec();
    let in_port = campaign.phase == Phase::Docked && campaign.stop() == Some(Stop::Port);
    parent.spawn(card(500.0)).with_children(|sheet| {
        let role = if index == 0 { "capitânia, " } else { "" };
        let title = format!("{} ({role}{})", ship.name, layout.name);
        sheet.spawn(f.bold(&title, 15.0, TEXT));
        let condition = ship.condition();
        let tint = match condition {
            c if c > 0.85 => GOOD,
            c if c > 0.55 => WARN,
            _ => BAD,
        };
        let crew = format!(
            "Estado {:.0}%     {} aptos, {} feridos, {} mortos     Experiência +{:.0}%",
            condition * 100.0,
            ship.count(Health::Fit),
            ship.count(Health::Wounded),
            ship.count(Health::Dead),
            (ship.drill() - 1.0) * 100.0
        );
        sheet.spawn(f.text(&crew, 13.0, tint));
        let stores = format!(
            "Railgun {} de {}     Torpedos {} de {}     Iscas {} de {}",
            ship.slugs,
            layout.rail_slugs,
            ship.torpedoes,
            layout.torpedoes,
            ship.decoys,
            layout.decoys
        );
        sheet.spawn(f.text(&stores, 13.0, DIM));
        let broken: Vec<String> = ship
            .worst_modules()
            .into_iter()
            .take(3)
            .map(|(kind, integrity)| {
                format!("{} {:.0}%", kind.name().to_lowercase(), integrity * 100.0)
            })
            .collect();
        if !broken.is_empty() {
            sheet.spawn(f.text(&format!("Avarias: {}", broken.join(", ")), 13.0, WARN));
        }
        if !ship.refits.is_empty() {
            let names: Vec<_> = ship
                .refits
                .iter()
                .map(|refit| refit.name().to_lowercase())
                .collect();
            sheet.spawn(f.text(&format!("Reformas: {}", names.join(", ")), 13.0, DIM));
        }
        sheet
            .spawn(Node {
                column_gap: px(8),
                ..default()
            })
            .with_children(|row| {
                if in_port {
                    let services: [(&str, u32, fn(&mut Campaign, usize)); 3] = [
                        ("Reparar", ship.repair_cost(), Campaign::repair),
                        ("Rearmar", ship.rearm_cost(), Campaign::rearm),
                        ("Recrutar", ship.recruit_cost(), Campaign::recruit),
                    ];
                    for (name, price, service) in services {
                        if price > 0 {
                            let label = format!("{name}: {price}");
                            let afford = campaign.supplies >= price;
                            offer_button(row, f, &label, afford, move |campaign| {
                                service(campaign, index);
                            });
                        }
                    }
                }
                if index > 0 && campaign.phase != Phase::Fighting {
                    offer_button(row, f, "Assumir comando", true, move |campaign| {
                        campaign.promote(index);
                    });
                }
            });
    });
}
