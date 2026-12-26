//! A `let` of a tuple whose first value is made of a raw pointer and whose others hold what may be
//! absent: an arm without a guard, an `if` without an `else`, a struct written without a base.
#[repr(C)]
struct Seen {
    count: u32,
    last: u32,
}

struct Step {
    by: u32,
    twice: bool,
}

fn take(p: *mut u8, kind: u32) -> u32 {
    let (seen, by, step) = (
        unsafe { &mut *p.cast::<Seen>() },
        match kind {
            0 => 1,
            1 => 10,
            _ => kind,
        },
        Step { by: kind + 1, twice: { if kind > 5 { println!("large"); } kind % 2 == 0 } },
    );
    seen.count += by;
    seen.last = if step.twice { step.by * 2 } else { step.by };
    seen.count + seen.last
}

fn main() {
    let mut memory = vec![0u32; 2];
    let data = memory.as_mut_ptr() as *mut u8;
    for kind in [0, 1, 7, 8] {
        println!("{}", take(data, kind));
    }
    println!("{} {}", memory[0], memory[1]);
}
