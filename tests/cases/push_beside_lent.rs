//! Writing to one field of a struct while what another lends is held, as clap's
//! `HelpTemplate::write_about`.

#[derive(Clone)]
struct Styled(String);

struct Command {
    about: Option<Styled>,
    long: Option<Styled>,
}

impl Command {
    fn about(&self) -> Option<&Styled> {
        self.about.as_ref()
    }

    fn long(&self) -> Option<&Styled> {
        self.long.as_ref()
    }
}

struct Template<'cmd, 'writer> {
    writer: &'writer mut Styled,
    cmd: &'cmd Command,
    use_long: bool,
}

impl Template<'_, '_> {
    fn write_about(&mut self, before: bool) {
        let about = if self.use_long {
            self.cmd.long().or_else(|| self.cmd.about())
        } else {
            self.cmd.about()
        };
        if let Some(output) = about {
            if before {
                self.writer.0.push_str("\n");
            }
            let mut output = output.clone();
            output.0.push('.');
            self.writer.0.push_str(&output.0);
        }
    }
}

pub fn run() -> String {
    let cmd = Command { about: Some(Styled("about".to_string())), long: None };
    let mut writer = Styled(String::new());
    Template { writer: &mut writer, cmd: &cmd, use_long: true }.write_about(true);
    Template { writer: &mut writer, cmd: &cmd, use_long: false }.write_about(false);
    writer.0
}
