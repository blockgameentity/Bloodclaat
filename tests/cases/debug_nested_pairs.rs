//! A derived `Debug` over lists of lists of pairs, and over an array of tuples.
#[derive(Clone, Debug, Default)]
struct Flags {
    variants: Vec<Vec<(String, String)>>,
    hashes: Vec<String>,
}

#[derive(Debug, Default)]
struct Tail {
    buckets: Vec<(f64, f64)>,
    fixed: [(f64, u64); 3],
}

pub fn run() -> String {
    let f = Flags { variants: vec![vec![("a".to_string(), "1".to_string())], Vec::new()], hashes: vec!["h".to_string()] };
    let t = Tail { buckets: vec![(1.0, 2.5)], fixed: [(1.5, 2); 3] };
    format!("{f:?} {:?} {t:?}\n", Flags::default())
}
