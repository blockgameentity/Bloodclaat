//! An associated constant that is a slice and names a constant of the module, as base64ct's `DECODER`,
//! beside one that writes the list itself.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Step { Range(u8, u8), Eq(u8) }

trait Alphabet {
    const DECODER: &'static [Step];
    const NAMES: &'static [&'static str];
    fn passes() -> usize { Self::DECODER.len() }
}

const DECODER: &[Step] = &[Step::Range(65, 90), Step::Eq(43)];
const NAMES: &[&str] = &["std", "url"];

struct Standard;
struct Url;

impl Alphabet for Standard {
    const DECODER: &'static [Step] = DECODER;
    const NAMES: &'static [&'static str] = NAMES;
}

impl Alphabet for Url {
    const DECODER: &'static [Step] = &[Step::Eq(45)];
    const NAMES: &'static [&'static str] = &[];
}

fn show<A: Alphabet>() -> String {
    format!("{} {:?} {:?};", A::passes(), A::DECODER.iter().rev().next(), A::NAMES)
}

pub fn run() -> String { show::<Standard>() + &show::<Url>() }
