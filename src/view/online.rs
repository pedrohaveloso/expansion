//! Playing with other people: the room, the code that opens it, and the thread between the
//! network and the battle on screen.

use super::Options;
use super::campaign::Journey;
use super::game::{Game, MAX_SHIPS, Mode, Plan, Recruit, Screen, Setup, launch, step_battle};
use super::glyphs::{self, Glyph};
use super::menu::{CONTENT, Page, page_title};
use super::portraits::close_up;
use super::tree::Progress;
use super::ui::{
    Clickable, Drawing, GOOD, Style, Tone, WARN, clickable, column, row, set_text, tone_of,
};
use crate::campaign::Campaign;
use crate::net::guest::Guest;
use crate::net::host::Host;
use crate::net::link::{HOST, IDLE, Lane, Link, Notice, PeerId, Reach, Trouble};
use crate::net::wire::{
    Bulletin, Input, Lobby, MAX_PLAYERS, PROTOCOL, Player, Start, ToGuest, ToHost, clean_name,
    decode, encode,
};
use crate::sim::ai::{Command, Pilot};
use crate::sim::field::Rock;
use crate::sim::replica::Newcomer;
use crate::sim::scenario::OPERATIONS;
use crate::sim::spec::{Faction, ShipClass, spec};
use crate::sim::stores::Loadout;
use crate::sim::{Battle, Event, ShipId};
use crate::store;
use bevy::clipboard::Clipboard;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};
use serde::{Deserialize, Serialize};
use std::time::Instant;

const FILE: &str = "online.json";
/// Longest wait for a slow computer before the battle starts without it, seconds.
const PATIENCE: f32 = 40.0;
/// Seconds between updates of the room.
const ROOM_PACE: f32 = 0.2;
/// Steps without news from the host after which the picture stops.
const LONGEST_GUESS: u64 = 90;
/// Letters in a name.
const NAME_LENGTH: usize = 16;

/// What this player told us once and should not have to repeat.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
struct Profile {
    name: String,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            name: "Comandante".into(),
        }
    }
}

struct Person {
    id: PeerId,
    name: String,
    class: ShipClass,
    side: u8,
    /// Side they last asked for. The host may have put them on another one since.
    asked: Option<u8>,
    loadout: Loadout,
    line: Option<(f64, bool)>,
    /// Chose to leave the battle under way, so it does not call them back.
    left: bool,
}

struct Room {
    link: Link,
    code: Option<String>,
    people: Vec<Person>,
    /// Connected but not introduced yet, and since when.
    strangers: Vec<(PeerId, Instant)>,
    /// Side of the host, which those beside them follow when it changes.
    own: u8,
    /// Guests of the battle under way.
    table: Option<Host>,
    battles: u32,
    /// What each guest was last told, to send only what changed.
    told: Vec<(PeerId, Lobby)>,
    waited: f32,
    verdict_sent: bool,
}

#[expect(clippy::struct_excessive_bools, reason = "independent facts")]
struct Visit {
    link: Link,
    connected: bool,
    retrying: bool,
    lobby: Option<Box<Lobby>>,
    table: Option<Guest>,
    /// Class, side and munitions as last sent.
    told: Option<(ShipClass, u8, Loadout)>,
    side: u8,
    ready: bool,
    /// The battle was built but is not on screen yet.
    fresh: bool,
    /// Frames since the battle was put on screen.
    settled: u32,
    line: Option<(f64, bool)>,
}

enum Role {
    Alone,
    Host(Room),
    Guest(Box<Visit>),
}

#[derive(Resource)]
pub struct Online {
    role: Role,
    profile: Profile,
    editing: bool,
    /// Why the last attempt ended.
    trouble: Option<&'static str>,
    /// Events that came from the host, to be shown with our own.
    events: Vec<Event>,
    /// Look of the page on screen, to rebuild it only when something changes.
    drawn: String,
}

impl Default for Online {
    fn default() -> Self {
        Self {
            role: Role::Alone,
            profile: Profile::default(),
            editing: false,
            trouble: None,
            events: Vec::new(),
            drawn: String::new(),
        }
    }
}

fn say<T: Serialize>(link: &Link, to: PeerId, lane: Lane, message: &T) {
    if let Some(bytes) = encode(message) {
        link.send(to, lane, bytes);
    }
}

impl Online {
    /// Simulated seconds per real second in a shared battle.
    pub fn rate(&self) -> f64 {
        match &self.role {
            Role::Guest(visit) => visit.table.as_ref().map_or(1.0, Guest::rate),
            Role::Alone | Role::Host(_) => 1.0,
        }
    }

    pub fn before_step(&mut self, battle: &mut Battle) {
        if let Role::Host(room) = &mut self.role
            && let Some(table) = &mut room.table
        {
            table.before_step(battle);
        }
    }

    pub fn after_step(&mut self, battle: &Battle) {
        if let Role::Guest(visit) = &mut self.role
            && let Some(table) = &mut visit.table
        {
            let input = table.after_step(battle);
            say(&visit.link, HOST, Lane::Swift, &input);
        }
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    pub fn order(&self, command: Command) {
        if let Role::Guest(visit) = &self.role {
            say(&visit.link, HOST, Lane::Steady, &ToHost::Order(command));
        }
    }

    /// Whether the battle being prepared takes any ship of the trees.
    pub fn is_open_choice(&self) -> bool {
        let Role::Guest(visit) = &self.role else {
            return false;
        };
        let mode = visit.lobby.as_ref().and_then(|lobby| lobby.mode);
        matches!(mode, None | Some(Mode::Custom))
    }

    /// Whether the page of the room shows a ship of ours to choose.
    pub fn wants_own_ship(&self) -> bool {
        let Role::Guest(visit) = &self.role else {
            return false;
        };
        let lobby = visit.lobby.as_ref().filter(|_| visit.connected);
        lobby.is_some_and(|lobby| lobby.mode != Some(Mode::Campaign))
    }

    pub fn is_guest(&self) -> bool {
        matches!(self.role, Role::Guest(_))
    }

    /// Typing a name: the keys belong to it.
    pub fn is_typing(&self) -> bool {
        self.editing
    }

    /// Whether whoever fights here is waiting for somebody, in words.
    pub fn waiting(&self) -> &'static str {
        match &self.role {
            Role::Guest(visit) if visit.retrying || !visit.connected => {
                "Conexão perdida: tentando voltar"
            }
            Role::Guest(visit) if visit.table.as_ref().is_some_and(Guest::is_underway) => {
                "Sem notícias do anfitrião"
            }
            Role::Alone | Role::Host(_) | Role::Guest(_) => "Esperando os outros jogadores",
        }
    }

    /// Who is in this battle, whoever hosts it first; empty for a battle of one. `class` is
    /// our own ship.
    pub fn players(&self, class: ShipClass) -> Vec<Companion> {
        let companion = |(index, player): (usize, &Player)| Companion {
            name: player.name.clone(),
            class: player.class,
            // Guests only know how far they are from the host.
            line: (index == 0).then_some(0),
        };
        match &self.role {
            Role::Alone => Vec::new(),
            Role::Guest(visit) => {
                let players = visit.lobby.iter().flat_map(|lobby| &lobby.players);
                players.enumerate().map(companion).collect()
            }
            Role::Host(room) => {
                let me = Companion {
                    name: self.profile.name.clone(),
                    class,
                    line: None,
                };
                let people = room.people.iter().enumerate();
                let guests = people.map(|(index, person)| Companion {
                    name: person.name.clone(),
                    class: person.class,
                    line: Some(index),
                });
                std::iter::once(me).chain(guests).collect()
            }
        }
    }

    /// One line for the other pages of the menu.
    fn banner(&self) -> String {
        match &self.role {
            Role::Alone => String::new(),
            Role::Host(room) => match room.people.len() {
                0 => "Sala aberta: só você".into(),
                1 => format!("Na sala: você e {}", room.people[0].name),
                guests => format!("Na sala: você e mais {guests}"),
            },
            Role::Guest(_) => "Na sala de outra pessoa".into(),
        }
    }
}

