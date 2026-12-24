//! A library the build asks for, which no `#[link]` names: the package has to name it too.
unsafe extern "C" {
    safe fn lround(x: f64) -> i64;
}

pub fn run() -> String {
    format!("{} {}", lround(2.5), lround(-2.5))
}
