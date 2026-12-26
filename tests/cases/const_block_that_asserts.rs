// A `const` block that only asserts, of the parameters of its function or type, runs as the program is
// compiled: time's `ascii_char` and every method of deranged's integers begin with one.
#[derive(Clone, Copy)]
struct Ranged<const MIN: u8, const MAX: u8>(u8);

impl<const MIN: u8, const MAX: u8> Ranged<MIN, MAX> {
    const ORDERED: () = assert!(MIN <= MAX);

    const fn new(value: u8) -> Option<Self> {
        const { assert!(MIN <= MAX); }
        if value < MIN || value > MAX { None } else { Some(Self(value)) }
    }

    fn get(self) -> u8 {
        let () = Self::ORDERED;
        const {
            assert!(MIN <= MAX);
            assert!(MAX < 200, "too much");
        }
        self.0
    }
}

fn ascii_char<const CHAR: u8>(input: &[u8]) -> Option<(&[u8], ())> {
    const {
        assert!(CHAR.is_ascii_graphic() || CHAR.is_ascii_whitespace());
    }
    match input {
        [c, remaining @ ..] if *c == CHAR => Some((remaining, ())),
        _ => None,
    }
}

fn wide<const N: usize>() -> usize {
    const { assert!(N > 0) }
    // One with a value is a value.
    const { 3 + 4 }
}

fn after_colon(input: &[u8], on: bool) -> &[u8] {
    let mut input = input;
    if on && let Some((rest, ())) = ascii_char::<b':'>(input) {
        input = rest;
    }
    input
}

fn main() {
    for n in [0, 1, 12, 13] {
        println!("{:?}", Ranged::<1, 12>::new(n).map(|r| r.get()));
    }
    println!("{:?} {:?}", ascii_char::<b':'>(b":30"), ascii_char::<b'-'>(b":30"));
    println!("{:?} {:?} {:?}", after_colon(b":30", true), after_colon(b":30", false), after_colon(b"30", true));
    println!("{}", wide::<2>());
}