fn line(measured: Option<(f64, bool)>) -> String {
    measured.map_or_else(
        || "conectando".into(),
        |(seconds, direct)| {
            let way = if direct { "direta" } else { "por servidor" };
            format!("{:.0} ms, conexão {way}", seconds * 1000.0)
        },
    )
}

fn explain(trouble: Trouble) -> &'static str {
    match trouble {
        Trouble::NoNetwork => "Não foi possível abrir a conexão neste computador.",
        Trouble::BadCode => "Isso não é um código de sala. Copie o código inteiro e tente de novo.",
        Trouble::Unreachable => "Ninguém respondeu. Confira se a sala ainda está aberta.",
        Trouble::Full => "A sala está cheia.",
        Trouble::HostGone => "A sala foi fechada.",
    }
}

pub struct OnlinePlugin;

impl Plugin for OnlinePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Online {
            profile: store::load::<Profile>(FILE).unwrap_or_default(),
            ..Online::default()
        })
        .add_systems(Startup, obey_switches)
        .add_systems(
            Update,
            (gather, share_room, start_when_met)
                .chain()
                .before(step_battle)
                .run_if(not(in_state(Screen::Loading))),
        )
        .add_systems(OnEnter(Screen::Battle), seat_everybody)
        .add_systems(OnExit(Screen::Battle), leave_table)
        .add_systems(
            Update,
            (
                wait_for_others.before(step_battle),
                broadcast.after(step_battle),
            )
                .run_if(in_state(Screen::Battle)),
        )
        .add_systems(
            Update,
            (
                (type_name, refresh_page)
                    .chain()
                    .before(super::menu::show_page)
                    .run_if(in_state(Screen::Menu)),
                (write_lines, light_letters.run_if(resource_exists::<Style>)).in_set(Drawing::Fill),
            ),
        );
    }
}

/// `--host` and `--join`, for rehearsals without anybody at the mouse.
fn obey_switches(options: Res<Options>, mut online: ResMut<Online>, mut page: ResMut<Page>) {
    if options.host {
        online.open_room();
        // A page may be asked for too, to see it with the room open.
        if options.page == 0 {
            *page = Page::Online;
        }
    } else if let Some(code) = &options.join {
        online.enter_room(code);
        *page = Page::Online;
    }
}

/// With `--host --demo`, starts the chosen mode as soon as somebody arrives.
fn start_when_met(
    commands: Commands,
    options: Res<Options>,
    online: Res<Online>,
    setup: Res<Setup>,
    screen: Res<State<Screen>>,
    next: ResMut<NextState<Screen>>,
    mut done: Local<bool>,
) {
    let waiting = options.host && options.demo && !*done && *screen.get() == Screen::Menu;
    let expected = options.guests.max(1);
    if !waiting || setup.guests.len() < expected || online.is_guest() {
        return;
    }
    *done = true;
    launch(
        commands,
        &Plan::new(options.battle_mode(), &setup),
        true,
        next,
    );
}

impl Online {
    fn open_room(&mut self) {
        self.trouble = None;
        self.role = Role::Host(Room {
            link: Link::host(MAX_PLAYERS - 1, Reach::Internet),
            code: None,
            people: Vec::new(),
            strangers: Vec::new(),
            own: 0,
            table: None,
            battles: 0,
            told: Vec::new(),
            waited: 0.0,
            verdict_sent: false,
        });
    }

    fn enter_room(&mut self, code: &str) {
        self.trouble = None;
        self.role = Role::Guest(Box::new(Visit {
            link: Link::join(code, Reach::Internet),
            connected: false,
            retrying: false,
            lobby: None,
            table: None,
            told: None,
            side: 0,
            ready: false,
            fresh: false,
            settled: 0,
            line: None,
        }));
    }
}

/// Reads everything the network brought since the last frame.
fn gather(
    mut commands: Commands,
    mut online: ResMut<Online>,
    mut setup: ResMut<Setup>,
    mut game: Option<ResMut<Game>>,
    plan: Option<Res<Plan>>,
    screen: Res<State<Screen>>,
    options: Res<Options>,
    mut page: ResMut<Page>,
    mut next: ResMut<NextState<Screen>>,
) {
    let online = &mut *online;
    let fighting = *screen.get() == Screen::Battle;
    let mut ended = None;
    match &mut online.role {
        Role::Alone => return,
        Role::Host(room) => {
            for notice in room.link.notices() {
                let battle = game
                    .as_deref_mut()
                    .filter(|_| fighting)
                    .map(|game| &mut game.battle);
                if let Some(trouble) = room.hear(notice, battle) {
                    ended = Some(trouble);
                }
            }
            room.dismiss_strangers(Instant::now());
            if let (true, Some(game), Some(plan)) = (fighting, game.as_deref_mut(), &plan)
                && game.verdict.is_none()
            {
                room.fill_vacancies(&mut game.battle, plan);
            }
            room.follow_host(setup.own_side() as u8);
            let guests: Vec<Recruit> = room
                .people
                .iter()
                .map(|person| Recruit {
                    name: person.name.clone(),
                    class: person.class,
                    side: person.side,
                    loadout: person.loadout.clone(),
                })
                .collect();
            if setup.guests != guests || setup.captain != online.profile.name {
                setup.guests = guests;
                setup.captain.clone_from(&online.profile.name);
            }
        }
        Role::Guest(visit) => {
            for notice in visit.link.notices() {
                let news = match notice {
                    Notice::Joined(_) => {
                        visit.greet(&online.profile.name);
                        continue;
                    }
                    Notice::Left(_) => {
                        visit.connected = false;
                        continue;
                    }
                    Notice::Retrying => {
                        visit.retrying = true;
                        continue;
                    }
                    Notice::Quality(_, seconds, direct) => {
                        visit.line = Some((seconds, direct));
                        continue;
                    }
                    Notice::Failed(trouble) => {
                        ended = Some(explain(trouble));
                        break;
                    }
                    Notice::Open { .. } => continue,
                    Notice::Message(_, lane, bytes) => (lane, bytes),
                };
                let current = game.as_deref_mut().filter(|_| fighting);
                match visit.hear(news.0, &news.1, current, &mut online.events) {
                    Heard::Nothing => {}
                    Heard::Trouble(trouble) => ended = Some(trouble),
                    Heard::Start(start) => {
                        if let Some((game, plan)) = visit.sit(*start, options.demo) {
                            commands.insert_resource(game);
                            commands.insert_resource(plan);
                            *page = Page::Online;
                            next.set(Screen::Battle);
                        } else {
                            ended =
                                Some("O anfitrião enviou uma batalha que este jogo não entende.");
                        }
                    }
                    Heard::Closed => {
                        visit.table = None;
                        // Whoever is reading the report leaves when done.
                        if fighting && game.as_ref().is_some_and(|game| !game.reported) {
                            next.set(Screen::Menu);
                        }
                    }
                }
            }
            if !setup.guests.is_empty() {
                setup.guests.clear();
            }
        }
    }
    if let Some(trouble) = ended {
        if online.is_guest() && fighting && game.is_some_and(|game| game.online && !game.reported) {
            next.set(Screen::Menu);
        }
        online.role = Role::Alone;
        online.trouble = Some(trouble);
        setup.guests.clear();
        *page = Page::Online;
    }
}

