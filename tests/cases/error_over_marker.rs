// A generic error that holds a `dyn Error` as its source, itself seen as `dyn Error`, as clap's is.
use std::error::Error as StdError;
use std::fmt;
use std::marker::PhantomData;

trait Formatter {
    fn mark() -> &'static str;
}

struct Rich;
struct Plain;

impl Formatter for Rich {
    fn mark() -> &'static str {
        "!"
    }
}

impl Formatter for Plain {
    fn mark() -> &'static str {
        "."
    }
}

struct Error<F: Formatter = Rich> {
    inner: Box<Inner>,
    phantom: PhantomData<F>,
}

#[derive(Debug)]
struct Inner {
    message: String,
    source: Option<Box<dyn StdError + Send + Sync>>,
}

impl<F: Formatter> Error<F> {
    fn new(message: &str) -> Self {
        Error { inner: Box::new(Inner { message: message.to_string(), source: None }), phantom: PhantomData }
    }

    fn because(mut self, source: Box<dyn StdError + Send + Sync>) -> Self {
        self.inner.source = Some(source);
        self
    }

    fn apply<G: Formatter>(self) -> Error<G> {
        Error { inner: self.inner, phantom: PhantomData }
    }
}

impl<F: Formatter> fmt::Debug for Error<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}

impl<F: Formatter> fmt::Display for Error<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.inner.message, F::mark())
    }
}

impl<F: Formatter> StdError for Error<F> {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.inner.source.as_ref().map(|e| e.as_ref() as _)
    }
}

impl<F: Formatter> From<fmt::Error> for Error<F> {
    fn from(e: fmt::Error) -> Self {
        Self::new("format").because(Box::new(e))
    }
}

fn parse(n: i32) -> Result<i32, Error> {
    match n {
        0 => Err(Error::new("zero")),
        1 => Err(Error::new("one").because("cause".into())),
        2 => Err(fmt::Error.into()),
        3 => Err(Error::<Plain>::new("three").apply()),
        _ => Ok(n),
    }
}

fn start(n: i32) -> Result<i32, Box<dyn StdError>> {
    let v = parse(n)?;
    Ok(v + 1)
}

fn main() {
    for n in 0..5 {
        match start(n) {
            Ok(v) => println!("{v}"),
            Err(e) => println!("{e} {e:?} {:?}", e.source().map(|s| s.to_string())),
        }
    }
    println!("{}", Error::<Plain>::new("last"));
}
