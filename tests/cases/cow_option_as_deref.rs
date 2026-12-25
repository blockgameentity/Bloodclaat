// as_deref of an Option of a Cow whose variant the program asks, as clap's help_flag.
use std::borrow::Cow;

struct Held {
    flag: Option<Cow<'static, str>>,
}

fn flag(long: bool) -> Option<Cow<'static, str>> {
    if long { Some(Cow::Borrowed("--help")) } else { Some(Cow::Owned("-h".to_string())) }
}

fn show(help: Option<&str>) {
    match help {
        Some(help) => println!("try {help}"),
        None => println!("none"),
    }
}

fn main() {
    let held = Held { flag: flag(true) };
    show(held.flag.as_deref());
    show(flag(false).as_deref());
    let none: Option<Cow<'static, str>> = None;
    show(none.as_deref());
    if let Some(cow) = flag(false) {
        println!("{}", matches!(cow, Cow::Borrowed(_)));
    }
}
