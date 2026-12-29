//! What happens when the graphics card gives up, most often for lack of memory. Drawing cannot
//! go on, and the libraries underneath may bring the whole game down before anybody is told.
//! So a battle is written to disk while it is fought, a second at a time, and when the game
//! opens again it offers to go back to the same moment.

use super::Options;
use super::budget::Thrift;
use super::campaign::{Journey, settle};
use super::game::{Game, Mode, Plan, Screen, Tape, step_battle};
use super::session::{curtain, sheet};
use super::ui::{Style, Tone, column, row, set_text};
use crate::campaign::Campaign;
use crate::store;
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::render::error_handler::{ErrorType, RenderError, RenderErrorHandler, RenderErrorPolicy};
use bevy::ui_widgets::{Activate, observe};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{self, Write};
use std::panic::PanicHookInfo;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

const FILE: &str = "interrupted.bin";
/// Tells the new process that it is taking over from one that failed.
const REOPENED: &str = "EXPANSION_REOPENED";
/// A game that was just reopened and fails again within this time would only do it forever.
const TRIAL: Duration = Duration::from_secs(60);
/// Seconds of battle between one part of the file and the next.
const PERIOD: f32 = 1.0;

/// Whether the card was nearly full, for a failure that cannot say why it happened.
static NEARLY_FULL: AtomicBool = AtomicBool::new(false);
/// The failure was already dealt with, and this process is on its way out.
static GAVE_UP: AtomicBool = AtomicBool::new(false);

/// Why the game could not go on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Cause {
    Memory,
    Card,
    /// It never got to say. Closing it by force looks the same.
    Unknown,
}

impl Cause {
    /// A card without memory is often reported as lost, with the reason only in words.
    fn of(kind: ErrorType, description: &str) -> Self {
        if kind == ErrorType::OutOfMemory || description.to_lowercase().contains("out of memory") {
            Self::Memory
        } else {
            Self::Card
        }
    }
}

/// The file is a list of these, after the build that wrote it. It may end in the middle of one.
#[derive(Debug, Clone, Serialize, Deserialize)]
enum Entry {
    Plan(Box<Plan>),
    Part {
        /// What was written on the tape since the part before.
        tape: Tape,
        ticks: u64,
        /// Where our ship was: if the tape leads somewhere else, it is not the same battle.
        place: DVec3,
    },
    Failed(Cause),
}

fn put(file: &mut impl Write, value: &impl Serialize) -> io::Result<()> {
    let bytes = postcard::to_allocvec(value).map_err(io::Error::other)?;
    file.write_all(&bytes)
}

/// Writes the battle under way to disk.
#[derive(Resource)]
struct Recorder<W: Write + Send + Sync + 'static = File> {
    file: W,
    /// Length of the tape already written.
    kept: [usize; 2],
    due: f32,
}

impl<W: Write + Send + Sync + 'static> Recorder<W> {
    fn new(mut file: W, plan: &Plan) -> io::Result<Self> {
        put(&mut file, &env!("EXPANSION_BUILD"))?;
        put(&mut file, &Entry::Plan(Box::new(plan.clone())))?;
        Ok(Self {
            file,
            kept: [0; 2],
            due: 0.0,
        })
    }

    fn write(&mut self, game: &Game) -> io::Result<()> {
        let part = Entry::Part {
            tape: game.tape.since(self.kept),
            ticks: game.battle.ticks,
            place: game.me().pos,
        };
        self.kept = game.tape.length();
        put(&mut self.file, &part)
    }
}

/// Whether the battle can be had again and is still open.
fn is_kept(game: &Game) -> bool {
    game.verdict.is_none() && !game.replay && game.can_replay()
}

/// Nobody goes back to a demonstration.
fn is_wanted(options: &Options) -> bool {
    !options.demo || options.card.is_some()
}

/// A battle cut short. Playing the tape on the plan leads back to it.
#[derive(Debug, Clone)]
struct Interrupted {
    plan: Plan,
    tape: Tape,
    ticks: u64,
    place: DVec3,
}

impl Interrupted {
    /// Fights the battle again up to where it stopped, counting the steps as it goes.
    fn relive(self, steps: &AtomicU64) -> Option<(Game, Plan)> {
        let mut game = Game::again(&self.plan, self.tape);
        while game.battle.ticks < self.ticks {
            game.relive_step();
            steps.store(game.battle.ticks, Ordering::Relaxed);
        }
        if game.me().pos != self.place {
            return None;
        }
        game.take_command();
        Some((game, self.plan))
    }
}

