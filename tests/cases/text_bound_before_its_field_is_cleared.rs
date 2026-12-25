// A reference to text bound out of a field that the arm then clears, as clap_lex's ShortFlags.
struct Flags<'s> {
    count: u32,
    suffix: Option<&'s str>,
}

impl<'s> Flags<'s> {
    fn next_flag(&mut self) -> Option<Result<u32, &'s str>> {
        if self.count > 0 {
            self.count -= 1;
            return Some(Ok(self.count));
        }
        if let Some(suffix) = self.suffix {
            self.suffix = None;
            return Some(Err(suffix));
        }
        None
    }

    fn rest(&mut self) -> Option<&'s str> {
        if let Some(suffix) = self.suffix {
            self.suffix = None;
            return Some(suffix);
        }
        None
    }
}

fn main() {
    let text = String::from("tail");
    let mut f = Flags { count: 2, suffix: Some(&text) };
    while let Some(x) = f.next_flag() {
        println!("{x:?}");
    }
    let mut g = Flags { count: 0, suffix: Some(&text) };
    println!("{:?} {:?}", g.rest(), g.rest());
}
