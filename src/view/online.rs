//! Playing with other people: the room, the code that opens it, and the thread between the
//! network and the battle on screen.

use super::Options;
use super::campaign::Journey;
use super::game::{Game, MAX_SHIPS, Mode, Plan, Recruit, Screen, Setup, launch, step_battle};
use super::menu::{Page, group_title, page_title, small};
use super::tree::{Errand, Progress, spawn_own_ship};
use super::ui::{BAD, DIM, Fonts, GOOD, TEXT, Tone, WARN, clickable, ink, set_text};
use super::world::Palette;
use crate::campaign::Campaign;
use crate::net::guest::Guest;
use crate::net::host::Host;
use crate::net::link::{HOST, IDLE, Lane, Link, Notice, PeerId, Reach, Trouble};
use crate::net::wire::{
    Bulletin, Input, Lobby, MAX_PLAYERS, PROTOCOL, Player, Start, ToGuest, ToHost, clean_name,
    decode, encode,
};
use crate::sim::ai::{Order, Pilot};
use crate::sim::field::Rock;
use crate::sim::replica::{MAX_ROSTER, Newcomer};
use crate::sim::scenario::OPERATIONS;
use crate::sim::spec::{ShipClass, spec};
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
    /// Class and side as last sent.
    told: Option<(ShipClass, u8)>,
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

    pub fn order(&self, order: Order) {
        if let Role::Guest(visit) = &self.role {
            say(&visit.link, HOST, Lane::Steady, &ToHost::Order(order));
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

    /// State of the connection for the battle display.
    pub fn connection(&self) -> String {
        match &self.role {
            Role::Alone => String::new(),
            Role::Guest(visit) => line(visit.line),
            Role::Host(room) => room
                .people
                .iter()
                .map(|person| format!("{}: {}", person.name, line(person.line)))
                .collect::<Vec<_>>()
                .join("     "),
        }
    }

    /// One line for the other pages of the menu.
    fn banner(&self) -> String {
        match &self.role {
            Role::Alone => String::new(),
            Role::Host(room) => match room.people.len() {
                0 => "Sala aberta, ninguém entrou ainda".into(),
                1 => format!("Na sala: você e {}", room.people[0].name),
                guests => format!("Na sala: você e mais {guests}"),
            },
            Role::Guest(_) => "Você está na sala de outra pessoa".into(),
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
            (type_name, refresh_page, write_lines).run_if(in_state(Screen::Menu)),
        );
    }
}

/// `--host` and `--join`, for rehearsals without anybody at the mouse.
fn obey_switches(options: Res<Options>, mut online: ResMut<Online>, mut page: ResMut<Page>) {
    if options.host {
        online.open_room();
        *page = Page::Online;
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
            let guests: Vec<Recruit> = room
                .people
                .iter()
                .map(|person| Recruit {
                    name: person.name.clone(),
                    class: person.class,
                    side: person.side,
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
                    side: 0,
                    line: None,
                    left: false,
                });
            }
            ToHost::Choice { class, side } => {
                if let Some(person) = self.people.iter_mut().find(|person| person.id == id) {
                    person.class = class;
                    person.side = side.min(2);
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
        now: battle.report(0, 1),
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
            return Heard::Trouble("O anfitrião usa outra versão do jogo.");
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
            Mode::Lesson(_) => false,
        };
        let setup = &start.setup;
        let sane = setup.total() <= MAX_SHIPS + MAX_PLAYERS
            && (1_000.0..200_000.0).contains(&setup.distance)
            && setup.rocks <= 200
            && start.rocks.len() <= 200
            && start.rocks.iter().all(Rock::is_sound)
            && start.joined.iter().all(Newcomer::is_sound);
        if !sound || !sane {
            return None;
        }
        let plan = Plan {
            mode: start.mode,
            setup: start.setup,
            campaign: start.campaign,
            seed: start.seed,
        };
        let (mut battle, _) = plan.battle();
        if battle.ships.len() + start.joined.len() > MAX_ROSTER {
            return None;
        }
        battle.rocks = start.rocks;
        for newcomer in start.joined {
            battle.add_ship(
                newcomer.class,
                newcomer.name,
                newcomer.team,
                newcomer.pos,
                None,
            );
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
        everybody(&ToGuest::Dispatch {
            battle: table.battle,
            tick: game.battle.ticks,
            news,
        });
    }
    if let Some(report) = table.report(&game.battle) {
        for (peer, bulletin) in table.bulletins(&report) {
            say(&room.link, peer, Lane::Swift, &bulletin);
        }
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
        Page::Home | Page::Training | Page::Settings | Page::Online => None,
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
            let choice = (class, visit.side);
            if visit.connected && visit.told != Some(choice) {
                visit.told = Some(choice);
                let (class, side) = choice;
                say(
                    &visit.link,
                    HOST,
                    Lane::Steady,
                    &ToHost::Choice { class, side },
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

impl Online {
    fn finish_name(&mut self) {
        self.editing = false;
        self.profile.name = clean_name(&self.profile.name);
        if let Err(error) = store::save(FILE, &self.profile) {
            warn!("name not saved: {error}");
        }
    }

    /// Everything on the page that calls for drawing it again when it changes.
    fn look(&self) -> String {
        match &self.role {
            Role::Alone => format!("{:?}", self.trouble),
            Role::Host(room) => {
                let people: Vec<_> = room
                    .people
                    .iter()
                    .map(|person| (&person.name, person.class, person.side))
                    .collect();
                format!("{:?}{people:?}", room.code)
            }
            Role::Guest(visit) => format!(
                "{}{}{}{:?}",
                visit.connected, visit.retrying, visit.side, visit.lobby
            ),
        }
    }
}

fn refresh_page(mut online: ResMut<Online>, mut page: ResMut<Page>) {
    if *page != Page::Online {
        return;
    }
    let look = online.look();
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

/// Reminder, on every page, of who is waiting in the room.
pub fn spawn_banner(root: &mut ChildSpawnerCommands, f: &Fonts) {
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: px(40),
            top: px(28),
            ..default()
        },
        Pickable::IGNORE,
        children![(f.bold("", 14.0, GOOD), Label::Banner)],
    ));
}

fn wide_button(tone: Tone) -> impl Bundle {
    clickable(
        tone,
        Node {
            padding: UiRect::axes(px(24), px(12)),
            ..default()
        },
    )
}

fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(gap),
        ..default()
    }
}

fn line_of(gap: f32) -> Node {
    Node {
        column_gap: px(gap),
        align_items: AlignItems::Center,
        ..default()
    }
}

pub fn spawn_page(
    page: &mut ChildSpawnerCommands,
    f: &Fonts,
    palette: &Palette,
    online: &Online,
    setup: &Setup,
    progress: &Progress,
) {
    page_title(page, f, "Jogar com amigos");
    match &online.role {
        Role::Alone => spawn_door(page, f, online),
        Role::Host(room) => spawn_room(page, f, room),
        Role::Guest(visit) => spawn_visit(page, f, palette, visit, setup, progress),
    }
}

fn spawn_door(page: &mut ChildSpawnerCommands, f: &Fonts, online: &Online) {
    if let Some(trouble) = online.trouble {
        page.spawn(f.bold(trouble, 16.0, BAD));
    }
    page.spawn(line_of(12.0)).with_children(|row| {
        row.spawn(f.text("Seu nome", 14.0, DIM));
        row.spawn((
            clickable(Tone::Plain, small(260.0)),
            children![(f.bold(&online.profile.name, 16.0, TEXT), Label::Name)],
            observe(|_: On<Activate>, mut online: ResMut<Online>| {
                if online.editing {
                    online.finish_name();
                } else {
                    online.editing = true;
                }
            }),
        ));
        row.spawn(f.text("clique para mudar, Enter para confirmar", 13.0, DIM));
    });
    for (text, label, tone, action) in [
        (
            "Abra uma sala, mande o código para até três pessoas e escolha o que jogar.",
            "Criar sala",
            Tone::Primary,
            true,
        ),
        (
            "Recebeu um código? Copie a mensagem inteira e clique aqui.",
            "Entrar com o código copiado",
            Tone::Plain,
            false,
        ),
    ] {
        page.spawn(Node {
            margin: UiRect::top(px(14)),
            ..column(8.0)
        })
        .with_children(|block| {
            block.spawn(f.text(text, 15.0, TEXT));
            let mut button =
                block.spawn((wide_button(tone), children![f.bold(label, 17.0, ink(tone))]));
            if action {
                button.observe(|_: On<Activate>, mut online: ResMut<Online>| {
                    online.finish_name();
                    online.open_room();
                });
            } else {
                button.observe(paste_code);
            }
        });
    }
    page.spawn(Node {
        margin: UiRect::top(px(18)),
        width: px(760),
        ..default()
    })
    .with_children(|block| {
        block.spawn(f.paragraph(
            "Não é preciso mexer no roteador nem instalar outro programa. Todos precisam da mesma versão do jogo. \
             Se o Windows perguntar, permita o acesso à rede.",
            14.0,
            DIM,
        ));
    });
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

fn spawn_player(page: &mut ChildSpawnerCommands, f: &Fonts, player: &Player, you: bool) {
    let who = if you {
        format!("{} (você)", player.name)
    } else {
        player.name.clone()
    };
    page.spawn((
        Node {
            width: px(250),
            ..default()
        },
        children![f.bold(&who, 15.0, if you { WARN } else { TEXT })],
    ));
    let side = ["A", "B", "C"][usize::from(player.side.min(2))];
    let about = format!("{}, lado {side}", spec(player.class).name);
    page.spawn((
        Node {
            width: px(210),
            ..default()
        },
        children![f.text(&about, 14.0, DIM)],
    ));
}

fn spawn_room(page: &mut ChildSpawnerCommands, f: &Fonts, room: &Room) {
    let Some(code) = &room.code else {
        page.spawn(f.text("Abrindo a sala...", 16.0, TEXT));
        spawn_exit(page, f, "Cancelar");
        return;
    };
    page.spawn(f.text(
        "1. Mande este código para quem vai jogar. Ele vale enquanto a sala estiver aberta.",
        15.0,
        TEXT,
    ));
    page.spawn(line_of(14.0)).with_children(|row| {
        row.spawn((
            wide_button(Tone::Primary),
            children![f.bold("Copiar código", 16.0, ink(Tone::Primary))],
        ))
        .observe(copy_code);
        let short: String = code.chars().take(28).collect();
        row.spawn(f.text(&format!("{short}..."), 13.0, DIM));
    });
    page.spawn(Node {
        margin: UiRect::top(px(12)),
        ..column(6.0)
    })
    .with_children(|list| {
        list.spawn(f.text(
            &format!(
                "2. Espere: {} de {} na sala",
                room.people.len() + 1,
                MAX_PLAYERS
            ),
            15.0,
            TEXT,
        ));
        for (index, person) in room.people.iter().enumerate() {
            list.spawn(line_of(10.0)).with_children(|row| {
                let player = Player {
                    name: person.name.clone(),
                    class: person.class,
                    side: person.side,
                };
                spawn_player(row, f, &player, false);
                row.spawn((f.text("", 14.0, GOOD), Label::Line(index)));
            });
        }
    });
    page.spawn(Node {
        margin: UiRect::top(px(12)),
        ..column(8.0)
    })
    .with_children(|block| {
        block.spawn(f.text(
            "3. Escolha o que jogar. Quando você iniciar, a batalha abre para todos.",
            15.0,
            TEXT,
        ));
        for (target, title, about) in [
            (
                Page::Custom,
                "Batalha personalizada",
                "uns contra os outros ou juntos: cada um escolhe a nave e o lado",
            ),
            (
                Page::Career,
                "Carreira",
                "todos juntos por pesquisa; cada um com uma nave que já abriu",
            ),
            (
                Page::Operations(0),
                "Operações",
                "todos juntos; cada convidado traz mais um inimigo",
            ),
            (
                Page::Survival,
                "Sobrevivência",
                "todos juntos contra ondas maiores",
            ),
            (
                Page::Campaign,
                "Campanha",
                "cada um comanda uma nave da sua esquadra; o progresso fica com você",
            ),
        ] {
            block.spawn(line_of(14.0)).with_children(|row| {
                row.spawn((
                    clickable(Tone::Plain, small(230.0)),
                    children![f.bold(title, 15.0, TEXT)],
                ))
                .observe(move |_: On<Activate>, mut page: ResMut<Page>| *page = target);
                row.spawn(f.text(about, 13.0, DIM));
            });
        }
    });
    spawn_exit(page, f, "Fechar a sala");
}

fn spawn_exit(page: &mut ChildSpawnerCommands, f: &Fonts, label: &str) {
    page.spawn((
        clickable(
            Tone::Danger,
            Node {
                margin: UiRect::top(px(16)),
                ..small(200.0)
            },
        ),
        children![f.bold(label, 15.0, ink(Tone::Danger))],
    ))
    .observe(
        |_: On<Activate>, mut online: ResMut<Online>, mut setup: ResMut<Setup>| {
            online.role = Role::Alone;
            online.trouble = None;
            setup.guests.clear();
        },
    );
}

/// What the host is looking at, in words.
fn plans(lobby: &Lobby) -> String {
    match lobby.mode {
        None => "O anfitrião ainda está escolhendo o que jogar.".into(),
        Some(Mode::Custom) => "Batalha personalizada".into(),
        Some(Mode::Operation(index)) => OPERATIONS.get(index).map_or(String::new(), |operation| {
            format!("Operação: {}. {}", operation.title, operation.briefing)
        }),
        Some(Mode::Survival) => "Sobrevivência: ondas cada vez maiores, todos juntos.".into(),
        Some(Mode::Campaign) => "Campanha do anfitrião".into(),
        Some(Mode::Career) => {
            "Carreira: todos juntos contra uma esquadra do mesmo posto. Cada um ganha a sua pesquisa.".into()
        }
        Some(Mode::Lesson(_)) => String::new(),
    }
}

fn spawn_visit(
    page: &mut ChildSpawnerCommands,
    f: &Fonts,
    palette: &Palette,
    visit: &Visit,
    setup: &Setup,
    progress: &Progress,
) {
    let Some(lobby) = visit.lobby.as_ref().filter(|_| visit.connected) else {
        let state = if visit.retrying {
            "Sem resposta. Tentando de novo..."
        } else {
            "Procurando a sala..."
        };
        page.spawn(f.text(state, 16.0, TEXT));
        spawn_exit(page, f, "Cancelar");
        return;
    };
    page.spawn(line_of(12.0)).with_children(|row| {
        row.spawn(f.text("Conectado:", 14.0, DIM));
        row.spawn((f.text("", 14.0, GOOD), Label::Line(0)));
    });
    for (index, player) in lobby.players.iter().enumerate() {
        page.spawn(line_of(10.0))
            .with_children(|row| spawn_player(row, f, player, index == lobby.you));
    }
    page.spawn(Node {
        width: px(860),
        margin: UiRect::vertical(px(6)),
        ..default()
    })
    .with_children(|block| {
        block.spawn(f.paragraph(&plans(lobby), 16.0, TEXT));
    });
    if lobby.mode == Some(Mode::Campaign) {
        let seat = lobby.squadron.get(lobby.you).map_or_else(
            || "A esquadra não tem nave para você: você entra com uma nave leve emprestada.".into(),
            |(name, class)| format!("Você comanda {name}, classe {}.", spec(*class).name),
        );
        page.spawn(f.bold(&seat, 15.0, WARN));
    } else {
        group_title(page, f, "Sua nave");
        spawn_own_ship(page, f, palette, setup.player, Errand::Online);
        let free = matches!(lobby.mode, None | Some(Mode::Custom));
        if !free && !progress.0.owns(setup.player) {
            page.spawn(f.bold(
                "Você ainda não pesquisou esta nave: neste modo você entra com a primeira da nação dela.",
                14.0,
                WARN,
            ));
        }
    }
    if lobby.mode == Some(Mode::Custom) {
        page.spawn(line_of(8.0)).with_children(|row| {
            row.spawn(f.text("Seu lado", 14.0, DIM));
            for (side, label) in ["A", "B", "C"].into_iter().enumerate() {
                let tone = if usize::from(visit.side) == side {
                    Tone::Primary
                } else {
                    Tone::Plain
                };
                row.spawn((
                    clickable(tone, small(44.0)),
                    children![f.bold(label, 15.0, ink(tone))],
                ))
                .observe(move |_: On<Activate>, mut online: ResMut<Online>| {
                    if let Role::Guest(visit) = &mut online.role {
                        visit.side = side as u8;
                    }
                });
            }
            let host = lobby.players.first().map_or(0, |player| player.side.min(2));
            let text = format!(
                "O anfitrião está no lado {}. Quem está no mesmo lado luta junto.",
                ["A", "B", "C"][usize::from(host)]
            );
            row.spawn(f.text(&text, 13.0, DIM));
        });
    }
    let status = if lobby.fighting {
        "Há uma batalha em andamento. Você entra na próxima."
    } else {
        "A batalha abre sozinha quando o anfitrião começar."
    };
    page.spawn(f.text(status, 14.0, DIM));
    spawn_exit(page, f, "Sair da sala");
}

#[cfg(test)]
mod tests {
    use super::*;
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

    #[test]
    fn whoever_never_says_hello_is_shown_the_door() {
        let mut room = Room {
            link: Link::host(1, Reach::Local),
            code: None,
            people: Vec::new(),
            strangers: Vec::new(),
            table: None,
            battles: 0,
            told: Vec::new(),
            waited: 0.0,
            verdict_sent: false,
        };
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

        let _outdated = hello(PROTOCOL - 1);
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

        // The only place is free again.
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
