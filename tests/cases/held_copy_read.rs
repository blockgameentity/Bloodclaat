//! A struct that keeps a `&T` a method reads out of a `dyn Any`, as clap's `Usage::new` keeps
//! `cmd.get_styles()`.

use std::any::Any;

#[derive(Clone, Default)]
struct Styles {
    header: String,
}

impl Default for &Styles {
    fn default() -> Self {
        static PLAIN: Styles = Styles { header: String::new() };
        &PLAIN
    }
}

struct Command {
    held: Vec<Box<dyn Any>>,
}

impl Command {
    fn get<T: Any>(&self) -> Option<&T> {
        self.held.first().map(|e| e.downcast_ref::<T>().expect("by type"))
    }

    fn get_styles(&self) -> &Styles {
        self.get().unwrap_or_default()
    }
}

struct Usage<'a> {
    cmd: &'a Command,
    styles: &'a Styles,
}

impl<'a> Usage<'a> {
    fn new(cmd: &'a Command) -> Self {
        Usage { cmd, styles: cmd.get_styles() }
    }

    fn show(&self) -> String {
        format!("{}:{}", self.cmd.held.len(), self.styles.header)
    }
}

pub fn run() -> String {
    let cmd = Command { held: vec![Box::new(Styles { header: "bold".to_string() })] };
    Usage::new(&cmd).show()
}
