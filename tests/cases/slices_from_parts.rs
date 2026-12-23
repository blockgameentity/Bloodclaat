use std::alloc::{alloc, dealloc, Layout};
use std::slice;

fn sum(values: &[u32]) -> u64 {
    let mut total = 0;
    for v in values {
        total += *v as u64;
    }
    total
}

fn count(n: &mut usize) -> usize {
    *n += 1;
    println!("counted {}", *n);
    4
}

fn main() {
    let layout = Layout::new::<[u32; 4]>();
    unsafe {
        let p = alloc(layout) as *mut u32;
        for i in 0..4 {
            p.add(i).write(10 * i as u32 + 1);
        }
        let mut n = 0;
        let view = slice::from_raw_parts(p, count(&mut n));
        println!("{} {} {}", view.len(), view[3], sum(view));
        p.write(100);
        println!("{}", sum(slice::from_raw_parts(p.add(1), 2)));
        println!("{}", slice::from_raw_parts(p, 4)[0]);
        println!("{}", sum(slice::from_raw_parts(p, 0)));
        dealloc(p.cast(), layout);
    }
}
