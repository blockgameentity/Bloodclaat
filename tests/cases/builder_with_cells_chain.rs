//! A builder with cells in it, made, set and used in one chain that may fail.
use std::cell::RefCell;

#[derive(Clone, Debug, Default)]
struct Config {
    limit: Option<usize>,
}

#[derive(Clone, Debug)]
struct Builder {
    names: Vec<String>,
}

#[derive(Clone, Debug)]
struct Compiler {
    config: Config,
    builder: RefCell<Builder>,
    seen: RefCell<usize>,
}

impl Compiler {
    fn new() -> Compiler {
        Compiler { config: Config::default(), builder: RefCell::new(Builder { names: vec![] }), seen: RefCell::new(0) }
    }

    fn configure(&mut self, config: Config) -> &mut Compiler {
        self.config = Config { limit: config.limit.or(self.config.limit) };
        self
    }

    fn build(&self, words: &[&str]) -> Result<Vec<String>, String> {
        self.builder.borrow_mut().names.clear();
        for w in words {
            *self.seen.borrow_mut() += 1;
            if self.config.limit.map_or(false, |l| *self.seen.borrow() > l) {
                return Err(format!("too many: {w}"));
            }
            self.builder.borrow_mut().names.push(w.to_uppercase());
        }
        Ok(self.builder.borrow().names.clone())
    }
}

#[derive(Debug)]
struct Failed(String);

impl Failed {
    fn new(why: String) -> Failed {
        Failed(why)
    }
}

struct Outer {
    compiler: Compiler,
}

impl Outer {
    fn new() -> Outer {
        Outer { compiler: Compiler::new() }
    }

    fn configure(&mut self, limit: usize) -> &mut Outer {
        self.compiler.configure(Config { limit: Some(limit) });
        self
    }

    fn run(&self, words: &[&str]) -> Result<usize, String> {
        self.compiler.build(words).map(|w| w.len())
    }
}

fn once(config: &Config, words: &[&str]) -> Result<Vec<String>, Failed> {
    let made = Compiler::new().configure(config.clone()).build(words).map_err(Failed::new)?;
    let both = if words.len() > 1 {
        let other = Compiler::new()
            .configure(Config { limit: Some(1) })
            .build(&words[1..])
            .map_err(Failed::new)?;
        (Some(other), made.len())
    } else {
        (None, 0)
    };
    println!("{both:?}");
    Ok(made)
}

fn wrapped(limit: usize, words: &[&str]) -> Result<usize, Failed> {
    let n = Outer::new().configure(limit).run(words).map_err(Failed::new)?;
    Ok(n + 1)
}

struct Loud(&'static str, Vec<String>);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("end {} {:?}", self.0, self.1);
    }
}

impl Loud {
    fn add(&mut self, s: &Loud) -> &mut Loud {
        self.1.push(s.0.to_string());
        self
    }

    fn all(&self) -> Result<String, String> {
        if self.1.len() > 2 { Err(self.1.join("+")) } else { Ok(self.1.concat()) }
    }
}

fn loud(name: &'static str) -> Loud {
    println!("make {name}");
    Loud(name, vec![])
}

fn ordered(more: bool) -> Result<usize, String> {
    let s = loud("a").add(&loud("b")).add(&loud("c")).all()?;
    println!("then {s}");
    if more {
        let n = loud("d").add(&loud("e")).add(&loud("f")).add(&loud("g")).all()?.len();
        return Ok(n);
    }
    Ok(s.len())
}

fn main() {
    println!("{:?}", ordered(false));
    println!("{:?}", ordered(true));
    println!("{:?}", once(&Config { limit: Some(2) }, &["a", "b"]));
    println!("{:?}", once(&Config { limit: Some(2) }, &["a", "b", "c"]));
    println!("{:?}", once(&Config::default(), &["a", "b", "c"]));
    println!("{:?}", once(&Config::default(), &["a"]));
    println!("{:?} {:?}", wrapped(1, &["a", "b"]), wrapped(2, &["a", "b"]));
}