impl Room {
    fn hear(&mut self, notice: Notice, mut battle: Option<&mut Battle>) -> Option<&'static str> {
        match notice {
            Notice::Open { code } => {
                info!("room open, code: {code}");
                self.code = Some(code);
            }
            Notice::Failed(trouble) => return Some(explain(trouble)),
            // Nobody counts before saying hello.
            Notice::Joined(id) => self.strangers.push((id, Instant::now())),
            Notice::Retrying => {}
            Notice::Left(id) => {
                self.people.retain(|person| person.id != id);
                self.strangers.retain(|(other, _)| *other != id);
                self.told.retain(|(other, _)| *other != id);
                if let (Some(table), Some(battle)) = (&mut self.table, &mut battle) {
                    table.vacate(id, battle);
                }
            }
            Notice::Quality(id, seconds, direct) => {
                if let Some(person) = self.people.iter_mut().find(|person| person.id == id) {
                    person.line = Some((seconds, direct));
                }
            }
            Notice::Message(id, Lane::Swift, bytes) => {
                if let Some(input) = decode::<Input>(&bytes)
                    && let (Some(table), Some(battle)) = (&mut self.table, battle)
                {
                    table.receive(id, &input, battle);
                }
            }
            Notice::Message(id, Lane::Steady, bytes) => match decode::<ToHost>(&bytes) {
                Some(message) => self.answer(id, message, battle),
                None => self.link.drop_peer(id),
            },
        }
        None
    }

    fn answer(&mut self, id: PeerId, message: ToHost, battle: Option<&mut Battle>) {
        match message {
            ToHost::Hello { protocol, name } => {
                if protocol != PROTOCOL {
                    let reply = ToGuest::WrongVersion { protocol: PROTOCOL };
                    say(&self.link, id, Lane::Steady, &reply);
                    return;
                }
                if self.people.iter().any(|person| person.id == id) {
                    return;
                }
                self.strangers.retain(|(other, _)| *other != id);
                self.people.push(Person {
                    id,
                    name: clean_name(&name),
                    class: ShipClass::Gibraltar,
                    // Everybody arrives beside the host.
                    side: self.own,
                    asked: None,
                    loadout: Loadout::standard(crate::career::first_ship(Faction::Earth)),
                    line: None,
                    left: false,
                });
            }
            ToHost::Choice {
                class,
                side,
                loadout,
            } => {
                // Craft and mission ships are nobody's to choose.
                if let Some(person) = self.people.iter_mut().find(|person| person.id == id)
                    && ShipClass::ALL.contains(&class)
                {
                    person.class = class;
                    let side = side.min(2);
                    // What they start with is not a request, and a new ship is not one either.
                    if person.asked.is_some_and(|asked| asked != side) {
                        person.side = side;
                    }
                    person.asked = Some(side);
                    person.loadout = loadout.or_standard(class);
                }
            }
            ToHost::Ready { battle } => {
                if let Some(table) = self.table.as_mut().filter(|table| table.battle == battle)
                    && let Some(seat) = table.seat_of(id)
                {
                    seat.ready = true;
                }
            }
            ToHost::Order(order) => {
                if let (Some(table), Some(battle)) = (&self.table, battle) {
                    table.order(id, order, battle);
                }
            }
            ToHost::Leave { battle: number } => {
                if let Some(table) = self.table.as_mut().filter(|table| table.battle == number)
                    && let Some(battle) = battle
                {
                    table.vacate(id, battle);
                }
                if let Some(person) = self.people.iter_mut().find(|person| person.id == id) {
                    person.left = true;
                }
            }
        }
    }

    /// Whoever takes a place without a proper hello gives it back.
    fn dismiss_strangers(&mut self, now: Instant) {
        self.strangers.retain(|(id, since)| {
            let waiting = now.duration_since(*since) < IDLE;
            if !waiting {
                self.link.drop_peer(*id);
            }
            waiting
        });
    }

    /// Ships whose player left go to whoever is waiting in the room, including the same
    /// player coming back.
    fn fill_vacancies(&mut self, battle: &mut Battle, plan: &Plan) {
        let Some(table) = &mut self.table else {
            return;
        };
        for person in &self.people {
            if person.left || table.seat_of(person.id).is_some() {
                continue;
            }
            let Some(ship) = table.take_vacancy(person.id, battle) else {
                return;
            };
            let start = invitation(table.battle, plan, battle, ship);
            let message = ToGuest::Start(Box::new(start));
            say(&self.link, person.id, Lane::Steady, &message);
        }
    }
}

/// Everything somebody needs to build the battle under way.
fn invitation(number: u32, plan: &Plan, battle: &Battle, ship: ShipId) -> Start {
    let (original, _) = plan.battle();
    Start {
        battle: number,
        mode: plan.mode,
        setup: plan.setup.clone(),
        seed: plan.seed,
        campaign: plan.campaign.clone(),
        rocks: battle.rocks.clone(),
        ship,
        joined: battle
            .ships
            .iter()
            .skip(original.ships.len())
            .map(Newcomer::of)
            .collect(),
        wave: battle.director.wave,
        now: battle.report(None),
    }
}

enum Heard {
    Nothing,
    Start(Box<Start>),
    Closed,
    Trouble(&'static str),
}

impl Visit {
    fn greet(&mut self, name: &str) {
        self.connected = true;
        self.retrying = false;
        self.told = None;
        let hello = ToHost::Hello {
            protocol: PROTOCOL,
            name: name.into(),
        };
        say(&self.link, HOST, Lane::Steady, &hello);
    }

    fn hear(
        &mut self,
        lane: Lane,
        bytes: &[u8],
        game: Option<&mut Game>,
        events: &mut Vec<Event>,
    ) -> Heard {
        if lane == Lane::Swift {
            if let Some(bulletin) = decode::<Bulletin>(bytes)
                && let (Some(table), Some(game)) = (&mut self.table, game)
            {
                let latency = self.line.map_or(0.05, |(seconds, _)| seconds);
                table.receive(&bulletin, &mut game.battle, latency);
            }
            return Heard::Nothing;
        }
        let Some(message) = decode::<ToGuest>(bytes) else {
            return Heard::Trouble("A sala usa outra versão. Atualize o jogo dos dois lados.");
        };
        let playing = |number: u32| {
            self.table
                .as_ref()
                .is_some_and(|table| table.battle == number)
        };
        match message {
            ToGuest::WrongVersion { protocol } if protocol > PROTOCOL => Heard::Trouble(
                "O anfitrião tem uma versão mais nova. Feche e abra o jogo para atualizar.",
            ),
            ToGuest::WrongVersion { .. } => Heard::Trouble(
                "O anfitrião tem uma versão antiga. Peça para fechar e abrir o jogo.",
            ),
            ToGuest::Lobby(lobby) => {
                let seat = |lobby: &Lobby| lobby.players.get(lobby.you).map(|you| you.side);
                let before = self.lobby.as_deref().and_then(seat);
                // Only a change made by the host overrides what we have just asked for.
                if let Some(side) = seat(&lobby).filter(|side| Some(*side) != before) {
                    self.side = side.min(2);
                }
                self.lobby = Some(lobby);
                Heard::Nothing
            }
            ToGuest::Start(start) => Heard::Start(start),
            ToGuest::Dispatch { battle, tick, news } => {
                if let Some(game) = game.filter(|_| playing(battle)) {
                    events.extend(Guest::hear(&mut game.battle, news, tick));
                }
                Heard::Nothing
            }
            ToGuest::Over { battle, verdict } => {
                if let Some(game) = game.filter(|_| playing(battle)) {
                    game.verdict = Some(verdict);
                }
                Heard::Nothing
            }
            ToGuest::Closed { battle } if playing(battle) => Heard::Closed,
            ToGuest::Closed { .. } => Heard::Nothing,
        }
    }

