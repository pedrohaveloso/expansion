//! Bridges the simulation and the renderer: owns the battle, steps it, and exposes poses.

use super::online::Online;
use crate::campaign::Campaign;
use crate::sim::ai::{Command, Pilot};
use crate::sim::field::Place;
use crate::sim::scenario::{self, OPERATIONS};
use crate::sim::sense::{Known, Track};
use crate::sim::ship::{Controls, Ship};
use crate::sim::spec::{Branch, Faction, RANKS, ShipClass, spec};
use crate::sim::stores::Loadout;
use crate::sim::{Battle, DT, Event, ShipId, Verdict};
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Screen {
    /// Startup systems are still building assets.
    #[default]
    Loading,
    Menu,
    Battle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    Custom,
    /// Index into `OPERATIONS`.
    Operation(usize),
    Survival,
    /// Index into the training lessons.
    Lesson(usize),
    Campaign,
    /// Even teams at the player's rank, for research.
    Career,
    /// Our ship against a target that does not shoot back, to try the guns.
    Range,
}

/// The battle about to start or under way, kept so it can be replayed and shared.
#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    pub mode: Mode,
    pub setup: Setup,
    /// As it was before this battle: its ships carry their history into it.
    pub campaign: Option<Campaign>,
    pub seed: u64,
    /// Seed asked for on the command line, instead of a new one for each battle.
    pub fixed: Option<u64>,
}

impl Plan {
    pub fn new(mode: Mode, setup: &Setup) -> Self {
        Self {
            mode,
            setup: setup.clone(),
            campaign: None,
            seed: 1,
            fixed: None,
        }
    }

    /// Builds the battle, always the same for the same plan, and the ships of the guests.
    pub fn battle(&self) -> (Battle, Vec<ShipId>) {
        let (mut battle, seats) = self.assemble();
        if self.mode != Mode::Campaign && !matches!(self.mode, Mode::Lesson(_)) {
            let guests = self.setup.guests.iter().map(|guest| &guest.loadout);
            let captains = std::iter::once(ShipId(0)).chain(seats.iter().copied());
            for (seat, loadout) in captains.zip(std::iter::once(&self.setup.loadout).chain(guests))
            {
                let class = battle.ship(seat).spec.class;
                battle.equip(seat, &loadout.clone().or_standard(class));
            }
        }
        // Guests may have brought carriers of their own.
        battle.man_hangars();
        (battle, seats)
    }

    fn assemble(&self) -> (Battle, Vec<ShipId>) {
        let (setup, seed) = (&self.setup, self.seed);
        let mut squadron = 1;
        let (mut battle, mut seats) = match (self.mode, &self.campaign) {
            (Mode::Campaign, Some(campaign)) => {
                squadron = campaign.squadron.len();
                let battle = campaign.clone().battle();
                (battle.unwrap_or_else(|| setup.battle(seed)), Vec::new())
            }
            (Mode::Career, _) => {
                let guests: Vec<ShipClass> = setup.guests.iter().map(|guest| guest.class).collect();
                let sides = crate::career::lineup(setup.player, &guests, seed);
                let sides: Vec<&[ShipClass]> = sides.iter().map(Vec::as_slice).collect();
                let skill = crate::career::skill(setup.player);
                let mut battle = Battle::skirmish(seed, &sides, 15_000.0, skill);
                battle.place = setup.place;
                crate::career::assign(&mut battle, setup.player, seed);
                battle.scatter_rocks(14, 11_800.0);
                (battle, (1..=guests.len()).map(ShipId).collect())
            }
            (Mode::Custom | Mode::Campaign, _) => (setup.battle(seed), setup.seats()),
            (Mode::Operation(index), _) => (
                OPERATIONS[index % OPERATIONS.len()].battle(
                    setup.player,
                    setup.skill,
                    setup.place,
                    seed,
                ),
                Vec::new(),
            ),
            (Mode::Range, _) => (scenario::range(setup.player, setup.place, seed), Vec::new()),
            (Mode::Survival, _) => (
                scenario::endless(setup.player, setup.skill, setup.place, seed),
                Vec::new(),
            ),
            (Mode::Lesson(index), _) => (super::lessons::battle(index, seed), Vec::new()),
        };
        if setup.guests.is_empty() {
            return (battle, seats);
        }
        if seats.is_empty() {
            let light = ShipClass::core(battle.ships[0].spec.faction)[0];
            for (index, guest) in setup.guests.iter().enumerate() {
                // Campaign guests take the ships of the squadron, and bring a light one of
                // their own when there are not enough.
                seats.push(match self.mode {
                    Mode::Campaign if index + 1 < squadron => ShipId(index + 1),
                    Mode::Campaign => battle.escort(light, index),
                    _ => battle.escort(guest.class, index),
                });
            }
            if self.mode != Mode::Campaign {
                battle.raise_the_stakes(setup.guests.len());
            }
        }
        // Whoever flies a ship is named next to it.
        let captains = setup.guests.iter().map(|guest| &guest.name);
        let bridges = std::iter::once(ShipId(0)).chain(seats.iter().copied());
        for (ship, captain) in bridges.zip(std::iter::once(&setup.captain).chain(captains)) {
            let ship = &mut battle.ships[ship.0];
            ship.name = format!("{} ({captain})", ship.name);
        }
        (battle, seats)
    }
}

