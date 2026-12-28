//@ gap: Parsed.parse: a part of a list of bytes set anew in a loop by what changes a struct of bytes
// The rest of the input after each part, read into a struct with a `u8`, as time's `Parsed::parse_v3_inner`.
#[derive(Default, Debug)]
struct Parsed {
    day: Option<u8>,
}
enum Part {
    Day,
    Skip(usize),
    All(Vec<Part>),
}
impl Parsed {
    fn parse<'a>(&mut self, mut input: &'a [u8], part: &Part) -> Result<&'a [u8], u8> {
        match part {
            Part::Day => {
                self.day = Some(*input.first().ok_or(1)?);
                Ok(&input[1..])
            }
            Part::Skip(n) => input.get(*n..).ok_or(2),
            Part::All(parts) => {
                for p in parts {
                    input = self.parse(input, p)?;
                }
                Ok(input)
            }
        }
    }
}
fn main() {
    let mut p = Parsed::default();
    println!(
        "{:?}",
        p.parse(
            b"abcd",
            &Part::All(vec![Part::Skip(1), Part::Day, Part::Skip(1)])
        )
    );
    println!("{p:?}");
}
