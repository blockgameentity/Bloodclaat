//! A generic function that converts the items it walks, `E: Into<T>`, given a list of the program's own enum, as rustls'
//! has_duplicates is told `u16` for its extensions.
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Algorithm {
    Zlib,
    Brotli,
    Unknown(u16),
}

impl From<Algorithm> for u16 {
    fn from(a: Algorithm) -> u16 {
        match a {
            Algorithm::Zlib => 1,
            Algorithm::Brotli => 2,
            Algorithm::Unknown(n) => n,
        }
    }
}

fn has_duplicates<I: IntoIterator<Item = E>, E: Into<T>, T: Eq + Ord>(iter: I) -> bool {
    let mut seen = BTreeSet::new();
    for x in iter {
        if !seen.insert(x.into()) {
            return true;
        }
    }
    false
}

pub struct Hello {
    algorithms: Option<Vec<Algorithm>>,
    ids: Vec<u16>,
}

impl Hello {
    fn twice(&self) -> bool {
        if let Some(algs) = &self.algorithms {
            has_duplicates::<_, _, u16>(algs.iter().cloned())
        } else {
            false
        }
    }
    fn ids_twice(&self) -> bool {
        has_duplicates::<_, _, u16>(self.ids.iter().copied()) || has_duplicates::<_, _, u32>(self.ids.iter().copied())
    }
}

pub fn run() -> String {
    let a = Hello { algorithms: Some(vec![Algorithm::Zlib, Algorithm::Unknown(1)]), ids: vec![1, 2] };
    let b = Hello { algorithms: Some(vec![Algorithm::Zlib, Algorithm::Brotli]), ids: vec![3, 3] };
    let c = Hello { algorithms: None, ids: vec![] };
    format!("{} {} {} {} {} {}", a.twice(), b.twice(), c.twice(), a.ids_twice(), b.ids_twice(), c.ids_twice())
}