/// Starts, or restarts, the battle described by `plan`.
pub fn launch(
    mut commands: Commands,
    plan: &Plan,
    demo: bool,
    mut next: ResMut<NextState<Screen>>,
) {
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(1, |now| now.as_nanos() as u64);
    let plan = Plan {
        seed: plan.fixed.unwrap_or(seed),
        ..plan.clone()
    };
    let (battle, _) = plan.battle();
    commands.insert_resource(Game::new(battle, plan.mode, ShipId(0), demo));
    commands.insert_resource(plan);
    next.set(Screen::Battle);
}

/// Everything that came from outside the simulation during a battle. Together with the plan it
/// is enough to have the same battle again.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Tape {
    /// Controls of our ship from the step written beside them on, and whether the autopilot
    /// set them.
    controls: Vec<(u64, bool, Controls)>,
    /// Orders to the squadron and the step they were given at.
    commands: Vec<(u64, Command)>,
    /// How much of each was played.
    played: [usize; 2],
}

impl Tape {
    /// Writes down what ruled the step just taken.
    fn note(&mut self, battle: &Battle, ship: ShipId) {
        let now = &battle.ship(ship).controls;
        let pilot = battle.has_pilot(ship);
        let same = |(_, by, last): &(u64, bool, Controls)| *by == pilot && last == now;
        if !self.controls.last().is_some_and(same) {
            self.controls.push((battle.ticks, pilot, now.clone()));
        }
    }

    /// Repeats what ruled the step about to be taken.
    fn play(&mut self, battle: &mut Battle, ship: ShipId) {
        while let Some((_, command)) = self
            .commands
            .get(self.played[1])
            .filter(|(tick, _)| *tick <= battle.ticks)
        {
            battle.order_wing(ship, *command);
            self.played[1] += 1;
        }
        while let Some((_, pilot, controls)) = self
            .controls
            .get(self.played[0])
            .filter(|(tick, ..)| *tick <= battle.ticks + 1)
        {
            // A person has their hands on the controls before the others think, and the
            // autopilot decides along with them.
            if *pilot {
                battle.script(ship, controls.clone());
            } else {
                battle.ships[ship.0].controls = controls.clone();
            }
            self.played[0] += 1;
        }
    }

    /// How much of each there is.
    pub fn length(&self) -> [usize; 2] {
        [self.controls.len(), self.commands.len()]
    }

    /// What was written down after the tape had this length.
    pub fn since(&self, [controls, commands]: [usize; 2]) -> Self {
        Self {
            controls: self.controls[controls..].to_vec(),
            commands: self.commands[commands..].to_vec(),
            played: [0; 2],
        }
    }

    pub fn append(&mut self, mut rest: Self) {
        self.controls.append(&mut rest.controls);
        self.commands.append(&mut rest.commands);
    }

    pub fn rewind(mut self) -> Self {
        self.played = [0; 2];
        self
    }
}

/// Reasons for time to stand still.
#[derive(Debug, Clone, Copy, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent reasons that can overlap"
)]
pub struct Hold {
    /// The player wants to think; camera and orders still work.
    pub tactical: bool,
    pub menu: bool,
    /// The window lost focus.
    pub away: bool,
    /// Some hull in this battle is still being modelled.
    pub loading: bool,
    /// Somebody else's computer is not ready yet.
    pub others: bool,
}

/// Ships one faction brings, besides the player's own.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fleet {
    /// Factions with the same side fight together.
    pub side: u8,
    pub ships: Vec<ShipClass>,
}

/// Somebody else in this battle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recruit {
    pub name: String,
    pub class: ShipClass,
    pub side: u8,
    pub loadout: Loadout,
}

/// Choices made in the menu.
#[derive(Resource, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Setup {
    pub player: ShipClass,
    /// Munitions of the player's ship.
    pub loadout: Loadout,
    /// In `Faction::ALL` order.
    pub fleets: [Fleet; 3],
    /// Nation that duels and squadrons are set up against; not ours.
    pub foe: Faction,
    pub skill: f64,
    pub place: Place,
    /// Metres between sides at the start.
    pub distance: f64,
    /// How many asteroids are scattered over the field.
    pub rocks: usize,
    /// Name of the host, shown when there are guests.
    pub captain: String,
    /// People who joined, besides whoever hosts.
    pub guests: Vec<Recruit>,
}

/// Most ships in a custom battle, guests included and craft aside. The reference machine still
/// plays it, and the reports of the network are written for this many.
pub const MAX_SHIPS: usize = 64;

impl Default for Setup {
    fn default() -> Self {
        let mut setup = Self {
            player: ShipClass::Gibraltar,
            loadout: Loadout::standard(ShipClass::Gibraltar),
            fleets: Default::default(),
            foe: Faction::Venus,
            skill: 0.2,
            place: Place::Saturn,
            distance: 16_000.0,
            rocks: 14,
            captain: String::new(),
            guests: Vec::new(),
        };
        setup.apply_duel();
        setup
    }
}

impl Setup {
    pub fn faction(&self) -> Faction {
        spec(self.player).faction
    }

