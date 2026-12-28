// A wrapper that keeps `Into::into` given by its name, as `body.map_err(Into::into)`, boxed as a `dyn` of its trait: once
// for a conversion the program writes and twice around for `Box<dyn Error>`, as the bodies of an HTTP client are.
use std::error::Error;
use std::fmt;

trait Body {
    type Error;
    fn hint(&self) -> u32;
    fn poll(&mut self) -> Result<u32, Self::Error>;
    fn map_err<F, E>(self, f: F) -> MapErr<Self, F>
    where
        Self: Sized,
        F: FnMut(Self::Error) -> E,
    {
        MapErr::new(self, f)
    }
}

#[derive(Debug)]
struct Small(u8);

impl fmt::Display for Small {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "small {}", self.0)
    }
}

impl Error for Small {}

#[derive(Debug)]
struct Big(String);

impl From<Small> for Big {
    fn from(s: Small) -> Big {
        Big(format!("big {}", s.0))
    }
}

struct Chunk {
    left: u32,
}

impl Body for Chunk {
    type Error = Small;
    fn hint(&self) -> u32 {
        self.left
    }
    fn poll(&mut self) -> Result<u32, Small> {
        if self.left == 0 {
            return Err(Small(7));
        }
        self.left -= 1;
        Ok(self.left)
    }
}

struct MapErr<B, F> {
    inner: B,
    f: F,
}

impl<B, F> MapErr<B, F> {
    fn new(inner: B, f: F) -> Self {
        Self { inner, f }
    }
}

impl<B: Body, F: FnMut(B::Error) -> E, E> Body for MapErr<B, F> {
    type Error = E;
    fn hint(&self) -> u32 {
        self.inner.hint()
    }
    fn poll(&mut self) -> Result<u32, E> {
        match self.inner.poll() {
            Ok(n) => Ok(n),
            Err(e) => Err((self.f)(e)),
        }
    }
}

type Boxed = Box<dyn Body<Error = Big>>;

fn boxed<B>(b: B) -> Boxed
where
    B: Body + 'static,
    B::Error: Into<Big>,
{
    Box::new(MapErr {
        inner: b,
        f: Into::into,
    })
}

type Failure = Box<dyn Error + Send + Sync>;

struct Whole {
    inner: Box<dyn Body<Error = Failure>>,
}

impl Whole {
    fn of<T, E>(body: T) -> Whole
    where
        T: Body<Error = E> + 'static,
        E: Into<Failure> + 'static,
    {
        Whole::inside(body.map_err(Into::into))
    }

    fn inside<T, E>(body: T) -> Whole
    where
        T: Body<Error = E> + 'static,
        E: Into<Failure> + 'static,
    {
        Whole {
            inner: Box::new(body.map_err(Into::into)),
        }
    }
}

fn main() {
    let mut b = boxed(Chunk { left: 1 });
    println!("{} {:?} {:?}", b.hint(), b.poll(), b.poll());
    let mut w = Whole::of(Chunk { left: 2 });
    println!("{} {:?}", w.inner.hint(), w.inner.poll().ok());
    println!("{:?}", w.inner.poll().ok());
    match w.inner.poll() {
        Ok(n) => println!("{n}"),
        Err(e) => println!("{e}"),
    }
}
