// Parts of a pair behind a `&mut Option`, bound by `ref mut` as rustc does and only read, before the whole
// is taken: serde's flat_map_take_entry.
#[derive(Debug, Clone, PartialEq)]
enum Content {
    Text(String),
    Small(u8),
}

fn as_str(content: &Content) -> Option<&str> {
    match content {
        Content::Text(v) => Some(v),
        Content::Small(_) => None,
    }
}

fn take_entry(entry: &mut Option<(Content, Content)>, recognized: &[&str]) -> Option<(Content, Content)> {
    let is_recognized = match entry {
        None => false,
        Some((k, _v)) => as_str(k).is_some_and(|name| recognized.contains(&name)),
    };
    if is_recognized { entry.take() } else { None }
}

struct Pair {
    left: Vec<u8>,
    right: String,
}

fn length(of: &mut Option<(Pair, u8)>) -> usize {
    match of {
        Some((pair, _)) => pair.left.len() + pair.right.len(),
        None => 0,
    }
}

pub fn run() -> String {
    let text = |s: &str| Content::Text(s.to_owned());
    let mut entries = vec![Some((text("cores"), Content::Small(8))), None, Some((Content::Small(1), text("x"))), Some((text("name"), text("a")))];
    let mut out = String::new();
    for wanted in [&["free"][..], &["cores", "free"], &["name"]] {
        let mut taken = Vec::new();
        for entry in &mut entries {
            taken.push(take_entry(entry, wanted));
        }
        out += &format!("{taken:?}\n");
    }
    let mut pair = Some((Pair { left: vec![1, 2], right: "abc".into() }, 9));
    format!("{out}{entries:?} {} {}", length(&mut pair), length(&mut None))
}