    pub fn total(&self) -> usize {
        let others: usize = self.fleets.iter().map(|fleet| fleet.ships.len()).sum();
        others + 1 + self.guests.len()
    }

    /// How many of a class its nation brings.
    pub fn count(&self, class: ShipClass) -> usize {
        self.fleets[class.faction() as usize]
            .ships
            .iter()
            .filter(|other| **other == class)
            .count()
    }

    /// Adds a ship to the fleet of its nation, or takes one away.
    pub fn change_count(&mut self, class: ShipClass, change: i8) {
        let full = self.total() >= MAX_SHIPS;
        let ships = &mut self.fleets[class.faction() as usize].ships;
        if change < 0 {
            if let Some(index) = ships.iter().rposition(|other| *other == class) {
                ships.remove(index);
            }
        } else if !full {
            ships.push(class);
        }
    }

    /// Brings this many of a class, or as many as still fit.
    pub fn set_count(&mut self, class: ShipClass, count: usize) {
        let now = self.count(class);
        let change = if count < now { -1 } else { 1 };
        // More than the limit would only be refused one by one.
        for _ in 0..now.abs_diff(count).min(MAX_SHIPS) {
            self.change_count(class, change);
        }
    }

    /// Whoever the presets put on the other side. Taking a ship of that nation makes it ours,
    /// and then it is the next one.
    pub fn rival(&self) -> Faction {
        if self.foe == self.faction() {
            Faction::ALL[(self.faction() as usize + 1) % 3]
        } else {
            self.foe
        }
    }

    /// Changes who the preset in use is fought against.
    pub fn face(&mut self, nation: Faction) {
        let (total, even) = (self.total(), self.is_even(2));
        self.foe = nation;
        if even && total == 2 {
            self.apply_duel();
        } else if even {
            self.apply_even(2, total);
        }
    }

    /// Nations of the presets: our own, the rival and the one left.
    fn nation(&self, shift: usize) -> Faction {
        let (own, rival) = (self.faction(), self.rival());
        match shift {
            0 => own,
            1 => rival,
            _ => Faction::ALL[3 - own as usize - rival as usize],
        }
    }

    /// Classes of a nation around the player's own rank, one per line.
    fn peers(&self, faction: Faction, lines: &[Branch], shift: isize) -> Vec<ShipClass> {
        let rank = (self.player.rank() - 1).saturating_add_signed(shift);
        lines
            .iter()
            .map(|line| ShipClass::tree(faction)[*line as usize][rank.min(RANKS - 1)])
            .collect()
    }

    /// One enemy of the same rank.
    pub fn apply_duel(&mut self) {
        self.clear();
        let foe = self.nation(1);
        self.fleets[foe as usize].ships = self.peers(foe, &[Branch::Line], 0);
    }

    /// Shares `total` ships equally among our nation and the next ones, `nations` in all, with
    /// ships of every line around the player's own rank. Whoever is aboard one counts.
    pub fn apply_even(&mut self, nations: usize, total: usize) {
        const LINES: [Branch; 5] = [
            Branch::Line,
            Branch::Escort,
            Branch::Missiles,
            Branch::Assault,
            Branch::Gunnery,
        ];
        self.clear();
        let each = (total.min(MAX_SHIPS) / nations).max(1);
        for shift in 0..nations {
            let nation = self.nation(shift);
            let guests = self.guests.iter();
            let crewed = guests
                .filter(|guest| usize::from(guest.side.min(2)) == nation as usize)
                .count()
                + usize::from(shift == 0);
            let ranks = [0, -1].map(|below| self.peers(nation, &LINES, below));
            let line = ranks.iter().flatten().copied().cycle();
            self.fleets[nation as usize].ships = line
                .skip(crewed)
                .take(each.saturating_sub(crewed))
                .collect();
        }
    }

    /// The closest total that `nations` can share equally.
    pub fn even_total(nations: usize, wanted: usize) -> usize {
        // One against one is a duel.
        let least = if nations == 2 { 4 } else { nations };
        let shares = (wanted.min(MAX_SHIPS) + nations / 2) / nations;
        (shares * nations).clamp(least, MAX_SHIPS / nations * nations)
    }

    /// Whether the fleets are still as `apply_even` leaves them.
    pub fn is_even(&self, nations: usize) -> bool {
        let mut even = self.clone();
        even.apply_even(nations, self.total());
        even.total() == self.total() && even.fleets == self.fleets
    }

    fn clear(&mut self) {
        let before = self.own_side();
        for (index, fleet) in self.fleets.iter_mut().enumerate() {
            *fleet = Fleet {
                side: index as u8,
                ships: Vec::new(),
            };
        }
        self.keep_together(before);
    }

    /// Whoever was on our side stays on it when it gets another letter.
    fn keep_together(&mut self, before: usize) {
        let now = self.own_side() as u8;
        for guest in &mut self.guests {
            if usize::from(guest.side.min(2)) == before {
                guest.side = now;
            }
        }
    }

