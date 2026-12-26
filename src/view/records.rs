//! What the player has achieved, kept between sessions.

use super::game::{Game, Mode, Screen, step_battle};
use super::tree::Progress;
use crate::career;
use crate::sim::Verdict;
use crate::store;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const FILE: &str = "records.json";

#[derive(Resource, Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Records {
    /// Finished lessons, by index.
    pub lessons: BTreeSet<usize>,
    /// Best time of each operation won, in seconds, by title.
    pub operations: BTreeMap<String, f64>,
    pub best_wave: u32,
    pub battles_won: u32,
    pub ships_defeated: u32,
}

impl Records {
    pub fn store(&self) {
        if let Err(error) = store::save(FILE, self) {
            warn!("records not saved: {error}");
        }
    }

    fn note(&mut self, game: &Game, verdict: Verdict) {
        let won = verdict == Verdict::Won(game.me().team);
        self.battles_won += u32::from(won);
        self.ships_defeated += game.battle.tallies[game.player.0].kills.len() as u32;
        if game.online {
            // Help would make the marks of solo play meaningless.
            return;
        }
        match game.mode {
            Mode::Operation(index) if won => {
                let title = crate::sim::scenario::OPERATIONS[index].title.to_string();
                let best = self.operations.entry(title).or_insert(f64::INFINITY);
                *best = best.min(game.battle.time);
            }
            Mode::Survival => self.best_wave = self.best_wave.max(game.battle.director.wave),
            Mode::Operation(_) | Mode::Custom | Mode::Career | Mode::Lesson(_) | Mode::Campaign => {
            }
        }
    }
}

pub struct RecordsPlugin;

impl Plugin for RecordsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(store::load::<Records>(FILE).unwrap_or_default())
            .add_systems(
                Update,
                book.after(step_battle).run_if(in_state(Screen::Battle)),
            );
    }
}

/// Writes the outcome down once, the moment it is known.
fn book(
    game: Res<Game>,
    options: Res<super::Options>,
    mut records: ResMut<Records>,
    mut progress: ResMut<Progress>,
    mut booked: Local<bool>,
) {
    let Some(verdict) = game.verdict else {
        *booked = false;
        return;
    };
    if *booked || options.demo {
        return;
    }
    *booked = true;
    records.note(&game, verdict);
    records.store();
    // Free battles and lessons teach nothing new to the engineers back home.
    if matches!(game.mode, Mode::Custom | Mode::Lesson(_)) {
        progress.0.last = None;
        return;
    }
    let earned = career::reward(&game.battle, game.player, verdict);
    progress.0.earn(game.me().spec.faction, earned);
    progress.store();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::ShipId;
    use crate::view::game::Setup;

    #[test]
    fn only_better_results_replace_a_record() {
        let mut records = Records::default();
        let mut game = Game::new(
            Setup::default().battle(1),
            Mode::Operation(0),
            ShipId(0),
            false,
        );
        for (time, best) in [(90.0, 90.0), (120.0, 90.0), (60.0, 60.0)] {
            game.battle.time = time;
            records.note(&game, Verdict::Won(0));
            let kept = records.operations.values().next().copied();
            assert_eq!(kept, Some(best));
        }
        game.battle.time = 10.0;
        records.note(&game, Verdict::Won(1));
        assert_eq!(records.operations.values().next().copied(), Some(60.0));
        assert_eq!(records.battles_won, 3);
    }
}
