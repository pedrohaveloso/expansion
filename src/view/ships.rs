//! Ship, turret and torpedo entities kept in step with the simulation.

use super::cache;
use super::camera::MainCamera;
use super::game::{Game, Plan, Screen, Setup, step_battle};
use super::hulls::{self, Coat, Section, ShipModel, Skin, arsenal};
use super::markings;
use super::meshes::{Builder, Bvh};
use super::world::{Effect, GlowMaterial, Palette, SpriteBatch, faction_index};
use super::wrecks::{Broken, REMAINS};
use crate::sim::ShipId;
use crate::sim::arms::{Cannon, Method, Missile, Rail, Special};
use crate::sim::fit::{Bay, Cooling, Plating};
use crate::sim::ordnance::within_arc;
use crate::sim::spec::{Faction, ModuleKind, Mount, ShipClass, ShipSpec, spec};
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::PrimitiveTopology;
use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

const MAX_SCARS: usize = 220;

/// One class as the graphics card knows it.
pub struct ClassMeshes {
    pub sections: [[Option<Handle<Mesh>>; 3]; 3],
    pub flags: Vec<(Transform, Vec2)>,
    pub nozzles: Vec<(Vec3, f32)>,
    pub surface: Arc<Bvh>,
    middle: Parts,
    distant: Handle<Mesh>,
    /// Frames since `sections` went to the graphics card, or `None` while they are not there.
    /// They are most of the model, and a fleet far away never shows them.
    close: Option<u32>,
    /// Seconds since anybody looked at the ship from close by.
    idle: f32,
}

impl ClassMeshes {
    /// Whether the detailed hull can be drawn; the card has it a frame or two after it goes.
    fn is_close(&self) -> bool {
        self.close.is_some_and(|frames| frames > 2)
    }

    /// Sends the detailed hull to the graphics card, or takes it back.
    fn bring(&mut self, model: &Hull, meshes: &mut Assets<Mesh>, close: bool) {
        if close == self.close.is_some() {
            return;
        }
        let handles = self.sections.iter().flatten();
        for (handle, mesh) in handles.zip(model.sections.iter().flatten()) {
            let (Some(handle), Some(mesh)) = (handle, mesh) else {
                continue;
            };
            if close {
                // Fails only for a handle of a table that is gone.
                meshes.insert(handle.id(), mesh.clone()).ok();
            } else {
                meshes.remove(handle.id());
            }
        }
        self.close = close.then_some(0);
    }
}

/// What makes one ship look unlike others of its class: the parts from the workshop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Look {
    class: ShipClass,
    cannon: Cannon,
    plating: Plating,
    cooling: Cooling,
    bay: Bay,
    paint: u8,
}

impl Look {
    pub fn of(ship: &ShipSpec) -> Self {
        Self {
            class: ship.class,
            cannon: ship.arms.cannon,
            plating: ship.fit.plating,
            cooling: ship.fit.cooling,
            bay: ship.fit.bay,
            paint: ship.fit.paint,
        }
    }

    /// Whatever of it depends on the workshop alone.
    fn spec(self) -> ShipSpec {
        let mut ship = spec(self.class).clone();
        (ship.fit.plating, ship.fit.cooling) = (self.plating, self.cooling);
        (ship.fit.bay, ship.fit.paint) = (self.bay, self.paint);
        ship
    }

    fn coat(self) -> Coat {
        Coat {
            class: self.class,
            paint: self.paint,
        }
    }
}

/// The parts of a look as they are drawn, before the graphics card has its say. This is what
/// goes to disk.
#[derive(Serialize, Deserialize)]
struct Outfit {
    cannon: Section,
    trim: Section,
    radiators: Vec<(usize, Builder)>,
}

impl Outfit {
    fn draw(look: Look) -> Self {
        let ship = look.spec();
        let bare = look.plating == Plating::Plain && look.bay == Bay::Empty;
        let trim = if bare {
            Section::default()
        } else {
            hulls::trim::trim(&ship, &hulls::assemble(look.class).surface)
        };
        let radiators = ship.modules_of(ModuleKind::Radiator).map(|index| {
            let half = ship.modules[index].shape.half.as_vec3();
            (index, hulls::trim::radiator(half, look.cooling))
        });
        Self {
            cannon: arsenal::ship_cannon(look.cannon, look.coat()),
            trim,
            radiators: radiators.collect(),
        }
    }
}

/// Models of the parts of a look.
struct Dressing {
    cannon: [Option<Mesh>; 3],
    /// Plates and pods over the hull.
    trim: [Option<Mesh>; 3],
    radiators: Vec<(usize, Mesh)>,
}

impl Dressing {
    fn build(look: Look) -> Self {
        let Look {
            class,
            cannon,
            plating,
            cooling,
            bay,
            paint,
        } = look;
        let name = format!("look-{class:?}-{cannon:?}-{plating:?}-{cooling:?}-{bay:?}-{paint}");
        let outfit = cache::model(&name, || Outfit::draw(look));
        let radiators = outfit.radiators.into_iter();
        Self {
            radiators: radiators.map(|(index, b)| (index, b.into_mesh())).collect(),
            cannon: pack_all(outfit.cannon),
            trim: pack_all(outfit.trim),
        }
    }
}

/// The same on the graphics card.
pub struct Dressed {
    pub cannon: Parts,
    pub trim: Parts,
    pub radiators: Vec<(usize, Handle<Mesh>)>,
}

/// A finished model, packed the way the graphics card wants it.
struct Hull {
    sections: [[Option<Mesh>; 3]; 3],
    /// Guns at rest and everything smaller than a pixel left out, for a ship that covers a
    /// small part of the screen.
    middle: [Option<Mesh>; 3],
    /// The whole ship in a few thousand triangles, for when it is far away.
    distant: Mesh,
    flags: Vec<(Transform, Vec2)>,
    nozzles: Vec<(Vec3, f32)>,
    surface: Arc<Bvh>,
}

/// A model as it is drawn, before the graphics card has its say. This is what goes to disk.
#[derive(Serialize, Deserialize)]
struct Drawing {
    sections: [Section; 3],
    middle: Section,
    distant: Builder,
    flags: Vec<(Transform, Vec2)>,
    nozzles: Vec<(Vec3, f32)>,
}

impl Drawing {
    fn draw(coat: Coat) -> Self {
        let (ship, model) = (spec(coat.class), hulls::model(coat));
        Self {
            middle: middle(ship, &model, coat),
            distant: distant(ship, &model),
            flags: model.flags.iter().map(|f| (f.transform, f.size)).collect(),
            nozzles: model.nozzles,
            sections: model.sections,
        }
    }
}

impl Hull {
    fn build(coat: Coat) -> Self {
        let name = format!("hull-{:?}-{}", coat.class, coat.paint);
        cache::model(&name, || Drawing::draw(coat)).into()
    }
}

impl From<Drawing> for Hull {
    fn from(drawing: Drawing) -> Self {
        Self {
            // Quick to work out again, and it would add half to the size of the file.
            surface: Arc::new(hulls::surface(&drawing.sections)),
            sections: drawing.sections.map(pack_all),
            middle: pack_all(drawing.middle),
            distant: drawing.distant.into_mesh(),
            flags: drawing.flags,
            nozzles: drawing.nozzles,
        }
    }
}

/// In the order of `Skin::ALL`.
fn pack_all(section: Section) -> [Option<Mesh>; 3] {
    [section.hull, section.machinery, section.glow].map(pack)
}

fn pack(mesh: Builder) -> Option<Mesh> {
    (!mesh.is_empty()).then(|| mesh.into_mesh())
}

/// Meshes of one section, by skin.
pub type Parts = [Option<Handle<Mesh>>; 3];

#[derive(Resource)]
pub struct Shipyard {
    /// Finished models, in main memory.
    models: HashMap<Coat, Hull>,
    /// The ones on the graphics card, which could not hold them all.
    classes: HashMap<Coat, ClassMeshes>,
    dressings: HashMap<Look, Dressing>,
    pub looks: HashMap<Look, Dressed>,
    /// In the order of `ALL` of each kind; the mines come after the missiles.
    rails: Vec<Parts>,
    specials: Vec<Parts>,
    missiles: Vec<Parts>,
    plume: Handle<Mesh>,
    flag: Handle<Mesh>,
}

