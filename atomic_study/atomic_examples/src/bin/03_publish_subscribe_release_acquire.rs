use std::cell::UnsafeCell;
use std::hint::spin_loop;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::thread;

const MAGIC: usize = 0xCAFE_BABE;

#[derive(Clone, Copy, Debug)]
struct Message {
    value: usize,
    checksum: usize,
}

struct SharedCell<T> {
    value: UnsafeCell<T>,
}

unsafe impl<T: Send> Sync for SharedCell<T> {}

impl<T> SharedCell<T> {
    fn new(value: T) -> Self {
        Self {
            value: UnsafeCell::new(value),
        }
    }

    unsafe fn write(&self, value: T) {
        unsafe {
            *self.value.get() = value;
        }
    }

    unsafe fn read_copy(&self) -> T
    where
        T: Copy,
    {
        unsafe { *self.value.get() }
    }
}

fn main() {
    let data = Arc::new(SharedCell::new(Message {
        value: 0,
        checksum: 0,
    }));
    let ready = Arc::new(AtomicBool::new(false));

    let writer_data = Arc::clone(&data);
    let writer_ready = Arc::clone(&ready);
    let writer = thread::spawn(move || {
        let message = Message {
            value: 42,
            checksum: 42 ^ MAGIC,
        };

        unsafe {
            writer_data.write(message);
        }

        writer_ready.store(true, Ordering::Release);
    });

    let reader_data = Arc::clone(&data);
    let reader_ready = Arc::clone(&ready);
    let reader = thread::spawn(move || {
        while !reader_ready.load(Ordering::Acquire) {
            spin_loop();
        }

        let message = unsafe { reader_data.read_copy() };
        assert_eq!(message.checksum, message.value ^ MAGIC);
        message
    });

    writer.join().expect("writer thread panicked");
    let message = reader.join().expect("reader thread panicked");

    println!("received message: {message:?}");
}
