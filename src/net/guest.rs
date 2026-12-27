//! The following side: flies its own ship at once and keeps the copy lined up.

use super::wire::{Bulletin, Input};
use crate::sim::replica::{Console, Logbook, News};
use crate::sim::{Battle, DT, Event, ShipId};

/// Steps by which controls should reach the host before they are due: enough to absorb the
/// usual jitter, and little enough to go unnoticed.
const CUSHION: f64 = 3.0;
/// Beyond this many steps out of time, jump instead of running faster or slower.
const LOST: f64 = 40.0;

#[derive(Debug)]
pub struct Guest {
    pub battle: u32,
    pub ship: ShipId,
    log: Logbook,
    /// Tick of the newest report applied.
    newest: Option<u64>,
    /// Lead of our controls at the host, smoothed towards the worst case.
    margin: Option<f64>,
    /// Steps since the last report.
    pub silence: u64,
}

impl Guest {
    pub fn new(number: u32, ship: ShipId, battle: &mut Battle) -> Self {
        battle.follow(ship);
        Self {
            battle: number,
            ship,
            log: Logbook::default(),
            newest: None,
            margin: None,
            silence: 0,
        }
    }

    /// The copy has something real to show.
    pub fn is_underway(&self) -> bool {
        self.newest.is_some()
    }

    /// How fast time should run to keep the controls arriving just before they are due.
    pub fn rate(&self) -> f64 {
        let error = CUSHION - self.margin.unwrap_or(CUSHION);
        1.0 + (error * 0.012).clamp(-0.06, 0.06)
    }

    /// Notes the controls that ruled the step just taken; the result goes to the host.
    pub fn after_step(&mut self, battle: &Battle) -> Input {
        let controls = &battle.ship(self.ship).controls;
        self.log.note(battle.ticks, controls);
        self.silence += 1;
        Input {
            battle: self.battle,
            tick: battle.ticks,
            console: Console::from(controls),
        }
    }

    /// Applies a report. `latency` is the time a packet takes to come and go, in seconds.
    pub fn receive(&mut self, bulletin: &Bulletin, battle: &mut Battle, latency: f64) {
        let tick = bulletin.report.tick;
        if bulletin.battle != self.battle || self.newest.is_some_and(|newest| tick <= newest) {
            return;
        }
        if self.newest.is_none() {
            let lead = (latency / DT).clamp(0.0, 60.0).round() + CUSHION;
            self.set_clock(battle, tick + lead as u64);
        }
        self.newest = Some(tick);
        self.silence = 0;
        if bulletin.margin != i32::MIN {
            let margin = f64::from(bulletin.margin);
            // Late controls matter at once; early ones only if they keep coming early.
            let known = self.margin.unwrap_or(margin);
            let margin = margin.min(known + (margin - known) * 0.08);
            self.margin = Some(margin);
            if (CUSHION - margin).abs() > LOST {
                let shift = (CUSHION - margin).round();
                self.set_clock(battle, battle.ticks.saturating_add_signed(shift as i64));
                self.margin = None;
            }
        }
        battle.correct(&bulletin.report, &self.log);
    }

    fn set_clock(&mut self, battle: &mut Battle, tick: u64) {
        battle.ticks = tick;
        battle.time = tick as f64 * DT;
        self.log.clear();
    }

