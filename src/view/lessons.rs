//! Training: one idea at a time, checked by what the player does.

use super::camera::{Assist, Helm};
use super::game::{Game, Mode, Plan, Screen, launch, step_battle};
use super::glyphs;
use super::keys::say;
use super::records::Records;
use super::ui::{GOOD, PLATE, Style, TEXT, TRACK, Tone, column, row, set_text};
use crate::sim::ai::{Order, Pilot};
use crate::sim::mission::Objective;
use crate::sim::ship::{ModuleState, PdcMode};
use crate::sim::spec::{ModuleKind, ShipClass};
use crate::sim::{Battle, ShipId};
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};

pub struct Lesson {
    pub title: &'static str,
    pub about: &'static str,
    build: fn(&mut Battle),
    steps: &'static [Step],
}

struct Step {
    text: &'static str,
    done: fn(&Attempt) -> bool,
}

/// What a step may look at.
struct Attempt<'a> {
    game: &'a Game,
    helm: &'a Helm,
    /// Real seconds spent on this step.
    since: f32,
    start: &'a Baseline,
}

/// The situation when the current step began.
#[derive(Debug, Clone, Default)]
struct Baseline {
    look: Vec3,
    vel: DVec3,
    hits: u32,
    launched: u32,
    stopped: u32,
    decoys: u32,
    broken: usize,
}

impl Baseline {
    fn of(game: &Game, helm: &Helm) -> Self {
        let me = game.me();
        let tally = &game.battle.tallies[game.player.0];
        Self {
            look: helm.look,
            vel: me.vel,
            hits: tally.slugs_hit,
            launched: tally.torpedoes_fired,
            stopped: tally.torpedoes_stopped,
            decoys: me.decoys,
            broken: broken(game),
        }
    }
}

fn broken(game: &Game) -> usize {
    game.me()
        .modules
        .iter()
        .filter(|module| module.state() != ModuleState::Working)
        .count()
}

