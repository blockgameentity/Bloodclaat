//! A method that answers `impl Display` of a type of its own, written and made a string, as
//! anstyle's `Style::render` in clap's help.
use std::fmt;

#[derive(Clone, Copy)]
struct Style(u8);

struct Shown(u8);

impl fmt::Display for Shown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<{}>", self.0)
    }
}

impl Style {
    fn render(self) -> impl fmt::Display + Copy + 'static {
        Code(self.0)
    }

    fn reset(self) -> impl fmt::Display {
        Shown(self.0)
    }
}

#[derive(Clone, Copy)]
struct Code(u8);

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[")?;
        write!(f, "{}]", self.0)
    }
}

pub fn run() -> String {
    let style = Style(3);
    let mut out = format!("{}x{}", style.render(), style.reset());
    out += &style.render().to_string();
    out
}
