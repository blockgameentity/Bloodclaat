// A trait with methods that name Self, implemented for Infallible, which there is no value of, as
// clap implements FromArgMatches for it.
use std::convert::Infallible;

trait Read: Sized {
    fn read(text: &str) -> Result<Self, String>;
    fn update(&mut self, text: &str) -> Result<(), String>;
    fn read_again(text: &str) -> Result<Self, String> {
        Self::read(text)
    }
}

impl Read for Infallible {
    fn read(text: &str) -> Result<Self, String> {
        Err(format!("nothing reads {text}"))
    }
    fn update(&mut self, _text: &str) -> Result<(), String> {
        unreachable!()
    }
}

struct Line(String);

impl Read for Line {
    fn read(text: &str) -> Result<Self, String> {
        Ok(Line(text.to_string()))
    }
    fn update(&mut self, text: &str) -> Result<(), String> {
        self.0.push_str(text);
        Ok(())
    }
}

fn main() {
    let mut line = Line::read_again("one").unwrap();
    line.update(" two").unwrap();
    println!("{}", line.0);
}
