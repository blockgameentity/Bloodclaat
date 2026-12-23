//! A closure that borrows a local with drop work leaves it to end where it would have, and one that
//! assigns to it ends what was there.
struct Loud {
    id: u32,
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.id);
    }
}

fn apply(f: impl Fn(u32) -> u32) -> u32 {
    f(1)
}

fn read(n: u32) -> u32 {
    let a = Loud { id: n };
    let b = Loud { id: n + 1 };
    let sum = apply(|x| x + a.id + b.id);
    let each: Vec<u32> = (0..2u32).map(|i| i + a.id).collect();
    println!("sum {sum}");
    sum + each.iter().sum::<u32>()
}

fn write(n: u32) -> u32 {
    let mut held = Loud { id: n };
    let mut next = |id: u32| {
        println!("next {id}");
        held = Loud { id };
    };
    next(n + 1);
    next(n + 2);
    println!("done {}", held.id);
    held.id
}

pub fn run() -> String {
    let a = read(10);
    println!("-");
    let b = write(20);
    format!("{a} {b}\n")
}
