//! Automatic captain: holds a preferred range, burns, dodges, and shares the player's limits.

use super::arms::{Envelope, Method, Slug};
use super::damage::Weapon;
use super::fit::Bay;
use super::hangar::Sortie;
use super::math::{G, Rng};
use super::navigation;
use super::ordnance::{Course, missile_reach, rail_solution};
use super::ship::{Controls, Core, PdcMode, Power, Ship};
use super::spec::{Branch, ModuleKind};
use super::{Battle, ShipId};
use bevy::math::DVec3;
use serde::{Deserialize, Serialize};

/// Standing instruction from the squadron leader.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum Order {
    /// Pick targets and distance freely.
    #[default]
    Free,
    Focus(ShipId),
    /// Stay close to a ship and engage whatever threatens it.
    Cover(ShipId),
    /// Go to a point and fight from there.
    Hold(DVec3),
    /// Leave the fight.
    Withdraw,
    /// Fly along a direction and leave when possible; for cargo ships.
    Transit(DVec3),
}

/// How far from the enemy a captain fights, compared with what suits the ship.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Stance {
    Near,
    #[default]
    Usual,
    Far,
}

impl Stance {
    pub const ALL: [Self; 3] = [Self::Near, Self::Usual, Self::Far];

    pub fn name(self) -> &'static str {
        match self {
            Self::Near => "de perto",
            Self::Usual => "normal",
            Self::Far => "de longe",
        }
    }

    fn reach(self) -> f64 {
        match self {
            Self::Near => 0.55,
            Self::Usual => 1.0,
            Self::Far => 1.7,
        }
    }
}

/// How far from the point it was sent to a ship may wander while it fights, metres.
const NEAR_POST: f64 = 1_600.0;

/// Places the squadron keeps around its leader.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Formation {
    /// Everybody goes where the fight takes them.
    #[default]
    None,
    /// One behind another, so only the first is in front of the guns.
    Column,
    /// Side by side, with every broadside free.
    Wall,
    /// Ahead of the leader, between it and the missiles.
    Screen,
}

impl Formation {
    pub const ALL: [Self; 4] = [Self::None, Self::Column, Self::Wall, Self::Screen];

    pub fn name(self) -> &'static str {
        match self {
            Self::None => "sem formação",
            Self::Column => "coluna",
            Self::Wall => "muro",
            Self::Screen => "cortina antimíssil",
        }
    }

    /// Place number `slot` from the leader, who faces `ahead`.
    fn place(self, slot: usize, ahead: DVec3) -> DVec3 {
        let beam = ahead.cross(DVec3::Y).normalize_or(DVec3::X);
        let up = beam.cross(ahead);
        // Right, left, further right and so on.
        let side = if slot.is_multiple_of(2) { 1.0 } else { -1.0 };
        let rank = (slot / 2 + 1) as f64;
        match self {
            Self::None => DVec3::ZERO,
            Self::Column => ahead * (-750.0 * (slot + 1) as f64),
            Self::Wall => beam * (side * rank * 800.0) + up * (rank * 120.0),
            Self::Screen => ahead * 1_500.0 + beam * (side * (rank - 0.5) * 900.0) + up * 150.0,
        }
    }
}

/// One instruction, for one ship or for the whole squadron.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Word {
    Go(Order),
    Keep(Stance),
    Form(Formation),
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Command {
    /// Everybody but the leader when `None`.
    pub to: Option<ShipId>,
    pub word: Word,
}

#[derive(Debug, Clone)]
pub struct Pilot {
    pub order: Order,
    pub stance: Stance,
    /// Shape to keep, and the ship it is kept around.
    pub formation: (Formation, ShipId),
    /// Never gives up, whatever the damage; for ships defending their home.
    pub stands_ground: bool,
    /// System this captain likes to shoot at.
    favourite: Option<ModuleKind>,
    /// 0 is a conscript, 1 is a veteran.
    skill: f64,
    rng: Rng,
    target: Option<ShipId>,
    burning: bool,
    jink: DVec3,
    jink_left: f64,
    side: DVec3,
    salvo_wait: f64,
    salvo_left: f64,
    aim_error: DVec3,
    aim_left: f64,
    /// Seconds until the next mine.
    mine_wait: f64,
    /// How the missiles of this salvo fly.
    course: Course,
}