    /// Builds the battle described by the host and takes our seat in it.
    fn sit(&mut self, start: Start, demo: bool) -> Option<(Game, Plan)> {
        let sound = match start.mode {
            Mode::Custom | Mode::Career | Mode::Survival => true,
            Mode::Operation(index) => index < OPERATIONS.len(),
            Mode::Campaign => start.campaign.as_ref().is_some_and(Campaign::is_usable),
            Mode::Lesson(_) | Mode::Range => false,
        };
        let setup = &start.setup;
        let sane = setup.total() <= MAX_SHIPS + MAX_PLAYERS
            && (1_000.0..200_000.0).contains(&setup.distance)
            && setup.rocks <= 200
            && start.rocks.len() <= 200
            && start.rocks.iter().all(Rock::is_sound);
        if !sound || !sane {
            return None;
        }
        let plan = Plan {
            mode: start.mode,
            setup: start.setup,
            campaign: start.campaign,
            seed: start.seed,
            fixed: None,
        };
        let (mut battle, _) = plan.battle();
        battle.rocks = start.rocks;
        if !start.joined.into_iter().all(|ship| battle.welcome(ship)) {
            return None;
        }
        if start.ship.0 >= battle.ships.len() {
            return None;
        }
        battle.director.wave = start.wave;
        let table = Guest::new(start.battle, start.ship, &mut battle);
        battle.ticks = start.now.tick;
        battle.time = start.now.tick as f64 * crate::sim::DT;
        battle.correct(&start.now, &crate::sim::replica::Logbook::default());
        let mut game = Game::new(battle, plan.mode, start.ship, demo);
        if demo {
            let captain = Pilot::new(0.8, start.seed);
            game.battle.set_pilot(start.ship, Some(captain));
        }
        game.online = true;
        game.hold.others = true;
        self.table = Some(table);
        self.ready = false;
        self.fresh = true;
        self.settled = 0;
        self.retrying = false;
        Some((game, plan))
    }
}

/// The host seats its guests the moment a battle begins.
fn seat_everybody(mut online: ResMut<Online>, plan: Option<Res<Plan>>, mut game: ResMut<Game>) {
    online.events.clear();
    if let Role::Guest(visit) = &mut online.role {
        visit.fresh = false;
    }
    let (Role::Host(room), Some(plan)) = (&mut online.role, plan) else {
        return;
    };
    if room.people.is_empty() || matches!(plan.mode, Mode::Lesson(_)) {
        return;
    }
    let (_, seats) = plan.battle();
    let guests: Vec<(PeerId, ShipId)> = room
        .people
        .iter()
        .map(|person| person.id)
        .zip(seats)
        .collect();
    room.battles += 1;
    for person in &mut room.people {
        person.left = false;
    }
    let table = Host::new(room.battles, &mut game.battle, &guests);
    for (peer, ship) in guests {
        let start = invitation(room.battles, &plan, &game.battle, ship);
        say(
            &room.link,
            peer,
            Lane::Steady,
            &ToGuest::Start(Box::new(start)),
        );
    }
    room.table = Some(table);
    room.waited = 0.0;
    room.verdict_sent = false;
    game.online = true;
    game.hold.others = true;
}

fn leave_table(mut online: ResMut<Online>) {
    match &mut online.role {
        Role::Alone => {}
        Role::Host(room) => {
            if let Some(table) = room.table.take() {
                for person in &room.people {
                    let farewell = ToGuest::Closed {
                        battle: table.battle,
                    };
                    say(&room.link, person.id, Lane::Steady, &farewell);
                }
            }
        }
        Role::Guest(visit) => {
            // A new battle may already have replaced the one being left.
            if !visit.fresh
                && let Some(table) = visit.table.take()
            {
                let farewell = ToHost::Leave {
                    battle: table.battle,
                };
                say(&visit.link, HOST, Lane::Steady, &farewell);
            }
        }
    }
}

/// Keeps time still until everybody can see the battle, and when the host goes quiet.
fn wait_for_others(time: Res<Time>, mut online: ResMut<Online>, mut game: ResMut<Game>) {
    if !game.online {
        return;
    }
    let loading = game.hold.loading;
    let others = match &mut online.role {
        Role::Alone => false,
        Role::Host(room) => {
            room.waited += time.delta_secs();
            let late = room.waited > PATIENCE;
            game.hold.others && room.table.as_ref().is_some_and(|table| !table.is_ready()) && !late
        }
        Role::Guest(visit) => {
            visit.settled += 1;
            if let Some(table) = &visit.table {
                // The first frames have not checked the hulls yet.
                if !visit.ready && !loading && visit.settled > 5 {
                    visit.ready = true;
                    let ready = ToHost::Ready {
                        battle: table.battle,
                    };
                    say(&visit.link, HOST, Lane::Steady, &ready);
                }
                !table.is_underway() || table.silence > LONGEST_GUESS
            } else {
                false
            }
        }
    };
    if game.hold.others != others {
        game.hold.others = others;
    }
}

/// Tells the guests what the steps of this frame brought.
fn broadcast(mut online: ResMut<Online>, game: Res<Game>) {
    let Role::Host(room) = &mut online.role else {
        return;
    };
    let Some(table) = &mut room.table else {
        return;
    };
    let everybody = |message: &ToGuest| {
        if let Some(bytes) = encode(message) {
            for person in &room.people {
                room.link.send(person.id, Lane::Steady, bytes.clone());
            }
        }
    };
    let news = table.news(&game.battle, &game.events);
    if !news.is_empty() {
        for seat in &table.seats {
            let Some(peer) = seat.peer else { continue };
            let dispatch = ToGuest::Dispatch {
                battle: table.battle,
                tick: game.battle.ticks,
                news: news.iter().map(|news| news.told_to(seat.ship)).collect(),
            };
            say(&room.link, peer, Lane::Steady, &dispatch);
        }
    }
    for (peer, bulletin) in table.bulletins(&game.battle) {
        say(&room.link, peer, Lane::Swift, &bulletin);
    }
    if let Some(verdict) = game.verdict
        && !room.verdict_sent
    {
        room.verdict_sent = true;
        everybody(&ToGuest::Over {
            battle: table.battle,
            verdict,
        });
    }
}

fn mode_of(page: Page) -> Option<Mode> {
    match page {
        Page::Custom => Some(Mode::Custom),
        Page::Operations(index) => Some(Mode::Operation(index)),
        Page::Survival => Some(Mode::Survival),
        Page::Campaign => Some(Mode::Campaign),
        Page::Career => Some(Mode::Career),
        Page::Tree(errand) => errand.mode(),
        Page::Munitions(bench) => mode_of(bench.origin()),
        Page::Home
        | Page::Training
        | Page::Settings
        | Page::Keys
        | Page::Online
        | Page::Analysis(_) => None,
    }
}

/// Keeps everybody in the room up to date about who is there and what comes next.
fn share_room(
    time: Res<Time>,
    mut online: ResMut<Online>,
    setup: Res<Setup>,
    page: Res<Page>,
    journey: Res<Journey>,
    progress: Res<Progress>,
    mut since: Local<f32>,
) {
    *since += time.delta_secs();
    if *since < ROOM_PACE {
        return;
    }
    *since = 0.0;
    let name = online.profile.name.clone();
    match &mut online.role {
        Role::Alone => {}
        Role::Guest(visit) => {
            let mode = visit.lobby.as_ref().and_then(|lobby| lobby.mode);
            let free = matches!(mode, None | Some(Mode::Custom | Mode::Campaign));
            let class = if free || progress.0.owns(setup.player) {
                setup.player
            } else {
                crate::career::first_ship(setup.player.faction())
            };
            let choice = (class, visit.side, progress.0.loadout(class));
            if visit.connected && visit.told.as_ref() != Some(&choice) {
                visit.told = Some(choice.clone());
                let (class, side, loadout) = choice;
                say(
                    &visit.link,
                    HOST,
                    Lane::Steady,
                    &ToHost::Choice {
                        class,
                        side,
                        loadout,
                    },
                );
            }
        }
        Role::Host(room) => {
            let host = Player {
                name,
                class: setup.player,
                side: setup.own_side() as u8,
            };
            let guests = room.people.iter().map(|person| Player {
                name: person.name.clone(),
                class: person.class,
                side: person.side,
            });
            let players: Vec<Player> = std::iter::once(host).chain(guests).collect();
            let mode = mode_of(*page);
            let squadron = match (&journey.0, mode) {
                (Some(campaign), Some(Mode::Campaign)) => campaign
                    .squadron
                    .iter()
                    .map(|record| (record.name.clone(), record.class))
                    .collect(),
                _ => Vec::new(),
            };
            for (index, person) in room.people.iter().enumerate() {
                let lobby = Lobby {
                    players: players.clone(),
                    you: index + 1,
                    mode,
                    setup: setup.clone(),
                    squadron: squadron.clone(),
                    fighting: room.table.is_some(),
                };
                let told = room.told.iter().position(|(id, _)| *id == person.id);
                if told.is_some_and(|at| room.told[at].1 == lobby) {
                    continue;
                }
                say(
                    &room.link,
                    person.id,
                    Lane::Steady,
                    &ToGuest::Lobby(Box::new(lobby.clone())),
                );
                match told {
                    Some(at) => room.told[at].1 = lobby,
                    None => room.told.push((person.id, lobby)),
                }
            }
        }
    }
}

/// Somebody in the same battle.
#[derive(Debug, Clone, PartialEq)]
pub struct Companion {
    pub name: String,
    pub class: ShipClass,
    /// Which connection leads to them, if we know it.
    line: Option<usize>,
}

/// List of who is playing and how each one is connected, for the menu of the battle.
pub fn spawn_companions(page: &mut ChildSpawnerCommands, f: &Style, players: &[Companion]) {
    page.spawn(Node {
        width: percent(100),
        ..column(2.0)
    })
    .with_children(|list| {
        for player in players {
            list.spawn((
                Node {
                    width: percent(100),
                    height: px(36),
                    padding: UiRect::horizontal(px(12)),
                    ..row(12.0)
                },
                BackgroundColor(f.livery.lift),
            ))
            .with_children(|line| {
                line.spawn(f.glyph(Glyph::Crew, 18.0, f.livery.pale));
                line.spawn(f.bold(&player.name, 19.0, f.livery.pale));
                line.spawn((
                    Node {
                        flex_grow: 1.0,
                        ..default()
                    },
                    children![f.text(spec(player.class).name, 18.0, f.livery.soft)],
                ));
                if let Some(index) = player.line {
                    line.spawn((f.text("", 18.0, GOOD), Label::Line(index)));
                }
            });
        }
    });
}

#[derive(Component)]
enum Label {
    /// Name being typed.
    Name,
    /// Connection of a guest, by position in the room.
    Line(usize),
    Banner,
}

fn type_name(mut keys: MessageReader<KeyboardInput>, page: Res<Page>, mut online: ResMut<Online>) {
    if !online.editing {
        keys.clear();
        return;
    }
    if *page != Page::Online {
        online.finish_name();
        return;
    }
    for key in keys.read().filter(|key| key.state == ButtonState::Pressed) {
        match &key.logical_key {
            Key::Enter | Key::Escape => {
                online.finish_name();
                return;
            }
            Key::Backspace => {
                online.profile.name.pop();
            }
            _ => {
                let typed = key.text.as_deref().unwrap_or_default();
                for letter in typed.chars().filter(|letter| !letter.is_control()) {
                    if online.profile.name.chars().count() < NAME_LENGTH {
                        online.profile.name.push(letter);
                    }
                }
            }
        }
    }
}

impl Room {
    /// When the side of the host gets another letter, whoever was on it goes along.
    fn follow_host(&mut self, own: u8) {
        if self.own == own {
            return;
        }
        for person in self.people.iter_mut().filter(|p| p.side == self.own) {
            person.side = own;
        }
        self.own = own;
    }

