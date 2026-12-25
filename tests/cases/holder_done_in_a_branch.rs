// A struct that holds `&mut` of a value is last used in the call a branch or a `?` tests, and the
// owner is read right behind it, as clap's `_do_parse` does with its Parser.
struct Command {
    names: Vec<String>,
    lenient: bool,
}

struct Parser<'c> {
    cmd: &'c mut Command,
    seen: u32,
}

impl<'c> Parser<'c> {
    fn new(cmd: &'c mut Command) -> Self {
        Parser { cmd, seen: 0 }
    }

    fn take(&mut self, name: &str) -> Result<u32, String> {
        if name.is_empty() {
            return Err(format!("empty after {}", self.seen));
        }
        self.cmd.names.push(name.to_string());
        self.seen += 1;
        Ok(self.seen)
    }
}

impl Command {
    fn branch(&mut self, name: &str) -> Result<usize, String> {
        let mut p = Parser::new(self);
        if let Err(error) = p.take(name) {
            if self.lenient {
                self.names.push("lenient".to_string());
            } else {
                return Err(error);
            }
        }
        Ok(self.names.len())
    }

    fn early(&mut self, name: &str) -> Result<usize, String> {
        let mut p = Parser::new(self);
        p.take(name)?;
        self.names.push("behind".to_string());
        Ok(self.names.len())
    }
}

fn main() {
    let mut cmd = Command { names: Vec::new(), lenient: false };
    println!("{:?}", cmd.branch("a"));
    println!("{:?}", cmd.branch(""));
    cmd.lenient = true;
    println!("{:?}", cmd.branch(""));
    println!("{:?}", cmd.early("b"));
    println!("{:?}", cmd.early(""));
    println!("{:?}", cmd.names);
}
