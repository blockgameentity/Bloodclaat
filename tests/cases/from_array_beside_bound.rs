#[derive(Clone, Debug)]
struct Possible(String);

impl From<&'static str> for Possible {
    fn from(s: &'static str) -> Self {
        Possible(s.to_string())
    }
}

trait Typed: Clone {
    fn parse(&self, s: &str) -> Option<String>;
}

#[derive(Clone)]
struct Upper;

impl Typed for Upper {
    fn parse(&self, s: &str) -> Option<String> {
        Some(s.to_uppercase())
    }
}

#[derive(Clone)]
struct OneOf(Vec<Possible>);

impl<P: Into<Possible>, const C: usize> From<[P; C]> for OneOf {
    fn from(values: [P; C]) -> Self {
        let mut all: Vec<Possible> = values.into_iter().map(|v| v.into()).collect();
        all.truncate(C.min(9));
        OneOf(all)
    }
}

impl Typed for OneOf {
    fn parse(&self, s: &str) -> Option<String> {
        self.0.iter().find(|p| p.0 == s).map(|p| p.0.clone())
    }
}

trait Any {
    fn any(&self, s: &str) -> Option<String>;
}

impl<P: Typed> Any for P {
    fn any(&self, s: &str) -> Option<String> {
        self.parse(s)
    }
}

struct Parser(Box<dyn Any>);

impl<P: Typed + 'static> From<P> for Parser {
    fn from(p: P) -> Self {
        Parser(Box::new(p))
    }
}

impl<P: Into<Possible>, const C: usize> From<[P; C]> for Parser {
    fn from(values: [P; C]) -> Self {
        let inner = OneOf::from(values);
        Self::from(inner)
    }
}

fn arg(p: impl Into<Parser>) -> Parser {
    p.into()
}

fn main() {
    for p in [arg(Upper), arg(["-"]), arg(["a", "b"])] {
        println!("{:?} {:?}", p.0.any("-"), p.0.any("b"));
    }
}