impl Shipyard {
    /// Cannon of a ship, as its class mounts it.
    pub fn cannon(&self, ship: &ShipSpec) -> Parts {
        let look = self.looks.get(&Look::of(ship));
        look.map_or_default(|look| look.cannon.clone())
    }

    /// Whether everything a ship is made of can be drawn.
    pub fn is_ready(&self, ship: &ShipSpec) -> bool {
        self.classes.contains_key(&Coat::of(ship)) && self.looks.contains_key(&Look::of(ship))
    }

    /// Hull of a ship, once it is ready.
    pub fn hull(&self, ship: &ShipSpec) -> Option<&ClassMeshes> {
        self.classes.get(&Coat::of(ship))
    }

    /// Whether some ship of a class can be drawn, whatever its coat.
    pub fn has(&self, class: ShipClass) -> bool {
        self.classes.keys().any(|coat| coat.class == class)
    }

    pub fn special(&self, model: Special) -> Parts {
        self.specials[model as usize].clone()
    }

    /// Panel of one radiator of a ship.
    pub fn radiator(&self, ship: &ShipSpec, module: usize) -> Option<Handle<Mesh>> {
        let panels = &self.looks.get(&Look::of(ship))?.radiators;
        let panel = panels.iter().find(|(index, _)| *index == module);
        panel.map(|(_, mesh)| mesh.clone())
    }
}

/// One of the bodies of a ship on screen. Each stands on its own instead of hanging from a
/// common parent, so whatever is hidden costs nothing to move.
#[derive(Component)]
struct Body(ShipId, Role);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    /// The model up close, `ShipView`.
    Whole,
    Middle,
    Distant,
    /// Radiators, flags and flames, which go with the first two.
    Trim,
}

/// The model up close, with everything that hangs from it.
#[derive(Component)]
pub struct ShipView(pub ShipId);

#[derive(Component)]
struct PdcView {
    ship: ShipId,
    gun: usize,
}

#[derive(Component)]
struct SpecialView {
    ship: ShipId,
    gun: usize,
}

#[derive(Component)]
pub struct RailView {
    pub ship: ShipId,
    pub gun: usize,
}

#[derive(Component)]
struct RadiatorView {
    ship: ShipId,
    module: usize,
    material: Handle<StandardMaterial>,
}

#[derive(Component)]
struct PlumeView {
    ship: ShipId,
    nozzle: usize,
    material: Handle<GlowMaterial>,
}

#[derive(Component)]
struct DriveLight(ShipId);

#[derive(Component)]
struct TorpedoView(u64);

/// Seconds since each lost ship came apart.
#[derive(Resource, Default)]
pub struct Wrecks(HashMap<ShipId, f32>);

impl Wrecks {
    pub fn age(&self, ship: ShipId) -> f32 {
        self.0.get(&ship).copied().unwrap_or_default()
    }
}

/// Anything that disappears when the hull it sits on breaks up.
#[derive(Component)]
pub struct Whole(pub ShipId);

/// Windows and lamps, dark on a dead ship.
#[derive(Component)]
struct Lit(ShipId);

/// How much of a ship can be told apart from where the camera is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Detail {
    #[default]
    Near,
    Middle,
    Far,
}

impl Detail {
    /// From the share of the height of the screen the ship takes up. It has to grow a little
    /// past the limit to come back, or a ship right on it would flicker.
    fn choose(share: f32, now: Self) -> Self {
        /// Below this, turrets are a few pixels wide.
        const MIDDLE: f32 = 0.15;
        const FAR: f32 = 0.065;
        const SLACK: f32 = 1.08;
        let (middle, far) = match now {
            Self::Near => (MIDDLE, FAR),
            Self::Middle => (MIDDLE * SLACK, FAR),
            Self::Far => (MIDDLE * SLACK, FAR * SLACK),
        };
        if share < far {
            Self::Far
        } else if share < middle {
            Self::Middle
        } else {
            Self::Near
        }
    }

    fn shows(self, role: Role) -> bool {
        match role {
            Role::Whole => self == Self::Near,
            Role::Middle => self == Self::Middle,
            Role::Distant => self == Self::Far,
            Role::Trim => self != Self::Far,
        }
    }
}

/// By number of ship.
#[derive(Resource, Default)]
struct Details(Vec<Detail>);

/// Ships somebody is close enough to for their detailed hull to be worth its memory.
#[derive(Resource, Default)]
struct CloseUps(HashSet<Coat>);

impl Details {
    fn of(&self, ship: ShipId) -> Detail {
        self.0.get(ship.0).copied().unwrap_or_default()
    }
}

/// Burn marks per ship.
#[derive(Resource, Default)]
pub struct Scars(HashMap<ShipId, Soot>);

/// Triangles on the hull, with the place of each corner on the mark, from -1 to 1.
pub type Patch = Vec<[(Vec3, Vec2); 3]>;

/// The marks on one hull. They follow its shape, and all of them are a single mesh.
#[derive(Default)]
struct Soot {
    /// Oldest first, each with its radius.
    patches: Vec<(f32, Patch)>,
    mesh: Option<Handle<Mesh>>,
    /// Oldest first.
    pits: Vec<Pit>,
    hollow: Option<Handle<Mesh>>,
    stale: bool,
}

/// A tear that shows the inside of the ship.
struct Pit {
    patch: Patch,
    point: Vec3,
    radius: f32,
    lift: f32,
    /// Its own up and side, for the shader to look through.
    normal: Vec3,
    side: Vec3,
    /// Moment it was made, on the clock the shaders read.
    born: f32,
}

const MAX_PITS: usize = 40;
/// How far off the plate marks are laid, metres, so that they do not flicker with it.
pub const LIFT: f32 = 0.04;
/// Between a mark and whatever is laid over it.
const LAYER: f32 = 0.025;

pub struct ShipsPlugin;

impl Plugin for ShipsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Wrecks>()
            .init_resource::<Scars>()
            .init_resource::<Details>()
            .init_resource::<CloseUps>()
            .add_systems(Startup, build_shipyard)
            .add_systems(
                Update,
                wait_for_hulls
                    .before(step_battle)
                    .run_if(in_state(Screen::Battle)),
            )
            .add_systems(PreUpdate, launch_hulls.run_if(resource_exists::<Slipway>))
            .add_systems(OnEnter(Screen::Battle), forget_wrecks)
            .add_systems(
                Update,
                (
                    spawn_ships,
                    choose_detail,
                    move_ships,
                    (
                        aim_turrets,
                        update_radiators,
                        update_plumes,
                        sync_torpedoes,
                        mourn,
                        paint_soot,
                    ),
                )
                    .chain()
                    .after(step_battle)
                    .run_if(in_state(Screen::Battle)),
            );
    }
}

/// Seconds a detailed hull stays on the graphics card after the last look at it.
const LINGER: f32 = 12.0;

/// Finished models kept in main memory for ships that are not on screen.
const KEPT: usize = 14;

/// Work for the slipway.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Order {
    Hull(Coat),
    Dressing(Look),
}

enum Finished {
    Hull(Coat, Box<Hull>),
    Dressing(Look, Box<Dressing>),
}

/// Hulls being modelled on other threads. Nothing is built before somebody needs it: there
/// are far too many classes to make them all.
#[derive(Resource)]
struct Slipway {
    orders: Sender<Order>,
    finished: Mutex<Receiver<Finished>>,
    ordered: HashSet<Order>,
}

impl Slipway {
    fn open() -> Self {
        let (orders, queue) = channel::<Order>();
        let queue = Arc::new(Mutex::new(queue));
        let (sender, finished) = channel();
        // Leaves cores for the game itself.
        let hands = std::thread::available_parallelism().map_or(1, |cores| cores.get().div_ceil(2));
        for _ in 0..hands {
            let (queue, sender) = (queue.clone(), sender.clone());
            std::thread::spawn(move || {
                loop {
                    let order = queue.lock().ok().and_then(|queue| queue.recv().ok());
                    let done = match order {
                        // The game was closed.
                        None => return,
                        Some(Order::Hull(coat)) => {
                            Finished::Hull(coat, Box::new(Hull::build(coat)))
                        }
                        Some(Order::Dressing(look)) => {
                            Finished::Dressing(look, Box::new(Dressing::build(look)))
                        }
                    };
                    if sender.send(done).is_err() {
                        return;
                    }
                }
            });
        }
        Self {
            orders,
            finished: Mutex::new(finished),
            ordered: HashSet::default(),
        }
    }