    /// Ships of each side that has any, the player's side and ship first and the guests
    /// ahead of the automatic captains.
    fn sides(&self) -> Vec<Vec<ShipClass>> {
        let mut sides: [Vec<ShipClass>; 3] = Default::default();
        let mine = self.own_side();
        sides[mine].push(self.player);
        for guest in &self.guests {
            sides[usize::from(guest.side.min(2))].push(guest.class);
        }
        for fleet in &self.fleets {
            sides[usize::from(fleet.side.min(2))].extend(&fleet.ships);
        }
        sides.rotate_left(mine);
        sides.into_iter().filter(|side| !side.is_empty()).collect()
    }

    /// Side of whoever hosts.
    pub fn own_side(&self) -> usize {
        usize::from(self.fleets[self.faction() as usize].side.min(2))
    }

    /// Ships of the guests, following the order in which `sides` puts them on the field.
    fn seats(&self) -> Vec<ShipId> {
        let mine = self.own_side();
        let sides = self.sides();
        // Sides that brought nothing do not show up in `sides`.
        let present: Vec<usize> = (0..3)
            .map(|shift| (mine + shift) % 3)
            .filter(|&side| {
                let crewed = self
                    .guests
                    .iter()
                    .any(|g| usize::from(g.side.min(2)) == side);
                let fleet = |f: &Fleet| usize::from(f.side.min(2)) == side && !f.ships.is_empty();
                side == mine || crewed || self.fleets.iter().any(fleet)
            })
            .collect();
        let mut taken = [0usize; 3];
        taken[mine] = 1;
        self.guests
            .iter()
            .map(|guest| {
                let side = usize::from(guest.side.min(2));
                let before: usize = present
                    .iter()
                    .zip(&sides)
                    .take_while(|(other, _)| **other != side)
                    .map(|(_, ships)| ships.len())
                    .sum();
                taken[side] += 1;
                ShipId(before + taken[side] - 1)
            })
            .collect()
    }

    /// Why this battle cannot start, if it cannot.
    pub fn problem(&self) -> Option<String> {
        if self.sides().len() < 2 {
            return Some("Escolha ao menos uma nave em um lado adversário".into());
        }
        (self.total() > MAX_SHIPS).then(|| format!("O limite é de {MAX_SHIPS} naves"))
    }

    pub fn battle(&self, seed: u64) -> Battle {
        let sides = self.sides();
        let sides: Vec<&[ShipClass]> = sides.iter().map(Vec::as_slice).collect();
        let mut battle = Battle::skirmish(seed, &sides, self.distance, self.skill);
        battle.place = self.place;
        battle.scatter_rocks(self.rocks, self.distance * 0.62 + 2_500.0);
        battle
    }
}

#[derive(Resource)]
#[expect(clippy::struct_excessive_bools, reason = "independent facts")]
pub struct Game {
    pub battle: Battle,
    pub player: ShipId,
    pub target: Option<ShipId>,
    /// Any of `hold`, or the report being read.
    pub paused: bool,
    pub hold: Hold,
    /// Simulated seconds per real second.
    pub rate: f64,
    /// Simulated seconds covered by the current frame.
    pub frame_time: f32,
    pub mode: Mode,
    /// Ship the camera follows; differs from the player's once that one is gone.
    pub focus: ShipId,
    /// Real seconds since the verdict.
    pub over_for: f32,
    pub reported: bool,
    /// No human at the helm.
    pub demo: bool,
    /// Shared with other people: time cannot stop for one of them.
    pub online: bool,
    /// What our ship and squadron were told, step by step.
    pub tape: Tape,
    /// The battle is being shown again from a tape, and nobody is in command.
    pub replay: bool,
    /// Fraction of a step elapsed since the last one.
    alpha: f64,
    debt: f64,
    /// Events of the current frame.
    pub events: Vec<Event>,
    pub verdict: Option<Verdict>,
    /// Render-space origin, in simulation coordinates.
    pub origin: DVec3,
}

impl Game {
    pub fn new(mut battle: Battle, mode: Mode, player: ShipId, demo: bool) -> Self {
        if !demo {
            battle.set_pilot(player, None);
        }
        let origin = battle.ship(player).pos;
        Self {
            battle,
            player,
            target: None,
            paused: false,
            hold: Hold::default(),
            rate: 1.0,
            frame_time: 0.0,
            mode,
            focus: player,
            over_for: 0.0,
            reported: false,
            demo,
            online: false,
            tape: Tape::default(),
            replay: false,
            alpha: 0.0,
            debt: 0.0,
            events: Vec::new(),
            verdict: None,
            origin,
        }
    }

    /// The same battle from the start, played from its tape.
    pub fn again(plan: &Plan, tape: Tape) -> Self {
        let mut game = Self::new(plan.battle().0, plan.mode, ShipId(0), false);
        (game.tape, game.replay) = (tape, true);
        game
    }

    /// Takes a step as it was lived the first time.
    pub fn relive_step(&mut self) {
        self.tape.play(&mut self.battle, self.player);
        self.battle.step();
        // Nobody is watching: old sparks and sounds would only pile up.
        self.battle.events.clear();
    }

    /// Takes a step of a battle that is ours alone, and writes down what ruled it.
    #[cfg(test)]
    pub fn live_step(&mut self) {
        self.battle.step();
        self.tape.note(&self.battle, self.player);
    }

    /// The battle stops being a replay and goes on from here, once the player says so.
    pub fn take_command(&mut self) {
        self.replay = false;
        self.hold.menu = true;
    }