/// What a game that did not close properly left behind.
#[derive(Debug, Clone)]
struct Note {
    cause: Cause,
    battle: Option<Interrupted>,
}

impl Note {
    /// Reads up to where the writing stopped. The build goes first: another one may write the
    /// rest differently, and would not fight the same battle anyway.
    fn read(bytes: &[u8]) -> Option<Self> {
        let (build, mut rest) = postcard::take_from_bytes::<&str>(bytes).ok()?;
        if build != env!("EXPANSION_BUILD") {
            return None;
        }
        let mut note = Self {
            cause: Cause::Unknown,
            battle: None,
        };
        while let Ok((entry, after)) = postcard::take_from_bytes::<Entry>(rest) {
            rest = after;
            match (entry, &mut note.battle) {
                (Entry::Failed(cause), _) => note.cause = cause,
                (Entry::Plan(plan), battle) => {
                    *battle = Some(Interrupted {
                        plan: *plan,
                        tape: Tape::default(),
                        ticks: 0,
                        place: DVec3::ZERO,
                    });
                }
                (Entry::Part { tape, ticks, place }, Some(battle)) => {
                    battle.tape.append(tape);
                    (battle.ticks, battle.place) = (ticks, place);
                }
                (Entry::Part { .. }, None) => return None,
            }
        }
        note.battle = note.battle.filter(|battle| {
            let campaign = battle.plan.campaign.as_ref();
            battle.ticks > 0 && campaign.is_none_or(Campaign::is_usable)
        });
        (note.battle.is_some() || note.cause != Cause::Unknown).then_some(note)
    }
}

/// What the last game left behind, until the player decides about it.
#[derive(Resource)]
pub struct Pending(Note);

/// The battle being fought again on another thread.
#[derive(Resource)]
struct Return {
    steps: Arc<AtomicU64>,
    total: u64,
    done: Mutex<Receiver<Option<(Game, Plan)>>>,
}

#[derive(Component)]
struct Notice;

/// Share of the battle already fought again.
#[derive(Component)]
struct Progress;

pub struct RescuePlugin;

impl Plugin for RescuePlugin {
    fn build(&self, app: &mut App) {
        if !app.world().resource::<Options>().is_unattended() {
            app.insert_resource(RenderErrorHandler(give_up));
            stand_by();
        }
        app.add_systems(Startup, undo_campaign)
            .add_systems(
                Update,
                (show_notice, come_back)
                    .chain()
                    .run_if(in_state(Screen::Menu)),
            )
            // Another battle, or this one resumed, takes the place of what was kept.
            .add_systems(OnEnter(Screen::Battle), drop_note)
            .add_systems(OnExit(Screen::Battle), drop_note)
            .add_systems(
                Update,
                record.after(step_battle).run_if(in_state(Screen::Battle)),
            )
            .add_systems(Last, leave);
        let Some(bytes) = store::load_bytes(FILE) else {
            return;
        };
        let Some(note) = Note::read(&bytes) else {
            forget();
            return;
        };
        if note.cause == Cause::Memory {
            app.world_mut().get_resource_or_init::<Thrift>().stay_low();
        }
        app.insert_resource(Pending(note));
        // Straight to the notice, whatever the command line asked for.
        app.insert_resource(super::menu::AutoStart(None));
    }
}

fn forget() {
    if let Err(error) = store::forget(FILE) {
        warn!("interrupted battle not forgotten: {error}");
    }
}

fn drop_note(mut commands: Commands) {
    commands.remove_resource::<Recorder>();
    commands.remove_resource::<Pending>();
    forget();
}

/// The journey was saved as fighting, which costs repairs to whoever closes the game. A card
/// that fails is not the player's doing: it goes back to before the battle.
fn undo_campaign(pending: Option<Res<Pending>>, mut journey: ResMut<Journey>) {
    let Some(pending) = pending.filter(|pending| pending.0.cause != Cause::Unknown) else {
        return;
    };
    let battle = pending.0.battle.as_ref();
    if let Some(plan) = battle.map(|battle| &battle.plan)
        && plan.mode == Mode::Campaign
    {
        journey.0.clone_from(&plan.campaign);
        journey.store();
    }
}

