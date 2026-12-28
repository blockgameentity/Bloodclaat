// A method that keeps what a `for` over a list gives it, and one that calls itself in such a loop.
struct Command {
    name: String,
    parts: Vec<Command>,
}

struct Walk<'c> {
    inner: Option<&'c Command>,
    seen: usize,
}

impl<'c> Walk<'c> {
    fn all(&mut self, command: &'c Command) {
        for part in &command.parts {
            self.one(part);
        }
    }

    fn one(&mut self, part: &'c Command) {
        self.inner = Some(part);
        self.seen += part.name.len();
    }

    fn deep(&mut self, command: &'c Command) {
        self.seen += command.name.len();
        for part in &command.parts {
            if part.parts.is_empty() {
                self.inner = Some(part);
            }
            self.deep(part);
        }
    }

    fn name(&self) -> &str {
        self.inner.map(|c| c.name.as_str()).unwrap_or("none")
    }
}

fn leaf(name: &str) -> Command {
    Command { name: name.to_string(), parts: Vec::new() }
}

fn main() {
    let under = Command { name: "bc".to_string(), parts: vec![leaf("def"), leaf("g")] };
    let command = Command { name: "a".to_string(), parts: vec![under, leaf("hijk")] };
    let mut walk = Walk { inner: None, seen: 0 };
    println!("{} {}", walk.seen, walk.name());
    walk.all(&command);
    println!("{} {}", walk.seen, walk.name());
    walk.deep(&command.parts[0]);
    println!("{} {}", walk.seen, walk.name());
    walk.deep(&command);
    println!("{} {}", walk.seen, walk.name());
}