    /// Everybody beside the host, or one after the other on the three sides.
    fn share(&mut self, own: u8, apart: bool) {
        for (index, person) in self.people.iter_mut().enumerate() {
            person.side = if apart {
                (own + 1 + index as u8) % 3
            } else {
                own
            };
        }
    }

    /// Puts one player on a side, the host being the first of them.
    fn seat(&mut self, setup: &mut Setup, player: usize, side: u8) {
        match player.checked_sub(1) {
            // Moving away from the others is the point here, so nobody follows.
            None => {
                let nation = setup.faction() as usize;
                setup.fleets[nation].side = side;
                self.own = side;
            }
            Some(guest) => {
                if let Some(person) = self.people.get_mut(guest) {
                    person.side = side;
                }
            }
        }
    }
}

impl Online {
    pub fn is_in_room(&self) -> bool {
        !matches!(self.role, Role::Alone)
    }

    fn finish_name(&mut self) {
        self.editing = false;
        self.profile.name = clean_name(&self.profile.name);
        if let Err(error) = store::save(FILE, &self.profile) {
            warn!("name not saved: {error}");
        }
    }

    /// Everything on the page that calls for drawing it again when it changes. The sides light
    /// up by themselves, except where fleets hang on them.
    fn look(&self, fleets: bool) -> String {
        match &self.role {
            Role::Alone => format!("{:?}", self.trouble),
            Role::Host(room) => {
                let people: Vec<_> = room
                    .people
                    .iter()
                    .map(|person| (&person.name, person.class, person.side * u8::from(fleets)))
                    .collect();
                format!("{:?}{people:?}", room.code)
            }
            Role::Guest(visit) => {
                let lobby = visit.lobby.as_ref().map(|lobby| {
                    let players = lobby.players.iter();
                    let players: Vec<_> = players.map(|one| (&one.name, one.class)).collect();
                    let squadron = &lobby.squadron;
                    (players, lobby.you, lobby.mode, squadron, lobby.fighting)
                });
                format!("{}{}{lobby:?}", visit.connected, visit.retrying)
            }
        }
    }

    /// The side each person in the room is on, the host first.
    fn sides(&self, setup: &Setup) -> Vec<u8> {
        match &self.role {
            Role::Alone => Vec::new(),
            Role::Host(room) => {
                let guests = room.people.iter().map(|person| person.side);
                std::iter::once(setup.own_side() as u8)
                    .chain(guests)
                    .collect()
            }
            Role::Guest(visit) => {
                let lobby = visit.lobby.iter();
                let players = lobby.flat_map(|lobby| &lobby.players);
                players.map(|player| player.side).collect()
            }
        }
    }
}

/// One of the three letters beside a person.
#[derive(Component)]
struct Letter {
    player: usize,
    side: u8,
}

/// The side of somebody who is not ours to move.
#[derive(Component)]
struct SideOf(usize);

const SIDES: [&str; 3] = ["A", "B", "C"];

/// Shows a change of side without drawing the page again.
fn light_letters(
    online: Res<Online>,
    setup: Res<Setup>,
    style: Res<Style>,
    mut letters: Query<(&Letter, &mut Clickable, &Children)>,
    mut inks: Query<&mut TextColor>,
    mut told: Query<(&SideOf, &mut Text)>,
) {
    if letters.is_empty() && told.is_empty() {
        return;
    }
    let sides = online.sides(&setup);
    let side_of = |player: usize| sides.get(player).map_or(0, |side| (*side).min(2));
    for (letter, mut button, children) in &mut letters {
        let tone = tone_of(side_of(letter.player) == letter.side);
        if button.0 == tone {
            continue;
        }
        button.0 = tone;
        for child in children {
            if let Ok(mut ink) = inks.get_mut(*child) {
                ink.0 = style.ink(tone);
            }
        }
    }
    for (whose, mut text) in &mut told {
        set_text(&mut text, SIDES[usize::from(side_of(whose.0))].into());
    }
}

fn refresh_page(mut online: ResMut<Online>, mut page: ResMut<Page>) {
    let shown = match *page {
        Page::Online => true,
        // The sides of the players are there too.
        Page::Custom => matches!(online.role, Role::Host(_)),
        _ => false,
    };
    if !shown {
        return;
    }
    let look = online.look(*page == Page::Custom);
    if look != online.drawn {
        online.drawn = look;
        page.set_changed();
    }
}

fn write_lines(online: Res<Online>, mut labels: Query<(&Label, &mut Text)>) {
    for (label, mut text) in &mut labels {
        let content = match label {
            Label::Name if online.editing => format!("{}_", online.profile.name),
            Label::Name => online.profile.name.clone(),
            Label::Banner => online.banner(),
            Label::Line(index) => match &online.role {
                Role::Host(room) => room
                    .people
                    .get(*index)
                    .map_or(String::new(), |person| line(person.line)),
                Role::Guest(visit) => line(visit.line),
                Role::Alone => String::new(),
            },
        };
        set_text(&mut text, content);
    }
}

/// Reminder, on every page, of who is waiting in the room, over the free space beside it.
pub fn spawn_banner(root: &mut ChildSpawnerCommands, f: &Style, page: Page) {
    // The figures of the ship take the corner of the workshop.
    let taken = if matches!(page, Page::Munitions(_)) {
        super::workshop::FIGURES
    } else {
        0.0
    };
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: px(48.0 + taken),
            top: px(if taken > 0.0 { 58 } else { 36 }),
            ..default()
        },
        Pickable::IGNORE,
        children![(f.bold("", 20.0, GOOD), TextShadow::default(), Label::Banner)],
    ));
}

pub fn spawn_page(
    page: &mut ChildSpawnerCommands,
    f: &Style,
    online: &Online,
    setup: &Setup,
    progress: &Progress,
) {
    page_title(page, f, "Com amigos");
    match &online.role {
        Role::Alone => spawn_door(page, f, online),
        Role::Host(room) => spawn_room(page, f, room, online, setup),
        Role::Guest(visit) => spawn_visit(page, f, visit, setup, progress),
    }
}