impl Pilot {
    /// Captains with the same seed make the same choices.
    pub fn new(skill: f64, seed: u64) -> Self {
        Self {
            skill,
            rng: Rng::new(seed),
            order: Order::Free,
            stance: Stance::Usual,
            formation: (Formation::None, ShipId(0)),
            stands_ground: false,
            favourite: preferred_part(skill, seed),
            target: None,
            burning: false,
            jink: DVec3::ZERO,
            jink_left: 0.0,
            side: DVec3::ZERO,
            salvo_wait: 0.0,
            salvo_left: 0.0,
            aim_error: DVec3::ZERO,
            aim_left: 0.0,
            mine_wait: 0.0,
            course: Course::Direct,
        }
    }

    pub fn is_civilian(&self) -> bool {
        matches!(self.order, Order::Transit(_))
    }

    pub fn think(&mut self, battle: &Battle, id: ShipId, dt: f64) -> Controls {
        let me = battle.ship(id);
        // Taken out while deciding, so the rest of the captain can be borrowed too.
        let mut rng = std::mem::replace(&mut self.rng, Rng::new(0));
        let controls = self.decide(battle, me, dt, &mut rng);
        self.rng = rng;
        controls
    }

    fn decide(&mut self, battle: &Battle, me: &Ship, dt: f64, rng: &mut Rng) -> Controls {
        let mut controls = Controls {
            pdc_mode: PdcMode::Free,
            heading: me.controls.heading,
            up: me.controls.up,
            ..Controls::default()
        };
        self.update_timers(me, dt, rng);
        if let Some(berth) = me.berth {
            if berth.docked {
                return controls;
            }
            let carrier = battle.ship(berth.carrier);
            let home = !carrier.destroyed && carrier.is_present();
            let sortie = battle.duty(berth);
            if home && (sortie == Sortie::Hold || me.is_spent()) {
                return Self::go_home(battle, me, carrier, controls);
            }
            if me.is_spent() {
                return self.flee(battle, me, controls);
            }
            self.order = match sortie {
                Sortie::Strike(target) => Order::Focus(target),
                Sortie::Escort(ward) => Order::Cover(ward),
                Sortie::Patrol(place) => Order::Hold(place),
                Sortie::Hold => Order::Free,
            };
        }
        if let Core::Breaching(left) = me.core {
            controls.eject_core = left < 9.0 - 5.0 * self.skill;
        }
        match self.order {
            Order::Withdraw => return self.flee(battle, me, controls),
            Order::Transit(way) => {
                controls.pdc_mode = PdcMode::Defend;
                controls.heading = steer_clear(battle, me, way);
                controls.throttle = if me.forward().dot(controls.heading) > 0.9 {
                    1.0
                } else {
                    0.0
                };
                controls.retreat = true;
                let danger = battle
                    .inbound(me.id)
                    .first()
                    .map_or(f64::INFINITY, |(_, t)| *t);
                controls.drop_decoy = danger < 5.0;
                return controls;
            }
            Order::Free | Order::Focus(_) | Order::Cover(_) | Order::Hold(_) => {}
        }
        if me.is_broken() && !self.stands_ground && me.output(ModuleKind::Drive) > 0.0 {
            return self.flee(battle, me, controls);
        }
        self.target = match self.order {
            Order::Focus(target) if battle.ship(target).is_effective() => Some(target),
            Order::Cover(ward) => nearest_threat(battle, me, battle.ship(ward).pos),
            Order::Hold(place) => nearest_threat(battle, me, place),
            Order::Free | Order::Focus(_) | Order::Withdraw | Order::Transit(_) => {
                pick_target(battle, me, self.target)
            }
        };
        let Some(target) = self.target else {
            return controls;
        };
        controls.target = Some(target);
        let enemy = battle.ship(target);
        controls.missile = pick_missile(me, enemy);
        controls.slug = pick_slug(me, enemy);

        let offset = enemy.pos - me.pos;
        let distance = offset.length();
        let sight = offset.normalize_or(DVec3::NEG_Z);
        let threats = battle.inbound(me.id);
        let danger = threats.first().map_or(f64::INFINITY, |(_, time)| *time);

        // Velocity we would like to have relative to the enemy.
        // Long hulls shoot from further out; small ones have to get close.
        let habit = match me.spec.class.branch() {
            // Buckshot opens like a fan: worth nothing from afar.
            _ if me.spec.arms.rail.spec().is_buckshot() => 0.5,
            Branch::Assault => 0.8,
            Branch::Escort => 0.85,
            Branch::Line => 1.0,
            Branch::Gunnery => 1.15,
            Branch::Missiles => 1.1,
            // The wing goes in its place.
            Branch::Carrier => 1.7,
            // Worth more alive than any shot they could fire.
            Branch::Watch => 1.45,
            Branch::Support => 1.9,
        };
        let preferred = if me.is_interceptor() {
            900.0
        } else if me.berth.is_some() {
            1_700.0
        } else {
            (me.spec.length * 52.0).clamp(2_600.0, 9_000.0) * habit * self.stance.reach()
        };
        let approach = ((distance - preferred) * 0.055).clamp(-220.0, 520.0);
        let tangent = (self.side - sight * self.side.dot(sight)).normalize_or(DVec3::Y);
        let mut wanted = sight * approach + tangent * 140.0;
        let mut frame = enemy.vel;
        if let Order::Cover(ward) = self.order {
            let ward = battle.ship(ward);
            let gap = ward.pos - me.pos;
            if gap.length() > 2200.0 {
                // Closing up comes before position against the enemy.
                wanted = gap * 0.09;
                wanted = wanted.clamp_length_max(420.0);
                frame = ward.vel;
            }
        }
        if let Order::Hold(place) = self.order {
            let gap = place - me.pos;
            if gap.length() > NEAR_POST {
                wanted = (gap * 0.07).clamp_length_max(480.0);
                frame = DVec3::ZERO;
            }
        }
        if let Some((gap, leader)) = self.station(battle, me, sight) {
            // Closing the gap comes first; once there, the shape moves as one ship.
            wanted = (gap * 0.12).clamp_length_max(480.0);
            frame = leader;
        }
        // Without a line of fire, go around whatever is in the way.
        if let Some(way) = battle.detour(me.pos, enemy.pos, me.spec.radius + 160.0) {
            wanted = (way - me.pos).normalize_or(sight) * 260.0;
            frame = DVec3::ZERO;
        }
        let correction = wanted - (me.vel - frame);
        let error = correction.length();
        // Ships with a fixed gun must stop burning and face the enemy when it is loaded.
        let loaded = me.railguns.first().is_some_and(|gun| gun.cooldown < 1.6);
        let fixed = !me.spec.has_turrets() && me.output(ModuleKind::Railgun) > 0.0;
        let gun_run =
            fixed && loaded && me.slugs.total() > 0 && distance < 26_000.0 && error < 420.0;
        self.burning = !gun_run && error > if self.burning { 35.0 } else { 130.0 };

        let aim = me.spec.railguns.first().and_then(|mount| {
            let muzzle = me.to_world(mount.position);
            rail_solution(me, muzzle, enemy, self.favourite)
        });
        if self.burning {
            controls.heading = correction / error;
            let aligned = me.forward().dot(controls.heading) > 0.96;
            controls.throttle = if aligned {
                (error / 90.0).clamp(0.3, 1.0)
            } else {
                0.0
            };
            if aligned && me.strain < 0.55 && error > 300.0 {
                controls.throttle = 2.0;
            }
        } else if let Some((dir, _)) = aim {
            controls.heading = dir;
            controls.throttle = if gun_run && approach > 0.0 { 0.35 } else { 0.0 };
        }
        // A torpedo about to arrive outranks everything: burn across its path.
        if danger < 5.0 && me.strain < 0.8 {
            controls.heading = tangent;
            controls.throttle = if me.forward().dot(tangent) > 0.8 {
                2.0
            } else {
                0.0
            };
        }
        controls.strafe = if slug_incoming(battle, me) {
            self.jink.signum()
        } else {
            self.jink * (0.3 + 0.7 * self.skill)
        };

        if let Some((dir, flight)) = aim {
            // The first shots of a battle are ranging shots.
            let settling = 1.0 + ((40.0 - battle.time) / 12.0).clamp(0.0, 2.0);
            controls.rail_aim = Some((dir + self.aim_error * settling).normalize());
            if me.spec.has_turrets()
                && let Some(up) = navigation::bank(me, controls.heading, dir, me.spec.rail_decks())
            {
                controls.up = up;
            }
            // Green crews hold fire until the shot is easy.
            controls.aim_part = self.favourite;
            // A cartridge of pellets is wasted from afar, and so is a shot at a blur.
            let track = battle.track(me.team, target);
            let patience = (0.6 + 0.4 * track.quality)
                * if me.spec.arms.rail.spec().is_buckshot() {
                    0.45
                } else {
                    0.9 + 1.5 * self.skill
                };
            controls.fire_rail =
                flight < patience && me.heat < 0.9 && battle.clear_line(me.pos, enemy.pos);
        }
        // Veterans wait until running away would not save the target.
        let reach = missile_reach(me, enemy);
        let in_reach = enemy.is_effective()
            && match reach.envelope {
                Envelope::Sure => true,
                Envelope::Marginal => rng.chance((1.0 - self.skill) * 0.01),
                Envelope::Beyond => false,
            };
        if self.salvo_wait <= 0.0 && in_reach && me.torpedoes.total() > 0 {
            self.salvo_left = rng.range(4.0, 9.0);
            self.course = self.pick_course(me, distance, rng);
            // Missile ships live by saturating the defence, and carry enough to insist.
            let haste = match me.spec.class.branch() {
                Branch::Missiles => 0.3,
                _ => 1.0,
            };
            self.salvo_wait = (rng.range(28.0, 50.0) - 10.0 * self.skill) * haste;
        }
        controls.fire_torpedo = self.salvo_left > 0.0;
        controls.course = self.course;
        controls.fire_special = self.wants_special(me, enemy, distance, danger);
        if me.spec.wing > 0 {
            controls.flights = deploy(battle, me, target, danger);
        }
        controls.drop_decoy = danger < 3.0 + 3.0 * self.skill && threats.len() > 1;
        // Terrain beats everything: nothing else matters after hitting a rock.
        let clear = steer_clear(battle, me, controls.heading);
        if clear != controls.heading {
            controls.heading = clear;
            controls.throttle = if me.forward().dot(clear) > 0.8 {
                1.0
            } else {
                0.0
            };
        }
        let exposed = danger < 6.0 || distance < 4000.0;
        controls.radiators_out = !exposed || me.heat > 0.75;
        controls.power = self.feed(&controls, danger, distance > preferred * 1.6);
        controls.use_bay = match me.spec.fit.bay {
            Bay::Sink => me.heat > 0.55,
            Bay::Phantoms => danger < 9.0 && threats.len() > 1,
            Bay::Empty | Bay::Workshop | Bay::Flares => false,
        };
        controls
    }