pub const LESSONS: [Lesson; 5] = [
    Lesson {
        title: "Voar",
        about: "Rumo, câmera, parada, mapa e igualar velocidades.",
        build: flight,
        steps: &[
            Step {
                text: "Mexa o mouse para olhar em volta. A câmera é livre: a nave não gira junto.",
                done: |a| a.helm.look.angle_between(a.start.look) > 0.9,
            },
            Step {
                text: "Segure {W}. A nave vira para onde você olha e só então acelera.",
                done: |a| (a.game.me().vel - a.start.vel).length() > 70.0,
            },
            Step {
                text: "Aperte {W} duas vezes rápido. O motor fica ligado nesse rumo e você pode olhar para onde quiser.",
                done: |a| a.helm.cruise,
            },
            Step {
                text: "Olhe para o lado enquanto a nave acelera. Segurar {C} faz o mesmo com {W} apertado: ao soltar, a vista volta.",
                done: |a| {
                    let me = a.game.me();
                    a.since > 2.0 && a.helm.look.angle_between(me.forward().as_vec3()) > 0.8
                },
            },
            Step {
                text: "Aperte {X} para parar. A nave vira de costas para o movimento e queima até zerar a velocidade.",
                done: |a| a.game.me().vel.length() < 6.0,
            },
            Step {
                text: "{Shift} aumenta a potência e {Z} diminui. Leve a 100%.",
                done: |a| a.helm.throttle >= 1.0,
            },
            Step {
                text: "Aperte {M} para abrir o mapa. Clique em um ponto, arraste para dar altura e solte: a nave vai até lá.",
                done: |a| matches!(a.helm.assist, Assist::Travel(_)),
            },
            Step {
                text: "Feche o mapa com {M}. Ela acelera, vira e freia sozinha até o ponto. Espere andar um pouco.",
                done: |a| a.since > 6.0 && a.game.me().vel.length() > 40.0,
            },
            Step {
                text: "Há um cargueiro à deriva por perto. Aperte {Y} para igualar sua velocidade com a dele.",
                done: |a| {
                    let cargo = a.game.battle.ship(ShipId(1));
                    a.since > 1.0 && a.game.me().vel.distance(cargo.vel) < 8.0
                },
            },
        ],
    },
    Lesson {
        title: "Atirar",
        about: "Railgun, solução de tiro e escolha do sistema a atingir.",
        build: gunnery,
        steps: &[
            Step {
                text: "O alvo é um casco abandonado. O círculo verde mostra onde mirar. Aperte {F} para a nave manter o nariz nele.",
                done: |a| a.helm.assist == Assist::Track,
            },
            Step {
                text: "Com a arma {1} selecionada, segure o clique esquerdo para disparar a railgun. Acerte uma vez.",
                done: |a| a.game.battle.tallies[0].slugs_hit > a.start.hits,
            },
            Step {
                text: "O painel no canto mostrou por onde o tiro passou. Aperte {H} até a mira indicar o reator.",
                done: |a| a.game.me().controls.aim_part == Some(ModuleKind::Reactor),
            },
            Step {
                text: "Segure o botão direito para ver o alvo de perto. A roda do mouse ajusta o zoom.",
                done: |a| a.helm.zoom && a.since > 1.5,
            },
            Step {
                text: "Danifique o reator dele.",
                done: |a| {
                    let hulk = a.game.battle.ship(ShipId(1));
                    hulk.output(ModuleKind::Reactor) < 1.0 || hulk.destroyed
                },
            },
        ],
    },
    Lesson {
        title: "Mísseis",
        about: "Defesa de ponto, iscas e salvas.",
        build: torpedoes,
        steps: &[
            Step {
                text: "Aquela lancha vai lançar mísseis. Seus canhões atiram neles sozinhos: derrube dois.",
                done: |a| a.game.battle.tallies[0].torpedoes_stopped >= a.start.stopped + 2,
            },
            Step {
                text: "Quando houver um míssil perto, aperte {V} para soltar iscas.",
                done: |a| a.game.me().decoys < a.start.decoys,
            },
            Step {
                text: "Aperte {2} e segure o clique para assumir os canhões no manual. Atire por um instante.",
                done: |a| a.game.me().controls.pdc_aim.is_some(),
            },
            Step {
                text: "Sua vez. Segure {G} para lançar uma salva: um míssil sozinho raramente passa.",
                done: |a| a.game.battle.tallies[0].torpedoes_fired >= a.start.launched + 2,
            },
            Step {
                text: "Seus canhões começam em fogo livre: atiram em mísseis e em naves próximas. Aperte {R} para deixá-los só na defesa e poupar munição.",
                done: |a| a.game.me().controls.pdc_mode == PdcMode::Defend,
            },
        ],
    },
    Lesson {
        title: "Avarias",
        about: "Mandar os engenheiros aonde precisa e controlar o calor.",
        build: damage_control,
        steps: &[
            Step {
                text: "Fomos atingidos. Aperte {N} para abrir o quadro de avarias e clique no motor: os engenheiros vão até ele primeiro.",
                done: |a| {
                    let me = a.game.me();
                    let first = me.controls.repair_first;
                    first.is_some_and(|module| me.modules[module].kind == ModuleKind::Drive)
                },
            },
            Step {
                text: "Feche o quadro com {N}. Os engenheiros trabalham melhor com ar. Aperte {K} para pressurizar a cabine. Em combate isso traz risco de fogo.",
                done: |a| !a.game.me().controls.vented,
            },
            Step {
                text: "Espere um sistema voltar a funcionar. {.} acelera e {,} desacelera o tempo.",
                done: |a| broken(a.game) < a.start.broken,
            },
            Step {
                text: "Aperte {L} para recolher os radiadores. Eles ficam protegidos, mas a nave esquenta.",
                done: |a| !a.game.me().controls.radiators_out,
            },
            Step {
                text: "Aperte {L} de novo antes que o calor suba demais.",
                done: |a| a.game.me().controls.radiators_out,
            },
        ],
    },
    Lesson {
        title: "Comandar",
        about: "Pausa tática e ordens para a esquadra.",
        build: command,
        steps: &[
            Step {
                text: "Você tem duas aliadas. Aperte {Q} para a pausa tática. O tempo para, mas você ainda olha em volta e dá ordens.",
                done: |a| a.game.hold.tactical,
            },
            Step {
                text: "Escolha um alvo com {T} e aperte {F6} para a esquadra inteira atacá-lo.",
                done: |a| matches!(a.helm.wing.standing().order, Order::Focus(_)),
            },
            Step {
                text: "Aperte {Q} para voltar o tempo e tire uma nave inimiga de ação.",
                done: |a| {
                    a.game
                        .battle
                        .ships
                        .iter()
                        .any(|ship| ship.team == 1 && !ship.is_effective())
                },
            },
            Step {
                text: "Aperte {F7} para a esquadra cobrir sua nave. {F5} devolve a liberdade a ela.",
                done: |a| matches!(a.helm.wing.standing().order, Order::Cover(_)),
            },
        ],
    },
];

pub fn battle(index: usize, seed: u64) -> Battle {
    let mut battle = Battle::new(seed);
    battle.objective = Objective::Practice;
    battle.lay_bare();
    let origin = DVec3::ZERO;
    battle.add_ship(ShipClass::Gibraltar, "NCT Resoluta".into(), 0, origin, None);
    battle.ships[0].face(DVec3::NEG_Z);
    (LESSONS[index].build)(&mut battle);
    battle
}

