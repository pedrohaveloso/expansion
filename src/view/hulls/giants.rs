//! Models of the largest warships. Long flats would look empty with the details of a cruiser,
//! so the galleries of lit decks tell how large they are. Stations follow `sim::yards::giants`.

pub(super) mod earth;
pub(super) mod saturn;
pub(super) mod venus;

use super::kit::{Kit, SIDES};
use super::v;
use bevy::prelude::*;

/// Rows of lit ports on both beams of a hull centred on `x`, one row for each height.
fn galleries(y: &mut Kit, (x, half): (f32, f32), heights: &[f32], zs: &[f32], count: usize) {
    for side in SIDES {
        for &height in heights {
            for &z in zs {
                y.ports(v(x + side * half, height, z), Vec3::X * side, count);
            }
        }
    }
}