    /// Way to this ship's place in the formation, and the velocity of whoever leads it.
    fn station(&self, battle: &Battle, me: &Ship, sight: DVec3) -> Option<(DVec3, DVec3)> {
        let (shape, leader) = self.formation;
        let holds = matches!(self.order, Order::Free | Order::Focus(_));
        if shape == Formation::None || !holds || leader == me.id || me.berth.is_some() {
            return None;
        }
        let leader = battle
            .ships
            .get(leader.0)
            .filter(|ship| ship.is_effective())?;
        // The shape faces what the leader is after, so it turns with the fight.
        let foe = leader.controls.target.and_then(|id| battle.ships.get(id.0));
        let ahead = foe.map_or(sight, |foe| (foe.pos - leader.pos).normalize_or(sight));
        let slot = (battle.ships.iter())
            .take(me.id.0)
            .filter(|ship| ship.team == me.team && ship.id != leader.id)
            .filter(|ship| ship.berth.is_none() && ship.is_effective() && !ship.spec.is_civilian())
            .count();
        let place = leader.pos + shape.place(slot, ahead);
        Some((place - me.pos, leader.vel))
    }

    /// How the next salvo should fly. Only good crews do anything but the obvious.
    fn pick_course(&self, me: &Ship, distance: f64, rng: &mut Rng) -> Course {
        let far = distance > 7_000.0;
        if !far || !rng.chance((self.skill - 0.35).max(0.0)) {
            Course::Direct
        } else if me.spec.class.branch() == Branch::Missiles || rng.chance(0.6) {
            Course::Fan
        } else {
            Course::Silent
        }
    }

