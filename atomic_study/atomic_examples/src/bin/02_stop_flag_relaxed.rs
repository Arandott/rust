use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};
use std::thread;
use std::time::Duration;

fn main() {
    let stop = Arc::new(AtomicBool::new(false));
    let ticks = Arc::new(AtomicUsize::new(0));

    let worker_stop = Arc::clone(&stop);
    let worker_ticks = Arc::clone(&ticks);

    let worker = thread::spawn(move || {
        while !worker_stop.load(Ordering::Relaxed) {
            worker_ticks.fetch_add(1, Ordering::Relaxed);
            if worker_ticks.load(Ordering::Relaxed).is_multiple_of(50_000) {
                thread::yield_now();
            }
        }
    });

    thread::sleep(Duration::from_millis(50));
    stop.store(true, Ordering::Relaxed);

    worker.join().expect("worker thread panicked");

    let ticks = ticks.load(Ordering::Relaxed);
    println!("worker stopped after {ticks} ticks");
    assert!(ticks > 0);
}
