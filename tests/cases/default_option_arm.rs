//! `Default::default()` of an `Option` in an arm of a `match` that a binding with no written type
//! takes, as serde's derive fills a field that was not given.

fn pick(given: Option<Option<u8>>) -> String {
    let taken = match given {
        Some(taken) => taken,
        None => Default::default(),
    };
    format!("{taken:?}")
}

pub fn run() -> String {
    format!("{} {}", pick(None), pick(Some(Some(4))))
}
