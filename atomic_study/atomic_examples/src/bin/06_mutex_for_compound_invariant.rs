use std::sync::{Arc, Mutex};
use std::thread;

const THREADS: usize = 4;
const PER_THREAD: usize = 1_000;

#[derive(Debug)]
struct Totals {
    items: Vec<usize>,
    sum: usize,
}

fn main() {
    let totals = Arc::new(Mutex::new(Totals {
        items: Vec::new(),
        sum: 0,
    }));

    let mut handles = Vec::with_capacity(THREADS);

    for thread_id in 0..THREADS {
        let totals = Arc::clone(&totals);
        handles.push(thread::spawn(move || {
            for i in 1..=PER_THREAD {
                let value = thread_id * PER_THREAD + i;
                let mut guard = totals.lock().expect("mutex poisoned");
                guard.items.push(value);
                guard.sum += value;
            }
        }));
    }

    for handle in handles {
        handle.join().expect("worker thread panicked");
    }

    let guard = totals.lock().expect("mutex poisoned");
    let recomputed: usize = guard.items.iter().sum();

    println!(
        "items={}, stored_sum={}, recomputed_sum={}",
        guard.items.len(),
        guard.sum,
        recomputed
    );

    assert_eq!(guard.items.len(), THREADS * PER_THREAD);
    assert_eq!(guard.sum, recomputed);
}
