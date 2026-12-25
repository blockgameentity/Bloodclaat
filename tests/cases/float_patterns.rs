// A constant of a float as a pattern, which Blood has none of: compared as Rust compares it, so
// `0.0` takes `-0.0` and nothing takes a NaN.
const HALF: f64 = 0.5;

fn border(c: (f32, f32, f32, f32)) -> u32 {
    let [r, g, b, a] = [c.0, c.1, c.2, c.3];
    match (r, g, b, a) {
        (0.0, 0.0, 0.0, 0.0) => 0,
        (0.0, 0.0, 0.0, 1.0) => 1,
        (1.0, 1.0, 1.0, 1.0) => 2,
        _ => 3,
    }
}

fn clamp(x: f32) -> Option<f32> {
    match x {
        0.0 => None,
        c if c.is_finite() => Some(c.abs()),
        _ => None,
    }
}

fn kind(x: f64) -> &'static str {
    match x {
        HALF | -1.5 => "listed",
        _ => "other",
    }
}

fn main() {
    for c in [(0.0, -0.0, 0.0, 0.0), (0.0, 0.0, 0.0, 1.0), (1.0, 1.0, 1.0, 1.0), (f32::NAN, 0.0, 0.0, 0.0)] {
        println!("{}", border(c));
    }
    println!("{:?} {:?} {:?} {:?}", clamp(0.0), clamp(-0.0), clamp(-2.5), clamp(f32::INFINITY));
    for x in [0.5, -1.5, 2.0, f64::NAN] {
        println!("{} {}", kind(x), matches!(x, -1.5));
    }
}
