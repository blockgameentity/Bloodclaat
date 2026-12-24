use std::error::Error;
use std::fmt;

#[derive(Debug)]
struct Parse {
    at: u32,
}

impl fmt::Display for Parse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bad input at {}", self.at)
    }
}

impl Error for Parse {}

#[derive(Debug)]
enum Load {
    Read(Parse),
    Empty,
}

impl fmt::Display for Load {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Load::Read(_) => f.write_str("cannot read"),
            Load::Empty => f.write_str("empty"),
        }
    }
}

impl Error for Load {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Load::Read(e) => Some(e),
            Load::Empty => None,
        }
    }
}

fn parse(n: u32) -> Result<u32, Parse> {
    if n > 9 { Err(Parse { at: n }) } else { Ok(n * 2) }
}

fn load(n: u32) -> Result<u32, Box<dyn Error>> {
    if n == 0 {
        return Err(Box::new(Load::Empty));
    }
    if n == 1 {
        return Err("one is not allowed".into());
    }
    if n == 2 {
        return Err(From::from(format!("got {n}")));
    }
    if n == 3 {
        parse(30).map_err(Load::Read)?;
    }
    Ok(parse(n)?)
}

fn chain(e: &dyn Error) -> String {
    let mut out = e.to_string();
    let mut next = e.source();
    while let Some(cause) = next {
        out.push_str(": ");
        out.push_str(&cause.to_string());
        next = cause.source();
    }
    out
}

#[derive(Debug)]
struct Context {
    what: &'static str,
    cause: Box<dyn Error + Send + Sync>,
}

impl fmt::Display for Context {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "while {}: {}", self.what, self.cause)
    }
}

impl Error for Context {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.cause.as_ref())
    }
}

fn number(s: &str) -> Result<u32, Box<dyn Error + Send + Sync>> {
    if s.is_empty() {
        return Err(std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "nothing to read").into());
    }
    Ok(s.parse::<u32>()?)
}

fn wrapped(s: &str) -> Result<u32, Box<dyn Error>> {
    match number(s) {
        Ok(v) => Ok(v),
        Err(cause) => Err(Box::new(Context { what: "reading", cause })),
    }
}

fn main() {
    for s in ["7", "", "x"] {
        match wrapped(s) {
            Ok(v) => println!("ok {v}"),
            Err(e) => println!("{e} | {e:?} | {}", chain(&*e)),
        }
    }
    let lone = Parse { at: 1 };
    let held = Load::Read(Parse { at: 2 });
    println!("{} {}", lone.source().is_none(), held.source().map(|c| c.to_string()).unwrap_or_default());
    let e: Box<dyn Error> = "pad".into();
    println!("[{e:>6}] [{:<5}] {}", e, e.to_string().len());
    for n in [0, 1, 2, 3, 4, 12] {
        match load(n) {
            Ok(v) => println!("{n} ok {v}"),
            Err(e) => println!("{n} {e} | {e:?} | {}", chain(e.as_ref())),
        }
    }
}
