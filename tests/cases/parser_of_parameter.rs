// clap's `value_parser!`: which `impl` answers is told by how often the type is borrowed, the last one
// for whatever parses itself, and that takes `T::from_str` as a function pointer.
use std::any::Any;
use std::error::Error;
use std::fmt;
use std::marker::PhantomData;
use std::str::FromStr;
use std::sync::Arc;

type Failure = Box<dyn Error + Send + Sync + 'static>;

trait AnyParser: Send + Sync + 'static {
    fn parse_any(&self, text: &str) -> Result<Box<dyn Any + Send + Sync>, String>;
    fn parse_from(&self, text: &str, _source: u8) -> Result<Box<dyn Any + Send + Sync>, String> {
        self.parse_any(text)
    }
}

trait Typed: Clone + Send + Sync + 'static {
    type Value: Any + Send + Sync + Clone;
    fn parse_ref(&self, text: &str) -> Result<Self::Value, String>;
    fn parse_ref_from(&self, text: &str, _source: u8) -> Result<Self::Value, String> {
        self.parse_ref(text)
    }
}

impl<F, T, E> Typed for F
where
    F: Fn(&str) -> Result<T, E> + Clone + Send + Sync + 'static,
    E: Into<Failure>,
    T: Any + Send + Sync + Clone,
{
    type Value = T;
    fn parse_ref(&self, text: &str) -> Result<T, String> {
        println!("a function reads {text}");
        (self)(text).map_err(|e| {
            let e: Failure = e.into();
            format!("invalid value '{text}': {e}")
        })
    }
}

impl<P: Typed> AnyParser for P {
    fn parse_any(&self, text: &str) -> Result<Box<dyn Any + Send + Sync>, String> {
        let value = self.parse_ref(text)?;
        Ok(Box::new(value))
    }
    fn parse_from(&self, text: &str, source: u8) -> Result<Box<dyn Any + Send + Sync>, String> {
        let value = Typed::parse_ref_from(self, text, source)?;
        Ok(Box::new(value))
    }
}

// Prints as it parses, so the methods of both traits do more than answer.
#[derive(Clone)]
struct Loud {
    name: String,
}

impl Typed for Loud {
    type Value = usize;
    fn parse_ref(&self, text: &str) -> Result<usize, String> {
        println!("{} reads {text}", self.name);
        if text.is_empty() { Err("nothing".to_string()) } else { Ok(text.len()) }
    }
}

#[derive(Clone)]
struct Parser(Arc<dyn AnyParser>);

impl Parser {
    fn new<P: Typed>(parser: P) -> Self {
        Parser(Arc::new(parser))
    }
}

struct Infer<T>(PhantomData<T>);

impl<T> Infer<T> {
    fn new() -> Self {
        Infer(PhantomData)
    }
}

trait Known {
    fn parser() -> Parser;
}

fn yes(s: &str) -> Result<bool, String> {
    if s == "yes" { Ok(true) } else { Err(format!("{s} is no yes")) }
}

impl Known for bool {
    fn parser() -> Parser {
        let named: fn(&str) -> Result<bool, String> = yes;
        Parser::new(named)
    }
}

trait ByFactory {
    fn value_parser(&self) -> Parser;
}

impl<P: Known> ByFactory for &Infer<P> {
    fn value_parser(&self) -> Parser {
        P::parser()
    }
}

trait ByFromStr {
    fn value_parser(&self) -> Parser;
}

impl<T> ByFromStr for Infer<T>
where
    T: FromStr + Any + Clone + Send + Sync + 'static,
    <T as FromStr>::Err: Into<Failure>,
{
    fn value_parser(&self) -> Parser {
        let func: fn(&str) -> Result<T, <T as FromStr>::Err> = T::from_str;
        Parser::new(func)
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Pair(u8, u8);

#[derive(Debug)]
struct NoPair;

impl fmt::Display for NoPair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "two numbers with a dash are wanted")
    }
}

impl Error for NoPair {}

impl FromStr for Pair {
    type Err = NoPair;
    fn from_str(s: &str) -> Result<Self, NoPair> {
        let (a, b) = s.split_once('-').ok_or(NoPair)?;
        Ok(Pair(a.parse().map_err(|_| NoPair)?, b.parse().map_err(|_| NoPair)?))
    }
}

fn show<T: Any + fmt::Debug>(parser: &Parser, text: &str) {
    match parser.0.parse_from(text, 3) {
        Ok(value) => match value.downcast_ref::<T>() {
            Some(v) => println!("{text}: {v:?}"),
            None => println!("{text}: another type"),
        },
        Err(e) => println!("{e}"),
    }
}

fn main() {
    let load = {
        let auto = Infer::<f64>::new();
        (&&auto).value_parser()
    };
    show::<f64>(&load, "0.75");
    show::<f64>(&load.clone(), "much");
    show::<bool>(&load, "1");
    let pair = {
        let auto = Infer::<Pair>::new();
        (&&auto).value_parser()
    };
    show::<Pair>(&pair, "3-4");
    show::<Pair>(&pair, "34");
    let flag = {
        let auto = Infer::<bool>::new();
        (&&auto).value_parser()
    };
    show::<bool>(&flag, "yes");
    show::<bool>(&flag, "no");
    let loud = Parser::new(Loud { name: "it".to_string() });
    show::<usize>(&loud, "four");
    show::<usize>(&loud, "");
    println!("{}", loud.0.parse_any("five5").is_ok());
}
