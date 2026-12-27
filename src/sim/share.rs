//! Splits the questions of a large battle among cores. Only what reads the battlefield without
//! changing it goes through here, and answers come back in order, so a battle is the same on
//! any computer.

use bevy::tasks::{ComputeTaskPool, TaskPool};
use std::sync::OnceLock;

/// Applies `work` to every item and collects the answers in the order of the items. `least` is
/// how many items make it worth waking another core.
pub(super) fn among_cores<T, R>(
    items: &mut [T],
    least: usize,
    work: impl Fn(usize, &mut T) -> R + Sync,
) -> Vec<R>
where
    T: Send,
    R: Send + 'static,
{
    /// The rest are left for drawing and for the system.
    const MOST: usize = 6;
    // Asking the system takes longer than a step of a small battle.
    static CORES: OnceLock<usize> = OnceLock::new();
    let cores = *CORES.get_or_init(|| {
        let all = std::thread::available_parallelism().map_or(1, usize::from);
        (all / 2).clamp(1, MOST)
    });
    let crews = (items.len() / least.max(1)).clamp(1, cores);
    let run = |start: usize, part: &mut [T]| -> Vec<R> {
        let mut answers = Vec::with_capacity(part.len());
        for (index, item) in part.iter_mut().enumerate() {
            answers.push(work(start + index, item));
        }
        answers
    };
    if crews == 1 {
        return run(0, items);
    }
    let size = items.len().div_ceil(crews);
    // Threads that already exist: starting new ones took longer than some of the questions.
    let pool = ComputeTaskPool::get_or_init(TaskPool::default);
    let parts = pool.scope(|scope| {
        for (turn, part) in items.chunks_mut(size).enumerate() {
            let run = &run;
            scope.spawn(async move { run(turn * size, part) });
        }
    });
    let mut answers = Vec::with_capacity(items.len());
    for part in parts {
        answers.extend(part);
    }
    answers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_come_back_in_order_whoever_gives_them() {
        for count in [0, 1, 7, 100, 1_001] {
            for least in [1, 10, 10_000] {
                let mut items: Vec<usize> = (0..count).collect();
                let answers = among_cores(&mut items, least, |index, item| {
                    *item += 1;
                    index * 2
                });
                let expected: Vec<usize> = (0..count).map(|index| index * 2).collect();
                assert_eq!(answers, expected);
                assert!(items.iter().enumerate().all(|(at, item)| *item == at + 1));
            }
        }
    }
}