/// Large button for the ways into a room.
fn gateway(f: &Style, tone: Tone, glyph: Glyph, title: &str, about: &str) -> impl Bundle + use<> {
    let ink = f.ink(tone);
    let soft = if tone == Tone::Primary {
        ink
    } else {
        f.livery.soft
    };
    (
        clickable(
            tone,
            Node {
                width: percent(100),
                height: px(170),
                padding: UiRect::horizontal(px(40)),
                column_gap: px(36),
                justify_content: JustifyContent::FlexStart,
                ..default()
            },
        ),
        children![
            f.glyph(glyph, 72.0, ink),
            (
                column(0.0),
                children![f.bold(title, 40.0, ink), f.text(about, 21.0, soft)]
            )
        ],
    )
}

fn spawn_door(page: &mut ChildSpawnerCommands, f: &Style, online: &Online) {
    if let Some(trouble) = online.trouble {
        page.spawn(f.bold(trouble, 21.0, WARN));
    }
    page.spawn(row(16.0)).with_children(|line| {
        line.spawn(f.bold("Seu nome", 21.0, f.livery.soft));
        line.spawn((
            clickable(
                Tone::Plain,
                Node {
                    min_width: px(280),
                    height: px(46),
                    padding: UiRect::horizontal(px(16)),
                    justify_content: JustifyContent::FlexStart,
                    ..default()
                },
            ),
            children![(
                f.bold(&online.profile.name, 22.0, f.livery.pale),
                Label::Name
            )],
            observe(|_: On<Activate>, mut online: ResMut<Online>| {
                if online.editing {
                    online.finish_name();
                } else {
                    online.editing = true;
                }
            }),
        ));
    });
    page.spawn(gateway(
        f,
        Tone::Primary,
        Glyph::Home,
        "Criar sala",
        "Você recebe um código para mandar a até três pessoas",
    ))
    .observe(|_: On<Activate>, mut online: ResMut<Online>| {
        online.finish_name();
        online.open_room();
    });
    page.spawn(gateway(
        f,
        Tone::Plain,
        Glyph::Copy,
        "Entrar com o código copiado",
        "Copie a mensagem inteira que você recebeu",
    ))
    .observe(paste_code);
    if cfg!(windows) {
        page.spawn(f.text(
            "Se o Windows perguntar, permita o acesso à rede.",
            18.0,
            f.livery.soft,
        ));
    }
}

fn paste_code(_: On<Activate>, mut clipboard: ResMut<Clipboard>, mut online: ResMut<Online>) {
    online.finish_name();
    let text = clipboard
        .fetch_text()
        .poll_result()
        .and_then(Result::ok)
        .unwrap_or_default();
    // People copy the message around the code too.
    let code = text
        .split_whitespace()
        .max_by_key(|word| word.len())
        .unwrap_or_default();
    if code.len() < 20 {
        online.trouble =
            Some("Não há um código copiado. Copie o que você recebeu e tente de novo.");
        return;
    }
    online.enter_room(code);
}

fn copy_code(_: On<Activate>, mut clipboard: ResMut<Clipboard>, online: Res<Online>) {
    if let Role::Host(room) = &online.role
        && let Some(code) = &room.code
        && let Err(error) = clipboard.set_text(code.clone())
    {
        warn!("code not copied: {error:?}");
    }
}

/// A place in the room: who sits there, with which ship, on which side.
fn spawn_seat(
    list: &mut ChildSpawnerCommands,
    f: &Style,
    player: Option<&Player>,
    you: bool,
    line: Option<usize>,
    index: usize,
    hold: Hold,
) {
    let paint = &f.livery;
    let fill = if player.is_some() {
        paint.pale.with_alpha(0.05)
    } else {
        paint.deep
    };
    list.spawn((
        Node {
            width: percent(100),
            height: px(66),
            padding: UiRect::horizontal(px(18)),
            ..row(18.0)
        },
        BackgroundColor(fill),
    ))
    .with_children(|seat| {
        let Some(player) = player else {
            seat.spawn(f.glyph(Glyph::Crew, 24.0, paint.soft.with_alpha(0.5)));
            seat.spawn(f.text("Lugar livre", 19.0, paint.soft));
            return;
        };
        let tint = if you { paint.mark } else { paint.pale };
        seat.spawn(f.glyph(Glyph::Crew, 24.0, tint));
        seat.spawn((
            Node {
                width: px(230),
                overflow: Overflow::clip(),
                ..default()
            },
            children![f.bold(&player.name, 23.0, tint)],
        ));
        seat.spawn(close_up(f, player.class, 130.0));
        seat.spawn((
            Node {
                width: px(120),
                ..default()
            },
            children![f.text(spec(player.class).name, 19.0, paint.pale)],
        ));
        let free = match hold {
            Hold::Host => true,
            Hold::Guest => you,
            Hold::Nobody => false,
        };
        if free {
            spawn_letters(seat, f, player.side, index);
        } else {
            let side = SIDES[usize::from(player.side.min(2))];
            seat.spawn((f.bold(side, 24.0, paint.pale), SideOf(index)));
        }
        if let Some(index) = line {
            seat.spawn((f.text("", 18.0, GOOD), Label::Line(index)));
        }
    });
}

/// Who may change the sides on the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hold {
    /// Everybody's.
    Host,
    /// Only their own.
    Guest,
    Nobody,
}

/// The three sides, with the one a player is on lit.
fn spawn_letters(line: &mut ChildSpawnerCommands, f: &Style, side: u8, player: usize) {
    line.spawn(row(2.0)).with_children(|letters| {
        for (index, label) in SIDES.into_iter().enumerate() {
            let choice = index as u8;
            let tone = tone_of(side.min(2) == choice);
            letters.spawn((
                Letter {
                    player,
                    side: choice,
                },
                clickable(
                    tone,
                    Node {
                        width: px(42),
                        height: px(42),
                        ..default()
                    },
                ),
                children![f.bold(label, 20.0, f.ink(tone))],
                observe(
                    move |_: On<Activate>,
                          mut online: ResMut<Online>,
                          mut setup: ResMut<Setup>,
                          mut page: ResMut<Page>| {
                        // Our side is that of our fleet, listed on the page of the battle.
                        if *page == Page::Custom {
                            page.set_changed();
                        }
                        match &mut online.role {
                            Role::Host(room) => room.seat(&mut setup, player, choice),
                            Role::Guest(visit) => visit.side = choice,
                            Role::Alone => {}
                        }
                    },
                ),
            ));
        }
    });
}

/// Two ways to share the sides in one click.
fn spawn_teams(line: &mut ChildSpawnerCommands, f: &Style) {
    for (label, apart) in [("Todos do mesmo lado", false), ("Cada um de um lado", true)] {
        line.spawn((
            clickable(
                Tone::Plain,
                Node {
                    height: px(42),
                    padding: UiRect::horizontal(px(16)),
                    ..default()
                },
            ),
            children![f.bold(label, 19.0, f.livery.pale)],
            observe(
                move |_: On<Activate>, mut online: ResMut<Online>, setup: Res<Setup>| {
                    if let Role::Host(room) = &mut online.role {
                        room.share(setup.own_side() as u8, apart);
                    }
                },
            ),
        ));
    }
}

/// On the page of a free battle, the side of each person in the room.
pub fn spawn_sides(page: &mut ChildSpawnerCommands, f: &Style, online: &Online, setup: &Setup) {
    let Role::Host(room) = &online.role else {
        return;
    };
    if room.people.is_empty() {
        return;
    }
    page.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        ..row(24.0)
    })
    .with_children(|line| {
        let players = players_of(room, online, setup);
        for (index, player) in players.iter().enumerate() {
            line.spawn(row(9.0)).with_children(|one| {
                one.spawn(f.bold(&player.name, 19.0, f.livery.pale));
                spawn_letters(one, f, player.side, index);
            });
        }
    });
}

