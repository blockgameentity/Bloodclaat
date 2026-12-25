//! A list extended by a chain whose closures name their item as the list is named, as clap's
//! `HelpTemplate::spec_vals` gathers aliases.

struct Arg {
    short_aliases: Vec<(char, bool)>,
    aliases: Vec<(String, bool)>,
}

fn spec_vals(a: &Arg) -> String {
    let mut als = Vec::new();
    let short_als = a.short_aliases.iter().filter(|als| als.1).map(|als| format!("-{}", als.0));
    als.extend(short_als);
    let long_als = a.aliases.iter().filter(|als| als.1).map(|als| format!("--{}", als.0));
    als.extend(long_als);
    als.join(", ")
}

pub fn run() -> String {
    let a = Arg {
        short_aliases: vec![('a', true), ('b', false), ('c', true)],
        aliases: vec![("long".to_string(), true), ("hidden".to_string(), false)],
    };
    spec_vals(&a)
}
