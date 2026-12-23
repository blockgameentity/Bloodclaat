//! Printing from deep in the call graph, so every caller has to declare it.

fn shout(n: u32) {
    println!("shout {}", n);
}

fn down(n: u32) -> u32 {
    if n == 0 {
        return 0;
    }
    print!("$");
    shout(n);
    down(n - 1) + n
}

pub fn run() -> String {
    let twice = |n: u32| {
        shout(n);
        n * 2
    };
    let a = twice(7);
    let b = down(3);
    println!();
    println!("{} {}", a, b);
    format!("done {}\n", a + b)
}