/// Everybody in the room, the host first.
fn players_of(room: &Room, online: &Online, setup: &Setup) -> Vec<Player> {
    let host = Player {
        name: online.profile.name.clone(),
        class: setup.player,
        side: setup.own_side() as u8,
    };
    let guests = room.people.iter().map(|person| Player {
        name: person.name.clone(),
        class: person.class,
        side: person.side,
    });
    std::iter::once(host).chain(guests).collect()
}

fn spawn_seats(
    page: &mut ChildSpawnerCommands,
    f: &Style,
    players: &[Player],
    you: usize,
    hold: Hold,
    line: impl Fn(usize) -> Option<usize>,
) {
    page.spawn(Node {
        width: percent(100),
        ..column(4.0)
    })
    .with_children(|list| {
        for index in 0..MAX_PLAYERS {
            let player = players.get(index);
            spawn_seat(list, f, player, index == you, line(index), index, hold);
        }
    });
}

fn spawn_room(
    page: &mut ChildSpawnerCommands,
    f: &Style,
    room: &Room,
    online: &Online,
    setup: &Setup,
) {
    if room.code.is_none() {
        page.spawn(f.bold("Abrindo a sala", 24.0, f.livery.pale));
        spawn_exit(page, f, "Cancelar");
        return;
    }
    let players = players_of(room, online, setup);
    page.spawn((
        f.action(Tone::Primary, Some(Glyph::Copy), "Copiar código", None),
        observe(copy_code),
    ));
    spawn_seats(page, f, &players, 0, Hold::Host, |index| {
        index.checked_sub(1)
    });
    if players.len() > 1 {
        page.spawn(row(6.0))
            .with_children(|line| spawn_teams(line, f));
    }
    page.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(6),
        row_gap: px(6),
        margin: UiRect::top(px(8)),
        ..default()
    })
    .with_children(|grid| {
        for (target, glyph, title, about) in [
            (
                Page::Custom,
                Glyph::Custom,
                "Batalha livre",
                "Juntos ou uns contra os outros",
            ),
            (
                Page::Career,
                Glyph::Career,
                "Carreira",
                "Cada um ganha a sua pesquisa",
            ),
            (
                Page::Operations(0),
                Glyph::Operations,
                "Operações",
                "Cada convidado traz mais um inimigo",
            ),
            (
                Page::Survival,
                Glyph::Survival,
                "Sobrevivência",
                "Ondas maiores",
            ),
            (
                Page::Campaign,
                Glyph::Campaign,
                "Campanha",
                "Cada um comanda uma nave da sua esquadra",
            ),
        ] {
            grid.spawn((
                clickable(
                    Tone::Plain,
                    Node {
                        width: px((CONTENT - 6.0) / 2.0),
                        height: px(78),
                        padding: UiRect::horizontal(px(18)),
                        column_gap: px(18),
                        justify_content: JustifyContent::FlexStart,
                        ..default()
                    },
                ),
                children![
                    f.glyph(glyph, 32.0, f.livery.mark),
                    (
                        column(0.0),
                        children![
                            f.bold(title, 23.0, f.livery.pale),
                            f.text(about, 18.0, f.livery.soft)
                        ]
                    )
                ],
                observe(move |_: On<Activate>, mut page: ResMut<Page>| *page = target),
            ));
        }
    });
    spawn_exit(page, f, "Fechar a sala");
}

fn spawn_exit(page: &mut ChildSpawnerCommands, f: &Style, label: &str) {
    page.spawn(f.action(Tone::Danger, Some(Glyph::Exit), label, None))
        .observe(
            |_: On<Activate>, mut online: ResMut<Online>, mut setup: ResMut<Setup>| {
                online.role = Role::Alone;
                online.trouble = None;
                setup.guests.clear();
            },
        );
}

/// What the host is looking at: pictogram, name and what it asks for.
fn plans(lobby: &Lobby) -> (Glyph, &'static str, &'static str) {
    match lobby.mode {
        None | Some(Mode::Lesson(_) | Mode::Range) => {
            (Glyph::Clock, "O anfitrião está escolhendo", "")
        }
        Some(Mode::Custom) => (Glyph::Custom, "Batalha livre", ""),
        Some(Mode::Operation(index)) => {
            OPERATIONS
                .get(index)
                .map_or((Glyph::Operations, "Operações", ""), |operation| {
                    let glyph = glyphs::OPERATIONS[index];
                    (glyph, operation.title, operation.briefing)
                })
        }
        Some(Mode::Survival) => (Glyph::Survival, "Sobrevivência", ""),
        Some(Mode::Campaign) => (Glyph::Campaign, "Campanha do anfitrião", ""),
        Some(Mode::Career) => (Glyph::Career, "Carreira", "Cada um ganha a sua pesquisa."),
    }
}

