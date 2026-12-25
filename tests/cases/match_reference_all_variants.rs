// Every variant named through a reference, and a `_` arm after them that nothing reaches, as the
// `ValueEnum` clap derives writes.
#[derive(Clone, Copy)]
enum Mode {
    Native,
    Enabled,
    Disabled,
}

impl Mode {
    #[allow(unreachable_patterns)]
    fn name(&self) -> Option<&'static str> {
        match self {
            Self::Native => Some("native"),
            Self::Enabled => Some("enabled"),
            Self::Disabled => Some("disabled"),
            _ => None,
        }
    }
}

fn main() {
    for mode in [Mode::Native, Mode::Enabled, Mode::Disabled] {
        println!("{:?}", mode.name());
    }
}
