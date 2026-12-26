// An iterator whose closures call functions of the program that only read, given to a generic function
// that may leave early or panic: listing it ahead is the same.
use std::iter::once;

struct Name {
    text: String,
}

impl Name {
    fn as_str(&self) -> &str {
        &self.text
    }
}

struct Command {
    name: Name,
    aliases: Vec<(Name, bool)>,
    inner: Vec<Command>,
}

impl Command {
    fn new(name: &str, aliases: &[&str]) -> Command {
        Command { name: named(name), aliases: aliases.iter().map(|a| (named(a), true)).collect(), inner: Vec::new() }
    }
    fn get_name(&self) -> &str {
        self.name.as_str()
    }
    fn get_aliases(&self) -> impl Iterator<Item = &str> + '_ {
        self.aliases.iter().map(|a| a.0.as_str())
    }
    fn get_inner(&self) -> impl Iterator<Item = &Command> {
        self.inner.iter()
    }
    fn all_names(&self) -> impl Iterator<Item = &str> + '_ {
        self.get_inner().flat_map(|sc| {
            let name = sc.get_name();
            let aliases = sc.get_aliases();
            once(name).chain(aliases)
        })
    }
}

fn named(text: &str) -> Name {
    Name { text: text.to_string() }
}

fn near<T, I>(v: &str, possible: I) -> Vec<String>
where
    T: AsRef<str>,
    I: IntoIterator<Item = T>,
{
    let mut found: Vec<(f64, String)> = Vec::new();
    for p in possible {
        let shared = v.chars().filter(|c| p.as_ref().contains(*c)).count();
        let close = shared as f64 / v.len() as f64;
        if close > 0.5 {
            let new = (close, p.as_ref().to_owned());
            let at = found
                .binary_search_by(|probe| if probe.0 > close { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Less })
                .unwrap_or_else(|e| e);
            found.insert(at, new);
        }
        if found.len() == 4 {
            break;
        }
    }
    found.into_iter().map(|(_, p)| p).collect()
}

fn main() {
    let mut top = Command::new("top", &[]);
    top.inner.push(Command::new("pack", &["archive", "p"]));
    top.inner.push(Command::new("unpack", &[]));
    top.inner.push(Command::new("help", &["kap", "acpk"]));
    for word in ["pakc", "hlep", "zzz", "unpak"] {
        println!("{word}: {:?}", near(word, top.all_names()));
    }
}