    pub fn hear(battle: &mut Battle, news: Vec<News>, tick: u64) -> Vec<Event> {
        news.into_iter()
            .filter_map(|news| battle.hear(news, tick))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::host::Host;
    use super::super::wire::{decode, encode};
    use super::*;
    use crate::sim::ai::Pilot;
    use crate::sim::arms::Missile;
    use crate::sim::damage::Weapon;
    use crate::sim::hangar::{Berth, Sortie};
    use crate::sim::mission::{Fate, Tally};
    use crate::sim::ordnance::{Course, Decoy, Seek, Torpedo};
    use crate::sim::replica::{MAX_ROSTER, Newcomer};
    use crate::sim::spec::{Faction, ShipClass};
    use bevy::math::DVec3;
    use std::collections::VecDeque;

    const PEER: u32 = 7;

    enum Packet {
        Report(Vec<u8>),
        News(u64, Vec<News>),
    }

    /// Host and guest joined by a line with delay and loss, one step at a time.
    struct Table {
        original: Battle,
        host: Host,
        copy: Battle,
        guest: Guest,
        /// Steps a packet takes in each direction.
        delay: usize,
        up: VecDeque<(usize, Vec<u8>)>,
        down: VecDeque<(usize, Packet)>,
        now: usize,
        debt: f64,
        drop_every: usize,
        seen: Vec<Event>,
    }

    impl Table {
        fn new(classes: [&[ShipClass]; 2], delay: usize, drop_every: usize) -> Self {
            let build = || Battle::skirmish(11, &classes, 9_000.0, 0.7);
            let (mut original, mut copy) = (build(), build());
            let ship = ShipId(classes[0].len());
            let host = Host::new(1, &mut original, &[(PEER, ship)]);
            let guest = Guest::new(1, ship, &mut copy);
            Self {
                original,
                host,
                copy,
                guest,
                delay,
                up: VecDeque::new(),
                down: VecDeque::new(),
                now: 0,
                debt: 0.0,
                drop_every,
                seen: Vec::new(),
            }
        }

        fn run(&mut self, seconds: f64, mut fly: impl FnMut(&mut Battle, ShipId)) {
            for _ in 0..(seconds / DT) as usize {
                self.now += 1;
                while self.up.front().is_some_and(|(at, _)| *at <= self.now) {
                    let (_, bytes) = self.up.pop_front().expect("checked");
                    let input = decode(&bytes).expect("input");
                    self.host.receive(PEER, &input, &self.original);
                }
                self.host.before_step(&mut self.original);
                self.original.step();
                let events = std::mem::take(&mut self.original.events);
                let news = self.host.news(&self.original, &events);
                let arrival = self.now + self.delay;
                if !news.is_empty() {
                    let packet = Packet::News(self.original.ticks, news);
                    self.down.push_back((arrival, packet));
                }
                for (_, bulletin) in self.host.bulletins(&self.original) {
                    let lost = self.drop_every > 0 && self.now % self.drop_every < 3;
                    if !lost {
                        let bytes = encode(&bulletin).expect("bulletin");
                        self.down.push_back((arrival, Packet::Report(bytes)));
                    }
                }
                while self.down.front().is_some_and(|(at, _)| *at <= self.now) {
                    match self.down.pop_front().expect("checked").1 {
                        Packet::Report(bytes) => {
                            let bulletin = decode(&bytes).expect("bulletin");
                            let latency = self.delay as f64 * 2.0 * DT;
                            self.guest.receive(&bulletin, &mut self.copy, latency);
                        }
                        Packet::News(tick, news) => {
                            let heard = Guest::hear(&mut self.copy, news, tick);
                            self.seen.extend(heard);
                        }
                    }
                }
                if !self.guest.is_underway() {
                    continue;
                }
                self.debt += self.guest.rate();
                while self.debt >= 1.0 {
                    self.debt -= 1.0;
                    fly(&mut self.copy, self.guest.ship);
                    self.copy.step();
                    self.seen.append(&mut self.copy.events);
                    let input = self.guest.after_step(&self.copy);
                    if self.drop_every == 0 || !self.now.is_multiple_of(self.drop_every) {
                        let bytes = encode(&input).expect("input");
                        self.up.push_back((self.now + self.delay, bytes));
                    }
                }
            }
        }

        /// Distance between where the copy shows a ship and where the original has it, with
        /// the original brought forward to the same step.
        fn gap(&self, index: usize) -> f64 {
            let ahead = self.copy.ticks as f64 - self.original.ticks as f64;
            let ship = &self.original.ships[index];
            let there = ship.pos + ship.vel * (ahead * DT);
            there.distance(self.copy.ships[index].pos)
        }
    }

    fn burn_sideways(battle: &mut Battle, ship: ShipId) {
        // A turn every few seconds, the worst case for a prediction.
        let phase = (battle.time / 5.0) as u64 % 2;
        let way = if phase == 0 { DVec3::X } else { DVec3::Y };
        let controls = &mut battle.ships[ship.0].controls;
        controls.heading = way;
        controls.throttle = 1.0;
    }

    #[test]
    fn the_copy_stays_close_at_a_hundred_milliseconds_with_loss() {
        let mut table = Table::new([&[ShipClass::Gibraltar], &[ShipClass::Artemis]], 3, 40);
        table.run(6.0, burn_sideways);
        let mut worst = [0.0f64; 2];
        for _ in 0..200 {
            table.run(0.1, burn_sideways);
            if table.original.ships.iter().any(|ship| ship.destroyed) {
                break;
            }
            for (index, worst) in worst.iter_mut().enumerate() {
                *worst = worst.max(table.gap(index));
            }
        }
        assert!(worst[1] < 6.0, "own ship {:.2} m off", worst[1]);
        assert!(worst[0] < 12.0, "enemy {:.2} m off", worst[0]);
    }

    #[test]
    fn a_whole_fleet_stays_close_too() {
        let fleet = |faction: Faction| -> Vec<ShipClass> {
            let tree = ShipClass::tree(faction);
            (0..32)
                .map(|index| tree[index % 5][5 + index % 3])
                .collect()
        };
        let sides = [fleet(Faction::Earth), fleet(Faction::Saturn)];
        let mut table = Table::new([&sides[0], &sides[1]], 3, 40);
        table.run(14.0, burn_sideways);
        let (mut gaps, mut strangers, mut seen) = (Vec::new(), 0, 0);
        for _ in 0..40 {
            table.run(0.2, burn_sideways);
            for (index, ship) in table.original.ships.iter().enumerate() {
                if !ship.destroyed && ship.is_present() {
                    gaps.push(table.gap(index));
                }
            }
            let flying = &table.original.torpedoes;
            seen += flying.len();
            let known = |id: u64| table.copy.torpedoes.iter().any(|other| other.id == id);
            strangers += flying.iter().filter(|torpedo| !known(torpedo.id)).count();
        }
        gaps.sort_by(f64::total_cmp);
        let at = |share: f64| gaps[(gaps.len() as f64 * share) as usize];
        assert!(at(0.5) < 1.0, "half of them {:.2} m off", at(0.5));
        assert!(at(0.99) < 12.0, "some of them {:.2} m off", at(0.99));
        // Those launched within the last tenth of a second are still on their way here.
        assert!(seen > 500 && strangers * 12 < seen, "{strangers} of {seen}");
    }

    /// The whole way between two computers, except for the distance: the largest battle, in
    /// real time, over a real connection.
    #[test]
    fn sixty_four_ships_fit_through_a_real_connection() {
        use super::super::link::{HOST, Lane, Link, Notice, Reach};
        use std::time::{Duration, Instant};
        const SECONDS: u64 = 4;
        let messages = |link: &Link| -> Vec<(u32, Vec<u8>)> {
            let notices = link.notices().into_iter();
            notices
                .filter_map(|notice| match notice {
                    Notice::Message(from, _, bytes) => Some((from, bytes)),
                    _ => None,
                })
                .collect()
        };
        let started = Instant::now();
        let wait = |link: &Link, found: &dyn Fn(Notice) -> Option<String>| loop {
            assert!(started.elapsed() < Duration::from_secs(20), "nobody came");
            if let Some(answer) = link.notices().into_iter().find_map(found) {
                break answer;
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        let room = Link::host(1, Reach::Local);
        let code = wait(&room, &|notice| match notice {
            Notice::Open { code } => Some(code),
            _ => None,
        });
        let line = Link::join(&code, Reach::Local);
        wait(&line, &|notice| match notice {
            Notice::Joined(_) => Some(String::new()),
            _ => None,
        });
        line.send(HOST, Lane::Steady, vec![0]);
        let peer = wait(&room, &|notice| match notice {
            Notice::Message(from, ..) => Some(from.to_string()),
            _ => None,
        });
        let peer: u32 = peer.parse().expect("number");

        let fleet = |faction: Faction| -> Vec<ShipClass> {
            let tree = ShipClass::tree(faction);
            (0..32).map(|index| tree[index % 5][6]).collect()
        };
        let sides = [fleet(Faction::Earth), fleet(Faction::Venus)];
        let build = || Battle::skirmish(5, &[&sides[0], &sides[1]], 9_000.0, 0.7);
        let (mut original, mut copy) = (build(), build());
        // Straight to where everything is firing.
        for _ in 0..18 * 60 {
            original.step();
        }
        original.events.clear();
        let ship = ShipId(32);
        let mut host = Host::new(1, &mut original, &[(peer, ship)]);
        let mut guest = Guest::new(1, ship, &mut copy);
        let first = Bulletin {
            battle: 1,
            margin: i32::MIN,
            report: original.report(None),
        };
        guest.receive(&first, &mut copy, 0.0);
        let (mut sent, mut heard) = (0, 0);
        let clock = Instant::now();
        for step in 0..SECONDS * 60 {
            for (from, bytes) in messages(&room) {
                host.receive(from, &decode(&bytes).expect("input"), &original);
            }
            host.before_step(&mut original);
            original.step();
            original.events.clear();
            for (to, bulletin) in host.bulletins(&original) {
                sent += 1;
                let bytes = encode(&bulletin).expect("bulletin");
                room.send(to, Lane::Swift, bytes);
            }
            for (_, bytes) in messages(&line) {
                heard += 1;
                guest.receive(&decode(&bytes).expect("bulletin"), &mut copy, 0.0);
            }
            copy.step();
            let input = guest.after_step(&copy);
            line.send(HOST, Lane::Swift, encode(&input).expect("input"));
            let due = Duration::from_secs_f64((step + 1) as f64 * DT);
            std::thread::sleep(due.saturating_sub(clock.elapsed()));
        }
        assert!(sent >= SECONDS * 20 - 1, "{sent} sent");
        // Other tests may be keeping every core busy.
        assert!(heard * 10 >= sent * 8, "{heard} of {sent} arrived");
        let ahead = (copy.ticks as f64 - original.ticks as f64) * DT;
        let mut gaps: Vec<f64> = original
            .ships
            .iter()
            .zip(&copy.ships)
            .filter(|(there, _)| !there.destroyed)
            .map(|(there, here)| (there.pos + there.vel * ahead).distance(here.pos))
            .collect();
        gaps.sort_by(f64::total_cmp);
        assert!(gaps.len() > 40);
        assert!(
            gaps[gaps.len() / 2] < 2.0,
            "{:.1} m off",
            gaps[gaps.len() / 2]
        );
    }

    #[test]
    fn controls_arrive_just_before_they_are_due() {
        for delay in [0, 2, 9] {
            let mut table = Table::new([&[ShipClass::Gibraltar], &[ShipClass::Akna]], delay, 0);
            table.run(20.0, burn_sideways);
            let margin = table.guest.margin.expect("reports came");
            assert!((1.0..7.0).contains(&margin), "delay {delay}: {margin:.1}");
        }
    }

    #[test]
    fn both_sides_agree_on_who_is_lost() {
        let mut table = Table::new([&[ShipClass::Adriatic], &[ShipClass::Akna]], 4, 25);
        let mut captain = Pilot::new(0.9, 3);
        for _ in 0..300 {
            table.run(1.0, |battle, ship| {
                battle.ships[ship.0].controls = captain.think(battle, ship, DT);
            });
            if table.original.ships.iter().any(|ship| !ship.is_effective()) {
                break;
            }
        }
        // Long enough for every missile still in the air to be accounted for.
        table.run(45.0, |_, _| {});
        for (original, copy) in table.original.ships.iter().zip(&table.copy.ships) {
            assert_eq!(
                original.is_effective(),
                copy.is_effective(),
                "{}",
                original.name
            );
            assert_eq!(original.destroyed, copy.destroyed);
            assert_eq!(original.torpedoes, copy.torpedoes);
        }
        assert!(table.original.ships.iter().any(|ship| !ship.is_effective()));
        assert_eq!(table.original.tallies, table.copy.tallies);
        let impacts = |event: &Event| matches!(event, Event::Impact { .. });
        assert!(table.seen.iter().any(impacts), "the guest saw no hit");
    }

    #[test]
    fn our_own_shot_is_drawn_once_and_at_once() {
        let mut table = Table::new([&[ShipClass::Hauler], &[ShipClass::Danu]], 6, 0);
        table.run(13.0, |_, _| {});
        table.seen.clear();
        let aim = |battle: &mut Battle, ship: ShipId| {
            let way = battle.ship(ship).forward();
            let controls = &mut battle.ships[ship.0].controls;
            controls.rail_aim = Some(way);
            controls.fire_rail = true;
        };
        let shots = |table: &Table| {
            let own = table.guest.ship;
            table
                .seen
                .iter()
                .filter(|event| matches!(event, Event::RailFired { ship, .. } if *ship == own))
                .count() as u32
        };
        table.run(0.1, aim);
        assert!(shots(&table) > 0, "the shot waited for the host");
        table.run(20.0, aim);
        table.run(1.0, |battle, ship| {
            battle.ships[ship.0].controls.fire_rail = false;
        });
        assert_eq!(shots(&table), table.original.tallies[1].slugs_fired);
    }

    #[test]
    fn a_silent_guest_coasts_and_a_missing_one_gets_a_captain() {
        let mut table = Table::new([&[ShipClass::Gibraltar], &[ShipClass::Akna]], 1, 0);
        // A lucky hit would leave no ship to hand over.
        table.original.lock_weapons(60.0);
        table.run(4.0, burn_sideways);
        for _ in 0..90 {
            table.host.before_step(&mut table.original);
            table.original.step();
        }
        assert!(table.original.ships[1].controls.throttle < 1e-9);
        table.host.vacate(PEER, &mut table.original);
        let mut burned = false;
        for _ in 0..600 {
            table.host.before_step(&mut table.original);
            table.original.step();
            burned |= table.original.ships[1].burn > 0.0;
        }
        assert!(burned, "nobody took the helm");
        let ship = table.host.take_vacancy(9, &mut table.original);
        assert_eq!(ship, Some(ShipId(1)));
        assert_eq!(table.host.take_vacancy(10, &mut table.original), None);
    }

    #[test]
    fn nonsense_from_the_wire_does_no_harm() {
        let mut table = Table::new([&[ShipClass::Gibraltar], &[ShipClass::Akna]], 1, 0);
        table.run(1.0, |battle, ship| {
            let controls = &mut battle.ships[ship.0].controls;
            controls.heading = DVec3::NAN;
            controls.throttle = f64::INFINITY;
            controls.strafe = DVec3::splat(1e300);
            controls.target = Some(ShipId(900));
            controls.rail_aim = Some(DVec3::ZERO);
            controls.special_aim = Some(DVec3::NAN);
            controls.repair_first = Some(60_000);
            (controls.slug, controls.missile) = (250, 250);
            controls.flights = [Sortie::Strike(ShipId(900)), Sortie::Escort(ShipId(0))];
            controls.solo[0] = Some(Sortie::Strike(ShipId(900)));
            controls.solo[1] = Some(Sortie::Escort(ShipId(0)));
        });
        let ship = &table.original.ships[1];
        assert!(ship.pos.is_finite() && ship.rot.is_finite());
        assert!(ship.controls.throttle <= 2.0 && ship.controls.target.is_none());
        assert_eq!(ship.controls.special_aim, None);
        // An order about a ship that exists goes through.
        let flights = [Sortie::Hold, Sortie::Escort(ShipId(0))];
        assert_eq!(ship.controls.flights, flights);
        assert_eq!(ship.controls.solo[..2], flights.map(Some));
    }

    /// A battle, its copy and somebody following it from the second ship.
    fn duel() -> (Battle, Battle, Guest) {
        let sides: [&[ShipClass]; 2] = [&[ShipClass::Gibraltar], &[ShipClass::Akna]];
        let build = || Battle::skirmish(11, &sides, 9_000.0, 0.7);
        let (original, mut copy) = (build(), build());
        let guest = Guest::new(1, ShipId(1), &mut copy);
        (original, copy, guest)
    }

    /// Hands over a report with the condition of every ship, as it crosses the wire.
    fn deliver(original: &Battle, copy: &mut Battle, guest: &mut Guest) {
        let bulletin = Bulletin {
            battle: 1,
            margin: i32::MIN,
            report: original.report(None),
        };
        let bytes = encode(&bulletin).expect("bulletin");
        guest.receive(&decode(&bytes).expect("bulletin"), copy, 0.05);
    }

    fn torpedo(owner: ShipId, seek: Seek) -> Torpedo {
        let model = Missile::Mistral;
        Torpedo {
            id: 1,
            model,
            owner,
            team: 0,
            course: Course::Direct,
            seek,
            pos: DVec3::X * 3_000.0,
            prev_pos: DVec3::X * 3_000.0,
            vel: DVec3::X,
            acc: DVec3::ZERO,
            nose: DVec3::X,
            age: 0.0,
            delta_v: model.spec().delta_v,
            integrity: 1.0,
        }
    }

    #[test]
    fn torpedoes_of_missing_ships_are_ignored() {
        let (here, gone) = (ShipId(0), ShipId(2));
        for (owner, seek, kept) in [
            (here, Seek::Ship(ShipId(1)), 1),
            (here, Seek::Lost, 1),
            (here, Seek::Ship(gone), 0),
            (gone, Seek::Ship(ShipId(1)), 0),
        ] {
            let (mut original, mut copy, mut guest) = duel();
            original.torpedoes.push(torpedo(owner, seek));
            deliver(&original, &mut copy, &mut guest);
            copy.step();
            assert_eq!(copy.torpedoes.len(), kept, "{owner:?} {seek:?}");
        }
    }

    #[test]
    fn drones_that_pass_for_missing_ships_are_ignored() {
        for (of, kept) in [(None, 1), (Some(ShipId(1)), 1), (Some(ShipId(2)), 0)] {
            let (mut original, mut copy, mut guest) = duel();
            original.decoys.push(Decoy {
                id: 7,
                team: 0,
                pos: DVec3::X * 3_000.0,
                prev_pos: DVec3::X * 3_000.0,
                vel: DVec3::X,
                age: 0.0,
                of,
            });
            deliver(&original, &mut copy, &mut guest);
            copy.step();
            assert_eq!(copy.decoys.len(), kept, "{of:?}");
        }
    }

    #[test]
    fn ships_reported_nowhere_stay_where_they_are() {
        let (mut original, mut copy, mut guest) = duel();
        let start = copy.ships[0].pos;
        original.ships[0].pos = DVec3::new(f64::NAN, 0.0, 0.0);
        deliver(&original, &mut copy, &mut guest);
        assert_eq!(copy.ships[0].pos, start);
        original.ships[0].pos = start + DVec3::Y * 500.0;
        original.step();
        deliver(&original, &mut copy, &mut guest);
        assert_ne!(copy.ships[0].pos, start);
    }

    #[test]
    fn events_about_missing_parts_are_ignored() {
        let (_, mut copy, _) = duel();
        let modules = copy.ships[0].modules.len();
        for (ship, module, heard) in [
            (ShipId(0), modules - 1, 1),
            (ShipId(0), modules, 0),
            (ShipId(2), 0, 0),
        ] {
            let news = News::Event(Event::FireStarted { ship, module });
            let events = Guest::hear(&mut copy, vec![news], 0);
            assert_eq!(events.len(), heard, "{ship:?} {module}");
        }
    }

    #[test]
    fn deeds_against_missing_ships_wait_until_they_arrive() {
        let gone = ShipId(2);
        let killed = Tally {
            kills: vec![gone],
            ..Tally::default()
        };
        let lost = Tally {
            fate: Some((Fate::Collision, Some((gone, Weapon::Slug)))),
            ..Tally::default()
        };
        for tally in [killed, lost] {
            let (mut original, mut copy, mut guest) = duel();
            original.tallies[1] = tally.clone();
            deliver(&original, &mut copy, &mut guest);
            assert_eq!(copy.tallies[1], Tally::default());

            let ship = original.add_ship(ShipClass::Akna, "Tarde".into(), 0, DVec3::Y, None);
            let news = News::Joined(Newcomer::of(original.ship(ship)));
            Guest::hear(&mut copy, vec![news], original.ticks);
            original.step();
            original.tallies[1] = tally.clone();
            deliver(&original, &mut copy, &mut guest);
            assert_eq!(copy.tallies[1], tally);
        }
    }

    #[test]
    fn nobody_is_lost_twice() {
        let (mut original, mut copy, mut guest) = duel();
        original.tallies[1].kills = vec![ShipId(0); 3];
        deliver(&original, &mut copy, &mut guest);
        assert_eq!(copy.tallies[1], Tally::default());
    }

    #[test]
    fn craft_need_a_carrier_that_is_already_there() {
        for (carrier, joined) in [(ShipId(0), 3), (ShipId(2), 2), (ShipId(900), 2)] {
            let (original, mut copy, _) = duel();
            let craft = Newcomer {
                class: ShipClass::Petrel,
                berth: Some(Berth {
                    carrier,
                    flight: 0,
                    place: 0,
                    docked: true,
                    turnaround: 0.0,
                }),
                ..Newcomer::of(original.ship(ShipId(0)))
            };
            Guest::hear(&mut copy, vec![News::Joined(craft)], 0);
            assert_eq!(copy.ships.len(), joined, "{carrier:?}");
            copy.step();
        }
    }

    #[test]
    fn a_crowd_of_newcomers_stops_at_the_limit() {
        let (original, mut copy, _) = duel();
        let newcomer = Newcomer::of(original.ship(ShipId(0)));
        let nowhere = Newcomer {
            pos: DVec3::NAN,
            ..newcomer.clone()
        };
        Guest::hear(&mut copy, vec![News::Joined(nowhere)], 0);
        assert_eq!(copy.ships.len(), 2);
        Guest::hear(&mut copy, vec![News::Joined(newcomer); MAX_ROSTER], 0);
        assert_eq!(copy.ships.len(), MAX_ROSTER);
        assert_eq!(copy.tallies.len(), MAX_ROSTER);
    }

    /// What a guest downloads in large battles, and what following one costs:
    /// `cargo test --lib traffic_report -- --ignored --nocapture`.
    #[test]
    #[ignore = "prints a report"]
    #[expect(clippy::print_stdout, reason = "the report is the point")]
    fn traffic_report() {
        use std::time::Instant;
        /// Seconds of battle, long enough for the worst of it.
        const LENGTH: usize = 45;
        let fight = |side: usize| {
            let fleet = |faction: Faction| -> Vec<ShipClass> {
                let tree = ShipClass::tree(faction);
                (0..side)
                    .map(|index| tree[index % 5][7 - index / 5 % 2])
                    .collect()
            };
            let sides = [fleet(Faction::Earth), fleet(Faction::Venus)];
            let mut original = Battle::skirmish(3, &[&sides[0], &sides[1]], 8_000.0, 0.5);
            let mut copy = Battle::skirmish(3, &[&sides[0], &sides[1]], 8_000.0, 0.5);
            let ship = ShipId(side);
            let mut host = Host::new(1, &mut original, &[(PEER, ship)]);
            let mut guest = Guest::new(1, ship, &mut copy);
            let (mut news, mut reports) = ([0usize; LENGTH], [0usize; LENGTH]);
            let (mut largest, mut missiles) = (0, 0);
            let (mut correct, mut follow) = (Vec::new(), Vec::new());
            for step in 0..LENGTH * 60 {
                original.step();
                let events = std::mem::take(&mut original.events);
                let mut told = host.news(&original, &events);
                for news in &mut told {
                    *news = news.told_to(ship);
                }
                missiles = missiles.max(original.torpedoes.len());
                if !told.is_empty() {
                    news[step / 60] += encode(&told).expect("news").len();
                    Guest::hear(&mut copy, told, original.ticks);
                }
                for (_, bulletin) in host.bulletins(&original) {
                    let size = encode(&bulletin).expect("bulletin").len();
                    reports[step / 60] += size;
                    largest = largest.max(size);
                    let start = Instant::now();
                    guest.receive(&bulletin, &mut copy, 0.1);
                    correct.push(start.elapsed().as_secs_f64() * 1e3);
                }
                let start = Instant::now();
                copy.step();
                copy.events.clear();
                follow.push(start.elapsed().as_secs_f64() * 1e3);
            }
            let rate = |bytes: &[usize]| {
                let peak = bytes.iter().max().copied().unwrap_or(0);
                let mean = bytes.iter().sum::<usize>() / bytes.len();
                format!("{} KB/s, peak {}", mean / 1000, peak / 1000)
            };
            let middle = |times: &mut Vec<f64>| {
                times.sort_by(f64::total_cmp);
                let at = |share: f64| times[(times.len() as f64 * share) as usize];
                format!("{:.1} ms, worst 1% {:.1}", at(0.5), at(0.99))
            };
            println!(
                "{side} x {side}: reports {} (largest {largest} bytes), news {}, \
                 {missiles} missiles; correcting {}, following {}",
                rate(&reports),
                rate(&news),
                middle(&mut correct),
                middle(&mut follow),
            );
        };
        for side in [8, 16, 32] {
            fight(side);
        }
    }
}
