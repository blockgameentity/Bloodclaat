//! A `let .. else` whose block only panics, in a function that returns a value.
fn second(xs: &[u32]) -> u32 {
    let Some(x) = xs.get(1) else { panic!("too short") };
    *x * 2
}

pub fn run() -> String {
    format!("{}\n", second(&[1, 2, 3]))
}