    /// Whether what happened can be shown again: lessons change the battle on their own, and in
    /// a shared one the orders of the others are not on our tape.
    pub fn can_replay(&self) -> bool {
        !self.online && !matches!(self.mode, Mode::Lesson(_)) && !self.tape.controls.is_empty()
    }

    /// Passes an order to our squadron.
    pub fn order(&mut self, command: Command) {
        self.tape.commands.push((self.battle.ticks, command));
        self.battle.order_wing(self.player, command);
    }

    /// The player's ship can no longer do anything, or never could.
    pub fn is_out(&self) -> bool {
        self.replay || !self.me().is_effective()
    }

    /// Ship on screen.
    pub fn watched(&self) -> &Ship {
        self.battle.ship(self.focus)
    }

    /// The camera is with one of our craft while our own ship fights on.
    pub fn is_aside(&self) -> bool {
        self.focus != self.player && !self.is_out()
    }

    /// The ship whose fate is on screen: our own, or the one being followed after losing it.
    pub fn subject(&self) -> &Ship {
        if self.is_out() {
            self.watched()
        } else {
            self.me()
        }
    }

    /// Puts the camera on a ship, or back on our own.
    pub fn watch(&mut self, ship: ShipId) {
        self.focus = ship;
    }

    /// Moves the camera to the next friendly ship still in the fight.
    pub fn watch_next(&mut self) {
        let team = self.me().team;
        let count = self.battle.ships.len();
        let next = (1..=count)
            .map(|shift| (self.focus.0 + shift) % count)
            .find(|&index| {
                let ship = &self.battle.ships[index];
                (self.replay || ship.team == team) && ship.is_effective()
            });
        if let Some(index) = next {
            self.focus = ShipId(index);
        }
    }

    /// Ends the battle now, with whatever the outcome looks like.
    pub fn conclude(&mut self) {
        if self.verdict.is_none() {
            if self.mode == Mode::Campaign {
                // Whoever can still fly saves themselves; the campaign goes on with them.
                self.battle.concede(0);
            }
            self.verdict = Some(match self.battle.verdict() {
                Verdict::Ongoing => Verdict::Won(1),
                decided @ (Verdict::Won(_) | Verdict::Draw) => decided,
            });
        }
        self.over_for = f32::INFINITY;
    }

    pub fn me(&self) -> &Ship {
        self.battle.ship(self.player)
    }

    /// How much our side knows about a ship. Once we are out, there is nothing left to hide.
    pub fn track(&self, ship: ShipId) -> Track {
        let side = if self.is_out() {
            self.battle.ship(ship).team
        } else {
            self.me().team
        };
        self.battle.track(side, ship)
    }

    /// Name of a ship, or the number of the contact while we do not know who it is.
    pub fn call(&self, id: ShipId) -> String {
        if self.track(id).known == Known::Name {
            return self.battle.ship(id).name.clone();
        }
        let mine = self.me().team;
        let before = &self.battle.ships[..=id.0];
        let number = before.iter().filter(|ship| ship.team != mine).count();
        format!("Contato {number}")
    }

    /// Interpolates between the last two simulation steps.
    pub fn blend(&self, previous: DVec3, current: DVec3) -> DVec3 {
        previous.lerp(current, self.alpha)
    }

    pub fn position(&self, ship: &Ship) -> DVec3 {
        self.blend(ship.prev_pos, ship.pos)
    }

    pub fn rotation(&self, ship: &Ship) -> DQuat {
        ship.prev_rot.slerp(ship.rot, self.alpha)
    }

    /// Where something that is at `position` in the latest step appears on screen now.
    /// Frames fall between steps, and at orbital speeds a step is worth several metres.
    pub fn on_screen(&self, position: DVec3, velocity: DVec3) -> DVec3 {
        position - velocity * ((1.0 - self.alpha) * DT)
    }

    /// Moment of the battle the screen shows, a little behind the latest step.
    pub fn moment(&self) -> f64 {
        self.battle.time - (1.0 - self.alpha) * DT
    }

    /// Simulation position to render space.
    pub fn place(&self, position: DVec3) -> Vec3 {
        (position - self.origin).as_vec3()
    }

    pub fn ship_transform(&self, ship: &Ship) -> Transform {
        Transform::from_translation(self.place(self.position(ship)))
            .with_rotation(self.rotation(ship).as_quat())
    }

    /// Hands the helm to the computer or back.
    pub fn toggle_autopilot(&mut self) {
        self.demo = !self.demo;
        let pilot = self
            .demo
            .then(|| Pilot::new(0.8, self.battle.time.to_bits()));
        self.battle.set_pilot(self.player, pilot);
    }
}

