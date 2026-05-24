use std::sync::{
    Arc, Barrier,
    atomic::{AtomicUsize, Ordering},
};
use std::thread;

const ITERS: usize = 2_000;

fn main() {
    let mut both_zero = 0usize;

    for _ in 0..ITERS {
        let x = Arc::new(AtomicUsize::new(0));
        let y = Arc::new(AtomicUsize::new(0));
        let start = Arc::new(Barrier::new(3));

        let x1 = Arc::clone(&x);
        let y1 = Arc::clone(&y);
        let start1 = Arc::clone(&start);
        let t1 = thread::spawn(move || {
            start1.wait();
            x1.store(1, Ordering::Relaxed);
            y1.load(Ordering::Relaxed)
        });

        let x2 = Arc::clone(&x);
        let y2 = Arc::clone(&y);
        let start2 = Arc::clone(&start);
        let t2 = thread::spawn(move || {
            start2.wait();
            y2.store(1, Ordering::Relaxed);
            x2.load(Ordering::Relaxed)
        });

        start.wait();
        let r1 = t1.join().expect("thread 1 panicked");
        let r2 = t2.join().expect("thread 2 panicked");

        if r1 == 0 && r2 == 0 {
            both_zero += 1;
        }
    }

    println!("iterations={ITERS}, both_zero_outcomes={both_zero}");
    println!(
        "both_zero may be 0 on a given run or architecture; the point is that Relaxed does not forbid it."
    );
}
