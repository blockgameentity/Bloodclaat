use std::mem::MaybeUninit;

fn fill(out: *mut u32) {
    unsafe { *out += 5 };
}

fn next(count: &mut u64) -> u64 {
    *count += 1;
    println!("next {}", *count);
    *count
}

fn main() {
    let mut x = 10u32;
    let p = &mut x as *mut u32;
    unsafe { *p = 11 };
    println!("{} {}", x, unsafe { *p });
    x += 2;
    println!("{} {}", x, unsafe { *p });
    fill(&mut x);
    fill(std::ptr::addr_of_mut!(x));
    println!("{}", x);

    let flag = true;
    let f = &flag as *const bool;
    println!("{} {}", flag, unsafe { *f });

    let mut slot = MaybeUninit::<u64>::uninit();
    let s = slot.as_mut_ptr();
    unsafe { s.write(99) };
    println!("{}", unsafe { slot.assume_init() });
    slot.write(7);
    println!("{}", unsafe { *s });

    let mut count = 0;
    for _ in 0..3 {
        let mut here = next(&mut count);
        let at = &raw mut here;
        unsafe { *at *= 10 };
        if here > 20 {
            break;
        }
        println!("{}", here);
    }
}
