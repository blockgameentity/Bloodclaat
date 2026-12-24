#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Name(u8, u8);

struct Entry {
    priority: Option<u32>,
    label: Option<String>,
    name: Option<Name>,
}

fn order(a: &Entry, b: &Entry) -> std::cmp::Ordering {
    a.priority
        .cmp(&b.priority)
        .then_with(|| a.label.cmp(&b.label))
        .then_with(|| a.name.cmp(&b.name))
}

pub fn run() -> String {
    let entry = |priority, label: Option<&str>, name| Entry { priority, label: label.map(String::from), name };
    let all = [
        entry(None, None, None),
        entry(Some(1), Some("b"), None),
        entry(Some(1), Some("a"), Some(Name(1, 2))),
        entry(Some(1), Some("a"), Some(Name(1, 1))),
        entry(Some(0), Some("z"), None),
    ];
    let mut out = String::new();
    for a in &all {
        for b in &all {
            out.push(match order(a, b) {
                std::cmp::Ordering::Less => '<',
                std::cmp::Ordering::Equal => '=',
                std::cmp::Ordering::Greater => '>',
            });
        }
    }
    out
}
