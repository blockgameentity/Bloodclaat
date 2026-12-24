// An iterator held as a value over a lent list of structs that hold a function, answering text of
// one of them, as clap's possible_subcommand: no copy of an element can be kept.
#[derive(Clone)]
struct Sub {
    name: String,
    aliases: Vec<(String, bool)>,
    deferred: Option<fn(Sub) -> Sub>,
}

impl Sub {
    fn get_name(&self) -> &str {
        &self.name
    }
}

struct Cmd {
    subs: Vec<Sub>,
}

impl Cmd {
    fn get_subs(&self) -> impl Iterator<Item = &Sub> {
        self.subs.iter()
    }
}

struct Parser {
    cmd: Cmd,
}

impl Parser {
    fn possible(&self, arg: &str) -> Option<&str> {
        let mut iter = self.cmd.get_subs().filter_map(|s| {
            if s.get_name().starts_with(arg) {
                return Some(s.get_name());
            }
            s.aliases.iter().map(|a| a.0.as_str()).find(|a| a.starts_with(arg))
        });
        if let Some(name) = iter.next() {
            if iter.next().is_none() {
                return Some(name);
            }
        }
        None
    }
}

impl Parser {
    fn long(&self, arg: &str) -> Option<(&str, usize)> {
        let mut iter = self.cmd.get_subs().filter(|s| s.get_name().len() > 1).filter_map(|s| {
            if s.aliases[0].0.starts_with(arg) {
                Some((s.get_name(), s.aliases.len()))
            } else {
                None
            }
        });
        let first = iter.next()?;
        if iter.next().is_some() {
            return None;
        }
        Some(first)
    }
}

fn sub(name: &str, alias: &str) -> Sub {
    Sub { name: name.to_string(), aliases: vec![(alias.to_string(), true)], deferred: None }
}

fn main() {
    let p = Parser { cmd: Cmd { subs: vec![sub("test", "check"), sub("tell", "say")] } };
    for arg in ["tes", "te", "ch", "s", "x"] {
        println!("{arg} {:?}", p.possible(arg));
        println!("{:?}", p.long(arg));
    }
    println!("{} {}", p.cmd.subs.len(), p.cmd.subs[0].deferred.is_none());
}
