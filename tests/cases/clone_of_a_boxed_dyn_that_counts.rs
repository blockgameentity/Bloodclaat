//! A boxed `dyn` cloned by a method of its trait, where one type behind it has a `Clone` that counts: a copy of what holds it would not count.
//@ gap: a clone of what holds a type with a `Clone` of its own
trait Step {
    fn step(&mut self) -> u32;
    fn clone_any(&self) -> Box<dyn Step>;
}

trait Plain {
    fn next(&mut self) -> u32;
}

impl<P: Plain + Clone + 'static> Step for P {
    fn step(&mut self) -> u32 {
        self.next()
    }
    fn clone_any(&self) -> Box<dyn Step> {
        Box::new(self.clone())
    }
}

struct Up(u32);

impl Clone for Up {
    fn clone(&self) -> Self {
        println!("up is cloned");
        Up(self.0 + 100)
    }
}

impl Plain for Up {
    fn next(&mut self) -> u32 {
        self.0 += 1;
        self.0
    }
}

#[derive(Clone)]
struct Twice {
    seen: Vec<u32>,
}

impl Plain for Twice {
    fn next(&mut self) -> u32 {
        let next = self.seen.last().map_or(1, |n| n * 2);
        self.seen.push(next);
        next
    }
}

enum Kind {
    None,
    Fixed(u32),
    Other(Box<dyn Step>),
}

struct Parser(Kind);

impl Clone for Parser {
    fn clone(&self) -> Self {
        Self(match &self.0 {
            Kind::None => Kind::None,
            Kind::Fixed(n) => Kind::Fixed(*n),
            Kind::Other(o) => Kind::Other(o.clone_any()),
        })
    }
}

impl Parser {
    fn ask(&mut self) -> u32 {
        match &mut self.0 {
            Kind::None => 0,
            Kind::Fixed(n) => *n,
            Kind::Other(o) => o.step(),
        }
    }
}

#[derive(Clone)]
struct Arg {
    name: String,
    parser: Option<Parser>,
}

fn show(args: &mut [Arg]) {
    for a in args {
        println!("{} {:?}", a.name, a.parser.as_mut().map(|p| p.ask()));
    }
}

fn main() {
    let mut args = vec![
        Arg { name: "none".to_string(), parser: Some(Parser(Kind::None)) },
        Arg { name: "fixed".to_string(), parser: Some(Parser(Kind::Fixed(4))) },
        Arg { name: "up".to_string(), parser: Some(Parser(Kind::Other(Box::new(Up(6))))) },
        Arg { name: "twice".to_string(), parser: Some(Parser(Kind::Other(Box::new(Twice { seen: vec![] })))) },
        Arg { name: "bare".to_string(), parser: None },
    ];
    show(&mut args);
    let mut other = args.clone();
    show(&mut other);
    show(&mut other);
    let mut one = args[3].clone();
    println!("{:?}", one.parser.as_mut().map(|p| p.ask()));
    show(&mut args);
}
