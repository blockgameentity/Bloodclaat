// A list taken from an iterator of `&String`, borrowed, of which an item is kept as text of its own.
use std::cmp::Ordering;

fn did_you_mean<T: AsRef<str>, I: IntoIterator<Item = T>>(v: &str, values: I) -> Vec<String> {
    let mut candidates: Vec<(f64, String)> = Vec::new();
    for pv in values {
        let confidence = if pv.as_ref().starts_with(v) { 1.0 } else if pv.as_ref().ends_with(v) { 0.8 } else { 0.5 };
        if confidence > 0.7 {
            let new_elem = (confidence, pv.as_ref().to_owned());
            let pos = candidates
                .binary_search_by(|probe| if probe.0 > confidence { Ordering::Greater } else { Ordering::Less })
                .unwrap_or_else(|e| e);
            candidates.insert(pos, new_elem);
        }
    }
    candidates.into_iter().map(|(_, pv)| pv).collect()
}

pub fn run() -> String {
    let values: Vec<String> = ["test", "temp", "attest", "no"].iter().map(|s| s.to_string()).collect();
    format!("{:?} {:?}\n", did_you_mean("te", &values), did_you_mean("st", values.iter()))
}
