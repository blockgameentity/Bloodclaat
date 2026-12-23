//! Standard and trait functions passed by name, where a closure would also do.

use std::borrow::Cow;
use std::collections::HashMap;

trait Shown {
    fn shown(v: u32) -> String;
}

struct Hex;

impl Shown for Hex {
    fn shown(v: u32) -> String {
        format!("{v:x}")
    }
}

fn each<T: Shown>(v: Option<u32>) -> Option<String> {
    v.map(T::shown)
}

pub fn run() -> String {
    let none: Option<u32> = None;
    let number = none.unwrap_or_else(Default::default);
    let gone: Option<String> = None;
    let word = gone.unwrap_or_else(String::new);
    let lost: Option<Vec<u32>> = None;
    let list = lost.unwrap_or_else(Vec::new);
    let good: Result<u32, String> = Ok(4);
    let flat = Some(good).and_then(Result::ok);
    let text = Some(&31u32).map(ToString::to_string);
    let kept: Option<Cow<str>> = Some("seen").map(Cow::Borrowed);
    let mut map = HashMap::new();
    map.insert(1u32, 2u32);
    let size = Some(&map).map(HashMap::len);
    let most = Some(3u32).map(u32::count_ones);
    format!(
        "{number} [{word}] {list:?} {flat:?} {text:?} {kept:?} {size:?} {most:?} {:?}",
        each::<Hex>(Some(255))
    )
}
