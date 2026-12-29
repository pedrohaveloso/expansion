//! Campaign screens: sector map, signals and ports. The rules live in `crate::campaign`.

use super::game::{Game, Mode, Plan, Screen, Setup, launch, step_battle};
use super::glyphs::{Glyph, of_module, of_refit, of_stop};
use super::menu::{CONTENT, Page, page_title};
use super::munitions::Bench;
use super::portraits::close_up;
use super::sheet::thousands;
use super::ui::{BAD, GOOD, Style, Tone, WARN, clickable, column, meter, row, tone_of};
use crate::boarding::Haul;
use crate::campaign::{
    Campaign, FILE, HUNTED, MAX_SQUADRON, Phase, REFIT_PRICE, SECTORS, SIGNALS, ShipRecord, Stop,
};
use crate::sim::Verdict;
use crate::sim::crew::{Health, Post};
use crate::sim::spec::{Faction, ShipClass, spec};
use crate::store;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};
use std::time::{SystemTime, UNIX_EPOCH};

/// The campaign under way, if any.
#[derive(Resource, Default)]
pub struct Journey(pub Option<Campaign>);

impl Journey {
    pub fn store(&self) {
        let result = match &self.0 {
            Some(campaign) => store::save(FILE, campaign),
            None => store::forget(FILE),
        };
        if let Err(error) = result {
            warn!("campaign not saved: {error}");
        }
    }
}

/// How hard the next voyage will be, before it starts.
#[derive(Resource)]
pub struct Opening {
    hardness: u8,
}

pub struct CampaignPlugin;