    /// What the reactor should feed first. Green crews leave the switch alone.
    fn feed(&self, controls: &Controls, danger: f64, far: bool) -> Power {
        if self.skill < 0.35 {
            Power::Even
        } else if danger < 7.0 {
            Power::Defence
        } else if self.burning && (far || controls.throttle > 1.0) {
            Power::Drive
        } else if controls.fire_rail {
            Power::Guns
        } else {
            Power::Even
        }
    }

    /// Whether the special weapon is worth using now.
    fn wants_special(&mut self, me: &Ship, enemy: &Ship, distance: f64, danger: f64) -> bool {
        let Some(weapon) = me.spec.arms.special else {
            return false;
        };
        if !me.has_special() {
            return false;
        }
        let weapon = weapon.spec();
        match weapon.method {
            // Missiles first; hulls only while nothing is coming and there is heat to spare.
            // Worth the heat while there is somebody to blind and nothing to burn for.
            Method::Jammer => {
                me.heat < if me.is_jamming() { 0.75 } else { 0.45 } && distance < weapon.range
            }
            Method::Laser => danger > 12.0 && me.heat < 0.45 && distance < weapon.range * 0.7,
            Method::Howitzer | Method::Coilgun => distance < weapon.range * 0.85,
            Method::Rockets => distance < weapon.range * (0.55 + 0.25 * self.skill),
            Method::Mines(_) => {
                // In front of somebody who is coming this way.
                let closing = (me.vel - enemy.vel).dot(enemy.pos - me.pos) > 0.0;
                let good = closing && (1_500.0..8_000.0).contains(&distance);
                if good && self.mine_wait <= 0.0 {
                    self.mine_wait = 14.0;
                }
                good && self.mine_wait > 13.8
            }
        }
    }