fn add(
    battle: &mut Battle,
    class: ShipClass,
    team: u8,
    pos: DVec3,
    pilot: Option<Pilot>,
) -> ShipId {
    let names = crate::sim::spec::spec(class).names();
    let name = names[battle.ships.len() % names.len()].to_string();
    let id = battle.add_ship(class, name, team, pos, pilot);
    battle.ships[id.0].face(-pos.normalize_or(DVec3::Z));
    id
}

fn flight(battle: &mut Battle) {
    let cargo = add(
        battle,
        ShipClass::Hauler,
        1,
        DVec3::new(900.0, 150.0, -1_800.0),
        None,
    );
    battle.ships[cargo.0].vel = DVec3::new(35.0, 0.0, -20.0);
}

fn gunnery(battle: &mut Battle) {
    let hulk = add(
        battle,
        ShipClass::Hauler,
        1,
        DVec3::new(500.0, 200.0, -3_600.0),
        None,
    );
    battle.ships[hulk.0].vel = DVec3::new(40.0, 5.0, 0.0);
    battle.ships[hulk.0].face(DVec3::X);
}

fn torpedoes(battle: &mut Battle) {
    let pilot = Pilot::new(0.1, 7);
    let boat = add(
        battle,
        ShipClass::Daphnis,
        1,
        DVec3::new(0.0, 400.0, -9_500.0),
        Some(pilot),
    );
    // Only torpedoes: the lesson is about them.
    battle.ships[boat.0].slugs.set_total(0);
    battle.ships[boat.0].torpedoes.set_total(40);
}

fn damage_control(battle: &mut Battle) {
    for module in &mut battle.ships[0].modules {
        match module.kind {
            ModuleKind::Drive => module.integrity = 0.55,
            ModuleKind::Thrusters => module.integrity = 0.45,
            ModuleKind::Bridge => module.integrity = 0.62,
            ModuleKind::Engineering
            | ModuleKind::Quarters
            | ModuleKind::Reactor
            | ModuleKind::Tank
            | ModuleKind::Magazine
            | ModuleKind::Sensors
            | ModuleKind::Radiator
            | ModuleKind::Pdc
            | ModuleKind::Railgun
            | ModuleKind::Tube
            | ModuleKind::Special
            | ModuleKind::Hangar => {}
        }
    }
    battle.ships[0].heat = 0.4;
}

fn command(battle: &mut Battle) {
    for (side, seed) in [(-1.0, 3), (1.0, 4)] {
        let ally = DVec3::new(side * 900.0, 150.0, 300.0);
        add(
            battle,
            ShipClass::Gibraltar,
            0,
            ally,
            Some(Pilot::new(0.6, seed)),
        );
        let foe = DVec3::new(side * 1_800.0, 0.0, -9_000.0);
        add(
            battle,
            ShipClass::Daphnis,
            1,
            foe,
            Some(Pilot::new(0.0, seed + 9)),
        );
    }
    for ship in &mut battle.ships {
        let forward = if ship.team == 0 {
            DVec3::NEG_Z
        } else {
            DVec3::Z
        };
        ship.face(forward);
    }
}

#[derive(Resource, Default)]
struct Coach {
    step: usize,
    since: f32,
    /// Seconds since the last step was completed, for the small celebration.
    praise: f32,
    start: Option<Baseline>,
    finished: bool,
}

/// What to do now.
#[derive(Component)]
struct Instruction;

#[derive(Component)]
struct StepMark(usize);

#[derive(Component)]
struct CoachPanel;

pub struct LessonsPlugin;

impl Plugin for LessonsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Coach>()
            .add_systems(
                OnEnter(Screen::Battle),
                open.after(super::camera::enter_battle),
            )
            .add_systems(
                Update,
                (teach, write)
                    .chain()
                    .after(step_battle)
                    .run_if(in_state(Screen::Battle)),
            );
    }
}

