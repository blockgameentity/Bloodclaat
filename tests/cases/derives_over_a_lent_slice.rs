//! A derived order of a struct that keeps a slice, as der's `BytesRef`, and a derived hash of one that
//! keeps a `Cow` whose kind is asked for, as asn1_rs's `Oid`.
use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct BytesRef<'a> { length: u32, inner: &'a [u8] }

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Path<'a>(&'a [u8]);

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct Name<'a> { text: Cow<'a, str>, relative: bool }

fn sign(o: Ordering) -> i32 {
    match o { Ordering::Less => -1, Ordering::Equal => 0, Ordering::Greater => 1 }
}

pub fn run() -> String {
    let (long, short, other) = ([1u8, 2, 3], [1u8, 2], [1u8, 9]);
    let mut out = format!(
        "{} {} {} {}",
        sign(Path(&long).cmp(&Path(&short))),
        sign(Path(&long).cmp(&Path(&other))),
        sign(Path(&short).cmp(&Path(&[1, 2]))),
        BytesRef { length: 1, inner: &other } < BytesRef { length: 2, inner: &short },
    );
    let mut all = vec![BytesRef { length: 2, inner: &other }, BytesRef { length: 2, inner: &short }];
    all.sort();
    out += &format!(" {:?}", all[0].inner);
    let lent = Name { text: Cow::Borrowed("cn"), relative: false };
    let own = Name { text: Cow::Owned("cn".to_string()), relative: false };
    out += &format!(" {} {}", matches!(lent.text, Cow::Borrowed(_)), matches!(own.text, Cow::Borrowed(_)));
    let mut seen = HashSet::new();
    out += &format!(" {} {}", seen.insert(lent.clone()), seen.insert(own));
    let mut names = HashMap::new();
    names.insert(lent.clone(), 7);
    out += &format!(" {:?} {:?}", names.get(&lent), lent);
    out
}