    fn order(&mut self, order: Order) {
        if self.ordered.insert(order) {
            // Fails only while the game is closing.
            self.orders.send(order).ok();
        }
    }
}

/// Every weapon and projectile that is drawn apart from the ships.
#[derive(Serialize, Deserialize)]
struct Arsenal {
    rails: Vec<Section>,
    specials: Vec<Section>,
    missiles: Vec<Section>,
}

impl Arsenal {
    fn draw() -> Self {
        let mines = Special::ALL
            .into_iter()
            .filter_map(|special| match special.spec().method {
                Method::Mines(mine) => Some(mine),
                Method::Laser
                | Method::Howitzer
                | Method::Rockets
                | Method::Coilgun
                | Method::Jammer => None,
            });
        // In the order of the enum: a missile finds its model by number.
        let missiles = Missile::ALL
            .into_iter()
            .chain(mines)
            .chain(Faction::ALL.map(Missile::interceptor))
            .chain([Missile::Aurora]);
        // Occlusion takes a moment, and every model is independent.
        std::thread::scope(|scope| {
            let rails = Rail::ALL.map(|model| scope.spawn(move || arsenal::rail(model)));
            let specials = Special::ALL.map(|model| scope.spawn(move || arsenal::special(model)));
            let missiles: Vec<_> = missiles
                .map(|model| scope.spawn(move || arsenal::missile(model)))
                .collect();
            Self {
                rails: rails.map(|job| job.join().unwrap_or_default()).into(),
                specials: specials.map(|job| job.join().unwrap_or_default()).into(),
                missiles: missiles
                    .into_iter()
                    .map(|job| job.join().unwrap_or_default())
                    .collect(),
            }
        })
    }
}

fn build_shipyard(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, setup: Res<Setup>) {
    let mut stock = |models: Vec<Section>| -> Vec<Parts> {
        let packed = models.into_iter().map(pack_all);
        packed
            .map(|parts| parts.map(|mesh| mesh.map(|mesh| meshes.add(mesh))))
            .collect()
    };
    let arsenal = cache::model("arsenal", Arsenal::draw);
    let (rails, specials) = (stock(arsenal.rails), stock(arsenal.specials));
    let missiles = stock(arsenal.missiles);
    commands.insert_resource(Shipyard {
        models: HashMap::default(),
        classes: HashMap::default(),
        dressings: HashMap::default(),
        looks: HashMap::default(),
        rails,
        specials,
        missiles,
        plume: meshes.add(plume_mesh()),
        flag: meshes.add(Rectangle::new(1.0, 1.0)),
    });

    let mut slipway = Slipway::open();
    slipway.order(Order::Hull(Coat::plain(setup.player)));
    commands.insert_resource(slipway);
}

/// Collects finished models and keeps on the graphics card only the classes in use: those of
/// the battle, or the ship on the menu.
fn launch_hulls(
    mut slipway: ResMut<Slipway>,
    stage: Res<super::tree::OnStage>,
    next: Res<super::tree::Anticipated>,
    screen: Res<State<Screen>>,
    game: Option<Res<Game>>,
    (asked, time): (Res<CloseUps>, Res<Time>),
    mut yard: ResMut<Shipyard>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Shipyard {
        models,
        classes,
        dressings,
        looks,
        ..
    } = &mut *yard;
    let arrived: Vec<_> = slipway
        .finished
        .lock()
        .map_or_default(|queue| queue.try_iter().collect());
    for done in arrived {
        match done {
            Finished::Hull(coat, hull) => {
                slipway.ordered.remove(&Order::Hull(coat));
                models.insert(coat, *hull);
            }
            Finished::Dressing(look, dressing) => {
                slipway.ordered.remove(&Order::Dressing(look));
                dressings.insert(look, *dressing);
            }
        }
    }
    let dressed: HashSet<Look> = match game {
        Some(game) if *screen.get() == Screen::Battle => {
            let ships = game.battle.ships.iter();
            ships.map(|ship| Look::of(&ship.spec)).collect()
        }
        _ => std::iter::once(Look::of(&stage.spec())).collect(),
    };
    let next = next.0.map(Coat::plain);
    let wanted: HashSet<Coat> = dressed.iter().map(|look| look.coat()).collect();
    for coat in wanted.iter().chain(&next) {
        if !models.contains_key(coat) {
            slipway.order(Order::Hull(*coat));
        }
    }
    for look in &dressed {
        if !dressings.contains_key(look) && !looks.contains_key(look) {
            slipway.order(Order::Dressing(*look));
        }
    }
    looks.retain(|look, _| dressed.contains(look));
    // They are light: all that are ready go at once, and none is kept in main memory.
    let ready: Vec<Look> = dressings.keys().copied().collect();
    for look in ready {
        if let Some(dressing) = dressings.remove(&look).filter(|_| dressed.contains(&look)) {
            looks.insert(look, dress(&mut meshes, dressing));
        }
    }
    let spare: Vec<Coat> = models
        .keys()
        .copied()
        .filter(|coat| !wanted.contains(coat) && next != Some(*coat))
        .collect();
    for coat in spare.iter().skip(KEPT) {
        models.remove(coat);
    }
    // Ships still on screen hold their own handles, so nothing vanishes early.
    classes.retain(|coat, _| wanted.contains(coat));
    let fighting = *screen.get() == Screen::Battle;
    let mut sent = false;
    for (coat, class) in classes.iter_mut() {
        class.close = class.close.map(|frames| frames.saturating_add(1));
        let Some(model) = models.get(coat) else {
            continue;
        };
        // The ship on the menu is always looked at from close by.
        if !fighting || asked.0.contains(coat) {
            class.idle = 0.0;
            if class.close.is_none() && !sent {
                class.bring(model, &mut meshes, true);
                sent = true;
            }
        } else {
            class.idle += time.delta_secs();
            if class.idle > LINGER {
                class.bring(model, &mut meshes, false);
            }
        }
    }
    // One upload per frame, so none of them causes a hitch.
    if sent {
        return;
    }
    let next = wanted
        .into_iter()
        .filter(|coat| !classes.contains_key(coat))
        .find_map(|coat| Some((coat, models.get(&coat)?)));
    if let Some((coat, model)) = next {
        classes.insert(coat, load(&mut meshes, model));
    }
}

fn dress(meshes: &mut Assets<Mesh>, dressing: Dressing) -> Dressed {
    let Dressing {
        cannon,
        trim,
        radiators,
    } = dressing;
    let mut add = |mesh: Mesh| meshes.add(mesh);
    Dressed {
        cannon: cannon.map(|mesh| mesh.map(&mut add)),
        trim: trim.map(|mesh| mesh.map(&mut add)),
        radiators: radiators
            .into_iter()
            .map(|(index, mesh)| (index, add(mesh)))
            .collect(),
    }
}

/// Rough copy of a ship with its radiators out.
fn distant(ship: &ShipSpec, model: &ShipModel) -> Builder {
    let mut rough = Builder::new();
    let solid = model
        .sections
        .iter()
        .flat_map(|part| [&part.hull, &part.machinery]);
    rough.approximate(solid, ship.length as f32 / 42.0);
    for index in ship.modules_of(ModuleKind::Radiator) {
        let shape = ship.modules[index].shape;
        let half = shape.half.as_vec3().max(Vec3::splat(0.2));
        rough.block(shape.center.as_vec3(), half, 0.0, [0.12, 0.11, 0.11]);
    }
    rough
}

