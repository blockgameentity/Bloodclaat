//! A `&mut` of a field answered by a trait method of a concrete type, and written through.

pub struct Options {
    upper: bool,
    names: Vec<String>,
}

pub struct Printer {
    options: Options,
    count: u32,
}

pub trait Configured {
    fn options_mut(&mut self) -> &mut Options;
    fn count_mut(&mut self) -> &mut u32;
}

impl Configured for Printer {
    fn options_mut(&mut self) -> &mut Options {
        &mut self.options
    }
    fn count_mut(&mut self) -> &mut u32 {
        &mut self.count
    }
}

pub fn run() -> String {
    let mut p = Printer { options: Options { upper: false, names: Vec::new() }, count: 1 };
    p.options_mut().upper = true;
    p.options_mut().names.push("a".to_string());
    Configured::options_mut(&mut p).names.push("b".to_string());
    *p.count_mut() += 4;
    format!("{} {} {}", p.options.upper, p.options.names.join(","), p.count)
}
