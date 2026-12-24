// A function's chain written where it is called numbers the function's locals and its closures' as
// the caller numbers its own: the closure's parameter is no capture, and the caller's locals keep
// their values.
struct Scale {
    by: u32,
}

impl Scale {
    fn scaled(&self, from: u32, to: u32) -> impl Iterator<Item = u32> + '_ {
        let step = from + 1;
        (0..to).map(move |i| i * self.by + step)
    }
}

fn synthetic(n: u32) -> impl Iterator<Item = u32> {
    (0..n).map(|i| (i * 37 + 11) % 256)
}

fn first_two(mut it: impl Iterator<Item = u32>) -> (Option<u32>, Option<u32>) {
    (it.next(), it.next())
}

fn main() {
    let a = 1u32;
    let b = 2u32;
    let c = 3u32;
    let d = 4u32;
    let scale = Scale { by: 10 };
    let e = 5u32;
    let esc: String = synthetic(4).map(|b| format!("{b:02x}")).collect();
    println!("{esc}");
    println!("{:?}", first_two(synthetic(5)));
    let held: Vec<u32> = scale.scaled(a, 4).collect();
    println!("{held:?}");
    println!("{:?}", first_two(scale.scaled(b, 3)));
    println!("{a} {b} {c} {d} {e} {}", scale.by);
}
