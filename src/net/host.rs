//! The deciding side: applies what the guests ask for and tells them what happened.

use super::link::PeerId;
use super::wire::{Bulletin, Input};
use crate::sim::ai::{Order, Pilot};
use crate::sim::replica::{Console, Newcomer, News, Report};
use crate::sim::{Battle, Event, ShipId};
use std::collections::VecDeque;

/// Steps between reports: twenty each second.
const REPORT_EVERY: u64 = 3;
/// Reports it takes to cover the condition of every ship.
const CONDITION_TURNS: u64 = 5;
/// Steps without a word after which a ship stops obeying the last order.
const SILENCE: u64 = 45;
/// Orders waiting for their step; more than this means a broken or hostile guest.
const LONGEST_QUEUE: usize = 240;
/// Skill of the captain who covers for somebody who left.
const RELIEF_SKILL: f64 = 0.6;

#[derive(Debug)]
pub struct Seat {
    pub ship: ShipId,
    /// `None` while an automatic captain covers for the player.
    pub peer: Option<PeerId>,
    pub ready: bool,
    queue: VecDeque<(u64, Console)>,
    last: Option<Console>,
    silent: u64,
    /// Smallest lead of the orders that arrived since the last report.
    margin: Option<i32>,
}

/// The guests of one battle.
#[derive(Debug)]
pub struct Host {
    pub battle: u32,
    pub seats: Vec<Seat>,
    /// Ships the guests already know about.
    known: usize,
    turn: u64,
    reported: u64,
}

impl Host {
    pub fn new(number: u32, battle: &mut Battle, guests: &[(PeerId, ShipId)]) -> Self {
        let seats = guests
            .iter()
            .map(|&(peer, ship)| {
                battle.set_pilot(ship, None);
                Seat {
                    ship,
                    peer: Some(peer),
                    ready: false,
                    queue: VecDeque::new(),
                    last: None,
                    silent: 0,
                    margin: None,
                }
            })
            .collect();
        Self {
            battle: number,
            seats,
            known: battle.ships.len(),
            turn: 0,
            reported: 0,
        }
    }

    pub fn seat_of(&mut self, peer: PeerId) -> Option<&mut Seat> {
        self.seats.iter_mut().find(|seat| seat.peer == Some(peer))
    }

    pub fn is_ready(&self) -> bool {
        self.seats
            .iter()
            .all(|seat| seat.ready || seat.peer.is_none())
    }

    pub fn receive(&mut self, peer: PeerId, input: &Input, battle: &Battle) {
        if input.battle != self.battle {
            return;
        }
        let Some(seat) = self.seat_of(peer) else {
            return;
        };
        let margin = input.tick as i64 - battle.ticks as i64;
        let margin = margin.clamp(-6000, 6000) as i32;
        seat.margin = Some(seat.margin.map_or(margin, |least| least.min(margin)));
        seat.silent = 0;
        // Packets may overtake each other.
        let at = seat.queue.partition_point(|(tick, _)| *tick <= input.tick);
        seat.queue.insert(at, (input.tick, input.console));
        if seat.queue.len() > LONGEST_QUEUE {
            seat.queue.pop_front();
        }
    }

    pub fn order(&self, peer: PeerId, order: Order, battle: &mut Battle) {
        let ships = battle.ships.len();
        let sound = match order {
            Order::Focus(ship) | Order::Cover(ship) => ship.0 < ships,
            Order::Free | Order::Withdraw => true,
            // Only cargo ships travel, and only the scenario sends them.
            Order::Transit(_) => false,
        };
        let seat = self.seats.iter().find(|seat| seat.peer == Some(peer));
        if let Some(seat) = seat.filter(|_| sound) {
            battle.order_wing(seat.ship, order);
        }
    }

    /// An automatic captain takes over until the player returns.
    pub fn vacate(&mut self, peer: PeerId, battle: &mut Battle) {
        let seed = battle.ticks;
        if let Some(seat) = self.seat_of(peer) {
            seat.peer = None;
            battle.set_pilot(seat.ship, Some(Pilot::new(RELIEF_SKILL, seed)));
        }
    }

    /// Gives somebody who just connected a ship whose player left. Returns the ship.
    pub fn take_vacancy(&mut self, peer: PeerId, battle: &mut Battle) -> Option<ShipId> {
        let seat = self
            .seats
            .iter_mut()
            .find(|seat| seat.peer.is_none() && battle.ship(seat.ship).is_effective())?;
        seat.peer = Some(peer);
        seat.ready = true;
        seat.queue.clear();
        seat.last = None;
        seat.silent = 0;
        seat.margin = None;
        battle.set_pilot(seat.ship, None);
        Some(seat.ship)
    }

    /// Hands the ships of the guests the controls due at the step about to be taken.
    pub fn before_step(&mut self, battle: &mut Battle) {
        let due = battle.ticks + 1;
        let ships = battle.ships.len();
        for seat in self.seats.iter_mut().filter(|seat| seat.peer.is_some()) {
            let mut current: Option<Console> = None;
            while seat.queue.front().is_some_and(|(tick, _)| *tick <= due) {
                let Some((_, console)) = seat.queue.pop_front() else {
                    break;
                };
                current = Some(match current {
                    Some(older) => console.with_triggers_of(&older),
                    None => console,
                });
            }
            seat.silent += 1;
            if current.is_some() {
                seat.last = current;
            } else if seat.silent == SILENCE {
                current = seat.last.map(Console::idle);
            }
            if let Some(console) = current {
                battle.ships[seat.ship.0].controls = console.controls(ships);
            }
        }
    }

    /// News for every guest about the steps just taken, oldest first.
    pub fn news(&mut self, battle: &Battle, events: &[Event]) -> Vec<News> {
        let mut news: Vec<News> = battle
            .ships
            .iter()
            .skip(self.known)
            .map(|ship| News::Joined(Newcomer::of(ship)))
            .collect();
        self.known = battle.ships.len();
        news.extend(events.iter().filter_map(|event| {
            match event {
                // Every copy sees its own rounds strike the rocks.
                Event::RockHit { .. } | Event::SpecialFired { .. } => None,
                Event::RailFired { ship, gun, round } => battle
                    .rounds
                    .iter()
                    .find(|other| other.id == *round)
                    .map(|round| News::Shot {
                        ship: *ship,
                        gun: *gun,
                        pos: round.pos,
                        vel: round.vel,
                    }),
                other => Some(News::Event(other.clone())),
            }
        }));
        news
    }

    /// The next report, when it is time for one.
    pub fn report(&mut self, battle: &Battle) -> Option<Report> {
        if battle.ticks < self.reported + REPORT_EVERY {
            return None;
        }
        self.reported = battle.ticks;
        self.turn += 1;
        Some(battle.report(self.turn, CONDITION_TURNS))
    }

    /// Addresses a report to each guest, with how early their controls are arriving.
    pub fn bulletins(&mut self, report: &Report) -> Vec<(PeerId, Bulletin)> {
        let battle = self.battle;
        self.seats
            .iter_mut()
            .filter_map(|seat| {
                let bulletin = Bulletin {
                    battle,
                    margin: seat.margin.take().unwrap_or(i32::MIN),
                    report: report.clone(),
                };
                Some((seat.peer?, bulletin))
            })
            .collect()
    }
}
