//! `*b` of a box that holds a raw pointer is the pointer, `**b` what it leads to.
struct Node {
    at: Box<*mut u32>,
}

fn second(b: Box<*const u32>) -> u32 {
    let p: *const u32 = *b;
    unsafe { *p + **b }
}

fn main() {
    let row = [3u32, 5, 8];
    let mut b: Box<*const u32> = Box::new(&row[0]);
    println!("{}", unsafe { **b });
    *b = &row[2];
    let p = *b;
    println!("{} {}", unsafe { *p }, p == *b);
    println!("{}", second(b));
    let cell = Box::into_raw(Box::new(40u32));
    let node = Node { at: Box::new(cell) };
    unsafe {
        **node.at += 2;
        println!("{} {}", *cell, *node.at == cell);
        let given = Box::into_raw(Box::new(cell));
        println!("{}", **given);
        let back = *Box::from_raw(given);
        println!("{}", *back);
        drop(Box::from_raw(cell));
    }
}
