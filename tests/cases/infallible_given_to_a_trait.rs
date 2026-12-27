//! `Infallible` as what a trait's type is: inside a `Result` of its methods, asked for by a bound on that type, behind
//! `dyn`, from a conversion that cannot fail, and for a type that a method takes alone.
use std::convert::Infallible;
use std::fmt::{Debug, Display};

trait Value: Sized {
    type Error: Display + Debug + Clone;
    fn made(from: u32) -> Result<Self, Self::Error>;
}

impl Value for u32 {
    type Error = Infallible;
    fn made(from: u32) -> Result<Self, Self::Error> {
        u32::try_from(from)
    }
}

impl Value for char {
    type Error = Infallible;
    fn made(from: u32) -> Result<Self, Self::Error> {
        char::try_from(from as u8)
    }
}

impl Value for u8 {
    type Error = String;
    fn made(from: u32) -> Result<Self, Self::Error> {
        if from < 256 { Ok(from as u8) } else { Err(format!("{from} is too large")) }
    }
}

fn told<T: Value + Debug>(from: u32) -> String {
    match T::made(from) {
        Ok(v) => format!("{v:?}"),
        Err(e) => format!("{e} {e:?}"),
    }
}

fn all<T: Value>(from: &[u32]) -> Result<Vec<T>, T::Error> {
    from.iter().map(|n| T::made(*n)).collect()
}

struct List<T> {
    of: Vec<T>,
}

impl<T> List<T>
where
    T: Value + Clone,
{
    fn first(&self, other: u32) -> Result<T, T::Error> {
        match self.of.first() {
            Some(v) => Ok(v.clone()),
            None => T::made(other),
        }
    }
}

trait Source {
    type Error;
    fn next(&mut self) -> Result<Option<u8>, Self::Error>;
}

struct Down(u8);

impl Source for Down {
    type Error = Infallible;
    fn next(&mut self) -> Result<Option<u8>, Infallible> {
        self.0 -= 1;
        Ok(Some(self.0).filter(|n| *n > 0))
    }
}

struct Once(bool);

impl Source for Once {
    type Error = Infallible;
    fn next(&mut self) -> Result<Option<u8>, Infallible> {
        Ok(std::mem::take(&mut self.0).then_some(7))
    }
}

fn drain(from: &mut dyn Source<Error = Infallible>) -> usize {
    let mut n = 0;
    while let Ok(Some(_)) = from.next() {
        n += 1;
    }
    n
}

trait Writes {
    type Error;
    fn lent(&self) -> Option<Result<&str, (Self::Error, &str)>>;
    fn text(&self) -> Result<String, (Self::Error, String)> {
        match self.lent() {
            Some(Ok(s)) => Ok(s.to_string()),
            Some(Err((e, s))) => Err((e, s.to_string())),
            None => Ok("none".to_string()),
        }
    }
}

struct Plain(String);

impl Writes for Plain {
    type Error = Infallible;
    fn lent(&self) -> Option<Result<&str, (Infallible, &str)>> {
        if self.0.is_empty() { None } else { Some(Ok(&self.0)) }
    }
    fn text(&self) -> Result<String, (Infallible, String)> {
        Ok(self.0.clone())
    }
}

struct Checked(String);

impl Writes for Checked {
    type Error = usize;
    fn lent(&self) -> Option<Result<&str, (usize, &str)>> {
        Some(if self.0.len() > 2 { Err((self.0.len(), &self.0)) } else { Ok(&self.0) })
    }
}

fn written<W: Writes>(of: &W) -> String {
    match of.text() {
        Ok(s) => format!("{s} {}", of.lent().is_some()),
        Err((_, s)) => format!("not {s}"),
    }
}

trait Reports {
    type Fault;
    fn check(&self) -> Result<u8, Self::Fault>;
    fn text(&self, fault: Self::Fault) -> String;
}

struct Fine(u8);

impl Reports for Fine {
    type Fault = String;
    fn check(&self) -> Result<u8, String> {
        if self.0 > 3 { Ok(self.0) } else { Err("small".to_string()) }
    }
    fn text(&self, fault: String) -> String {
        format!("fault: {fault}")
    }
}

struct Always;

impl Reports for Always {
    type Fault = Infallible;
    fn check(&self) -> Result<u8, Infallible> {
        Ok(1)
    }
    fn text(&self, fault: Infallible) -> String {
        match fault {}
    }
}

fn report<R: Reports>(of: &R) -> String {
    match of.check() {
        Ok(n) => n.to_string(),
        Err(e) => of.text(e),
    }
}

pub fn run() -> String {
    let list = List { of: vec!['x'] };
    let none = List::<u32> { of: vec![] };
    format!(
        "{} {} {} {} {:?} {:?} {:?} {:?} {} {} {} {} {} {} {} {}",
        told::<u32>(300),
        told::<char>(65),
        told::<u8>(300),
        told::<u8>(30),
        all::<u32>(&[1, 2]),
        all::<u8>(&[1, 256]),
        list.first(5),
        none.first(5),
        drain(&mut Down(4)),
        drain(&mut Once(true)),
        report(&Fine(2)),
        report(&Fine(9)),
        report(&Always),
        written(&Plain("ab".to_string())),
        written(&Checked("ab".to_string())),
        written(&Checked("abc".to_string())),
    )
}