    /// Brings a craft back alongside, slow enough for the clamps.
    fn go_home(battle: &Battle, me: &Ship, carrier: &Ship, mut controls: Controls) -> Controls {
        // In front of the closest open door, or around the hull to get there.
        let radius = carrier.spec.radius;
        let door = carrier.door_near(me.pos).map(|door| carrier.doorway(door));
        let goal = door.map_or(carrier.pos, |(place, _, out)| {
            let from = me.pos - place;
            let ahead = from.dot(out);
            let aside = from - out * ahead;
            if ahead > 0.0 || aside.length() > radius {
                place + out * (12.0 + aside.length() * 0.5).min(radius)
            } else {
                place + out * 60.0 + aside.normalize_or(carrier.rot * DVec3::Y) * radius * 1.1
            }
        });
        let gap = goal - me.pos;
        let distance = gap.length();
        let clear = distance;
        // Never faster than what the drive can still take off on the way.
        let brake = me.spec.cruise_g * G * 0.45;
        let pace = (2.0 * brake * clear).sqrt().clamp(18.0, 520.0);
        let mut way = gap / distance.max(1.0);
        if clear > 900.0
            && let Some(around) = battle.detour(me.pos, carrier.pos, me.spec.radius + 120.0)
        {
            way = (around - me.pos).normalize_or(way);
        }
        let correction = way * pace - (me.vel - carrier.vel);
        let error = correction.length();
        controls.heading = if error > 12.0 {
            correction / error
        } else {
            carrier.forward()
        };
        let aligned = me.forward().dot(controls.heading) > 0.94;
        controls.throttle = if aligned && error > 12.0 {
            (error / 70.0).clamp(0.15, 1.0)
        } else {
            0.0
        };
        controls.strafe = (me.rot.inverse() * correction / 40.0).clamp_length_max(1.0);
        controls.target = nearest_threat(battle, me, me.pos);
        let danger = battle.inbound(me.id).first().map_or(f64::INFINITY, |t| t.1);
        controls.drop_decoy = danger < 3.0;
        controls
    }

    /// Runs from the closest enemy, still shooting down whatever follows.
    fn flee(&mut self, battle: &Battle, me: &Ship, mut controls: Controls) -> Controls {
        let Some(hunter) = nearest_threat(battle, me, me.pos) else {
            controls.retreat = true;
            return controls;
        };
        let away = (me.pos - battle.ship(hunter).pos).normalize_or(DVec3::Y);
        controls.target = Some(hunter);
        controls.retreat = true;
        controls.power = if self.skill < 0.35 {
            Power::Even
        } else {
            Power::Drive
        };
        controls.heading = steer_clear(battle, me, away);
        let aligned = me.forward().dot(controls.heading) > 0.9;
        controls.throttle = match (aligned, me.strain < 0.6) {
            (true, true) => 2.0,
            (true, false) => 1.0,
            (false, _) => 0.0,
        };
        controls.strafe = self.jink;
        let danger = battle
            .inbound(me.id)
            .first()
            .map_or(f64::INFINITY, |(_, t)| *t);
        controls.drop_decoy = danger < 5.0;
        controls.fire_torpedo = me.torpedoes.total() > 0
            && self.salvo_wait <= 0.0
            && missile_reach(me, battle.ship(hunter)).envelope != Envelope::Beyond;
        if self.salvo_wait <= -3.0 {
            self.salvo_wait = 20.0;
        }
        // Mines were made for whoever follows.
        let mines = me
            .spec
            .arms
            .special
            .is_some_and(|weapon| matches!(weapon.spec().method, Method::Mines(_)));
        if mines && self.mine_wait <= 0.0 {
            self.mine_wait = 9.0;
        }
        controls.fire_special = mines && self.mine_wait > 8.8;
        controls
    }