fn record(
    mut commands: Commands,
    time: Res<Time<Real>>,
    options: Res<Options>,
    game: Res<Game>,
    plan: Res<Plan>,
    thrift: Res<Thrift>,
    recorder: Option<ResMut<Recorder>>,
    mut broken: Local<bool>,
) {
    NEARLY_FULL.store(thrift.step() > 0, Ordering::Relaxed);
    if !is_kept(&game) || !is_wanted(&options) {
        if recorder.is_some() && game.verdict.is_some() {
            commands.remove_resource::<Recorder>();
            forget();
        }
        return;
    }
    if *broken {
        return;
    }
    let result = if let Some(mut recorder) = recorder {
        recorder.due -= time.delta_secs();
        if recorder.due > 0.0 || game.paused {
            return;
        }
        recorder.due = PERIOD;
        recorder.write(&game)
    } else {
        store::create(FILE)
            .and_then(|file| Recorder::new(file, &plan))
            .and_then(|mut recorder| {
                // A battle that was resumed brings a whole tape, and starts paused.
                recorder.write(&game)?;
                commands.insert_resource(recorder);
                Ok(())
            })
    };
    if let Err(error) = result {
        // A full disk stays full: the battle just goes on without this.
        *broken = true;
        warn!("the battle is not being kept: {error}");
    }
}

/// Whoever closes the game in the usual way leaves nothing to come back to.
fn leave(mut exits: MessageReader<AppExit>, pending: Option<Res<Pending>>) {
    let closing = exits.read().count() > 0;
    if closing && pending.is_none() && !GAVE_UP.load(Ordering::Relaxed) {
        forget();
    }
}

/// Called with a failure of the card on the frame after it, and again on every frame since.
/// Ignoring the failure would leave the screen flashing, so nothing else is drawn.
fn give_up(error: &RenderError, world: &mut World, _: &mut World) -> RenderErrorPolicy {
    if GAVE_UP.swap(true, Ordering::Relaxed) {
        return RenderErrorPolicy::StopRendering;
    }
    let cause = Cause::of(error.ty, &error.description);
    error!(
        "the graphics card gave up: {:?} {}",
        error.ty, error.description
    );
    if let Err(error) = keep_the_rest(world) {
        error!("the last moments of the battle were not kept: {error}");
    }
    world.write_message(if close(cause) {
        AppExit::Success
    } else {
        AppExit::error()
    });
    RenderErrorPolicy::StopRendering
}

/// Writes what happened since the last part, and books a battle that was already decided.
fn keep_the_rest(world: &mut World) -> io::Result<()> {
    if *world.resource::<State<Screen>>().get() != Screen::Battle {
        return Ok(());
    }
    world.resource_scope(|world, game: Mut<Game>| {
        let ours = game.mode == Mode::Campaign && !game.battle.is_replica() && !game.replay;
        if ours && game.verdict.is_some() && !game.reported {
            settle(&game, &mut world.resource_mut::<Journey>());
        }
        match world.get_resource_mut::<Recorder>() {
            Some(mut recorder) if is_kept(&game) => recorder.write(&game),
            _ => Ok(()),
        }
    })
}

/// Leaves word of the failure and opens the game again. `false` when it stays closed.
fn close(cause: Cause) -> bool {
    let word = store::open_end(FILE).or_else(|_| {
        let mut file = store::create(FILE)?;
        put(&mut file, &env!("EXPANSION_BUILD"))?;
        Ok(file)
    });
    if let Err(error) = word.and_then(|mut file| put(&mut file, &Entry::Failed(cause))) {
        error!("no word was left of the failure: {error}");
    }
    let uptime = STARTED.elapsed();
    if !may_reopen(std::env::var_os(REOPENED).is_some(), uptime) {
        return false;
    }
    reopen()
        .inspect_err(|error| error!("the game could not open again: {error}"))
        .is_ok()
}

fn may_reopen(reopened: bool, uptime: Duration) -> bool {
    !reopened || uptime > TRIAL
}

fn reopen() -> io::Result<()> {
    std::process::Command::new(std::env::current_exe()?)
        .args(std::env::args_os().skip(1))
        .env(REOPENED, "1")
        .spawn()
        .map(drop)
}

/// When this process started.
static STARTED: LazyLock<Instant> = LazyLock::new(Instant::now);

/// The library that talks to the card panics when it asks for something and there is no memory
/// left, on the same frame and before `give_up` is called. What follows is a race between
/// threads that take everything apart, so the process stops right there.
fn stand_by() {
    LazyLock::force(&STARTED);
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        usual(info);
        if !is_of_the_card(info) || GAVE_UP.swap(true, Ordering::Relaxed) {
            return;
        }
        close(if NEARLY_FULL.load(Ordering::Relaxed) {
            Cause::Memory
        } else {
            Cause::Card
        });
        std::process::abort();
    }));
}

