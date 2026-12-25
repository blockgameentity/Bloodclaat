#[repr(C)]
struct Blob {
    refs: u32,
    data: Vec<u64>,
}

fn sum(this: *const Blob) -> u64 {
    let blob = unsafe { &*this };
    let mut total = 0;
    for i in 0..blob.data.len() {
        total += blob.data[i];
    }
    total
}

fn main() {
    let made = Box::into_raw(Box::new(Blob { refs: 1, data: (0..100).collect() }));
    println!("{}", sum(made));
    unsafe { (&mut (*made).data)[3] = 1000 };
    println!("{} {}", sum(made), unsafe { (*made).data[3] + (*made).refs as u64 });
    drop(unsafe { Box::from_raw(made) });
}
