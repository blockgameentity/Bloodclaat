// A method that changes its receiver is given a reference kept in a field of it, and what it answers or keeps outlives the call.
use std::fmt::Write;

struct Command {
    name: String,
    parts: Vec<Command>,
}

#[derive(Clone, Copy)]
struct Style<'a> {
    mark: &'a str,
}

struct Template<'cmd, 'w> {
    out: &'w mut String,
    cmd: &'cmd Command,
    inner: Option<&'cmd Command>,
    style: Style<'cmd>,
    deepest: usize,
}

impl<'cmd, 'w> Template<'cmd, 'w> {
    fn write_all(&mut self) {
        self.write_parts(self.cmd, 0);
        self.write_inner(self.inner);
        self.write_style(self.style);
        let _ = writeln!(self.out, "deepest {}", self.deepest);
    }

    fn write_parts(&mut self, cmd: &'cmd Command, depth: usize) {
        let mut sorted: Vec<(usize, &'cmd Command)> = Vec::new();
        for part in &cmd.parts {
            sorted.push((part.name.len(), part));
        }
        sorted.sort_by_key(|(n, _)| *n);
        for (n, part) in sorted {
            let _ = writeln!(self.out, "{}{} ({n})", self.style.mark.repeat(depth), part.name);
            self.write_parts(part, depth + 1);
        }
        self.deepest = self.deepest.max(depth);
        self.inner = Some(cmd);
    }

    fn write_inner(&mut self, inner: Option<&'cmd Command>) {
        match inner {
            Some(c) => self.out.push_str(&format!("inner {}\n", c.name)),
            None => self.out.push_str("no inner\n"),
        }
        self.inner = None;
    }

    fn write_style(&mut self, style: Style<'cmd>) {
        self.out.push_str(style.mark);
        self.style = Style { mark: "" };
        self.out.push_str(style.mark);
        self.out.push('\n');
    }
}

fn command(name: &str, parts: Vec<Command>) -> Command {
    Command { name: name.to_string(), parts }
}

fn main() {
    let cmd = command("tool", vec![command("remove", vec![command("all", vec![])]), command("add", vec![])]);
    let mut out = String::new();
    let mut t = Template { out: &mut out, cmd: &cmd, inner: None, style: Style { mark: "- " }, deepest: 0 };
    t.write_all();
    println!("{} {}", t.inner.is_none(), t.style.mark.len());
    print!("{out}");
}