fn is_of_the_card(info: &PanicHookInfo) -> bool {
    info.location()
        .is_some_and(|place| is_card_code(place.file()))
}

fn is_card_code(file: &str) -> bool {
    // Folders are written with either slash, depending on the system.
    file.split(['/', '\\'])
        .any(|part| part.starts_with("wgpu") || part.starts_with("bevy_render"))
}

fn title(cause: Cause) -> &'static str {
    match cause {
        Cause::Memory => "A placa de vídeo ficou sem memória",
        Cause::Card => "A placa de vídeo parou de responder",
        Cause::Unknown => "O jogo fechou no meio da batalha",
    }
}

fn explanation(note: &Note) -> String {
    let kept = match &note.battle {
        Some(battle) => {
            let seconds = (battle.ticks as f64 * crate::sim::DT) as u64;
            format!(
                "A batalha parou em {}:{:02} e continua daí.",
                seconds / 60,
                seconds % 60
            )
        }
        None => "Seu progresso está guardado.".into(),
    };
    match note.cause {
        Cause::Memory => format!(
            "O jogo precisou reabrir. {kept}\n\nAté você fechar o jogo, as batalhas usam sombras e \
             bordas mais simples. Fechar outros programas também libera memória."
        ),
        Cause::Card => format!("O jogo precisou reabrir. {kept}"),
        Cause::Unknown => kept,
    }
}

fn show_notice(
    mut commands: Commands,
    style: Res<Style>,
    pending: Option<Res<Pending>>,
    returning: Option<Res<Return>>,
    notices: Query<Entity, With<Notice>>,
) {
    let Some(pending) = pending else {
        return;
    };
    if !notices.is_empty() {
        return;
    }
    let f = &*style;
    commands
        .spawn((Notice, curtain(Screen::Menu)))
        .with_children(|screen| {
            screen.spawn(sheet(f, 860.0)).with_children(|page| {
                page.spawn(f.bold(title(pending.0.cause), 42.0, f.livery.pale));
                page.spawn(column(0.0)).with_child(f.paragraph(
                    &explanation(&pending.0),
                    21.0,
                    f.livery.soft,
                ));
                if returning.is_some() {
                    page.spawn((f.bold("", 23.0, f.livery.pale), Progress));
                    return;
                }
                page.spawn(Node {
                    margin: UiRect::top(px(14)),
                    ..row(8.0)
                })
                .with_children(|line| {
                    if pending.0.battle.is_some() {
                        line.spawn((
                            f.action(Tone::Primary, None, "Voltar à batalha", None),
                            observe(go_back),
                        ));
                        line.spawn((
                            f.action(Tone::Danger, None, "Abandonar batalha", None),
                            observe(dismiss),
                        ));
                    } else {
                        line.spawn((
                            f.action(Tone::Primary, None, "Continuar", None),
                            observe(dismiss),
                        ));
                    }
                });
            });
        });
}

fn dismiss(_: On<Activate>, mut commands: Commands, notices: Query<Entity, With<Notice>>) {
    for notice in &notices {
        commands.entity(notice).despawn();
    }
    commands.remove_resource::<Pending>();
    forget();
}

fn go_back(
    _: On<Activate>,
    mut commands: Commands,
    pending: Res<Pending>,
    notices: Query<Entity, With<Notice>>,
) {
    let Some(battle) = pending.0.battle.clone() else {
        return;
    };
    let steps = Arc::new(AtomicU64::new(0));
    let (sender, receiver) = channel();
    let total = battle.ticks.max(1);
    let counter = steps.clone();
    std::thread::spawn(move || {
        // Nobody is left to receive it if the game closed meanwhile.
        let _ = sender.send(battle.relive(&counter));
    });
    commands.insert_resource(Return {
        steps,
        total,
        done: Mutex::new(receiver),
    });
    // It comes back with the progress in the place of the buttons.
    for notice in &notices {
        commands.entity(notice).despawn();
    }
}

