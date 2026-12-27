//! Films a battle frame by frame, for looking at effects: `--film folder from to`. The clock
//! moves a thirtieth of a second for each frame, however long it takes to draw, so with the
//! same `--seed` two films show the same moments.

use super::Options;
use super::game::Game;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::time::TimeUpdateStrategy;
use std::path::PathBuf;
use std::time::Duration;

const FRAME: f64 = 1.0 / 30.0;

/// What to film: where the frames go, and from when to when in the battle, in seconds.
#[derive(Debug, Clone, PartialEq)]
pub struct Reel {
    pub folder: PathBuf,
    pub from: f64,
    pub to: f64,
}

pub struct ReelPlugin;

impl Plugin for ReelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, film)
            .add_systems(PostUpdate, clear_stage.before(bevy::ui::UiSystems::Layout));
    }
}

fn film(
    mut commands: Commands,
    options: Res<Options>,
    game: Option<Res<Game>>,
    mut clock: ResMut<TimeUpdateStrategy>,
    mut count: Local<u32>,
    mut left: Local<u8>,
    mut exit: MessageWriter<AppExit>,
) {
    /// Frames for the last pictures to reach the disk.
    const WRAP: u8 = 240;
    let (Some(reel), Some(game)) = (&options.film, game) else {
        return;
    };
    if game.hold.loading {
        return;
    }
    *clock = TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(FRAME));
    let time = game.battle.time;
    if time >= reel.to {
        *left += 1;
        if *left == WRAP {
            exit.write(AppExit::Success);
        }
    } else if time >= reel.from {
        let path = reel.folder.join(format!("{:04}.png", *count));
        *count += 1;
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
    }
}

/// The interface stays out of the picture.
fn clear_stage(options: Res<Options>, mut roots: Query<&mut Node, Without<ChildOf>>) {
    if options.film.is_some() {
        for mut root in &mut roots {
            root.display = Display::None;
        }
    }
}
