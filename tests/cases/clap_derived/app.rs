use clap_builder::derive::{Args, Parser};

struct Cli {
    command: String,
    rest: usize,
}

#[automatically_derived]
impl Parser for Cli {}

#[automatically_derived]
impl Args for Cli {
    fn name() -> &'static str {
        "cli"
    }

    fn from_words(words: &[String]) -> Option<Self> {
        let command = words.first()?.clone();
        Some(Cli { command, rest: words.len() - 1 })
    }
}

fn main() {
    let words = vec![String::from("run"), String::from("now")];
    match Cli::parse_words(&words) {
        Some(cli) => println!("{} {}", cli.command, cli.rest),
        None => println!("none"),
    }
}
