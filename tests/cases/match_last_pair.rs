#[derive(Debug)]
enum Part {
    Wildcard,
    Single,
    Name(String),
}

fn verdict(parts: &[(u8, Part)]) -> &'static str {
    match parts.last() {
        None => return "empty",
        Some((_, Part::Wildcard)) => return "wildcard",
        _ => {}
    }
    match parts.first() {
        Some((0, Part::Name(name))) if name.len() > 1 => "named",
        Some((_, Part::Single)) => "single",
        _ => "other",
    }
}

fn main() {
    let all = [
        vec![],
        vec![(1, Part::Wildcard)],
        vec![(0, Part::Name("ab".to_string())), (2, Part::Single)],
        vec![(3, Part::Single)],
        vec![(4, Part::Name("c".to_string()))],
    ];
    for parts in &all {
        println!("{} {:?}", verdict(parts), parts.last());
    }
}
