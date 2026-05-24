use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use std::thread;

const THREADS: usize = 8;
const PER_THREAD: usize = 50_000;

fn main() {
    let counter = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::with_capacity(THREADS);

    for _ in 0..THREADS {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..PER_THREAD {
                counter.fetch_add(1, Ordering::Relaxed);
            }
        }));
    }

    for handle in handles {
        handle.join().expect("worker thread panicked");
    }

    let expected = THREADS * PER_THREAD;
    let actual = counter.load(Ordering::Relaxed);

    println!("expected={expected}, actual={actual}");
    assert_eq!(actual, expected);
}
