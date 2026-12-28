//! `--tour`: walks through every screen and transition on its own, then quits. A soak test
//! for whoever cannot, or should not, take over the mouse and keyboard.

use super::Options;
use super::campaign::Journey;
use super::game::{Game, Mode, Plan, Screen, Setup, launch};
use super::lessons::LESSONS;
use super::menu::Page;
use super::tree::{Browsing, Errand};
use crate::campaign::{Campaign, Phase, Stop};
use crate::sim::scenario::OPERATIONS;
use crate::sim::spec::{Faction, ShipClass};
use bevy::prelude::*;

#[derive(Debug, Clone, Copy)]
enum Leg {
    Page(Page),
    Launch(Mode),
    Pause(bool),
    Replay,
    /// Looks at another ship on the tree.
    Look(ShipClass),
    /// Shows the battle again from its tape, if there was time to record anything.
    Rerun,
    /// Ends the battle on the spot and waits for the report.
    Conclude,
    Menu,
    /// Travels one stop, answering or fighting whatever is there.
    Voyage,
    Quit,
}

#[derive(Resource)]
struct Itinerary {
    legs: Vec<Leg>,
    at: usize,
    wait: f32,
}

pub struct TourPlugin;

impl Plugin for TourPlugin {
    fn build(&self, app: &mut App) {
        let mut legs = Vec::new();
        for page in 0..Page::COUNT {
            legs.push(Leg::Page(Page::numbered(page)));
        }
        legs.push(Leg::Page(Page::Tree(Errand::Browse)));
        legs.extend([ShipClass::Bering, ShipClass::Atlantic, ShipClass::Hudson].map(Leg::Look));
        let mut modes = vec![Mode::Custom, Mode::Career, Mode::Survival];
        modes.extend((0..OPERATIONS.len()).map(Mode::Operation));
        modes.extend((0..LESSONS.len()).map(Mode::Lesson));
        for (index, mode) in modes.into_iter().enumerate() {
            legs.push(Leg::Launch(mode));
            if index % 3 == 0 {
                legs.extend([Leg::Pause(true), Leg::Pause(false), Leg::Replay]);
            }
            if index % 2 == 0 {
                legs.extend([Leg::Conclude, Leg::Rerun]);
            }
            legs.push(Leg::Menu);
        }
        legs.push(Leg::Page(Page::Campaign));
        for _ in 0..8 {
            legs.extend([Leg::Voyage, Leg::Conclude, Leg::Menu]);
        }
        legs.push(Leg::Quit);
        app.insert_resource(Itinerary {
            legs,
            at: 0,
            wait: 1.0,
        })
        .add_systems(Update, travel);
    }
}

fn travel(
    commands: Commands,
    time: Res<Time>,
    screen: Res<State<Screen>>,
    options: Res<Options>,
    setup: Res<Setup>,
    plan: Option<Res<Plan>>,
    game: Option<ResMut<Game>>,
    mut itinerary: ResMut<Itinerary>,
    (mut page, mut browsing): (ResMut<Page>, ResMut<Browsing>),
    mut journey: ResMut<Journey>,
    mut next: ResMut<NextState<Screen>>,
    mut exit: MessageWriter<AppExit>,
) {
    /// Real seconds on each leg.
    const STAY: f32 = 0.7;
    debug_assert!(options.tour);
    itinerary.wait -= time.delta_secs();
    if itinerary.wait > 0.0 {
        return;
    }
    itinerary.wait = STAY;
    let leg = itinerary.legs[itinerary.at];
    itinerary.at += 1;
    info!("tour: {leg:?}");
    let fighting = *screen.get() == Screen::Battle;
    match leg {
        Leg::Page(target) => *page = target,
        Leg::Launch(mode) => launch(commands, &Plan::new(mode, &setup), false, next),
        Leg::Pause(on) => {
            if let Some(mut game) = game {
                game.hold.menu = on;
            }
        }
        Leg::Replay => {
            if let Some(plan) = plan {
                launch(commands, &plan, false, next);
            }
        }
        Leg::Rerun => {
            let game = game.filter(|game| fighting && game.can_replay());
            if let (Some(plan), Some(mut game)) = (plan, game) {
                let tape = std::mem::take(&mut game.tape).rewind();
                let mut commands = commands;
                commands.insert_resource(Game::again(&plan, tape));
                next.set(Screen::Battle);
            }
        }
        Leg::Conclude => {
            if let Some(mut game) = game.filter(|_| fighting) {
                game.conclude();
            }
        }
        Leg::Look(class) => browsing.0 = class,
        Leg::Menu => next.set(Screen::Menu),
        Leg::Voyage => {
            let campaign = journey
                .0
                .get_or_insert_with(|| Campaign::new(Faction::Saturn, 0, 5));
            if matches!(campaign.phase, Phase::Won | Phase::Lost) {
                *campaign = Campaign::new(Faction::Venus, 0, 6);
            }
            if let Some(&stop) = campaign.reachable().first() {
                campaign.travel(stop);
            }
            match campaign.stop() {
                Some(Stop::Signal) => campaign.answer(0),
                Some(Stop::Port) => campaign.leave(),
                Some(_) => {
                    let before = campaign.clone();
                    if campaign.battle().is_some() {
                        let plan = Plan {
                            campaign: Some(before),
                            ..Plan::new(Mode::Campaign, &setup)
                        };
                        launch(commands, &plan, false, next);
                    }
                }
                None => {}
            }
        }
        Leg::Quit => {
            exit.write(AppExit::Success);
        }
    }
}
