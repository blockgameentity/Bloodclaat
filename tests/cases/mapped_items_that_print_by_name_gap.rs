//@ gap: an iterator that runs closures, passed as a list
struct Cmd {
    name: String,
    subs: Vec<Cmd>,
}

impl Cmd {
    fn new(name: &str) -> Self {
        Cmd { name: name.to_string(), subs: Vec::new() }
    }

    fn subcommand(mut self, sub: impl Into<Self>) -> Self {
        self.subs.push(sub.into());
        self
    }

    fn subcommands(mut self, subs: impl IntoIterator<Item = impl Into<Self>>) -> Self {
        for s in subs {
            self = self.subcommand(s);
        }
        self
    }
}

fn shout(x: &u32) -> u32 {
    println!("shout {x}");
    *x
}

fn made(x: &u32) -> Cmd {
    let one = [*x];
    let said: Vec<u32> = one.iter().map(shout).collect();
    Cmd::new(&format!("c{}", said[0]))
}

fn main() {
    let list = vec![1, 2, 3];
    let root = Cmd::new("root").subcommands(list.iter().map(made));
    println!("{} {}", root.name, root.subs.len());
}
