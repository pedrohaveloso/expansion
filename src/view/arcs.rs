//! Which ways a weapon can fire, drawn around the ship on the stage of the workshop while the
//! pointer is on one of its cards: a ring along the decks and another from keel to back,
//! lit wherever some gun bears and wider the more of them do.

use super::game::Screen;
use super::menu::Page;
use super::tree::OnStage;
use super::ui::{DIM, GOOD};
use super::workshop::{Aimed, Aiming, try_on};
use crate::sim::arms::Method;
use crate::sim::ordnance::within_arc;
use crate::sim::spec::{Mount, ShipSpec};
use bevy::math::DVec3;
use bevy::prelude::*;
use std::f64::consts::TAU;

/// Pieces of each ring.
const PIECES: usize = 180;
/// Width of the band when every gun bears, as a share of the ring.
const BAND: f32 = 0.16;

#[derive(Default, Reflect, GizmoConfigGroup)]
struct Arcs;

pub struct ArcsPlugin;

impl Plugin for ArcsPlugin {
    fn build(&self, app: &mut App) {
        app.init_gizmo_group::<Arcs>()
            .add_systems(Startup, |mut store: ResMut<GizmoConfigStore>| {
                let (config, _) = store.config_mut::<Arcs>();
                config.line.width = 3.5;
            })
            .add_systems(Update, draw.after(try_on).run_if(in_state(Screen::Menu)));
    }
}

/// Direction of a piece of one of the two rings, in ship space.
fn way(ring: usize, piece: usize) -> DVec3 {
    let (side, ahead) = (piece as f64 / PIECES as f64 * TAU).sin_cos();
    if ring == 0 {
        DVec3::new(side, 0.0, -ahead)
    } else {
        DVec3::new(0.0, side, -ahead)
    }
}

/// Share of the guns that bear on each piece of both rings; `None` for what is not aimed.
fn coverage(ship: &ShipSpec, weapon: Aimed) -> Option<[Vec<f32>; 2]> {
    let mut turns_freely = false;
    let mounts: &[Mount] = match weapon {
        Aimed::Rail => &ship.railguns,
        Aimed::Cannon => &ship.pdcs,
        Aimed::Special => match ship.arms.special.map(|special| special.spec().method) {
            Some(Method::Mines(_)) => return None,
            // Radio goes through the hull.
            Some(Method::Jammer) => {
                turns_freely = true;
                &ship.specials
            }
            Some(Method::Laser | Method::Howitzer | Method::Rockets | Method::Coilgun) => {
                &ship.specials
            }
            None => &ship.pdcs,
        },
    };
    let share = |dir: DVec3| {
        let bears = |mount: &&Mount| {
            turns_freely || within_arc(mount, dir) && !ship.is_in_the_way(mount, dir)
        };
        mounts.iter().filter(bears).count() as f32 / mounts.len().max(1) as f32
    };
    Some([0, 1].map(|ring| (0..PIECES).map(|piece| share(way(ring, piece))).collect()))
}

fn draw(
    page: Res<Page>,
    stage: Res<OnStage>,
    weapon: Res<Aiming>,
    mut known: Local<Option<(OnStage, Aimed, Option<[Vec<f32>; 2]>)>>,
    mut gizmos: Gizmos<Arcs>,
) {
    let Some(weapon) = weapon.0.filter(|_| matches!(*page, Page::Munitions(_))) else {
        *known = None;
        return;
    };
    let fresh = known
        .as_ref()
        .is_none_or(|(ship, of, _)| (*ship, *of) != (*stage, weapon));
    if fresh {
        *known = Some((*stage, weapon, coverage(&stage.spec(), weapon)));
    }
    let Some((.., Some(rings))) = known.as_ref() else {
        return;
    };
    let reach = stage.spec().length as f32 * 0.40;
    for (ring, shares) in rings.iter().enumerate() {
        for (piece, share) in shares.iter().enumerate() {
            let [from, to] = [piece, piece + 1].map(|at| way(ring, at).as_vec3() * reach);
            if *share <= 0.0 {
                gizmos.line(from, to, DIM.with_alpha(0.25));
                continue;
            }
            gizmos.line(from, to, GOOD);
            gizmos.line(from * (1.0 - BAND * share), from, GOOD.with_alpha(0.55));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::arms::Special;
    use crate::sim::spec::{ShipClass, spec};

    #[test]
    fn rings_show_where_guns_bear_and_where_the_hull_is_in_the_way() {
        let ship = spec(ShipClass::Tasman);
        for weapon in [Aimed::Rail, Aimed::Cannon, Aimed::Special] {
            let rings = coverage(ship, weapon).expect("aimed");
            let all = rings.concat();
            assert!(all.iter().all(|share| (0.0..=1.0).contains(share)));
            assert!(all.iter().any(|share| *share > 0.0), "{weapon:?} is blind");
            assert!(
                all.iter().any(|share| *share < 1.0),
                "{weapon:?} sees through the hull"
            );
        }
        let astern = PIECES / 2;
        assert_eq!(way(0, astern).z.round(), 1.0);
        let rails = coverage(ship, Aimed::Rail).expect("aimed");
        assert!(rails[0][0] > 0.0 && rails[0][astern] <= 0.0);
    }

    #[test]
    fn mines_are_not_aimed_and_radio_ignores_the_hull() {
        let mut ship = spec(ShipClass::Tasman).clone();
        ship.arms.special = Some(Special::Ourico);
        assert!(coverage(&ship, Aimed::Special).is_none());
        ship.arms.special = Some(Special::Estatica);
        let rings = coverage(&ship, Aimed::Special).expect("aimed");
        assert!(rings.concat().iter().all(|share| *share >= 1.0));
    }
}
