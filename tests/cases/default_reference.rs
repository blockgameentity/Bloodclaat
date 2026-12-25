//! `impl Default for &T`, another value than `T`'s own default, as clap's `&Styles` and `&StyledStr`.
#[derive(Clone, Default)]
struct Text(String);

#[derive(Clone)]
struct Styles {
    mark: String,
    width: u32,
}

impl Styles {
    const fn styled() -> Self {
        Styles { mark: String::new(), width: 4 }
    }
}

impl Default for &'_ Styles {
    fn default() -> Self {
        static STYLES: Styles = Styles::styled();
        &STYLES
    }
}

impl Default for &'_ Text {
    fn default() -> Self {
        static DEFAULT: Text = Text(String::new());
        &DEFAULT
    }
}

struct Arg {
    help: Option<Text>,
    styles: Option<Styles>,
}

impl Arg {
    fn help(&self) -> Option<&Text> {
        self.help.as_ref()
    }

    fn styles(&self) -> &Styles {
        self.styles.as_ref().unwrap_or_default()
    }
}

pub fn run() -> String {
    let none = Arg { help: None, styles: None };
    let some = Arg { help: Some(Text("h".to_string())), styles: Some(Styles { mark: "m".to_string(), width: 2 }) };
    let own = Text::default();
    format!(
        "[{}] [{}] {} {}{} {}{}",
        none.help().unwrap_or_default().0,
        some.help().unwrap_or_default().0,
        own.0.len(),
        none.styles().width,
        none.styles().mark,
        some.styles().width,
        some.styles().mark,
    )
}
