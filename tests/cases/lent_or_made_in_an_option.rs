// What an `Option` lends beside what is made on the spot: a `Copy` value lent by a getter for any type, a `Cow` of what
// was looked up, and one of two implementations as a `&dyn`.
use std::borrow::Cow;
use std::fmt::Debug;
use std::sync::Mutex;

#[derive(Clone, Copy, Debug)]
struct Skew(i64);

#[derive(Clone, Debug)]
struct Shelf<B, T> {
    body: B,
    kept: Vec<T>,
}

impl<B: Clone, T: Clone> Shelf<B, T> {
    fn last(&self) -> Option<&T> {
        self.kept.last()
    }
    fn last_of<U: Clone>(&self, other: &Shelf<B, U>) -> usize {
        self.kept.len() + other.kept.len()
    }
}

fn first<B: Clone, T: Clone>(shelf: &Shelf<B, T>) -> Option<&T> {
    shelf.kept.first()
}

struct Room {
    shelf: Option<Shelf<String, Skew>>,
}

impl Room {
    fn shelf(&self) -> Option<&Shelf<String, Skew>> {
        self.shelf.as_ref()
    }
    fn judge(&self) -> String {
        let Some(skew) = self.shelf().and_then(|s| first::<String, Skew>(s)) else {
            return "nothing".to_string();
        };
        let last = self.shelf().and_then(|s| s.last()).map_or(0, |l| l.0);
        format!("{} of {:?} to {last}", self.shelf().map_or("", |s| &s.body), skew)
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Options {
    double: bool,
    tags: Vec<String>,
}

#[derive(Clone, Debug)]
struct Config {
    region: Option<String>,
    name: Option<String>,
    options: Options,
}

#[derive(Debug)]
enum Missing {
    Config,
}

struct Bag {
    config: Option<Config>,
    region: Option<String>,
}

impl Bag {
    fn config(&self) -> Option<&Config> {
        self.config.as_ref()
    }
}

fn options<'a>(double: Option<bool>, from: &'a Options) -> Result<Cow<'a, Options>, Missing> {
    Ok(match double {
        Some(double) => Cow::Owned(Options { double, ..from.clone() }),
        None => Cow::Borrowed(from),
    })
}

fn resolve<'a>(double: Option<bool>, bag: &'a Bag) -> Result<Cow<'a, Config>, Missing> {
    let config = bag.config().ok_or(Missing::Config)?;
    let region = bag.region.clone();
    let options = options(double, &config.options)?;
    match (region, options) {
        (None, Cow::Borrowed(_)) => Ok(Cow::Borrowed(config)),
        (region, options) => {
            let mut config = config.clone();
            config.region = region.or(config.region);
            config.options = match options {
                Cow::Owned(o) => o,
                Cow::Borrowed(_) => config.options,
            };
            Ok(Cow::Owned(config))
        }
    }
}

trait Ids: Debug {
    fn next(&self) -> Option<u32>;
}

#[derive(Debug)]
struct Counting {
    at: Mutex<u32>,
}
impl Ids for Counting {
    fn next(&self) -> Option<u32> {
        let mut at = self.at.lock().unwrap();
        *at += 1;
        Some(*at)
    }
}

#[derive(Debug)]
struct Fixed(Option<u32>);
impl Ids for Fixed {
    fn next(&self) -> Option<u32> {
        self.0
    }
}

struct Giver {
    default: Counting,
}

impl Giver {
    fn give(&self, own: Option<&Fixed>) -> String {
        let ids = own.map(|o| o as &dyn Ids).unwrap_or(&self.default);
        match ids.next() {
            Some(n) => format!("id {n}"),
            None => "none".to_string(),
        }
    }
}

fn main() {
    let mut room = Room { shelf: None };
    println!("{}", room.judge());
    let shelf = Shelf { body: "oak".to_string(), kept: vec![Skew(4), Skew(-9)] };
    println!("{}", shelf.last_of(&Shelf { body: String::new(), kept: vec!["a", "b"] }));
    room.shelf = Some(shelf);
    println!("{}", room.judge());

    let config = Config { region: None, name: Some("s3".into()), options: Options { double: false, tags: vec!["x".into()] } };
    for (double, region, config) in [
        (None, None, Some(config.clone())),
        (Some(true), None, Some(config.clone())),
        (None, Some("north"), Some(config)),
        (None, None, None),
    ] {
        let bag = Bag { config, region: region.map(str::to_string) };
        match resolve(double, &bag) {
            Ok(c) => println!("{} {:?} {:?}", matches!(c, Cow::Borrowed(_)), c.name, c),
            Err(e) => println!("{e:?}"),
        }
    }

    let giver = Giver { default: Counting { at: Mutex::new(0) } };
    for own in [None, Some(Fixed(Some(70))), None, Some(Fixed(None)), None] {
        println!("{}", giver.give(own.as_ref()));
    }
}
