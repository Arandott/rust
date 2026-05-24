use std::mem::{align_of, size_of};
use std::sync::Arc;

#[derive(Debug)]
struct Payload {
    a: u64,
    b: u16,
    c: u32,
}

fn dump_bytes(label: &str, start: *const u8, len: usize) {
    print!("{:<28}: ", label);
    for i in 0..len {
        let byte = unsafe { *start.add(i) };
        print!("{byte:02x} ");
    }
    println!();
}

fn main() {
    let value = Payload {
        a: 0x1234_5678_9abc_def0,
        b: 0x2345,
        c: 0x89ab_cdef,
    };

    let arc = Arc::new(value);

    println!("--- Arc memory-layout probe (for learning, non-stable fields inside std) ---");
    println!("size_of::<Arc<Payload>>() = {}", size_of::<Arc<Payload>>());
    println!(
        "align_of::<Arc<Payload>>() = {}",
        align_of::<Arc<Payload>>()
    );
    println!("size_of::<Payload>() = {}", size_of::<Payload>());
    println!("align_of::<Payload>() = {}", align_of::<Payload>());

    let stack_arc_ptr = &arc as *const Arc<Payload> as *const u8;
    println!("&arc address: {:p}", &arc);
    dump_bytes(
        "stack bytes (Arc<T> itself)",
        stack_arc_ptr,
        size_of::<Arc<Payload>>(),
    );

    let data_ptr = Arc::as_ptr(&arc);
    println!("Arc::as_ptr(data): {:p}", data_ptr);
    dump_bytes("payload bytes", data_ptr as *const u8, size_of::<Payload>());

    let header_ptr = (data_ptr as *const usize).wrapping_sub(2);
    unsafe {
        println!("header guess strong_count ptr: {:p}", header_ptr);
        println!("header guess strong_count value: {}", *header_ptr);
        println!("header guess weak_count ptr: {:p}", header_ptr.add(1));
        println!("header guess weak_count value: {}", *header_ptr.add(1));
    }
    dump_bytes(
        "guess: [strong][weak][payload] bytes",
        (data_ptr as *const u8).wrapping_sub(3 * size_of::<usize>()),
        3 * size_of::<usize>() + size_of::<Payload>(),
    );

    println!("strong_count() before clone: {}", Arc::strong_count(&arc));
    println!("weak_count()  before clone: {}", Arc::weak_count(&arc));

    let arc2 = arc.clone();
    println!("strong_count() after clone: {}", Arc::strong_count(&arc));
    println!("weak_count()  after clone: {}", Arc::weak_count(&arc));

    drop(arc2);
    println!("strong_count() after drop: {}", Arc::strong_count(&arc));
    println!("weak_count()  after drop: {}", Arc::weak_count(&arc));

    println!("To run:");
    println!("  cargo run --manifest-path arc_study/arc_layout/Cargo.toml");
}
