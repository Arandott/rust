use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};
use std::thread;

const THREADS: usize = 8;
const NO_WINNER: usize = usize::MAX;

fn main() {
    let claimed = Arc::new(AtomicBool::new(false));
    let winner = Arc::new(AtomicUsize::new(NO_WINNER));
    let mut handles = Vec::with_capacity(THREADS);

    for id in 0..THREADS {
        let claimed = Arc::clone(&claimed);
        let winner = Arc::clone(&winner);

        handles.push(thread::spawn(move || {
            let result = claimed.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire);

            if result.is_ok() {
                winner.store(id, Ordering::Relaxed);
                Some(id)
            } else {
                None
            }
        }));
    }

    let mut successes = Vec::new();
    for handle in handles {
        if let Some(id) = handle.join().expect("worker thread panicked") {
            successes.push(id);
        }
    }

    let winner = winner.load(Ordering::Relaxed);
    println!("successes={successes:?}, winner={winner}");

    assert_eq!(successes.len(), 1);
    assert_eq!(successes[0], winner);
}