    fn update_timers(&mut self, me: &Ship, dt: f64, rng: &mut Rng) {
        self.salvo_wait -= dt;
        self.salvo_left -= dt;
        self.jink_left -= dt;
        self.aim_left -= dt;
        self.mine_wait -= dt;
        if self.side == DVec3::ZERO {
            self.side = rng.direction();
            self.salvo_wait = rng.range(4.0, 14.0);
        }
        if self.jink_left <= 0.0 {
            self.jink = rng.direction();
            self.jink_left = rng.range(0.5, 1.8);
            if rng.chance(0.03) {
                self.side = rng.direction();
            }
        }
        if self.aim_left <= 0.0 {
            let sigma = 0.0002 + (1.0 - self.skill) * 0.0016 + 0.0008 * me.strain;
            self.aim_error = rng.direction() * (sigma * rng.normal().abs());
            self.aim_left = 0.7;
        }
    }
}

/// Missile for a target: the hardest hitter that gets there, and nothing heavy for craft.
fn pick_missile(me: &Ship, enemy: &Ship) -> u8 {
    let offset = enemy.pos - me.pos;
    let distance = offset.length();
    let closing = (me.vel - enemy.vel).dot(offset) / distance.max(1.0);
    let small = enemy.spec.length < 30.0;
    let worth = |lot: &(super::arms::Missile, u32)| {
        let spec = lot.0.spec();
        let load = spec.splits.map_or(1.0, |(_, count)| count as f64 * 0.6);
        let punch = spec.penetration.sqrt() * (spec.damage + spec.fragments as f64) * load;
        let near = if spec.reach(closing, 0.0) * 0.9 > distance {
            1.0
        } else {
            0.05
        };
        let cost = if small {
            spec.bulk * spec.bulk
        } else {
            spec.bulk
        };
        if lot.1 > 0 { punch * near / cost } else { -1.0 }
    };
    let lots = &me.torpedoes.lots;
    (0..lots.len())
        .max_by(|a, b| worth(&lots[*a]).total_cmp(&worth(&lots[*b])))
        .unwrap_or(0) as u8
}

/// Slug for a target: rods against thick plate, splinters against thin, fire where there is
/// air.
fn pick_slug(me: &Ship, enemy: &Ship) -> u8 {
    let plate = enemy
        .spec
        .hull
        .iter()
        .map(|volume| volume.armor_mm)
        .fold(0.0, f64::max);
    let bite = me.spec.arms.rail.spec().penetration;
    let wish = if plate * 5.0 > bite {
        Slug::Lance
    } else if enemy.atmosphere > 0.3 {
        Slug::Incendiary
    } else if plate * 12.0 < bite {
        Slug::Frangible
    } else {
        Slug::Dart
    };
    let place = |kind: Slug| {
        me.slugs
            .lots
            .iter()
            .position(|(other, count)| *other == kind && *count > 0)
    };
    place(wish).or_else(|| place(Slug::Dart)).unwrap_or(0) as u8
}

/// Orders of an automatic carrier: one flight on the target, the other wherever it is needed.
fn deploy(battle: &Battle, me: &Ship, target: ShipId, danger: f64) -> [Sortie; 2] {
    let raided = battle.ships.iter().any(|ship| {
        ship.is_foe_of(me.team)
            && ship.berth.is_some()
            && ship.is_effective()
            && ship.pos.distance(me.pos) < 9_000.0
    });
    let guard = if raided || danger < 8.0 {
        Sortie::Escort(me.id)
    } else {
        Sortie::Strike(target)
    };
    [Sortie::Strike(target), guard]
}

/// Better crews go for what ends a fight; green ones shoot at the middle of the silhouette.
fn preferred_part(skill: f64, seed: u64) -> Option<ModuleKind> {
    if skill < 0.45 {
        return None;
    }
    [
        None,
        Some(ModuleKind::Drive),
        Some(ModuleKind::Railgun),
        Some(ModuleKind::Reactor),
    ][(seed % 4) as usize]
}