pub fn step_battle(
    time: Res<Time>,
    options: Res<super::Options>,
    mut game: ResMut<Game>,
    mut online: ResMut<Online>,
) {
    let game = &mut *game;
    if let Some(rate) = options.rate {
        game.rate = rate;
    }
    game.events.clear();
    let hold = game.hold;
    let alone = !game.online && (hold.tactical || hold.menu || hold.away);
    game.paused = alone || hold.loading || hold.others || game.reported;
    game.frame_time = 0.0;
    if game.paused {
        return;
    }
    if game.online {
        game.rate = online.rate();
    }
    let elapsed = time.delta_secs_f64() * game.rate;
    game.frame_time = elapsed as f32;
    // Drop time instead of spiralling when a frame takes too long.
    game.debt = (game.debt + elapsed).min(DT * 6.0 * game.rate.max(1.0));
    while game.debt >= DT {
        online.before_step(&mut game.battle);
        if game.replay {
            game.tape.play(&mut game.battle, game.player);
        }
        game.battle.step();
        if !game.replay && !game.online {
            game.tape.note(&game.battle, game.player);
        }
        online.after_step(&game.battle);
        game.debt -= DT;
    }
    game.alpha = game.debt / DT;
    game.events.append(&mut game.battle.events);
    game.events.extend(online.take_events());
    let shown = game.battle.ship(game.focus);
    game.origin = shown.prev_pos.lerp(shown.pos, game.alpha);
    // Only the original of a shared battle knows how it is going.
    if game.verdict.is_none() && !game.battle.is_replica() {
        match game.battle.verdict() {
            Verdict::Ongoing => {}
            verdict @ (Verdict::Won(_) | Verdict::Draw) => game.verdict = Some(verdict),
        }
    }
    let lost = game
        .target
        .is_none_or(|target| !game.battle.ship(target).is_effective());
    if lost {
        game.target = nearest_enemy(game);
    }
}