/// Every gun of a ship that turns, at rest.
fn guns_at_rest(ship: &ShipSpec, coat: Coat) -> Vec<(Transform, Arc<Section>)> {
    let mut guns = Vec::new();
    // One model serves every mount: its shading takes a moment to work out.
    let cannon = Arc::new(arsenal::ship_cannon(ship.arms.cannon, coat));
    for mount in &ship.pdcs {
        let (seat, axis) = (mount.position.as_vec3(), mount.axis.as_vec3());
        guns.push((turret_transform(seat, axis, axis), cannon.clone()));
    }
    if let Some(special) = ship.arms.special {
        let model = Arc::new(arsenal::special(special));
        for mount in &ship.specials {
            let seat = special_transform(mount, special, mount.axis.as_vec3());
            guns.push((seat, model.clone()));
        }
    }
    let rail = Arc::new(arsenal::rail(ship.arms.rail));
    for mount in ship.railguns.iter().filter(|mount| mount.is_turret()) {
        let side = Vec3::Y * mount.position.y.signum() as f32;
        let seat = turret_transform(mount.position.as_vec3(), side, Vec3::NEG_Z)
            .with_scale(Vec3::splat(mount.scale as f32));
        guns.push((seat, rail.clone()));
    }
    guns
}

/// Copy of a ship without what is smaller than a pixel when it covers `Detail::MIDDLE` of the
/// screen. Its guns are part of the hull.
fn middle(ship: &ShipSpec, model: &ShipModel, coat: Coat) -> Section {
    let guns = guns_at_rest(ship, coat);
    let simple = |skin: Skin| {
        let mut whole = Builder::new();
        for section in &model.sections {
            whole.append(section.mesh(skin), Transform::IDENTITY);
        }
        for (seat, gun) in &guns {
            whole.append(gun.mesh(skin), *seat);
        }
        whole.simplified(ship.length as f32 / 160.0)
    };
    Section {
        hull: simple(Skin::Hull),
        machinery: simple(Skin::Machinery),
        glow: simple(Skin::Glow),
    }
}

fn load(meshes: &mut Assets<Mesh>, hull: &Hull) -> ClassMeshes {
    let sections = hull.sections.each_ref().map(|section| {
        let reserve = |mesh: &Option<Mesh>| mesh.as_ref().map(|_| meshes.reserve_handle());
        section.each_ref().map(reserve)
    });
    let mut add = |mesh: &Mesh| meshes.add(mesh.clone());
    ClassMeshes {
        close: None,
        idle: 0.0,
        sections,
        flags: hull.flags.clone(),
        nozzles: hull.nozzles.clone(),
        surface: hull.surface.clone(),
        middle: hull
            .middle
            .each_ref()
            .map(|mesh| mesh.as_ref().map(&mut add)),
        distant: add(&hull.distant),
    }
}

/// Unit plume along +Z: radius 1 at the nozzle, swelling slightly, ending in a point.
fn plume_mesh() -> Mesh {
    let mut builder = super::meshes::Builder::new();
    let profile: Vec<(f32, f32)> = (0..=28)
        .map(|step| {
            let t = step as f32 / 28.0;
            (t, (1.0 + 1.1 * t) * (1.0 - t.powf(1.8)).max(0.0).sqrt())
        })
        .collect();
    builder.lathe(&profile, 32, |_| [1.0; 3]);
    // The shader wants the distance along the plume and the turn around it.
    for (uv, position) in builder.uvs.iter_mut().zip(&builder.positions) {
        *uv = Vec2::new(
            position.z,
            position.y.atan2(position.x) / std::f32::consts::TAU,
        );
    }
    builder.into_mesh()
}

fn skins(palette: &Palette, faction: Faction) -> [Handle<StandardMaterial>; 3] {
    [
        palette.hull[faction_index(faction)].clone(),
        palette.machinery.clone(),
        palette.glow.clone(),
    ]
}

fn spawn_parts(
    parent: &mut ChildSpawnerCommands,
    meshes: &[Option<Handle<Mesh>>; 3],
    materials: &[Handle<StandardMaterial>; 3],
) {
    for (mesh, material) in meshes.iter().zip(materials) {
        if let Some(mesh) = mesh {
            parent.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone())));
        }
    }
}

/// Static ship for the menu, with folded-out radiators and turrets at rest.
pub fn spawn_display(
    commands: &mut Commands,
    yard: &Shipyard,
    palette: &Palette,
    ship: &ShipSpec,
) -> Entity {
    let index = faction_index(ship.faction);
    let materials = skins(palette, ship.faction);
    let root = commands
        .spawn((Transform::default(), Visibility::default()))
        .id();
    let (Some(entry), Some(look)) = (yard.hull(ship), yard.looks.get(&Look::of(ship))) else {
        return root;
    };
    commands.entity(root).with_children(|root| {
        for section in entry.sections.iter().chain([&look.trim]) {
            spawn_parts(root, section, &materials);
        }
        for (transform, size) in &entry.flags {
            root.spawn((
                Mesh3d(yard.flag.clone()),
                MeshMaterial3d(palette.flag_materials[index].clone()),
                transform.with_scale(size.extend(1.0)),
                NotShadowCaster,
            ));
        }
        for (module, mesh) in &look.radiators {
            let center = ship.modules[*module].shape.center.as_vec3();
            root.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(palette.radiator.clone()),
                Transform::from_translation(center),
            ));
        }
        for mount in &ship.pdcs {
            root.spawn((
                turret_transform(mount.position.as_vec3(), mount.axis.as_vec3(), Vec3::NEG_Z),
                Visibility::default(),
            ))
            .with_children(|head| {
                spawn_parts(head, &look.cannon, &materials);
            });
        }
        if let Some(special) = ship.arms.special {
            for mount in &ship.specials {
                root.spawn((
                    special_transform(mount, special, Vec3::NEG_Z),
                    Visibility::default(),
                ))
                .with_children(|head| {
                    spawn_parts(head, &yard.specials[special as usize], &materials);
                });
            }
        }
        for mount in ship.railguns.iter().filter(|mount| mount.is_turret()) {
            let side = Vec3::Y * mount.position.y.signum() as f32;
            root.spawn((
                turret_transform(mount.position.as_vec3(), side, Vec3::NEG_Z)
                    .with_scale(Vec3::splat(mount.scale as f32)),
                Visibility::default(),
            ))
            .with_children(|head| {
                spawn_parts(head, &yard.rails[ship.arms.rail as usize], &materials);
            });
        }
    });
    root
}

/// Head whose barrel (-Z) follows `aim` while its base (+Y) stays near the mount axis.
pub fn turret_transform(position: Vec3, axis: Vec3, aim: Vec3) -> Transform {
    let up = if aim.dot(axis).abs() > 0.995 {
        axis.any_orthonormal_vector()
    } else {
        axis
    };
    Transform::from_translation(position).looking_to(aim, up)
}

/// Seat of a special weapon. Mine racks do not turn, and the pods of a craft hang from its
/// wings without a ring.
pub fn special_transform(mount: &Mount, special: Special, aim: Vec3) -> Transform {
    let (axis, scale) = (mount.axis.as_vec3(), mount.scale as f32);
    let aim = if matches!(special.spec().method, Method::Mines(_)) {
        axis
    } else {
        aim
    };
    let mut place = if scale < 0.6 {
        Transform::from_translation(mount.position.as_vec3()).looking_to(aim, Vec3::Y)
    } else {
        turret_transform(mount.position.as_vec3(), axis, aim)
    };
    if scale < 0.6 {
        let up = place.up();
        place.translation -= up * 0.85 * scale;
    }
    place.with_scale(Vec3::splat(scale))
}

fn forget_wrecks(mut wrecks: ResMut<Wrecks>, mut scars: ResMut<Scars>) {
    wrecks.0.clear();
    scars.0.clear();
}

/// Time waits while a ship of this battle has no hull to show.
pub fn wait_for_hulls(yard: Res<Shipyard>, mut game: ResMut<Game>) {
    let loading = game
        .battle
        .ships
        .iter()
        .any(|ship| !yard.is_ready(&ship.spec));
    if game.hold.loading != loading {
        game.hold.loading = loading;
    }
}