fn open(mut commands: Commands, game: Res<Game>, style: Res<Style>, mut coach: ResMut<Coach>) {
    *coach = Coach::default();
    let Mode::Lesson(index) = game.mode else {
        return;
    };
    commands
        .spawn((
            DespawnOnExit(Screen::Battle),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                top: px(72),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|center| {
            center
                .spawn((
                    Node {
                        width: px(760),
                        padding: UiRect::axes(px(24), px(18)),
                        column_gap: px(22),
                        ..default()
                    },
                    BackgroundColor(PLATE),
                ))
                .with_children(|panel| {
                    panel.spawn(style.glyph(glyphs::LESSONS[index], 46.0, style.livery.stripe));
                    panel
                        .spawn((
                            CoachPanel,
                            Node {
                                width: px(640),
                                ..column(12.0)
                            },
                        ))
                        .with_children(|words| {
                            words.spawn((style.paragraph("", 24.0, TEXT), Instruction));
                            // One mark for each step.
                            words.spawn(row(5.0)).with_children(|marks| {
                                for step in 0..LESSONS[index].steps.len() {
                                    marks.spawn((
                                        StepMark(step),
                                        Node {
                                            width: px(34),
                                            height: px(6),
                                            ..default()
                                        },
                                        BackgroundColor(TRACK),
                                    ));
                                }
                            });
                        });
                });
        });
}

fn teach(
    mut commands: Commands,
    time: Res<Time>,
    style: Res<Style>,
    helm: Res<Helm>,
    mut game: ResMut<Game>,
    mut coach: ResMut<Coach>,
    mut records: ResMut<Records>,
    panel: Query<Entity, With<CoachPanel>>,
) {
    let Mode::Lesson(index) = game.mode else {
        return;
    };
    if coach.finished || game.hold.menu || game.hold.away || game.hold.loading {
        return;
    }
    coach.since += time.delta_secs();
    coach.praise -= time.delta_secs();
    let start = coach
        .start
        .get_or_insert_with(|| Baseline::of(&game, &helm))
        .clone();
    let steps = LESSONS[index].steps;
    let attempt = Attempt {
        game: &game,
        helm: &helm,
        since: coach.since,
        start: &start,
    };
    if !(steps[coach.step].done)(&attempt) {
        return;
    }
    coach.step += 1;
    coach.since = 0.0;
    coach.praise = 1.2;
    coach.start = Some(Baseline::of(&game, &helm));
    if coach.step < steps.len() {
        return;
    }
    coach.finished = true;
    records.lessons.insert(index);
    records.store();
    // Frees the mouse for the buttons below.
    game.reported = true;
    let next = index + 1;
    for panel in &panel {
        commands.entity(panel).with_children(|panel| {
            panel
                .spawn(Node {
                    column_gap: px(12),
                    margin: UiRect::top(px(6)),
                    ..default()
                })
                .with_children(|row| {
                    if let Some(lesson) = LESSONS.get(next) {
                        row.spawn((
                            style.action(
                                Tone::Primary,
                                Some(glyphs::LESSONS[next]),
                                lesson.title,
                                None,
                            ),
                            observe(
                                move |_: On<Activate>, commands: Commands, plan: Res<Plan>, state: ResMut<NextState<Screen>>| {
                                    launch(commands, &Plan::new(Mode::Lesson(next), &plan.setup), false, state);
                                },
                            ),
                        ));
                    }
                    row.spawn((
                        style.action(Tone::Plain, None, "Menu", None),
                        observe(|_: On<Activate>, mut state: ResMut<NextState<Screen>>| state.set(Screen::Menu)),
                    ));
                });
        });
    }
}

fn write(
    game: Res<Game>,
    coach: Res<Coach>,
    mut text: Query<&mut Text, With<Instruction>>,
    mut marks: Query<(&StepMark, &mut BackgroundColor)>,
) {
    let Mode::Lesson(index) = game.mode else {
        return;
    };
    let step = LESSONS[index].steps.get(coach.step);
    for mut text in &mut text {
        let content = step.map_or_else(|| "Lição concluída".into(), |step| say(step.text));
        set_text(&mut text, content);
    }
    for (mark, mut fill) in &mut marks {
        let color = match mark.0.cmp(&coach.step) {
            std::cmp::Ordering::Less => GOOD,
            std::cmp::Ordering::Equal => TEXT,
            std::cmp::Ordering::Greater => TRACK,
        };
        fill.set_if_neq(BackgroundColor(color));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attempt<'a>(game: &'a Game, helm: &'a Helm, start: &'a Baseline) -> Attempt<'a> {
        Attempt {
            game,
            helm,
            since: 0.0,
            start,
        }
    }

    #[test]
    fn no_step_is_already_done_when_its_lesson_opens() {
        for (index, lesson) in LESSONS.iter().enumerate() {
            let game = Game::new(battle(index, 1), Mode::Lesson(index), ShipId(0), false);
            let helm = Helm::default();
            let start = Baseline::of(&game, &helm);
            assert!(
                !(lesson.steps[0].done)(&attempt(&game, &helm, &start)),
                "{}",
                lesson.title
            );
        }
    }

    #[test]
    fn damage_lesson_can_be_finished_by_the_engineers() {
        let mut game = Game::new(battle(3, 1), Mode::Lesson(3), ShipId(0), false);
        let start = broken(&game);
        assert!(start > 2);
        for _ in 0..60 * 40 {
            game.battle.step();
        }
        assert!(broken(&game) < start);
    }

    #[test]
    fn torpedo_lesson_really_sends_torpedoes() {
        let mut game = Game::new(battle(2, 1), Mode::Lesson(2), ShipId(0), false);
        for _ in 0..60 * 45 {
            game.battle.step();
        }
        assert!(game.battle.tallies[0].torpedoes_stopped >= 2);
        assert!(!game.is_out());
    }
}