/// The enemy of `me` that is closest to some place.
fn nearest_threat(battle: &Battle, me: &Ship, place: DVec3) -> Option<ShipId> {
    battle
        .ships
        .iter()
        .filter(|ship| ship.is_foe_of(me.team) && ship.is_effective())
        .min_by(|a, b| {
            let range = |ship: &Ship| ship.pos.distance_squared(place);
            range(a).total_cmp(&range(b))
        })
        .map(|ship| ship.id)
}

/// The heading asked for, or one that slides past a rock or ship on a collision course.
fn steer_clear(battle: &Battle, me: &Ship, heading: DVec3) -> DVec3 {
    let margin = me.spec.radius + 140.0;
    let ahead = me.pos + me.vel * 9.0;
    if let Some(way) = battle.detour(me.pos, ahead, margin) {
        // Push sideways; the speed already carries the ship forward.
        let sideways = way - me.pos;
        let along = me.vel.normalize_or(heading);
        return (sideways - along * sideways.dot(along)).normalize_or(heading);
    }
    for other in &battle.ships {
        let family = me.berth.is_some() || other.berth.is_some();
        if other.id == me.id || !other.is_present() || (family && other.team == me.team) {
            continue;
        }
        let offset = me.pos - other.pos;
        let drift = me.vel - other.vel;
        let time = -offset.dot(drift) / drift.length_squared().max(1.0);
        if !(0.0..5.0).contains(&time) {
            continue;
        }
        let miss = offset + drift * time;
        if miss.length() < me.spec.radius + other.spec.radius + 40.0 {
            return miss.normalize_or(DVec3::Y);
        }
    }
    heading
}

fn pick_target(battle: &Battle, me: &Ship, current: Option<ShipId>) -> Option<ShipId> {
    let mut best: Option<(f64, ShipId)> = None;
    for enemy in &battle.ships {
        if !enemy.is_foe_of(me.team) || !enemy.is_effective() {
            continue;
        }
        let mut cost = enemy.pos.distance(me.pos);
        if current == Some(enemy.id) {
            cost *= 0.6;
        }
        // Spread the squadron's fire a little.
        let shared = battle
            .ships
            .iter()
            .filter(|ship| ship.team == me.team && ship.id != me.id)
            .filter(|ship| ship.controls.target == Some(enemy.id))
            .count();
        cost *= 1.0 + 0.2 * shared as f64;
        // Cargo is what raiders came for.
        if enemy.spec.is_civilian() {
            cost *= 0.55;
        }
        if enemy.controls.retreat && !enemy.spec.is_civilian() {
            cost *= 1.8;
        }
        if enemy.output(ModuleKind::Drive) <= 0.0 {
            cost *= 1.4;
        }
        // Craft are for the cannons; the big guns look for whoever sent them.
        if enemy.berth.is_some() && me.berth.is_none() {
            cost *= 3.0;
        }
        if best.is_none_or(|(other, _)| cost < other) {
            best = Some((cost, enemy.id));
        }
    }
    best.map(|(_, id)| id)
}

/// Whether any railgun slug will pass close to the hull within the next moments.
fn slug_incoming(battle: &Battle, me: &Ship) -> bool {
    battle.rounds.iter().any(|round| {
        if round.weapon != Weapon::Slug || round.team == me.team {
            return false;
        }
        let offset = me.pos - round.pos;
        let closing = round.vel - me.vel;
        let time = offset.dot(closing) / closing.length_squared().max(1.0);
        (0.0..2.5).contains(&time) && (offset - closing * time).length() < me.spec.radius * 1.5
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captains_feed_what_the_moment_needs() {
        let mut pilot = Pilot::new(0.8, 3);
        pilot.burning = true;
        let calm = Controls::default();
        let shooting = Controls {
            fire_rail: true,
            ..Controls::default()
        };
        assert_eq!(pilot.feed(&shooting, 3.0, true), Power::Defence);
        assert_eq!(pilot.feed(&shooting, 60.0, true), Power::Drive);
        pilot.burning = false;
        assert_eq!(pilot.feed(&shooting, 60.0, true), Power::Guns);
        assert_eq!(pilot.feed(&calm, 60.0, false), Power::Even);
        let green = Pilot::new(0.2, 3);
        assert_eq!(green.feed(&shooting, 3.0, true), Power::Even);
    }
}