fn nearest_enemy(game: &Game) -> Option<ShipId> {
    let me = game.me();
    game.battle
        .ships
        .iter()
        .filter(|ship| ship.is_foe_of(me.team) && ship.is_effective())
        .min_by(|a, b| {
            let distance = |ship: &Ship| ship.pos.distance_squared(me.pos);
            let small = a.berth.is_some().cmp(&b.berth.is_some());
            small.then(distance(a).total_cmp(&distance(b)))
        })
        .map(|ship| ship.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tape_gives_the_same_battle_again() {
        use crate::sim::ai::{Formation, Word};
        let mut setup = Setup::default();
        setup.apply_even(2, 8);
        let plan = Plan {
            seed: 12,
            ..Plan::new(Mode::Custom, &setup)
        };
        let mut game = Game::new(plan.battle().0, plan.mode, ShipId(0), false);
        for step in 0..60 * 50 {
            match step {
                300 => game.order(Command {
                    to: None,
                    word: Word::Form(Formation::Wall),
                }),
                // Somebody flies by hand, then leaves it to the computer.
                900 => game.battle.ships[0].controls.throttle = 1.4,
                1_500 | 2_400 => game.toggle_autopilot(),
                _ => {}
            }
            game.battle.step();
            game.tape.note(&game.battle, game.player);
        }
        assert!(game.can_replay());
        let mut again = Game::again(&plan, game.tape.clone().rewind());
        assert!(again.is_out(), "nobody is in command of a replay");
        for _ in 0..60 * 50 {
            again.tape.play(&mut again.battle, again.player);
            again.battle.step();
        }
        for (one, other) in game.battle.ships.iter().zip(&again.battle.ships) {
            assert_eq!(one.pos, other.pos, "{}", one.name);
            assert_eq!(one.destroyed, other.destroyed);
        }
        assert_eq!(game.battle.tallies, again.battle.tallies);
    }

    #[test]
    fn leaving_a_campaign_battle_saves_the_ships_that_can_fly() {
        let mut setup = Setup::default();
        setup.apply_even(2, 8);
        let mut game = Game::new(setup.battle(4), Mode::Campaign, ShipId(0), false);
        game.battle.ships[0].destroyed = true;
        game.conclude();
        assert_eq!(game.verdict, Some(Verdict::Won(1)));
        let ours = game
            .battle
            .ships
            .iter()
            .filter(|ship| ship.team == 0)
            .skip(1);
        assert!(ours.clone().count() > 0);
        for ship in ours {
            assert!(ship.withdrawn, "{} was left behind", ship.name);
        }
    }

    #[test]
    fn player_leads_the_first_side() {
        let mut setup = Setup {
            player: ShipClass::Iapetus,
            ..default()
        };
        setup.apply_even(3, 9);
        let battle = setup.battle(1);
        assert_eq!(battle.ships[0].spec.class, ShipClass::Iapetus);
        assert_eq!(battle.ships.len(), setup.total());
        for side in 0..3 {
            let count = battle.ships.iter().filter(|s| s.team == side).count();
            assert_eq!(count, 3, "side {side}");
        }
    }

    fn recruit(name: &str, class: ShipClass, side: u8) -> Recruit {
        Recruit {
            name: name.into(),
            class,
            side,
            loadout: Loadout::standard(class),
        }
    }

    #[test]
    fn two_squadrons_fight_whoever_was_picked() {
        let mut setup = Setup {
            player: ShipClass::Ovda,
            ..default()
        };
        setup.apply_even(2, 16);
        let ships = |setup: &Setup| [0, 1, 2].map(|nation| setup.fleets[nation].ships.len());
        // Venus against itself makes no sense: the next nation steps in.
        assert_eq!((setup.rival(), ships(&setup)), (Faction::Saturn, [0, 7, 8]));
        setup.face(Faction::Earth);
        assert_eq!((setup.rival(), ships(&setup)), (Faction::Earth, [8, 7, 0]));
        assert!(setup.is_even(2) && setup.total() == 16);
        setup.apply_even(3, 9);
        assert_eq!(ships(&setup), [3, 2, 3]);
        setup.apply_duel();
        setup.face(Faction::Saturn);
        assert_eq!(ships(&setup), [0, 0, 1]);
        // Fleets put together by hand stay as they are.
        setup.change_count(ShipClass::Gibraltar, 1);
        let before = ships(&setup);
        setup.face(Faction::Earth);
        assert_eq!(ships(&setup), before);
    }

    fn shared(mode: Mode, campaign: Option<Campaign>) -> Plan {
        let mut setup = Setup {
            player: ShipClass::Iapetus,
            captain: "Ana".into(),
            ..default()
        };
        setup.apply_even(3, 9);
        setup.guests = vec![
            recruit("Beto", ShipClass::Sif, 0),
            recruit("Caio", ShipClass::Atlantic, 2),
            recruit("Duda", ShipClass::Themis, 0),
        ];
        Plan {
            campaign,
            seed: 77,
            ..Plan::new(mode, &setup)
        }
    }

    #[test]
    fn every_guest_gets_a_ship_of_their_own_in_every_mode() {
        let campaign = Campaign::ready_to_fight();
        let mut modes: Vec<(Mode, Option<Campaign>)> = (0..OPERATIONS.len())
            .map(|index| (Mode::Operation(index), None))
            .collect();
        modes.extend([
            (Mode::Custom, None),
            (Mode::Survival, None),
            (Mode::Campaign, Some(campaign)),
        ]);
        for (mode, campaign) in modes {
            let plan = shared(mode, campaign);
            let (battle, seats) = plan.battle();
            assert_eq!(seats.len(), 3, "{mode:?}");
            for (index, (seat, guest)) in seats.iter().zip(&plan.setup.guests).enumerate() {
                let ship = battle.ship(*seat);
                assert!(seat.0 > 0 && !seats[..index].contains(seat), "{mode:?}");
                assert!(
                    ship.name.ends_with(&format!("({})", guest.name)),
                    "{mode:?}"
                );
                if mode != Mode::Campaign {
                    assert_eq!(ship.spec.class, guest.class, "{mode:?}");
                }
                let together = ship.team == battle.ships[0].team;
                let expected =
                    mode != Mode::Custom || usize::from(guest.side) == plan.setup.own_side();
                assert_eq!(together, expected, "{mode:?}: {}", guest.name);
            }
            assert_eq!(battle.verdict(), Verdict::Ongoing, "{mode:?}");
            // Host and guests build it on their own, so it has to come out the same.
            let (again, _) = plan.battle();
            for (one, other) in battle.ships.iter().zip(&again.ships) {
                assert!(one.name == other.name && one.pos == other.pos, "{mode:?}");
            }
            for (index, ship) in battle.ships.iter().enumerate() {
                for other in &battle.ships[index + 1..] {
                    let room = ship.spec.radius + other.spec.radius;
                    assert!(
                        ship.pos.distance(other.pos) > room,
                        "{mode:?}: {} on top of {}",
                        ship.name,
                        other.name
                    );
                }
            }
        }
    }

    #[test]
    fn alone_nothing_changes() {
        let mut plan = shared(Mode::Operation(1), None);
        plan.setup.guests.clear();
        let (battle, seats) = plan.battle();
        assert_eq!(seats, []);
        assert!(!battle.ships[0].name.contains("Ana"));
        let solo = OPERATIONS[1].battle(
            plan.setup.player,
            plan.setup.skill,
            plan.setup.place,
            plan.seed,
        );
        assert_eq!(battle.ships.len(), solo.ships.len());
    }

    #[test]
    fn nobody_loads_more_than_the_magazines_hold() {
        use crate::sim::arms::Missile;
        let class = ShipClass::Iapetus;
        let mut fair = Loadout::standard(class);
        fair.change_missile(class, 0, -5);
        let mut packed = fair.clone();
        packed.missiles.lots[0].1 = 900;
        let mut foreign = fair.clone();
        foreign.missiles.lots[0].0 = Missile::Harmata;
        for (loadout, kept) in [(fair, true), (packed, false), (foreign, false)] {
            let mut plan = shared(Mode::Custom, None);
            plan.setup.loadout = loadout.clone();
            plan.setup.guests[0].class = class;
            plan.setup.guests[0].loadout = loadout.clone();
            let expected = if kept {
                loadout.missiles
            } else {
                Loadout::standard(class).missiles
            };
            let (battle, seats) = plan.battle();
            for seat in [ShipId(0), seats[0]] {
                assert_eq!(battle.ship(seat).torpedoes, expected);
            }
        }
    }

    #[test]
    fn guests_only_bring_craft_their_hangars_take() {
        let class = ShipClass::Labrador;
        for (craft, kept) in [(ShipClass::Albatross, true), (ShipClass::Erinys, false)] {
            let mut plan = shared(Mode::Custom, None);
            let mut loadout = Loadout::standard(class);
            loadout.flights = Some([craft; 2]);
            plan.setup.guests[0].class = class;
            plan.setup.guests[0].loadout = loadout;
            let (battle, seats) = plan.battle();
            let aboard: Vec<ShipClass> = battle
                .ships
                .iter()
                .filter(|ship| ship.berth.is_some_and(|berth| berth.carrier == seats[0]))
                .map(|ship| ship.spec.class)
                .collect();
            assert_eq!(aboard.len(), 6);
            assert_eq!(aboard.iter().all(|other| *other == craft), kept);
            assert!(
                aboard
                    .iter()
                    .all(|other| other.faction() == class.faction())
            );
        }
    }

    #[test]
    fn factions_can_share_a_side() {
        let mut setup = Setup::default();
        setup.apply_even(3, 9);
        setup.fleets[1].side = 0;
        let battle = setup.battle(1);
        assert_eq!(battle.ships.iter().filter(|s| s.team == 0).count(), 6);
        assert!(battle.ships.iter().all(|s| s.team < 2));
    }

    #[test]
    fn battles_without_an_opponent_or_too_large_are_refused() {
        let mut setup = Setup::default();
        assert!(setup.problem().is_none());
        setup.fleets = std::array::from_fn(|_| Fleet {
            side: 0,
            ships: vec![ShipClass::Bosporus; 4],
        });
        assert!(setup.problem().is_some());
        setup.fleets[1].side = 1;
        assert!(setup.problem().is_none());
        setup.fleets[1].ships = vec![ShipClass::Akna; MAX_SHIPS];
        assert!(setup.problem().is_some());
        setup.apply_even(2, MAX_SHIPS);
        assert_eq!(setup.total(), MAX_SHIPS);
        assert!(setup.problem().is_none());
        let battle = setup.battle(1);
        let count = |team| battle.ships.iter().filter(|s| s.team == team).count();
        assert_eq!([0, 1].map(count), [32; 2]);
        for (index, ship) in battle.ships.iter().enumerate() {
            for other in &battle.ships[index + 1..] {
                assert!(
                    ship.pos.distance(other.pos) > 400.0,
                    "{} on {}",
                    ship.name,
                    other.name
                );
                assert_ne!(ship.name, other.name);
            }
        }
        // One more person would be one ship too many, until the fleets make room.
        setup.guests = vec![recruit("Beto", ShipClass::Sif, 0)];
        assert!(setup.problem().is_some());
        setup.apply_even(2, MAX_SHIPS);
        assert_eq!(setup.total(), MAX_SHIPS);
        assert!(setup.problem().is_none());
    }

    #[test]
    fn a_total_is_shared_equally_among_the_nations() {
        let friends = [
            vec![],
            vec![recruit("Beto", ShipClass::Sif, 0)],
            vec![
                recruit("Beto", ShipClass::Sif, 2),
                recruit("Caio", ShipClass::Atlantic, 1),
                recruit("Duda", ShipClass::Themis, 1),
            ],
        ];
        for guests in friends {
            for (nations, total) in [(2, 8), (2, 32), (2, 64), (3, 9), (3, 30), (3, 63)] {
                let mut setup = Setup {
                    player: ShipClass::Iapetus,
                    guests: guests.clone(),
                    ..default()
                };
                setup.apply_even(nations, total);
                let battle = setup.battle(1);
                let mut sides = [0; 3];
                for ship in &battle.ships {
                    sides[usize::from(ship.team)] += 1;
                }
                let strays = setup.total() - total;
                let full = sides.iter().filter(|side| **side == total / nations);
                assert_eq!(full.count(), nations, "{nations} of {total}: {sides:?}");
                // Only somebody on a side that is not fighting makes it larger.
                assert_eq!(strays, sides.iter().sum::<usize>() - total);
                assert!(strays <= if nations == 3 { 0 } else { 2 });
                assert!(setup.is_even(nations) || strays > 0);
            }
        }
    }

    #[test]
    fn any_total_is_rounded_to_one_that_can_be_shared() {
        let rounded =
            |nations, wanted: [usize; 7]| wanted.map(|wanted| Setup::even_total(nations, wanted));
        let wanted = [0, 1, 7, 10, 31, 64, 99_999];
        assert_eq!(rounded(2, wanted), [4, 4, 8, 10, 32, 64, 64]);
        assert_eq!(rounded(3, wanted), [3, 3, 6, 9, 30, 63, 63]);
    }

    #[test]
    fn a_count_that_does_not_fit_stops_at_the_limit() {
        let mut setup = Setup::default();
        setup.set_count(ShipClass::Akna, 12);
        assert_eq!(setup.count(ShipClass::Akna), 12);
        setup.set_count(ShipClass::Akna, 5);
        assert_eq!(setup.count(ShipClass::Akna), 5);
        setup.set_count(ShipClass::Akna, 99_999);
        assert_eq!(setup.total(), MAX_SHIPS);
        setup.set_count(ShipClass::Akna, 0);
        assert_eq!(setup.count(ShipClass::Akna), 0);
    }

    #[test]
    fn a_fleet_changed_by_hand_is_no_longer_even() {
        let mut setup = Setup::default();
        setup.apply_even(3, 18);
        assert!(setup.is_even(3) && !setup.is_even(2));
        setup.change_count(ShipClass::Akna, 1);
        assert!(!setup.is_even(3));
    }
}
