// A struct found by a call that lends it, answered borrowed from one arm and owned from the other, as aws-runtime's
// extract_operation_config does.
use std::borrow::Cow;

#[derive(Debug, Clone, PartialEq)]
struct Options {
    twice: bool,
    tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
struct Config {
    region: Option<String>,
    name: Option<String>,
    options: Options,
}

struct Bag {
    config: Option<Config>,
}

#[derive(Debug)]
enum Failure {
    Missing,
}

impl Bag {
    fn load(&self) -> Option<&Config> {
        self.config.as_ref()
    }
}

fn found<'a>(bag: &'a Bag, region: Option<String>) -> Result<Cow<'a, Config>, Failure> {
    let config = bag.load().ok_or(Failure::Missing)?;
    match (region, config.options.twice) {
        (None, false) => Ok(Cow::Borrowed(config)),
        (region, _) => {
            let mut config = config.clone();
            config.region = region.or(config.region);
            Ok(Cow::Owned(config))
        }
    }
}

fn options<'a>(bag: &'a Bag, other: Option<&'a Options>) -> Cow<'a, Options> {
    match (other, bag.load()) {
        (Some(o), _) => Cow::Borrowed(o),
        (None, Some(c)) => Cow::Borrowed(&c.options),
        (None, None) => Cow::Owned(Options { twice: true, tags: vec![] }),
    }
}

fn main() {
    let made = Config { region: Some("north".into()), name: None, options: Options { twice: false, tags: vec!["a".into()] } };
    let bag = Bag { config: Some(made) };
    println!("{:?}", found(&bag, None));
    println!("{:?}", found(&bag, Some("south".into())));
    println!("{:?}", found(&Bag { config: None }, None));
    let mut own = found(&bag, None).unwrap().into_owned();
    own.name = Some("changed".into());
    println!("{:?} {:?}", own, bag.config);
    let other = Options { twice: true, tags: vec!["b".into(), "c".into()] };
    println!("{:?} {:?}", options(&bag, Some(&other)), options(&bag, None));
    println!("{:?}", options(&Bag { config: None }, None).into_owned());
}
