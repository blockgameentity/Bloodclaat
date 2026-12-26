// A variant in a borrowed array literal kept in a local, as toml_parser's `expected` lists: the
// local is a view, through which Blood reads no enum for a leading-dot call.
pub enum Expected {
    Literal(&'static str),
    Other(u32),
}

pub struct Report {
    total: usize,
}

impl Report {
    pub fn with_expected(mut self, expected: &'static [Expected]) -> Report {
        for e in expected {
            match e {
                Expected::Literal(s) => self.total += s.len(),
                Expected::Other(n) => self.total += *n as usize,
            }
        }
        self
    }
}

fn check(s: &str) -> Report {
    const SYMBOL: &str = "abc";
    let report = Report { total: s.len() };
    if s.len() > 1 {
        let expected = &[Expected::Literal(SYMBOL)];
        return report.with_expected(expected);
    }
    report
}

pub fn run() -> String {
    format!("{} {}", check("xy").total, check("x").total)
}

fn main() {
    println!("{}", run());
}
