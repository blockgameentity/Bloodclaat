//! Two blocks of one function in a `const _` each declare a type of one name, which a method answers beside the
//! associated type of a parameter, as the `deserialize` of a derived enum's fields does: rustc prints both alike.
trait Source<'a> {
    type Error;
    fn number(self) -> Result<u32, Self::Error>;
}

trait Make<'a>: Sized {
    fn make<S: Source<'a>>(from: S) -> Result<Self, S::Error>;
    fn shown(&self) -> String;
}

trait Read<'a>: Sized {
    fn read<S: Source<'a>>(first: bool, from: S) -> Result<Self, S::Error>;
}

struct Text<'a>(&'a str);

impl<'a> Source<'a> for Text<'a> {
    type Error = String;
    fn number(self) -> Result<u32, String> {
        self.0.parse().map_err(|e| format!("{}: {e}", self.0))
    }
}

#[derive(Debug)]
struct Whole(String);

#[derive(Debug)]
struct Half(String);

const _: () = {
    impl<'a> Read<'a> for Whole {
        fn read<S: Source<'a>>(_: bool, from: S) -> Result<Self, S::Error> {
            Ok(Whole(from.number()?.to_string()))
        }
    }
};

const _: () = {
    impl<'a> Read<'a> for Half {
        fn read<S: Source<'a>>(first: bool, from: S) -> Result<Self, S::Error> {
            if first {
                enum Part {
                    Low(u32),
                    High,
                }
                impl<'a> Make<'a> for Part {
                    fn make<S: Source<'a>>(from: S) -> Result<Self, S::Error> {
                        let n = from.number()?;
                        Ok(if n < 10 { Part::Low(n) } else { Part::High })
                    }
                    fn shown(&self) -> String {
                        match self {
                            Part::Low(n) => format!("low {n}"),
                            Part::High => "high".to_string(),
                        }
                    }
                }
                let part: Part = Make::make(from)?;
                Ok(Half(part.shown()))
            } else {
                struct Part(u32, u32);
                impl<'a> Make<'a> for Part {
                    fn make<S: Source<'a>>(from: S) -> Result<Self, S::Error> {
                        let n = from.number()?;
                        Ok(Part(n / 2, n % 2))
                    }
                    fn shown(&self) -> String {
                        format!("{} and {}", self.0, self.1)
                    }
                }
                let part: Part = Make::make(from)?;
                Ok(Half(part.shown()))
            }
        }
    }
};

fn main() {
    for text in ["7", "71", "x"] {
        println!(
            "{:?} {:?}",
            Half::read(true, Text(text)),
            Half::read(false, Text(text))
        );
        println!("{:?}", Whole::read(true, Text(text)));
    }
}
