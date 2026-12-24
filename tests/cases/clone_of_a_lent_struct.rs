#[derive(Clone, Default)]
struct Help(String);

impl Help {
    fn shout(&mut self) {
        self.0 = self.0.to_uppercase();
    }
}

struct Command {
    about: Option<Help>,
}

impl Command {
    fn about(&self) -> Option<&Help> {
        self.about.as_ref()
    }
}

fn push(into: &mut Vec<String>, help: Help) {
    into.push(help.0);
}

fn write(cmd: &Command, into: &mut Vec<String>) {
    let about = cmd.about();
    if let Some(output) = about {
        let mut output = output.clone();
        output.shout();
        push(into, output);
    }
}

fn main() {
    let cmd = Command { about: Some(Help("usage".to_string())) };
    let mut into = Vec::new();
    write(&cmd, &mut into);
    write(&cmd, &mut into);
    println!("{:?} {}", into, cmd.about().map_or("", |h| h.0.as_str()));
}
