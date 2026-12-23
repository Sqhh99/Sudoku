//! Work on many items with all cores.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

pub fn threads() -> usize {
    thread::available_parallelism().map_or(1, usize::from)
}

/// Applies `work` to all items and hands the results to `done` in order,
/// as soon as they are available.
pub fn for_each<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync, done: impl FnMut(&T, R) + Send) {
    let next = AtomicUsize::new(0);
    // Results that wait for earlier ones, and the next one to hand over.
    let waiting = Mutex::new((Vec::<(usize, R)>::new(), 0, done));
    thread::scope(|scope| {
        for _ in 0..threads().min(items.len()) {
            scope.spawn(|| {
                while let Some((i, item)) = {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    items.get(i).map(|item| (i, item))
                } {
                    let result = work(item);
                    let mut guard = waiting.lock().unwrap_or_else(|e| e.into_inner());
                    let (results, expected, done) = &mut *guard;
                    results.push((i, result));
                    while let Some(at) = results.iter().position(|(i, _)| i == expected) {
                        let (i, result) = results.swap_remove(at);
                        done(&items[i], result);
                        *expected += 1;
                    }
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn results_arrive_in_order() {
        let items: Vec<u64> = (0..200).collect();
        let mut out = Vec::new();
        let work = |i: &u64| {
            std::thread::sleep(std::time::Duration::from_micros(i % 7 * 50));
            i * 2
        };
        super::for_each(&items, work, |i, double| out.push((*i, double)));
        assert_eq!(out, items.iter().map(|i| (*i, i * 2)).collect::<Vec<_>>());
    }
}