impl Plugin for CampaignPlugin {
    fn build(&self, app: &mut App) {
        let mut saved = store::load_if(FILE, Campaign::is_usable);
        if let Some(campaign) = &mut saved {
            campaign.resume();
        }
        app.insert_resource(Opening { hardness: 1 })
            .insert_resource(Journey(saved))
            .add_systems(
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
    if *done || game.mode != Mode::Campaign || game.battle.is_replica() || game.replay {
        return;
    }
    *done = true;
    settle(&game, &mut journey);
}

/// What a finished battle leaves for the rest of the voyage.
pub fn settle(game: &Game, journey: &mut Journey) {
    if let Some(campaign) = &mut journey.0 {
        campaign.absorb(&game.battle, game.verdict == Some(Verdict::Won(0)));
        journey.store();
    }
}

/// Sheet over the stars, under the map.
fn card(f: &Style, width: Val) -> impl Bundle + use<> {
    (
        Node {
            width,
            padding: UiRect::axes(px(20), px(16)),
            align_items: AlignItems::FlexStart,
            ..column(12.0)
        },
        f.plate(),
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

pub fn spawn_page(
    page: &mut ChildSpawnerCommands,
    f: &Style,
    journey: &Journey,
    opening: &Opening,
) {
    let Some(campaign) = &journey.0 else {
        spawn_intro(page, f, opening);
        return;
    };
    match campaign.phase {
        Phase::Won | Phase::Lost => spawn_epilogue(page, f, campaign),
        Phase::Map | Phase::Docked | Phase::Fighting => spawn_squadron(page, f, campaign),
    }
}

fn spawn_intro(page: &mut ChildSpawnerCommands, f: &Style, opening: &Opening) {
    let hardness = opening.hardness;
    page_title(page, f, "Campanha");
    page.spawn((
        Node {
            width: px(840),
            ..default()
        },
        children![f.paragraph(
            "Leve duas naves por quatro setores com uma patrulha atrás. Avarias, munição gasta e \
             baixas seguem com você.",
            22.0,
            f.livery.pale,
        )],
    ));
    page.spawn(row(2.0)).with_children(|line| {
        for (level, label) in [(0u8, "Tranquila"), (1, "Normal"), (2, "Implacável")] {
            let tone = tone_of(level == hardness);
            line.spawn((
                clickable(
                    tone,
                    Node {
                        height: px(46),
                        padding: UiRect::horizontal(px(22)),
                        ..default()
                    },
                ),
                children![f.bold(label, 21.0, f.ink(tone))],
                observe(
                    move |_: On<Activate>, mut opening: ResMut<Opening>, mut page: ResMut<Page>| {
                        opening.hardness = level;
                        page.set_changed();
                    },
                ),
            ));
        }
    });
    // Choosing a flag is what starts the voyage.
    page.spawn(Node {
        margin: UiRect::top(px(10)),
        ..row(6.0)
    })
    .with_children(|line| {
        for faction in Faction::ALL {
            line.spawn((
                clickable(
                    Tone::Plain,
                    Node {
                        width: px((CONTENT - 2.0 * 6.0) / 3.0),
                        height: px(300),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(px(16)),
                        row_gap: px(26),
                        ..default()
                    },
                ),
                children![
                    f.flag(faction, 258.0),
                    f.bold(faction.name(), 26.0, f.livery.pale)
                ],
                observe(
                    move |_: On<Activate>, mut journey: ResMut<Journey>, mut page: ResMut<Page>| {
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

fn spawn_epilogue(page: &mut ChildSpawnerCommands, f: &Style, campaign: &Campaign) {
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
    page.spawn(row(18.0)).with_children(|words| {
        let glyph = if won { Glyph::Home } else { Glyph::Skull };
        words.spawn(f.glyph(glyph, 54.0, f.livery.mark));
        words.spawn((
            Node {
                width: px(760),
                ..default()
            },
            children![f.paragraph(&line, 23.0, f.livery.pale)],
        ));
    });
    if !campaign.fallen.is_empty() {
        let names = campaign.fallen.join(", ");
        page.spawn((
            Node {
                width: px(840),
                ..default()
            },
            children![f.paragraph(&format!("Não voltaram: {names}."), 19.0, f.livery.soft)],
        ));
    }
    page.spawn((
        f.action(Tone::Primary, None, "Nova campanha", None),
        observe(
            |_: On<Activate>, mut journey: ResMut<Journey>, mut page: ResMut<Page>| {
                journey.0 = None;
                journey.store();
                page.set_changed();
            },
        ),
    ));
}

/// Width of the sheet with the squadron while a voyage is under way.
pub const PANEL: f32 = 760.0;
/// Inside its margins.
const SQUADRON: f32 = PANEL - 2.0 * 30.0;

/// How the voyage stands and the ships in it. The map takes the rest of the screen.
fn spawn_squadron(page: &mut ChildSpawnerCommands, f: &Style, campaign: &Campaign) {
    page_title(page, f, &format!("Setor {} de {SECTORS}", campaign.sector));
    page.spawn(Node {
        width: px(SQUADRON),
        justify_content: JustifyContent::SpaceBetween,
        ..row(0.0)
    })
    .with_children(|state| {
        state.spawn(row(9.0)).with_children(|stock| {
            stock.spawn(f.glyph(Glyph::Crate, 26.0, f.livery.mark));
            stock.spawn(f.bold(&campaign.supplies.to_string(), 30.0, f.livery.pale));
            stock.spawn(f.text("suprimentos", 19.0, f.livery.soft));
        });
        state.spawn(row(5.0)).with_children(|chase| {
            let hunted = campaign.pursuit >= HUNTED;
            let tint = if hunted { BAD } else { WARN };
            let word = if hunted {
                "a patrulha nos alcançou"
            } else {
                "patrulha atrás"
            };
            chase.spawn((
                Node {
                    margin: UiRect::right(px(6)),
                    ..default()
                },
                children![f.text(word, 19.0, if hunted { BAD } else { f.livery.soft })],
            ));
            for step in 0..HUNTED {
                let fill = if step < campaign.pursuit {
                    tint
                } else {
                    f.livery.deep
                };
                chase.spawn((
                    Node {
                        width: px(18),
                        height: px(22),
                        ..default()
                    },
                    BackgroundColor(fill),
                ));
            }
        });
    });
    page.spawn(column(8.0)).with_children(|list| {
        for (index, ship) in campaign.squadron.iter().enumerate() {
            spawn_ship(list, f, campaign, index, ship);
        }
    });
}

/// The map over the stars, with what happened and what can be done here under it.
pub fn spawn_voyage(root: &mut ChildSpawnerCommands, f: &Style, campaign: &Campaign) {
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(PANEL),
            right: px(0),
            height: percent(100),
            padding: UiRect::all(px(20)),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..column(14.0)
        },
        Pickable::IGNORE,
    ))
    .with_children(|side| {
        spawn_map(side, f, campaign);
        side.spawn(column(8.0)).with_children(|notes| {
            if !campaign.news.is_empty() {
                notes.spawn(card(f, px(MAP.x))).with_children(|news| {
                    for line in &campaign.news {
                        news.spawn(f.paragraph(line, 20.0, f.livery.pale));
                    }
                });
            }
            if !campaign.hulks.is_empty() {
                spawn_hulks(notes, f, campaign);
            }
            if campaign.phase == Phase::Docked {
                spawn_stop(notes, f, campaign);
            }
        });
    });
}

/// Whether a voyage is under way: the page then needs the room the ship normally takes.
pub fn is_under_way(journey: &Journey) -> bool {
    let phase = journey.0.as_ref().map(|campaign| campaign.phase);
    phase.is_some_and(|phase| !matches!(phase, Phase::Won | Phase::Lost))
}

const MAP: Vec2 = Vec2::new(1096.0, 430.0);
const DOT: Vec2 = Vec2::new(154.0, 74.0);

fn spawn_map(parent: &mut ChildSpawnerCommands, f: &Style, campaign: &Campaign) {
    let last = campaign
        .nodes
        .iter()
        .map(|node| node.column)
        .max()
        .unwrap_or(1)
        .max(1);
    let place = |index: usize| {
        let node = &campaign.nodes[index];
        let room = MAP - DOT - Vec2::new(36.0, 36.0);
        Vec2::new(
            18.0 + room.x * node.column as f32 / last as f32,
            18.0 + room.y * node.height,
        ) + DOT / 2.0
    };
    let open = campaign.reachable();
    let paint = &f.livery;
    parent
        .spawn((Node {
            width: px(MAP.x),
            height: px(MAP.y),
            ..default()
        },))
        .with_children(|map| {
            for (index, node) in campaign.nodes.iter().enumerate() {
                for &next in &node.next {
                    let ahead = campaign.at == Some(index) && open.contains(&next);
                    let color = if ahead {
                        paint.pale
                    } else {
                        paint.pale.with_alpha(0.28)
                    };
                    spawn_line(map, place(index), place(next), color);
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
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    row_gap: px(3),
                    ..default()
                };
                let here = campaign.at == Some(index);
                let reachable = open.contains(&index);
                let ink = if reachable {
                    f.ink(Tone::Primary)
                } else if here {
                    paint.pale
                } else {
                    paint.soft
                };
                let mut stop = if reachable {
                    map.spawn((
                        clickable(Tone::Primary, slot),
                        act(move |campaign| campaign.travel(index)),
                    ))
                } else {
                    let fill = if here { paint.lift } else { paint.field };
                    let mut stop = map.spawn((slot, BackgroundColor(fill)));
                    if here {
                        // Where the squadron is, apart from where it can go.
                        stop.insert(Outline::new(px(2), px(0), paint.pale));
                    }
                    stop
                };
                stop.with_children(|stop| {
                    stop.spawn(f.glyph(of_stop(node.stop), 30.0, ink));
                    stop.spawn(f.bold(node.stop.name(), 18.0, ink));
                });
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

/// Enemies left adrift: who is still aboard, and the odds of each thing a party could go for.
fn spawn_hulks(parent: &mut ChildSpawnerCommands, f: &Style, campaign: &Campaign) {
    let paint = &f.livery;
    let (party, drill) = campaign.party();
    parent.spawn(card(f, px(MAP.x))).with_children(|panel| {
        panel.spawn(row(14.0)).with_children(|head| {
            head.spawn(f.glyph(Glyph::Craft, 34.0, paint.mark));
            head.spawn(f.bold("Abordar uma nave à deriva", 26.0, paint.pale));
            head.spawn(f.glyph(Glyph::Crew, 20.0, paint.soft));
            head.spawn(f.bold(&format!("{party} dos nossos"), 20.0, paint.soft));
        });
        for (index, hulk) in campaign.hulks.iter().enumerate() {
            panel.spawn(row(14.0)).with_children(|line| {
                line.spawn(close_up(f, hulk.class, 150.0));
                line.spawn(Node {
                    width: px(250),
                    ..column(0.0)
                })
                .with_children(|words| {
                    words.spawn(f.bold(&hulk.name, 21.0, paint.pale));
                    words.spawn(row(6.0)).with_children(|aboard| {
                        aboard.spawn(f.text(spec(hulk.class).name, 18.0, paint.soft));
                        aboard.spawn(f.glyph(Glyph::Crew, 16.0, paint.soft));
                        aboard.spawn(f.bold(&hulk.defenders.to_string(), 18.0, paint.soft));
                        aboard.spawn(f.text(hulk.danger(party), 18.0, paint.soft));
                    });
                });
                for haul in Haul::ALL {
                    let able = party > 0 && campaign.may_take(hulk, haul);
                    let chance = hulk.chance(haul, party, drill) * 100.0;
                    let node = Node {
                        width: px(186),
                        height: px(52),
                        padding: UiRect::horizontal(px(14)),
                        justify_content: JustifyContent::SpaceBetween,
                        ..row(8.0)
                    };
                    let mut button = if able {
                        line.spawn((
                            clickable(Tone::Plain, node),
                            act(move |campaign| campaign.board_hulk(index, haul)),
                        ))
                    } else {
                        line.spawn((node, BackgroundColor(paint.field.with_alpha(0.4))))
                    };
                    button.with_children(|words| {
                        let ink = if able { paint.pale } else { paint.soft };
                        words.spawn(f.bold(haul.name(), 20.0, ink));
                        if able {
                            words.spawn(f.bold(&format!("{chance:.0}%"), 20.0, paint.mark));
                        }
                    });
                }
            });
        }
    });
}

/// What can be done at the current stop.
fn spawn_stop(parent: &mut ChildSpawnerCommands, f: &Style, campaign: &Campaign) {
    let Some(stop) = campaign.stop() else {
        return;
    };
    let pale = f.livery.pale;
    parent.spawn(card(f, px(MAP.x))).with_children(|panel| {
        panel.spawn(row(14.0)).with_children(|head| {
            head.spawn(f.glyph(of_stop(stop), 34.0, f.livery.mark));
            head.spawn(f.bold(stop.name(), 30.0, pale));
        });
        if let (Stop::Signal, Some(signal)) = (stop, campaign.signal) {
            panel.spawn(f.paragraph(SIGNALS[signal].text, 20.0, pale));
            panel.spawn(row(10.0)).with_children(|line| {
                for (index, choice) in SIGNALS[signal].choices.iter().enumerate() {
                    line.spawn((
                        clickable(
                            Tone::Plain,
                            Node {
                                height: px(52),
                                padding: UiRect::horizontal(px(22)),
                                ..default()
                            },
                        ),
                        children![f.bold(choice.label, 21.0, pale)],
                        act(move |campaign| campaign.answer(index)),
                    ));
                }
            });
            return;
        }
        if stop.is_battle() {
            panel.spawn(f.text(stop.about(), 20.0, pale));
            panel.spawn((
                f.action(
                    Tone::Primary,
                    Some(Glyph::Operations),
                    "Entrar em combate",
                    None,
                ),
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

fn spawn_port(panel: &mut ChildSpawnerCommands, f: &Style, campaign: &Campaign) {
    let flagship = &campaign.squadron[0];
    panel
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(8),
            row_gap: px(8),
            ..default()
        })
        .with_children(|shelf| {
            if let Some(class) = campaign.market.ship {
                let price = Campaign::ship_price(class);
                let room = campaign.squadron.len() < MAX_SQUADRON;
                let offer = spec(class);
                let goods = Goods {
                    picture: Picture::Ship(class),
                    name: offer.name,
                    about: offer.role,
                    price,
                    available: room && campaign.supplies >= price,
                };
                spawn_goods(shelf, f, &goods, Campaign::buy_ship);
            }
            for refit in &campaign.market.refits {
                if flagship.refits.contains(refit) {
                    continue;
                }
                let refit = *refit;
                let goods = Goods {
                    picture: Picture::Glyph(of_refit(refit)),
                    name: refit.name(),
                    about: refit.effect(),
                    price: REFIT_PRICE,
                    available: campaign.supplies >= REFIT_PRICE,
                };
                spawn_goods(shelf, f, &goods, move |campaign| {
                    campaign.buy_refit(0, refit);
                });
            }
        });
    panel.spawn((
        f.action(Tone::Primary, None, "Seguir viagem", None),
        act(Campaign::leave),
    ));
}

enum Picture {
    Ship(ShipClass),
    Glyph(Glyph),
}

/// Something for sale in a port.
struct Goods {
    picture: Picture,
    name: &'static str,
    about: &'static str,
    price: u32,
    available: bool,
}

fn spawn_goods(
    shelf: &mut ChildSpawnerCommands,
    f: &Style,
    goods: &Goods,
    buy: impl Fn(&mut Campaign) + Send + Sync + 'static,
) {
    let node = Node {
        width: px(516),
        height: px(78),
        padding: UiRect::horizontal(px(16)),
        justify_content: JustifyContent::FlexStart,
        ..row(16.0)
    };
    let fade = if goods.available { 1.0 } else { 0.45 };
    let mut stand = if goods.available {
        shelf.spawn((clickable(Tone::Plain, node), act(buy)))
    } else {
        shelf.spawn((node, BackgroundColor(f.livery.field)))
    };
    stand.with_children(|line| {
        match goods.picture {
            Picture::Ship(class) => {
                line.spawn(close_up(f, class, 120.0));
            }
            Picture::Glyph(glyph) => {
                line.spawn(f.glyph(glyph, 34.0, f.livery.mark.with_alpha(fade)));
            }
        }
        line.spawn(Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            ..column(0.0)
        })
        .with_children(|words| {
            words.spawn(f.bold(goods.name, 20.0, f.livery.pale.with_alpha(fade)));
            words.spawn(f.paragraph(goods.about, 18.0, f.livery.soft.with_alpha(fade)));
        });
        spawn_price(line, f, goods.price, fade);
    });
}

fn spawn_price(line: &mut ChildSpawnerCommands, f: &Style, price: u32, fade: f32) {
    line.spawn(row(5.0)).with_children(|tag| {
        tag.spawn(f.glyph(Glyph::Crate, 16.0, f.livery.mark.with_alpha(fade)));
        tag.spawn(f.bold(&price.to_string(), 20.0, f.livery.pale.with_alpha(fade)));
    });
}

fn spawn_ship(
    parent: &mut ChildSpawnerCommands,
    f: &Style,
    campaign: &Campaign,
    index: usize,
    ship: &ShipRecord,
) {
    const PICTURE: f32 = 160.0;
    const SIDES: f32 = 16.0;
    const GAP: f32 = 18.0;
    let wrapping = |gap: f32| Node {
        width: px(SQUADRON - PICTURE - GAP - 2.0 * SIDES),
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        ..row(gap)
    };
    let layout = ship.spec();
    let paint = &f.livery;
    let in_port = campaign.phase == Phase::Docked && campaign.stop() == Some(Stop::Port);
    parent
        .spawn((
            Node {
                width: px(SQUADRON),
                padding: UiRect::axes(px(SIDES), px(10)),
                column_gap: px(GAP),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(paint.deep),
        ))
        .with_children(|sheet| {
            sheet.spawn(close_up(f, layout.class, PICTURE));
            sheet
                .spawn(Node {
                    flex_shrink: 1.0,
                    ..column(7.0)
                })
                .with_children(|facts| {
                    facts.spawn(row(10.0)).with_children(|name| {
                        if index == 0 {
                            name.spawn(f.glyph(Glyph::Career, 20.0, paint.mark));
                        }
                        name.spawn(f.bold(&ship.name, 22.0, paint.pale));
                        name.spawn(f.text(layout.name, 18.0, paint.soft));
                        let mut officers = ship.officers.iter();
                        let captain = officers.find(|officer| {
                            officer.post == Post::Command && officer.health != Health::Dead
                        });
                        if let Some(captain) = captain {
                            let who = format!("Cmte. {}", captain.name);
                            name.spawn(f.text(&who, 18.0, paint.soft));
                        }
                        for refit in &ship.refits {
                            name.spawn(f.glyph(of_refit(*refit), 18.0, paint.mark));
                        }
                    });
                    // With a lot broken and people hurt, the crew goes to a line of its own.
                    facts.spawn(wrapping(16.0)).with_children(|line| {
                        spawn_condition(line, f, ship);
                        spawn_crew(line, f, ship);
                    });
                    facts.spawn(row(18.0)).with_children(|line| {
                        let arms = layout.arms;
                        let (slugs, missiles) = ship.capacity();
                        for (picture, left, full) in [
                            (f.rail(arms.rail, 70.0), ship.slugs, slugs),
                            (f.missile(arms.missile, 70.0), ship.torpedoes, missiles),
                            (
                                {
                                    let glyph = f.glyph_image(Glyph::Decoy);
                                    super::ui::photo(glyph, 18.0, 18.0)
                                },
                                ship.decoys,
                                layout.decoys,
                            ),
                        ] {
                            line.spawn(row(6.0)).with_children(|store| {
                                store.spawn(picture);
                                // Ships saved before magazines had a mixture may hold more.
                                let full = full.max(left);
                                let tint = if left * 4 < full { WARN } else { paint.pale };
                                store.spawn(f.bold(&format!("{left}/{full}"), 18.0, tint));
                            });
                        }
                    });
                    facts.spawn(wrapping(6.0)).with_children(|line| {
                        if in_port {
                            let services: [(Glyph, &str, u32, fn(&mut Campaign, usize)); 3] = [
                                (
                                    Glyph::Wrench,
                                    "Reparar",
                                    ship.repair_cost(),
                                    Campaign::repair,
                                ),
                                (Glyph::Ammo, "Rearmar", ship.rearm_cost(), Campaign::rearm),
                                (
                                    Glyph::Crew,
                                    "Recrutar",
                                    ship.recruit_cost(),
                                    Campaign::recruit,
                                ),
                            ];
                            for (glyph, name, price, service) in services {
                                if price > 0 {
                                    let afford = campaign.supplies >= price;
                                    spawn_service(
                                        line,
                                        f,
                                        glyph,
                                        name,
                                        Some(price),
                                        afford,
                                        move |c| {
                                            service(c, index);
                                        },
                                    );
                                }
                            }
                        }
                        if campaign.phase != Phase::Fighting {
                            spawn_magazines(line, f, index);
                        }
                        if index > 0 && campaign.phase != Phase::Fighting {
                            let glyph = Glyph::Career;
                            spawn_service(
                                line,
                                f,
                                glyph,
                                "Assumir comando",
                                None,
                                true,
                                move |c| {
                                    c.promote(index);
                                },
                            );
                        }
                    });
                });
        });
}

/// State of the hull and the worst of what is broken.
fn spawn_condition(line: &mut ChildSpawnerCommands, f: &Style, ship: &ShipRecord) {
    let condition = ship.condition();
    let tint = match condition {
        c if c > 0.85 => GOOD,
        c if c > 0.55 => WARN,
        _ => BAD,
    };
    line.spawn(meter(110.0, 8.0, condition as f32, tint, f.livery.lift));
    line.spawn(f.bold(&format!("{:.0}%", condition * 100.0), 18.0, tint));
    for (kind, integrity) in ship.worst_modules().into_iter().take(3) {
        line.spawn(row(4.0)).with_children(|part| {
            let tint = if integrity < 0.3 { BAD } else { WARN };
            part.spawn(f.glyph(of_module(kind), 18.0, tint));
            part.spawn(f.bold(&format!("{:.0}%", integrity * 100.0), 18.0, tint));
        });
    }
}

/// People aboard by their health, how practised they are, and the officers out of action.
fn spawn_crew(line: &mut ChildSpawnerCommands, f: &Style, ship: &ShipRecord) {
    line.spawn(row(5.0)).with_children(|people| {
        for (health, tint) in [
            (Health::Fit, f.livery.pale),
            (Health::Wounded, WARN),
            (Health::Dead, BAD),
        ] {
            let count = ship.count(health);
            if count > 0 {
                let glyph = if health == Health::Dead {
                    Glyph::Skull
                } else {
                    Glyph::Crew
                };
                people.spawn(f.glyph(glyph, 16.0, tint));
                people.spawn(f.bold(&thousands(f64::from(count)), 18.0, tint));
            }
        }
        let drill = (ship.drill() - 1.0) * 100.0;
        if drill >= 1.0 {
            people.spawn(f.glyph(Glyph::Training, 16.0, f.livery.mark));
            people.spawn(f.bold(&format!("+{drill:.0}%"), 18.0, f.livery.mark));
        }
    });
    for officer in &ship.officers {
        let (glyph, tint) = match officer.health {
            Health::Fit => continue,
            Health::Wounded => (Glyph::Crew, WARN),
            Health::Dead => (Glyph::Skull, BAD),
        };
        line.spawn(row(4.0)).with_children(|person| {
            person.spawn(f.glyph(glyph, 16.0, tint));
            let who = format!("{} ({})", officer.name, officer.post.name());
            person.spawn(f.text(&who, 18.0, tint));
        });
    }
}

/// Way to what a ship of the squadron carries.
fn spawn_magazines(line: &mut ChildSpawnerCommands, f: &Style, index: usize) {
    line.spawn((
        clickable(
            Tone::Plain,
            Node {
                height: px(34),
                padding: UiRect::horizontal(px(10)),
                ..row(8.0)
            },
        ),
        children![
            f.glyph(Glyph::Wrench, 16.0, f.livery.pale),
            f.bold("Oficina", 18.0, f.livery.pale)
        ],
        observe(move |_: On<Activate>, mut page: ResMut<Page>| {
            *page = Page::Munitions(Bench::Squadron(index));
        }),
    ));
}

fn spawn_service(
    line: &mut ChildSpawnerCommands,
    f: &Style,
    glyph: Glyph,
    name: &str,
    price: Option<u32>,
    available: bool,
    work: impl Fn(&mut Campaign) + Send + Sync + 'static,
) {
    let node = Node {
        height: px(34),
        padding: UiRect::horizontal(px(10)),
        ..row(8.0)
    };
    let fade = if available { 1.0 } else { 0.45 };
    let mut button = if available {
        line.spawn((clickable(Tone::Plain, node), act(work)))
    } else {
        line.spawn(node)
    };
    button.with_children(|button| {
        button.spawn(f.glyph(glyph, 16.0, f.livery.pale.with_alpha(fade)));
        button.spawn(f.bold(name, 18.0, f.livery.pale.with_alpha(fade)));
        if let Some(price) = price {
            spawn_price(button, f, price, fade);
        }
    });
}
