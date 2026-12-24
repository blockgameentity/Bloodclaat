struct Point {
    x: u32,
}

fn pick(a: &mut Point, b: &mut Point, first: bool) {
    *if first { &mut a.x } else { &mut b.x } = 9;
}

fn made(n: u32) -> Option<(u32, u32)> {
    if n > 2 { Some((n, n + 1)) } else { None }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let count = std::env::args().count();
    println!("{args:?} {count}");
    let mut marked = 0;
    // SAFETY: one thread.
    unsafe { std::env::set_var("BC_SET", "there") };
    println!("{:?}", std::env::vars().find(|(n, _)| n == "BC_SET"));
    for (name, value) in std::env::vars() {
        if name == "HOME" {
            marked += value.len().min(1);
        }
    }
    let homes = std::env::vars().filter(|(n, _)| n == "HOME").count();
    println!("{marked} {homes}");
    let (mut a, mut b) = (Point { x: 1 }, Point { x: 2 });
    pick(&mut a, &mut b, false);
    println!("{} {}", a.x, b.x);
    for n in 1..5 {
        let Some((lo, hi)) = made(n) else {
            println!("no {n}");
            continue;
        };
        println!("{lo} {hi}");
    }
}