fn spawn_ships(
    mut commands: Commands,
    game: Res<Game>,
    yard: Res<Shipyard>,
    palette: Res<Palette>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut glows: ResMut<Assets<GlowMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    plan: Option<Res<Plan>>,
    views: Query<&ShipView>,
) {
    // Ships may join after the battle starts.
    if views.iter().count() == game.battle.ships.len() {
        return;
    }
    for ship in &game.battle.ships {
        if views.iter().any(|view| view.0 == ship.id) {
            continue;
        }
        let (Some(entry), Some(look)) =
            (yard.hull(&ship.spec), yard.looks.get(&Look::of(&ship.spec)))
        else {
            continue;
        };
        let id = ship.id;
        let faction = ship.spec.faction;
        let index = faction_index(faction);
        let skins = skins(&palette, faction);
        let body = |role: Role| {
            (
                Body(id, role),
                game.ship_transform(ship),
                Visibility::Hidden,
                DespawnOnExit(Screen::Battle),
            )
        };
        commands.spawn((
            body(Role::Distant),
            Mesh3d(entry.distant.clone()),
            MeshMaterial3d(skins[0].clone()),
            NotShadowCaster,
        ));
        commands.spawn(body(Role::Middle)).with_children(|root| {
            let [shell, machinery, lamps] = &entry.middle;
            spawn_parts(root, &[shell.clone(), machinery.clone(), None], &skins);
            if let Some(mesh) = lamps {
                root.spawn((
                    Lit(id),
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(skins[2].clone()),
                ));
            }
        });
        // Marks are earned in a campaign, by ships that come back from it.
        let kills = plan
            .as_ref()
            .and_then(|plan| plan.campaign.as_ref())
            .and_then(|campaign| campaign.squadron.get(id.0))
            .map_or(0, |record| record.kills);
        let ink = markings::ink(Coat::of(&ship.spec));
        let lettering = (ship.berth.is_none())
            .then(|| markings::lettering(&ship.name, kills, ink))
            .flatten()
            .and_then(|letters| {
                let mesh = markings::lay(&ship.spec, &entry.surface, &entry.flags, letters.wide)?;
                let material = materials.add(StandardMaterial {
                    base_color_texture: Some(images.add(letters.image)),
                    alpha_mode: AlphaMode::Blend,
                    perceptual_roughness: 0.7,
                    depth_bias: 30.0,
                    ..default()
                });
                Some((meshes.add(mesh), material))
            });
        commands
            .spawn((ShipView(id), body(Role::Whole)))
            .with_children(|root| {
                if let Some((mesh, material)) = lettering {
                    root.spawn((
                        Whole(id),
                        Mesh3d(mesh),
                        MeshMaterial3d(material),
                        NotShadowCaster,
                    ));
                }
                for section in entry.sections.iter().chain([&look.trim]) {
                    root.spawn((Whole(id), Transform::default(), Visibility::default()))
                        .with_children(|parent| {
                            let [shell, machinery, lamps] = section;
                            spawn_parts(parent, &[shell.clone(), machinery.clone(), None], &skins);
                            if let Some(mesh) = lamps {
                                parent.spawn((
                                    Lit(id),
                                    Mesh3d(mesh.clone()),
                                    MeshMaterial3d(skins[2].clone()),
                                ));
                            }
                        });
                }
                for (gun, mount) in ship.spec.pdcs.iter().enumerate() {
                    root.spawn((
                        PdcView { ship: id, gun },
                        Transform::from_translation(mount.position.as_vec3()),
                        Visibility::default(),
                    ))
                    .with_children(|head| {
                        spawn_parts(head, &look.cannon, &skins);
                    });
                }
                if let Some(special) = ship.spec.arms.special {
                    for (gun, mount) in ship.spec.specials.iter().enumerate() {
                        root.spawn((
                            SpecialView { ship: id, gun },
                            special_transform(mount, special, mount.axis.as_vec3()),
                            Visibility::default(),
                        ))
                        .with_children(|head| {
                            spawn_parts(head, &yard.specials[special as usize], &skins);
                        });
                    }
                }
                for (gun, mount) in ship.spec.railguns.iter().enumerate() {
                    if !mount.is_turret() {
                        continue;
                    }
                    root.spawn((
                        RailView { ship: id, gun },
                        Transform::from_translation(mount.position.as_vec3()),
                        Visibility::default(),
                    ))
                    .with_children(|head| {
                        spawn_parts(head, &yard.rails[ship.spec.arms.rail as usize], &skins);
                    });
                }
            });
        commands.spawn(body(Role::Trim)).with_children(|root| {
            for (transform, size) in &entry.flags {
                root.spawn((
                    Whole(id),
                    Mesh3d(yard.flag.clone()),
                    MeshMaterial3d(palette.flag_materials[index].clone()),
                    transform.with_scale(size.extend(1.0)),
                    NotShadowCaster,
                ));
            }
            for (module, mesh) in &look.radiators {
                let cold = materials.get(&palette.radiator).cloned();
                let material = materials.add(cold.unwrap_or_default());
                root.spawn((
                    RadiatorView {
                        ship: id,
                        module: *module,
                        material: material.clone(),
                    },
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material),
                    Transform::default(),
                ));
            }
            let color = match faction {
                Faction::Earth => LinearRgba::rgb(0.22, 0.50, 1.0),
                Faction::Venus => LinearRgba::rgb(0.75, 0.34, 1.0),
                Faction::Saturn => LinearRgba::rgb(0.18, 0.85, 0.80),
            };
            let mut stern = Vec3::ZERO;
            for (nozzle, (exit, _)) in entry.nozzles.iter().enumerate() {
                stern += *exit / entry.nozzles.len() as f32;
                let material = glows.add(GlowMaterial::new(Effect::Plume, color, 0.0));
                root.spawn((
                    PlumeView {
                        ship: id,
                        nozzle,
                        material: material.clone(),
                    },
                    Mesh3d(yard.plume.clone()),
                    MeshMaterial3d(material),
                    Transform::from_translation(*exit),
                    Visibility::Hidden,
                    NotShadowCaster,
                    NotShadowReceiver,
                ));
            }
            root.spawn((
                DriveLight(id),
                PointLight {
                    color: Color::srgb(0.7, 0.84, 1.0),
                    intensity: 0.0,
                    range: ship.spec.length as f32 * 2.0,
                    ..default()
                },
                Transform::from_translation(stern + Vec3::Z * ship.spec.length as f32 * 0.12),
            ));
        });
    }
}

