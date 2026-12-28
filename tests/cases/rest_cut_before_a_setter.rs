// A function that hands a value to a closure answers the rest of the input, cut further than it was given.
struct Item<'a>(&'a [u8], u8);

impl<'a> Item<'a> {
    fn consume(mut self, f: impl FnOnce(u8) -> Option<()>) -> Option<&'a [u8]> {
        self.0 = &self.0[1..];
        f(self.1)?;
        Some(self.0)
    }
}

#[derive(Debug, Default)]
struct Parsed {
    hour: Option<u8>,
    seen: String,
}

impl Parsed {
    fn set_hour(&mut self, value: u8) -> Option<()> {
        self.seen.push(char::from(b'a' + value % 26));
        if value > 23 {
            return None;
        }
        self.hour = Some(value);
        Some(())
    }
}

fn first(input: &[u8]) -> Option<Item<'_>> {
    if input.len() < 2 {
        return None;
    }
    Some(Item(&input[1..], input[0]))
}

fn hours<'a>(input: &'a [u8], parsed: &mut Parsed) -> Option<&'a [u8]> {
    let mut left = first(input).and_then(|item| item.consume(|hour| parsed.set_hour(hour)))?;
    if let Some(item) = first(left) {
        left = item.consume(|hour| parsed.set_hour(hour))?;
    }
    let _ = parsed.set_hour(left.len() as u8);
    Some(left)
}

fn main() {
    for input in [&[7u8, 1, 9, 2, 5][..], &[30, 1, 2], &[4, 5], &[1], &[3, 0, 99, 1]] {
        let mut parsed = Parsed::default();
        let left = hours(input, &mut parsed).map(|rest| rest.to_vec());
        println!("{input:?} {left:?} {parsed:?}");
    }
}