fn spawn_visit(
    page: &mut ChildSpawnerCommands,
    f: &Style,
    visit: &Visit,
    setup: &Setup,
    progress: &Progress,
) {
    let paint = &f.livery;
    let Some(lobby) = visit.lobby.as_ref().filter(|_| visit.connected) else {
        let state = if visit.retrying {
            "Sem resposta, tentando de novo"
        } else {
            "Procurando a sala"
        };
        page.spawn(f.bold(state, 24.0, paint.pale));
        spawn_exit(page, f, "Cancelar");
        return;
    };
    // The other battles put everybody on the same side.
    let hold = if lobby.mode == Some(Mode::Custom) {
        Hold::Guest
    } else {
        Hold::Nobody
    };
    spawn_seats(page, f, &lobby.players, lobby.you, hold, |index| {
        (index == lobby.you).then_some(0)
    });
    let (glyph, title, about) = plans(lobby);
    page.spawn(Node {
        margin: UiRect::vertical(px(10)),
        ..row(20.0)
    })
    .with_children(|line| {
        line.spawn(f.glyph(glyph, 44.0, paint.mark));
        line.spawn(Node {
            width: px(760),
            ..column(2.0)
        })
        .with_children(|words| {
            words.spawn(f.bold(title, 30.0, paint.pale));
            if !about.is_empty() {
                words.spawn(f.paragraph(about, 20.0, paint.soft));
            }
        });
    });
    if lobby.mode == Some(Mode::Campaign) {
        let seat = lobby.squadron.get(lobby.you).map_or_else(
            || "A esquadra não tem nave livre. Você entra com uma nave leve emprestada.".into(),
            |(name, class)| format!("Você comanda {name}, classe {}", spec(*class).name),
        );
        page.spawn(f.bold(&seat, 21.0, paint.mark));
    }
    let free = matches!(lobby.mode, None | Some(Mode::Custom | Mode::Campaign));
    if !free && !progress.0.owns(setup.player) {
        page.spawn(f.bold(
            "Você ainda não pesquisou esta nave e entra com a primeira da nação dela.",
            20.0,
            WARN,
        ));
    }
    if lobby.fighting {
        page.spawn(f.bold(
            "Há uma batalha em andamento. Você entra na próxima.",
            20.0,
            WARN,
        ));
    }
    spawn_exit(page, f, "Sair da sala");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::replica::MAX_ROSTER;
    use crate::store::published;
    use bevy::math::DVec3;
    use std::time::Duration;

    fn visit() -> Visit {
        Visit {
            link: Link::join("", Reach::Local),
            connected: true,
            retrying: false,
            lobby: None,
            table: None,
            told: None,
            side: 0,
            ready: false,
            fresh: false,
            settled: 0,
            line: None,
        }
    }

    fn start(mode: Mode, campaign: Option<Campaign>) -> Start {
        let plan = Plan {
            campaign,
            ..Plan::new(mode, &Setup::default())
        };
        let (mut battle, _) = plan.battle();
        battle.add_ship(ShipClass::Akna, "Reforço".into(), 1, DVec3::Y, None);
        invitation(1, &plan, &battle, ShipId(0))
    }

    #[test]
    fn only_battles_that_make_sense_are_joined() {
        let sound = start(Mode::Custom, None);
        assert!(!sound.rocks.is_empty() && sound.joined.len() == 1);
        assert!(visit().sit(sound.clone(), false).is_some());

        let mut rocks = sound.clone();
        rocks.rocks[0].radius = f64::NAN;
        let mut newcomer = sound.clone();
        newcomer.joined[0].pos = DVec3::INFINITY;
        let mut crowd = sound.clone();
        let ship = crowd.joined[0].clone();
        crowd.joined.resize(MAX_ROSTER, ship);
        let mut distance = sound.clone();
        distance.setup.distance = f64::NAN;
        let mut gravel = sound.clone();
        gravel.rocks.resize(201, sound.rocks[0]);
        let mut lesson = sound.clone();
        lesson.mode = Mode::Lesson(0);
        let mut seat = sound;
        seat.ship = ShipId(MAX_ROSTER);
        for (broken, start) in [
            ("rocks", rocks),
            ("newcomer", newcomer),
            ("crowd", crowd),
            ("distance", distance),
            ("gravel", gravel),
            ("lesson", lesson),
            ("seat", seat),
        ] {
            assert!(visit().sit(start, false).is_none(), "{broken}");
        }
    }

    #[test]
    fn campaigns_from_nowhere_are_refused() {
        let sound = start(Mode::Campaign, Some(Campaign::ready_to_fight()));
        assert!(visit().sit(sound.clone(), false).is_some());
        let mut nowhere = sound;
        if let Some(campaign) = &mut nowhere.campaign {
            campaign.sector = 0;
            campaign.battles = 600;
        }
        assert!(visit().sit(nowhere, false).is_none());
    }

    /// Runs the room until `done`, or gives up.
    fn serve(room: &mut Room, done: impl Fn(&Room) -> bool) {
        let start = Instant::now();
        while !done(room) {
            assert!(
                start.elapsed() < Duration::from_secs(20),
                "nothing happened"
            );
            for notice in room.link.notices() {
                room.hear(notice, None);
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn person(name: &str, side: u8) -> Person {
        Person {
            id: PeerId::default(),
            name: name.into(),
            class: ShipClass::Gibraltar,
            side,
            asked: None,
            loadout: Loadout::standard(ShipClass::Gibraltar),
            line: None,
            left: false,
        }
    }

    fn sides(room: &Room) -> Vec<u8> {
        room.people.iter().map(|person| person.side).collect()
    }

    #[test]
    fn the_host_puts_each_player_on_a_side() {
        let (mut room, mut setup) = (room(), Setup::default());
        room.own = setup.own_side() as u8;
        let own = room.own;
        room.people = vec![person("Ana", own), person("Beto", (own + 1) % 3)];
        room.share(own, false);
        assert_eq!(sides(&room), [own, own]);
        room.seat(&mut setup, 2, (own + 2) % 3);
        assert_eq!(sides(&room), [own, (own + 2) % 3]);
        // The host alone goes to another side, and nobody follows.
        room.seat(&mut setup, 0, (own + 1) % 3);
        room.follow_host(setup.own_side() as u8);
        assert_eq!(setup.own_side(), usize::from((own + 1) % 3));
        assert_eq!(sides(&room)[0], own);
        room.share(own, true);
        assert!(!sides(&room).contains(&own));
    }

    #[test]
    fn friends_stay_together_when_the_side_changes_its_letter() {
        let mut room = room();
        room.people = vec![person("Ana", 0), person("Beto", 2)];
        room.follow_host(1);
        assert_eq!(sides(&room), [1, 2]);
    }

    #[test]
    fn a_change_of_side_lights_the_letters_without_a_new_page() {
        use bevy::ecs::system::RunSystemOnce;
        let mut room = room();
        room.people = vec![person("Ana", 0)];
        let mut online = Online {
            role: Role::Host(room),
            ..Online::default()
        };
        let (before, listed) = (online.look(false), online.look(true));
        let mut world = World::new();
        world.insert_resource(Style::bare());
        world.insert_resource(Setup::default());
        let draw = |mut commands: Commands, f: Res<Style>| {
            commands
                .spawn(Node::default())
                .with_children(|line| spawn_letters(line, &f, 0, 1));
        };
        world.run_system_once(draw).expect("drawn");
        if let Role::Host(room) = &mut online.role {
            room.seat(&mut Setup::default(), 1, 2);
        }
        assert_eq!(online.look(false), before, "the page would be drawn again");
        assert_ne!(online.look(true), listed, "the fleets hang on the sides");
        world.insert_resource(online);
        world.run_system_once(light_letters).expect("lit");
        let mut letters: Vec<_> = world
            .query::<(&Letter, &Clickable)>()
            .iter(&world)
            .map(|(letter, button)| (letter.side, button.0))
            .collect();
        letters.sort_by_key(|(side, _)| *side);
        assert_eq!(
            letters,
            [(0, Tone::Plain), (1, Tone::Plain), (2, Tone::Chosen)]
        );
    }

    #[test]
    fn a_guest_changes_side_only_by_asking() {
        let mut room = room();
        room.own = 1;
        let id = PeerId::default();
        let hello = ToHost::Hello {
            protocol: PROTOCOL,
            name: "Beto".into(),
        };
        room.answer(id, hello, None);
        let choice = |side: u8| ToHost::Choice {
            class: ShipClass::Gibraltar,
            side,
            loadout: Loadout::standard(ShipClass::Gibraltar),
        };
        room.answer(id, choice(0), None);
        assert_eq!(sides(&room), [1], "arrives beside the host");
        room.people[0].side = 2;
        room.answer(id, choice(0), None);
        assert_eq!(sides(&room), [2], "a new ship is not a new side");
        room.answer(id, choice(9), None);
        assert_eq!(sides(&room), [2]);
        room.answer(id, choice(1), None);
        assert_eq!(sides(&room), [1]);
    }

    fn room() -> Room {
        Room {
            link: Link::host(1, Reach::Local),
            code: None,
            people: Vec::new(),
            strangers: Vec::new(),
            own: 0,
            table: None,
            battles: 0,
            told: Vec::new(),
            waited: 0.0,
            verdict_sent: false,
        }
    }

    #[test]
    fn whoever_never_says_hello_is_shown_the_door() {
        let mut room = room();
        serve(&mut room, |room| room.code.is_some());
        let code = room.code.clone().expect("open");

        let hello = |protocol: u32| {
            let guest = Link::join(&code, Reach::Local);
            let start = Instant::now();
            while !guest
                .notices()
                .iter()
                .any(|notice| matches!(notice, Notice::Joined(_)))
            {
                assert!(start.elapsed() < Duration::from_secs(20), "not let in");
                std::thread::sleep(Duration::from_millis(5));
            }
            let name = "Beto".into();
            let hello = ToHost::Hello { protocol, name };
            say(&guest, HOST, Lane::Steady, &hello);
            guest
        };

        let outdated = hello(PROTOCOL - 1);
        serve(&mut room, |room| !room.strangers.is_empty());
        room.dismiss_strangers(Instant::now());
        assert_eq!(room.strangers.len(), 1, "dismissed too soon");
        room.dismiss_strangers(Instant::now() + IDLE);
        assert_eq!(room.strangers, []);

        let start = Instant::now();
        while !room
            .link
            .notices()
            .iter()
            .any(|notice| matches!(notice, Notice::Left(_)))
        {
            assert!(start.elapsed() < Duration::from_secs(20), "still inside");
            std::thread::sleep(Duration::from_millis(5));
        }

        // Knowing why, whoever was dismissed doesn't come back for the only place.
        let start = Instant::now();
        let mut dismissed = false;
        while !dismissed {
            assert!(start.elapsed() < Duration::from_secs(20), "never told");
            for notice in outdated.notices() {
                assert!(!matches!(notice, Notice::Retrying), "insisted");
                dismissed |= matches!(notice, Notice::Failed(Trouble::HostGone));
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let _friend = hello(PROTOCOL);
        serve(&mut room, |room| !room.people.is_empty());
        room.dismiss_strangers(Instant::now() + IDLE);
        assert!(room.strangers.is_empty() && room.people.len() == 1);
    }

    #[test]
    fn published_saves_still_load() {
        for (version, text) in published::saves(FILE) {
            published::read::<Profile>(&version, &text, &[]);
        }
    }

    /// One of the files `scripts/publish.sh` keeps in `tests/saves`. No field has its
    /// default value, so a loss shows.
    #[test]
    #[ignore = "writes a save file"]
    fn sample_save() {
        let sample = Profile {
            name: "Almirante".into(),
        };
        published::write(FILE, &sample);
    }
}