/// Puts in place the bodies of each ship that show, and leaves the others alone.
fn move_ships(
    game: Res<Game>,
    wrecks: Res<Wrecks>,
    details: Res<Details>,
    mut bodies: Query<(&Body, &mut Transform, &mut Visibility)>,
) {
    for (Body(id, role), mut transform, mut visibility) in &mut bodies {
        let ship = game.battle.ship(*id);
        let gone = !ship.is_present() || wrecks.0.get(id).is_some_and(|age| *age > REMAINS);
        if gone || !details.of(*id).shows(*role) {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        *transform = game.ship_transform(ship);
    }
}

fn choose_detail(
    game: Res<Game>,
    camera: Single<(&Transform, &Projection), With<MainCamera>>,
    (yard, broken): (Res<Shipyard>, Res<Broken>),
    mut asked: ResMut<CloseUps>,
    mut details: ResMut<Details>,
) {
    let (camera, lens) = *camera;
    let fov = match lens {
        Projection::Perspective(lens) => lens.fov,
        Projection::Orthographic(_) | Projection::Custom(_) => 1.0,
    };
    let before = std::mem::take(&mut details.0);
    asked.0.clear();
    for ship in &game.battle.ships {
        let now = before.get(ship.id.0).copied().unwrap_or_default();
        // The telescope is always on the target, and a wreck is made of the detailed parts.
        let special =
            ship.destroyed || game.target == Some(ship.id) || game.watched().id == ship.id;
        if ship.destroyed && !broken.contains(ship.id) {
            // For the moment it takes to come apart it stays as it was.
            details.0.push(now);
            continue;
        }
        let wanted = if special {
            Detail::Near
        } else {
            let away = game.place(game.position(ship)).distance(camera.translation);
            let share = ship.spec.length as f32 / (away * 2.0 * (fov / 2.0).tan()).max(1e-3);
            Detail::choose(share, now)
        };
        // A wreck is made of its own pieces, and needs no hull.
        if wanted != Detail::Near || ship.destroyed {
            details.0.push(wanted);
            continue;
        }
        asked.0.insert(Coat::of(&ship.spec));
        let close = yard.hull(&ship.spec).is_some_and(ClassMeshes::is_close);
        details.0.push(if close { wanted } else { Detail::Middle });
    }
}

fn aim_turrets(
    game: Res<Game>,
    details: Res<Details>,
    mut pdcs: Query<(&PdcView, &mut Transform, &mut Visibility), Without<RailView>>,
    mut rails: Query<(&RailView, &mut Transform, &mut Visibility)>,
    mut specials: Query<
        (&SpecialView, &mut Transform, &mut Visibility),
        (Without<RailView>, Without<PdcView>),
    >,
) {
    let shown = |alive: bool| {
        if alive {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    for (view, mut transform, mut visibility) in &mut pdcs {
        if details.of(view.ship) != Detail::Near {
            continue;
        }
        let ship = game.battle.ship(view.ship);
        let mount = ship.spec.pdcs[view.gun];
        let aim = ship.pdcs[view.gun].aim;
        let rest = if within_arc(&mount, aim) {
            aim
        } else {
            mount.axis
        };
        *transform = turret_transform(
            mount.position.as_vec3(),
            mount.axis.as_vec3(),
            rest.as_vec3(),
        );
        let intact = ship.modules[mount.module].integrity > 0.0 && !ship.destroyed;
        visibility.set_if_neq(shown(intact));
    }
    for (view, mut transform, mut visibility) in &mut specials {
        if details.of(view.ship) != Detail::Near {
            continue;
        }
        let ship = game.battle.ship(view.ship);
        let mount = ship.spec.specials[view.gun];
        if let Some(special) = ship.spec.arms.special {
            let aim = ship.gadgets[view.gun].aim.as_vec3();
            *transform = special_transform(&mount, special, aim);
        }
        let intact = ship.modules[mount.module].integrity > 0.0 && !ship.destroyed;
        visibility.set_if_neq(shown(intact));
    }
    for (view, mut transform, mut visibility) in &mut rails {
        if details.of(view.ship) != Detail::Near {
            continue;
        }
        let ship = game.battle.ship(view.ship);
        let mount = ship.spec.railguns[view.gun];
        let side = Vec3::Y * mount.position.y.signum() as f32;
        let aim = ship.railguns[view.gun].aim.as_vec3();
        let mut seat = turret_transform(mount.position.as_vec3(), side, aim)
            .with_scale(Vec3::splat(mount.scale as f32));
        if ship.modules[mount.module].integrity <= 0.0 {
            // Off its bearings: down at the muzzle and leaning to one side.
            seat.rotate_local_x(-0.16);
            seat.rotate_local_z(if view.gun % 2 == 0 { 0.2 } else { -0.2 });
        }
        *transform = seat;
        visibility.set_if_neq(shown(!ship.destroyed));
    }
}

fn update_radiators(
    game: Res<Game>,
    details: Res<Details>,
    mut views: Query<(&RadiatorView, &mut Transform, &mut Visibility)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (view, mut transform, mut visibility) in &mut views {
        if details.of(view.ship) == Detail::Far {
            continue;
        }
        let ship = game.battle.ship(view.ship);
        let shape = ship.spec.modules[view.module].shape;
        let intact = ship.modules[view.module].integrity > 0.0 && !ship.destroyed;
        let out = ship.radiators as f32;
        let wanted = if intact && out > 0.02 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        visibility.set_if_neq(wanted);
        // Panels fold toward the hull axis.
        let center = shape.center.as_vec3();
        let side = center.truncate().extend(0.0);
        let inner = side - side.normalize_or(Vec3::Y) * shape.half.truncate().max_element() as f32;
        let mut scale = Vec3::ONE;
        if shape.half.x > shape.half.y {
            scale.x = out.max(0.02);
        } else {
            scale.y = out.max(0.02);
        }
        transform.translation = inner.lerp(side, out) + Vec3::Z * center.z;
        transform.scale = scale;
        // In steps: every change sends the material to the graphics card again.
        let heat = ((ship.heat as f32).clamp(0.0, 1.3) * 60.0).round() / 60.0;
        // From a red that is hardly there to an orange that lights up the hull.
        let glow = LinearRgba::rgb(
            heat.powf(2.4) * 3.4,
            heat.powf(4.6) * 1.5,
            heat.powi(9) * 0.42,
        );
        let stale = |material: &StandardMaterial| material.emissive != glow;
        if materials.get(&view.material).is_some_and(stale)
            && let Some(mut material) = materials.get_mut(&view.material)
        {
            material.emissive = glow;
        }
    }
}

fn update_plumes(
    time: Res<Time>,
    game: Res<Game>,
    yard: Res<Shipyard>,
    details: Res<Details>,
    mut plumes: Query<(&PlumeView, &mut Transform, &mut Visibility)>,
    mut lights: Query<(&DriveLight, &mut PointLight)>,
    mut glows: ResMut<Assets<GlowMaterial>>,
) {
    let flicker = 1.0 + 0.04 * (time.elapsed_secs() * 47.0).sin();
    for (view, mut transform, mut visibility) in &mut plumes {
        if details.of(view.ship) == Detail::Far {
            continue;
        }
        let ship = game.battle.ship(view.ship);
        // A drive that no longer works gives no flame, whatever the others are doing.
        let drive = ship.spec.modules_of(ModuleKind::Drive).nth(view.nozzle);
        let output = drive.map_or(0.0, |drive| ship.modules[drive].output());
        let burn = (ship.burn * output) as f32;
        let wanted = if burn > 0.004 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        visibility.set_if_neq(wanted);
        let nozzle = yard
            .hull(&ship.spec)
            .and_then(|entry| entry.nozzles.get(view.nozzle));
        let Some((_, radius)) = nozzle.copied() else {
            continue;
        };
        if burn > 0.004 {
            let length = radius * (10.0 + 36.0 * burn.sqrt()) * flicker;
            transform.scale = Vec3::new(radius * 0.86, radius * 0.86, length);
            let (light, phase) = (
                ((1.6 + 4.0 * burn.sqrt()) * 20.0).round() / 20.0,
                view.ship.0 as f32 * 3.7,
            );
            let stale =
                |glow: &GlowMaterial| glow.params.yz().distance(Vec2::new(light, phase)) > 0.01;
            if glows.get(&view.material).is_some_and(stale)
                && let Some(mut material) = glows.get_mut(&view.material)
            {
                (material.params.y, material.params.z) = (light, phase);
            }
        }
    }
    for (light, mut point) in &mut lights {
        if details.of(light.0) == Detail::Far {
            continue;
        }
        let ship = game.battle.ship(light.0);
        let size = ship.spec.length as f32 / 60.0;
        point.intensity = ship.burn as f32 * 3.2e7 * size * size * flicker;
    }
}

fn sync_torpedoes(
    mut commands: Commands,
    game: Res<Game>,
    yard: Res<Shipyard>,
    palette: Res<Palette>,
    mut views: Query<(Entity, &TorpedoView, &mut Transform)>,
) {
    let mut missing: HashMap<u64, usize> = game
        .battle
        .torpedoes
        .iter()
        .enumerate()
        .map(|(index, torpedo)| (torpedo.id, index))
        .collect();
    let pose = |index: usize| {
        let torpedo = &game.battle.torpedoes[index];
        let nose = torpedo.nose.as_vec3();
        Transform::from_translation(game.place(game.blend(torpedo.prev_pos, torpedo.pos)))
            .looking_to(nose, nose.any_orthonormal_vector())
    };
    for (entity, view, mut transform) in &mut views {
        match missing.remove(&view.0) {
            Some(index) => *transform = pose(index),
            None => commands.entity(entity).despawn(),
        }
    }
    for (id, index) in missing {
        let model = game.battle.torpedoes[index].model;
        commands
            .spawn((
                TorpedoView(id),
                pose(index),
                Visibility::default(),
                DespawnOnExit(Screen::Battle),
            ))
            .with_children(|parent| {
                spawn_parts(
                    parent,
                    &yard.missiles[model as usize],
                    &skins(&palette, model.spec().faction),
                );
            });
    }
}

/// Splits a dead ship along its section joints.
/// Ages the wrecks, hides what broke, and puts out the lights of dead ships.
fn mourn(
    game: Res<Game>,
    broken: Res<Broken>,
    mut wrecks: ResMut<Wrecks>,
    mut wholes: Query<(&Whole, &mut Visibility), Without<Lit>>,
    mut lights: Query<(&Lit, &mut Visibility), Without<Whole>>,
) {
    for ship in game.battle.ships.iter().filter(|ship| ship.destroyed) {
        *wrecks.0.entry(ship.id).or_default() += game.frame_time;
    }
    for (whole, mut visibility) in &mut wholes {
        // Until its pieces are cut the hull stays, rather than leaving nothing there.
        if broken.contains(whole.0) {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
    for (lit, mut visibility) in &mut lights {
        if !game.battle.ship(lit.0).is_effective() {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
}

impl Soot {
    /// Forgets the oldest of the smallest marks: a burst from a cannon leaves hundreds, and
    /// must not wipe out what a warhead did.
    fn trim(&mut self) {
        if self.patches.len() <= MAX_SCARS {
            return;
        }
        let sizes = self.patches.iter().map(|(radius, _)| *radius).enumerate();
        if let Some((least, _)) = sizes.min_by(|a, b| a.1.total_cmp(&b.1)) {
            self.patches.remove(least);
        }
    }
}

impl Scars {
    /// Burns a mark into the hull where a shot landed, in ship space.
    pub fn burn(&mut self, surface: &Bvh, ship: ShipId, point: Vec3, normal: Vec3, radius: f32) {
        let patch = patch(surface, point, normal, radius);
        if patch.is_empty() {
            return;
        }
        let soot = self.0.entry(ship).or_default();
        soot.patches.push((radius, patch));
        soot.trim();
        soot.stale = true;
    }

    /// Tears the plating open around a point. `born` is on the clock the shaders read.
    pub fn pierce(
        &mut self,
        surface: &Bvh,
        ship: ShipId,
        (point, normal): (Vec3, Vec3),
        radius: f32,
        born: f32,
    ) {
        let normal = normal.normalize_or(Vec3::Y);
        let side = normal.any_orthonormal_vector();
        let axes = [side, normal.cross(side), normal];
        let soot = self.0.entry(ship).or_default();
        // A smaller tear in the middle of this one is gone with the plate it was in.
        soot.pits.retain(|old| {
            let gap = old.point.distance(point);
            old.normal.dot(normal) < 0.5 || old.radius > radius || gap > radius * 0.45
        });
        let beside = soot.pits.iter().filter(|old| {
            let near = old.point.distance(point) < old.radius + radius;
            near && old.normal.dot(normal) > 0.5
        });
        // Each goes over the ones it touches, and all of them over the soot.
        let over = beside.map(|old| old.lift).fold(LIFT, f32::max);
        let lift = (over + LAYER).min(LIFT + LAYER * 8.0);
        let patch = stamp(surface, point, axes, Vec2::splat(radius), lift);
        if patch.is_empty() {
            return;
        }
        soot.pits.push(Pit {
            patch,
            point,
            radius,
            lift,
            normal,
            side,
            born,
        });
        if soot.pits.len() > MAX_PITS {
            soot.pits.remove(0);
        }
        soot.stale = true;
    }
}

/// Every tear of a ship in one mesh. The colour carries what the shader wants to know of each.
fn hollows(pits: &[Pit]) -> Mesh {
    let (mut positions, mut normals, mut uvs) = (Vec::new(), Vec::new(), Vec::new());
    let (mut tangents, mut colors) = (Vec::new(), Vec::new());
    for pit in pits {
        let seed = (pit.normal.x * 12.9 + pit.born * 3.7).sin().abs();
        for (position, place) in pit.patch.iter().flatten() {
            positions.push(*position);
            normals.push(pit.normal);
            uvs.push(*place);
            tangents.push(pit.side.extend(1.0));
            colors.push(Vec4::new(pit.born, seed, 0.0, 1.0));
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

/// The part of a surface under a square stamp, with the place of each corner on the stamp,
/// from -1 to 1. Whatever the stamp does not touch is left out, so nothing sticks out of it.
fn patch(surface: &Bvh, point: Vec3, normal: Vec3, radius: f32) -> Patch {
    let normal = normal.normalize_or(Vec3::Y);
    let turn = Quat::from_axis_angle(normal, point.x * 12.7 + point.z * 5.1);
    let side = turn * normal.any_orthonormal_vector();
    let up = normal.cross(side);
    stamp(
        surface,
        point,
        [side, up, normal],
        Vec2::splat(radius),
        LIFT,
    )
}

/// The same for a stamp of any proportions, whose sides follow `side` and `up`.
pub fn stamp(
    surface: &Bvh,
    point: Vec3,
    [side, up, normal]: [Vec3; 3],
    half: Vec2,
    lift: f32,
) -> Patch {
    /// Faces that look further away than this are around a corner.
    const FACING: f32 = 0.2;
    let deep = half.min_element();
    let mut pieces = Vec::new();
    // The corners are further than the sides.
    for corners in surface.around(point, half.length()) {
        let [a, b, c] = corners;
        let Some(face) = (b - a).cross(c - a).try_normalize() else {
            continue;
        };
        if face.dot(normal) < FACING {
            continue;
        }
        // Across the stamp, along it, and how deep.
        let mut shape: Vec<Vec3> = corners
            .iter()
            .map(|corner| {
                let from = corner - point;
                let across = Vec2::new(from.dot(side), from.dot(up)) / half;
                across.extend(from.dot(normal) / deep)
            })
            .collect();
        for (axis, limit) in [(Vec3::X, 1.0), (Vec3::Y, 1.0), (Vec3::Z, 0.8)] {
            shape = trimmed(&shape, axis, limit);
            shape = trimmed(&shape, -axis, limit);
        }
        let corner = |at: Vec3| {
            let place = point + side * at.x * half.x + up * at.y * half.y + normal * at.z * deep;
            (place + face * lift, at.truncate())
        };
        for index in 2..shape.len() {
            pieces.push([shape[0], shape[index - 1], shape[index]].map(corner));
        }
    }
    pieces
}

/// The part of a flat shape that goes no further than `limit` along an axis.
fn trimmed(shape: &[Vec3], axis: Vec3, limit: f32) -> Vec<Vec3> {
    let mut kept = Vec::with_capacity(shape.len() + 1);
    for (index, &here) in shape.iter().enumerate() {
        let next = shape[(index + 1) % shape.len()];
        let (from, to) = (here.dot(axis) - limit, next.dot(axis) - limit);
        if from <= 0.0 {
            kept.push(here);
        }
        if (from < 0.0) != (to < 0.0) {
            kept.push(here.lerp(next, from / (from - to)));
        }
    }
    kept
}

/// Puts new marks on the hulls. Shots come many at a time, so each hull waits a moment and
/// takes all of them at once.
fn paint_soot(
    mut commands: Commands,
    time: Res<Time>,
    palette: Res<Palette>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut scars: ResMut<Scars>,
    mut wait: Local<f32>,
    views: Query<(Entity, &ShipView)>,
) {
    const PERIOD: f32 = 0.12;
    *wait += time.delta_secs();
    if *wait < PERIOD {
        return;
    }
    *wait = 0.0;
    for (entity, view) in &views {
        let Some(soot) = scars.0.get_mut(&view.0).filter(|soot| soot.stale) else {
            continue;
        };
        soot.stale = false;
        if !soot.pits.is_empty() {
            let mesh = hollows(&soot.pits);
            if let Some(handle) = &soot.hollow {
                // Fails only for a handle that is gone, and this one is ours.
                let _ = meshes.insert(handle, mesh);
            } else {
                let handle = meshes.add(mesh);
                soot.hollow = Some(handle.clone());
                commands.spawn((
                    Mesh3d(handle),
                    MeshMaterial3d(palette.hole.clone()),
                    NotShadowCaster,
                    NotShadowReceiver,
                    NoFrustumCulling,
                    Whole(view.0),
                    ChildOf(entity),
                ));
            }
        }
        let mut batch = SpriteBatch::default();
        let black = Vec4::new(0.012, 0.011, 0.01, 0.94);
        for piece in soot.patches.iter().flat_map(|(_, patch)| patch) {
            batch.triangle(*piece, black, 3);
        }
        let mesh = batch.into_mesh(RenderAssetUsages::RENDER_WORLD);
        if let Some(handle) = &soot.mesh {
            // Fails only for a handle that is gone, and this one is ours.
            let _ = meshes.insert(handle, mesh);
            continue;
        }
        let handle = meshes.add(mesh);
        soot.mesh = Some(handle.clone());
        commands.spawn((
            Mesh3d(handle),
            MeshMaterial3d(palette.sprites_blend.clone()),
            NotShadowCaster,
            NotShadowReceiver,
            NoFrustumCulling,
            Whole(view.0),
            ChildOf(entity),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detail_follows_size_without_flickering() {
        use Detail::{Far, Middle, Near};
        let mut now = Near;
        let mut seen = Vec::new();
        for share in [
            0.4, 0.151, 0.149, 0.155, 0.149, 0.163, 0.05, 0.068, 0.071, 0.9,
        ] {
            now = Detail::choose(share, now);
            seen.push(now);
        }
        // Barely over the limit is not enough to come back.
        assert_eq!(
            seen,
            [
                Near, Near, Middle, Middle, Middle, Near, Far, Far, Middle, Near
            ]
        );
    }

    #[test]
    fn a_burn_mark_never_leaves_the_hull() {
        for class in [ShipClass::Dover, ShipClass::Akna, ShipClass::Titan] {
            let surface = hulls::assemble(class).surface;
            let length = spec(class).length as f32;
            let mut marks = 0;
            for step in 0..60 {
                let angle = step as f32 * 0.9;
                let away = Vec3::new(angle.cos(), angle.sin(), 0.0) * length;
                let along = Vec3::Z * length * (step as f32 / 60.0 - 0.5) * 0.9;
                let Some((distance, normal)) =
                    surface.cast(away + along, -away / length, length * 2.0)
                else {
                    continue;
                };
                let point = away + along - away / length * distance;
                for radius in [0.4, 9.0] {
                    let patch = patch(&surface, point, normal, radius);
                    marks += usize::from(!patch.is_empty());
                    for (corner, place) in patch.iter().flatten() {
                        assert!(place.abs().max_element() < 1.001);
                        let close = surface.around(*corner, 0.06);
                        assert!(!close.is_empty(), "{class:?}: {corner} is off the hull");
                    }
                }
            }
            assert!(marks > 60, "{class:?}: {marks} marks");
        }
    }

    #[test]
    fn no_two_marks_share_the_same_height() {
        let surface = hulls::assemble(ShipClass::Tasman).surface;
        let length = spec(ShipClass::Tasman).length as f32;
        let from = Vec3::new(length, 0.0, -20.0);
        let (distance, normal) = surface
            .cast(from, Vec3::NEG_X, length * 2.0)
            .expect("a side");
        let point = from + Vec3::NEG_X * distance;
        let (mut scars, ship) = (Scars::default(), ShipId(0));
        for shift in [0.0, 1.5, 3.0, 1.0] {
            let at = point + Vec3::Z * shift;
            scars.burn(&surface, ship, at, normal, 1.9);
            scars.pierce(&surface, ship, (at, normal), 1.7, 0.0);
        }
        let soot = &scars.0[&ship];
        assert!(soot.pits.len() >= 2);
        for (index, pit) in soot.pits.iter().enumerate() {
            assert!(pit.lift > LIFT + 0.01, "level with the soot");
            for other in &soot.pits[index + 1..] {
                let apart = pit.point.distance(other.point) >= pit.radius + other.radius;
                assert!(apart || (pit.lift - other.lift).abs() > 0.01);
            }
        }
        // One right on top of another takes its place.
        let before = soot.pits.len();
        scars.pierce(&surface, ship, (point, normal), 2.4, 1.0);
        assert!(scars.0[&ship].pits.len() <= before);
    }

    #[test]
    fn small_marks_never_wipe_out_a_large_one() {
        let mut soot = Soot::default();
        for (count, radius) in [(1, 5.5), (MAX_SCARS * 3, 0.42), (2, 2.4)] {
            for _ in 0..count {
                soot.patches.push((radius, Patch::new()));
                soot.trim();
            }
        }
        let large = soot.patches.iter().filter(|(radius, _)| *radius > 1.0);
        assert_eq!(large.count(), 3);
        assert_eq!(soot.patches.len(), MAX_SCARS);
    }

    #[test]
    fn every_level_shows_the_ship_exactly_once() {
        for detail in [Detail::Near, Detail::Middle, Detail::Far] {
            let hulls = [Role::Whole, Role::Middle, Role::Distant];
            let shown = hulls.iter().filter(|role| detail.shows(**role)).count();
            assert_eq!(shown, 1, "{detail:?}");
        }
    }

    #[test]
    fn a_middle_model_is_lighter_and_just_as_large() {
        for class in [ShipClass::Dover, ShipClass::Tellus, ShipClass::Titan] {
            let (ship, model) = (spec(class), hulls::assemble(class));
            let cell = ship.length as f32 / 160.0;
            let (mut full, mut light) = (0, 0);
            for section in &model.sections {
                let simple = section.hull.simplified(cell);
                full += section.hull.triangles();
                light += simple.triangles();
                let reach = |mesh: &Builder| {
                    let points = mesh.positions.iter().copied();
                    points.fold(Vec3::ZERO, |far, point| far.max(point.abs()))
                };
                let gap = (reach(&section.hull) - reach(&simple)).abs().max_element();
                assert!(gap < cell * 1.5, "{class:?} is off by {gap} m");
            }
            assert!(light * 10 < full * 8, "{class:?}: {light} of {full}");
        }
    }

    #[test]
    fn a_model_from_disk_is_the_one_that_was_drawn() {
        let drawing = Drawing::draw(Coat::plain(ShipClass::Dover));
        let bytes = postcard::to_allocvec(&drawing).expect("written");
        let back: Drawing = postcard::from_bytes(&bytes).expect("read");
        let (first, second) = (Hull::from(drawing), Hull::from(back));
        let meshes = |hull: &Hull| -> Vec<Vec<u8>> {
            let parts = hull.sections.iter().chain([&hull.middle]).flatten();
            let parts = parts.flatten().chain([&hull.distant]);
            parts.map(Mesh::create_packed_vertex_buffer_data).collect()
        };
        assert_eq!(meshes(&first), meshes(&second));
        let shot = |hull: &Hull| hull.surface.cast(Vec3::Y * 90.0, Vec3::NEG_Y, 200.0);
        assert!(shot(&first).is_some());
        assert_eq!(shot(&first), shot(&second));
        assert_eq!(first.flags, second.flags);
        assert_eq!(first.nozzles, second.nozzles);
    }

    #[test]
    #[ignore = "timing report, not a check"]
    #[expect(clippy::print_stdout, reason = "the report is the point")]
    fn cache_report() {
        use std::time::Instant;
        for class in [
            ShipClass::Dover,
            ShipClass::Tasman,
            ShipClass::Fenrir,
            ShipClass::Tellus,
        ] {
            let start = Instant::now();
            let drawing = Drawing::draw(Coat::plain(class));
            let drawn = start.elapsed();
            let bytes = postcard::to_allocvec(&drawing).expect("written");
            let start = Instant::now();
            std::hint::black_box(blake3::hash(&bytes));
            let back: Drawing = postcard::from_bytes(&bytes).expect("read");
            let read = start.elapsed();
            let start = Instant::now();
            drop(Hull::from(back));
            println!(
                "{class:?}: drawn in {drawn:.0?}, read in {read:.0?}, packed in {:.0?}, {:.1} MB",
                start.elapsed(),
                bytes.len() as f64 / 1e6
            );
        }
        let start = Instant::now();
        let arsenal = Arsenal::draw();
        let drawn = start.elapsed();
        let bytes = postcard::to_allocvec(&arsenal).expect("written");
        println!(
            "arsenal: drawn in {drawn:.0?}, {:.1} MB",
            bytes.len() as f64 / 1e6
        );
    }
}
