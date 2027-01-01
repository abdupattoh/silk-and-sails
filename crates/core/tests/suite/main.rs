//! Every test in one program, so that they share the cores instead of one
//! file waiting on another. Name a file to run only its tests:
//! `cargo test --release region::`

use std::sync::Mutex;

/// Runs `f` on each item over all the cores, and gives the results in order. A
/// test is one thread, so one that builds world after world would otherwise
/// leave the other cores idle at the end of the run.
fn spread<T: Send, R: Send>(items: impl IntoIterator<Item = T>, f: impl Fn(T) -> R + Sync) -> Vec<R> {
    let items: Vec<T> = items.into_iter().collect();
    let waiting = Mutex::new(items.into_iter().enumerate());
    let done = Mutex::new(Vec::new());
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..cores {
            scope.spawn(|| loop {
                let Some((i, item)) = waiting.lock().unwrap().next() else { break };
                let result = f(item);
                done.lock().unwrap().push((i, result));
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|x| x.0);
    done.into_iter().map(|x| x.1).collect()
}

mod city;
mod economy;
mod folk;
mod hard;
mod hazards;
mod ledger;
mod records;
mod region;
mod save;
