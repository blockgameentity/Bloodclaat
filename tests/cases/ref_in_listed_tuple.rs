//! A list of tuples with a reference to a row of a map in them.
use std::collections::HashMap;

struct Row {
    id: u32,
    text: String,
}

#[derive(Clone, Copy, PartialEq)]
enum Resolution {
    Keep,
    Drop,
}

struct Choice {
    id: u32,
    resolution: Resolution,
    reason: Option<String>,
}

type Written<'a> = (&'a Row, Resolution, Option<&'a str>);

fn write(open: &HashMap<u32, Row>, choices: &[Choice]) -> usize {
    let mut written: Vec<Written<'_>> = Vec::with_capacity(choices.len());
    for choice in choices {
        let Some(row) = open.get(&choice.id) else { continue };
        written.push((row, choice.resolution, choice.reason.as_deref()));
    }
    for (row, how, why) in &written {
        println!("{} {} {} {why:?}", row.id, row.text, *how == Resolution::Keep);
    }
    written.iter().map(|(r, _, why)| r.text.len() + why.map_or(0, str::len)).sum()
}

fn main() {
    let open = HashMap::from([(1, Row { id: 1, text: "one".into() }), (3, Row { id: 3, text: "three".into() })]);
    let choice = |id, resolution, reason: Option<&str>| Choice { id, resolution, reason: reason.map(Into::into) };
    println!("{}", write(&open, &[choice(3, Resolution::Keep, Some("why")), choice(2, Resolution::Drop, None), choice(1, Resolution::Drop, None)]));
    println!("{}", open.len());
}
