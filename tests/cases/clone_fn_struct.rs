//! A clone of a lent struct that holds a function, which is then changed or handed out, as clap's
//! `From<&Command> for Command` and `Usage::write_help_usage`.

#[derive(Clone)]
struct Cmd {
    name: String,
    deferred: Option<fn(Cmd) -> Cmd>,
}

impl Cmd {
    fn build(&mut self) {
        if let Some(f) = self.deferred.take() {
            *self = f(self.clone());
        }
    }
}

fn from_command(cmd: &Cmd) -> Cmd {
    cmd.clone()
}

struct Usage<'a> {
    cmd: &'a Cmd,
}

impl Usage<'_> {
    fn built(&self) -> String {
        let mut cmd = self.cmd.clone();
        cmd.build();
        cmd.name
    }
}

fn twice(mut c: Cmd) -> Cmd {
    c.name = c.name.repeat(2);
    c
}

pub fn run() -> String {
    let c = Cmd { name: "ab".to_string(), deferred: Some(twice) };
    let mut d = from_command(&c);
    d.name.push('!');
    format!("{} {} {}", Usage { cmd: &c }.built(), c.name, d.name)
}
