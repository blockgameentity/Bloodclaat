#[derive(Clone)]
struct Parser {
    text: Vec<u8>,
    at: usize,
}

#[derive(Clone)]
struct Broken(u32);

impl Parser {
    fn digit(&mut self) -> Result<u32, Broken> {
        match self.text.get(self.at) {
            Some(&c) if c.is_ascii_digit() => {
                self.at += 1;
                Ok((c - b'0') as u32)
            }
            _ => Err(Broken(self.at as u32)),
        }
    }

    fn eat(&mut self, c: u8) -> bool {
        if self.text.get(self.at) == Some(&c) {
            self.at += 1;
            return true;
        }
        false
    }
}

struct Printer {
    parser: Result<Parser, Broken>,
    out: String,
    errors: u32,
}

macro_rules! parse {
    ($printer:ident, $method:ident $(($($arg:expr),*))*) => {
        match $printer.parser {
            Ok(ref mut parser) => match parser.$method($($($arg),*)*) {
                Ok(x) => x,
                Err(err) => {
                    $printer.note("bad");
                    $printer.parser = Err(err);
                    return;
                }
            },
            Err(_) => return $printer.note("gone"),
        }
    };
}

impl Printer {
    fn note(&mut self, text: &str) {
        self.out.push_str(text);
        self.errors += 1;
    }

    /// The write after the call must win over the parser the call went on with.
    fn number(&mut self) {
        let d = parse!(self, digit);
        self.out.push_str(&d.to_string());
    }

    fn comma(&mut self) -> bool {
        match self.parser {
            Ok(ref mut parser) => match parser.eat(b',') {
                true => {
                    self.note(";");
                    true
                }
                false => false,
            },
            Err(_) => false,
        }
    }
}

pub fn run() -> String {
    let mut all = String::new();
    for text in ["1,23x4", "9", ""] {
        let parser = Parser { text: text.as_bytes().to_vec(), at: 0 };
        let mut p = Printer { parser: Ok(parser), out: String::new(), errors: 0 };
        for _ in 0..6 {
            p.number();
            p.comma();
        }
        let at = match p.parser {
            Ok(ref parser) => parser.at as u32,
            Err(Broken(at)) => at + 100,
        };
        all.push_str(&format!("{} {} {at}\n", p.out, p.errors));
    }
    all
}
