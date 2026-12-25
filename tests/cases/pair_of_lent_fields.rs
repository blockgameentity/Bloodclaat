// A name and a lent struct answered as a pair from a struct held in a box, as clap's
// ArgMatches::subcommand. Each is a value of its own: Blood lends no field of a binding inside a pair.
#[derive(Clone, Debug)]
struct Matches {
    ids: Vec<(String, Vec<u64>)>,
    sub: Option<Box<Sub>>,
}

#[derive(Clone, Debug)]
struct Sub {
    name: String,
    matches: Matches,
}

impl Matches {
    fn subcommand(&self) -> Option<(&str, &Matches)> {
        self.sub.as_ref().map(|sc| (sc.name.as_str(), &sc.matches))
    }

    fn count(&self, total: &mut usize) -> (u64, &Matches) {
        match &self.sub {
            Some(sc) => {
                *total += 1;
                (sc.matches.ids.len() as u64, &sc.matches)
            }
            None => (0, self),
        }
    }

    fn depth(&self) -> usize {
        match self.subcommand() {
            Some((_, m)) => 1 + m.depth(),
            None => 0,
        }
    }
}

fn main() {
    let inner = Matches { ids: vec![("a".to_string(), vec![1, 2])], sub: None };
    let m = Matches { ids: Vec::new(), sub: Some(Box::new(Sub { name: "run".to_string(), matches: inner })) };
    if let Some((name, sub)) = m.subcommand() {
        println!("{name} {} {:?}", sub.ids.len(), sub.subcommand().is_none());
    }
    let mut seen = 0;
    let (n, sub) = m.count(&mut seen);
    let (again, last) = sub.count(&mut seen);
    println!("{n} {again} {seen} {}", last.ids.len());
    println!("{} {} {:?}", m.ids.len(), m.depth(), m);
}
