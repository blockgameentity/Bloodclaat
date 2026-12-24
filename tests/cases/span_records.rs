//! Records that borrow their bytes from the input, moved where Blood takes no view.
#[derive(Debug, PartialEq, Eq)]
struct Record<'a> {
    name: Option<&'a str>,
    id: u8,
    packed: &'a [u8],
}

fn record_at(data: &[u8], at: usize) -> Option<(Record<'_>, usize)> {
    if at + 2 > data.len() {
        return None;
    }
    let len = data[at + 1] as usize;
    let end = at + 2 + len;
    if end > data.len() {
        return None;
    }
    Some((Record { name: Some("a long enough name to live on the heap"), id: data[at], packed: &data[at + 2..end] }, end))
}

fn records(data: &[u8]) -> Vec<Record<'_>> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some((record, next)) = record_at(data, at) {
        out.push(record);
        at = next;
    }
    out
}

fn total(bytes: &[u8]) -> u32 {
    bytes.iter().map(|b| *b as u32).sum()
}

fn one(data: &[u8], at: usize) -> Option<Record<'_>> {
    Some(Record { name: None, id: data[at], packed: data.get(at + 2..at + 4)? })
}

fn found(data: &[u8]) -> impl Iterator<Item = Record<'_>> {
    (0..2).filter_map(|at| one(data, at * 5))
}

/// Records of a list that is not named again: freed too early, they would read what came after.
fn late() -> (u32, u32) {
    let data: Vec<u8> = (0..64).map(|i| if i % 6 == 1 { 4 } else { i }).collect();
    let all = records(&data);
    let junk: Vec<u8> = vec![255; 64];
    let mut seen = 0;
    for r in &all {
        seen += total(r.packed);
    }
    (seen, total(&junk))
}

pub fn run() -> String {
    let data: Vec<u8> = vec![1, 3, 10, 20, 30, 2, 0, 3, 2, 40, 50];
    let mut out = String::new();
    let all = records(&data);
    for r in &all {
        out.push_str(&format!("{}:{}:{} ", r.id, r.packed.len(), total(r.packed)));
    }
    let (first, _) = record_at(&data, 0).unwrap();
    let rest = &first.packed[1..];
    out.push_str(&format!("\n{} {} {}", first.id, total(rest), rest[0]));
    let single = one(&data, 0).unwrap();
    out.push_str(&format!(" {}", total(single.packed)));
    let list: Vec<_> = found(&data).collect();
    out.push_str(&format!(" {} {}", list.len(), total(list[0].packed)));
    let next = found(&data).next().unwrap();
    out.push_str(&format!(" {}", next.packed[1]));
    let mut held = None;
    for at in 0..3 {
        if let Some(r) = one(&data, at) {
            held = Some(r);
            break;
        }
    }
    let kept = held.unwrap();
    out.push_str(&format!(" {}", total(kept.packed)));
    out.push_str(&format!(" {}", list[0].name.is_none() && all[0].name.is_some()));
    out.push_str(&format!(" {:?}", late()));
    out
}
