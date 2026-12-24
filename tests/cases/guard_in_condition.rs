use std::collections::BTreeMap;
use std::sync::Mutex;

static SLOT: Mutex<Option<BTreeMap<u32, Vec<u32>>>> = Mutex::new(None);

fn chain(at: Option<u32>, views: &str) -> u32 {
    let mut out = 0;
    if !views.is_empty()
        && let Some(at) = at
        && let Some(words) = SLOT.lock().unwrap().as_ref().and_then(|m| m.get(&at))
    {
        out += format!("{words:?}").len() as u32;
    }
    out
}

fn main() {
    *SLOT.lock().unwrap() = Some(BTreeMap::from([(1, vec![2, 3])]));
    println!("{} {}", chain(Some(1), "x"), chain(Some(2), "x"));
}