fn come_back(
    mut commands: Commands,
    returning: Option<Res<Return>>,
    mut labels: Query<&mut Text, With<Progress>>,
    notices: Query<Entity, With<Notice>>,
    mut journey: ResMut<Journey>,
    mut next: ResMut<NextState<Screen>>,
) {
    let Some(returning) = returning else {
        return;
    };
    let share = returning.steps.load(Ordering::Relaxed) * 100 / returning.total;
    for mut text in &mut labels {
        set_text(&mut text, format!("Voltando à batalha: {share}%"));
    }
    let result = match returning.done.lock().map(|done| done.try_recv()) {
        Ok(Ok(result)) => result,
        Ok(Err(TryRecvError::Empty)) => return,
        // The thread died: the battle cannot be had again.
        Ok(Err(TryRecvError::Disconnected)) | Err(_) => None,
    };
    commands.remove_resource::<Return>();
    let Some((game, plan)) = result else {
        error!("the interrupted battle did not come out the same");
        for notice in &notices {
            commands.entity(notice).despawn();
        }
        commands.insert_resource(Pending(Note {
            cause: Cause::Card,
            battle: None,
        }));
        return;
    };
    if plan.mode == Mode::Campaign {
        journey.0.clone_from(&plan.campaign);
        if let Some(campaign) = &mut journey.0 {
            // As when the battle first began: closing the game does not undo it.
            campaign.battle();
        }
        journey.store();
    }
    commands.insert_resource(game);
    commands.insert_resource(plan);
    next.set(Screen::Battle);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::game::Setup;

    /// A battle of two small fleets, `steps` in, with somebody at the helm.
    fn fought(steps: u64) -> (Game, Plan) {
        let mut setup = Setup::default();
        setup.apply_even(2, 8);
        let plan = Plan {
            seed: 12,
            ..Plan::new(Mode::Custom, &setup)
        };
        let mut game = Game::new(plan.battle().0, plan.mode, crate::sim::ShipId(0), false);
        for step in 0..steps {
            fly(&mut game, step);
        }
        (game, plan)
    }

    fn fly(game: &mut Game, step: u64) {
        let controls = &mut game.battle.ships[0].controls;
        controls.throttle = if step < 400 { 1.0 } else { 0.3 };
        controls.heading = DVec3::new((step as f64 * 0.01).sin(), 0.1, -1.0).normalize();
        game.live_step();
    }

    /// The file of a battle written every `period` steps.
    fn written(steps: u64, period: u64) -> (Vec<u8>, Game, Plan) {
        let (_, plan) = fought(0);
        let mut recorder = Recorder::new(Vec::new(), &plan).expect("written");
        let mut game = Game::new(plan.battle().0, plan.mode, crate::sim::ShipId(0), false);
        for step in 1..=steps {
            fly(&mut game, step);
            if step % period == 0 {
                recorder.write(&game).expect("written");
            }
        }
        (recorder.file, game, plan)
    }

    #[test]
    fn a_battle_goes_on_from_where_it_stopped() {
        let (mut bytes, mut game, plan) = written(1_800, 60);
        put(&mut bytes, &Entry::Failed(Cause::Memory)).expect("written");
        let note = Note::read(&bytes).expect("read");
        assert_eq!(note.cause, Cause::Memory);
        let back = note.battle.expect("battle");
        let (mut again, _) = back.relive(&AtomicU64::new(0)).expect("the same battle");
        assert!(!again.replay && !again.is_out(), "we are in command again");
        assert!(again.hold.menu, "time waits for the player");
        // It stays the same battle from there on, and can be cut short once more.
        let mut recorder = Recorder::new(Vec::new(), &plan).expect("written");
        for step in 0..600 {
            fly(&mut game, step);
            fly(&mut again, step);
        }
        for (one, other) in game.battle.ships.iter().zip(&again.battle.ships) {
            assert_eq!(one.pos, other.pos, "{}", one.name);
        }
        assert_eq!(game.battle.tallies, again.battle.tallies);
        recorder.write(&again).expect("written");
        let twice = Note::read(&recorder.file).and_then(|note| note.battle);
        assert!(twice.expect("battle").relive(&AtomicU64::new(0)).is_some());
    }

    #[test]
    fn a_file_cut_short_leads_to_the_last_whole_part() {
        let (bytes, _, _) = written(300, 60);
        let whole = Note::read(&bytes).and_then(|note| note.battle);
        assert_eq!(whole.expect("battle").ticks, 300);
        let cut = Note::read(&bytes[..bytes.len() - 40]).expect("read");
        assert_eq!(cut.cause, Cause::Unknown);
        let battle = cut.battle.expect("battle");
        assert_eq!(battle.ticks, 240);
        assert!(battle.relive(&AtomicU64::new(0)).is_some());
    }

    #[test]
    fn a_battle_that_comes_out_different_is_refused() {
        let (bytes, _, _) = written(300, 60);
        let mut battle = Note::read(&bytes)
            .and_then(|note| note.battle)
            .expect("battle");
        battle.place += DVec3::X;
        assert!(battle.relive(&AtomicU64::new(0)).is_none());
    }

    #[test]
    fn only_a_battle_of_our_own_still_open_is_kept() {
        let ours = || fought(10).0;
        assert!(is_kept(&ours()));
        let (mut shared, mut over, mut watched) = (ours(), ours(), ours());
        shared.online = true;
        over.conclude();
        watched.replay = true;
        for game in [shared, over, watched] {
            assert!(!is_kept(&game));
        }
    }

    #[test]
    fn a_note_from_another_build_or_with_nothing_in_it_is_ignored() {
        let (bytes, _, plan) = written(120, 60);
        assert!(Note::read(&bytes).is_some());
        assert!(Note::read(&[]).is_none());
        let mut foreign = Vec::new();
        put(&mut foreign, &"another").expect("written");
        let build = postcard::to_allocvec(&env!("EXPANSION_BUILD")).expect("written");
        foreign.extend(&bytes[build.len()..]);
        assert!(Note::read(&foreign).is_none());
        // A battle that never began is not worth a question.
        let empty = Recorder::new(Vec::new(), &plan).expect("written").file;
        assert!(Note::read(&empty).is_none());
        // A failure in the menus is.
        let mut menus = build;
        put(&mut menus, &Entry::Failed(Cause::Card)).expect("written");
        assert!(Note::read(&menus).is_some_and(|note| note.battle.is_none()));
    }

    #[test]
    fn a_card_without_memory_is_told_from_one_that_failed() {
        let cause = |kind, words| Cause::of(kind, words);
        assert_eq!(cause(ErrorType::OutOfMemory, ""), Cause::Memory);
        assert_eq!(cause(ErrorType::DeviceLost, "Out of memory"), Cause::Memory);
        assert_eq!(cause(ErrorType::DeviceLost, "Device is lost"), Cause::Card);
    }

    #[test]
    fn only_a_panic_of_the_card_closes_the_game() {
        assert!(is_card_code("/home/x/wgpu-30.0.2/src/util/device.rs"));
        assert!(is_card_code("C:\\x\\bevy_render-0.20.1\\src\\lib.rs"));
        assert!(!is_card_code("src/view/wrecks.rs"));
        assert!(!is_card_code("src/sim/mod.rs"));
    }

    #[test]
    fn a_game_that_fails_right_after_reopening_stays_closed() {
        let (soon, late) = (Duration::from_secs(5), Duration::from_secs(300));
        assert!(may_reopen(false, soon));
        assert!(may_reopen(true, late));
        assert!(!may_reopen(true, soon));
    }

    #[test]
    fn a_whole_fleet_on_autopilot_comes_out_the_same() {
        let mut setup = Setup {
            distance: 5_000.0,
            ..default()
        };
        setup.apply_even(2, 64);
        let plan = Plan {
            seed: 3,
            ..Plan::new(Mode::Custom, &setup)
        };
        let mut game = Game::new(plan.battle().0, plan.mode, crate::sim::ShipId(0), false);
        let mut recorder = Recorder::new(Vec::new(), &plan).expect("written");
        for step in 0..500 {
            if step == 100 {
                game.toggle_autopilot();
            }
            game.live_step();
        }
        assert!(is_kept(&game));
        recorder.write(&game).expect("written");
        let note = Note::read(&recorder.file).expect("read");
        let (again, _) = note
            .battle
            .and_then(|battle| battle.relive(&AtomicU64::new(0)))
            .expect("the same battle");
        for (one, other) in game.battle.ships.iter().zip(&again.battle.ships) {
            assert_eq!(one.pos, other.pos, "{}", one.name);
        }
    }

    /// Whether the last battle is kept depends on who started it, not on who is at the helm.
    #[test]
    fn only_demonstrations_are_not_written() {
        let options = |demo, card| Options {
            demo,
            card,
            ..default()
        };
        assert!(is_wanted(&options(false, None)));
        assert!(is_wanted(&options(true, Some(60))), "a rehearsal");
        assert!(!is_wanted(&options(true, None)));
    }
}
