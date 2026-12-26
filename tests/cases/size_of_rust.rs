//! Sizes that rustc chooses, as regex-automata adds them up against a limit.
#![allow(dead_code)]
use std::collections::{BTreeMap, HashMap};
use std::mem::{align_of, size_of};
use std::num::NonZeroU32;
use std::sync::Arc;

struct Transition {
    start: u8,
    end: u8,
    next: u32,
}

enum State {
    ByteRange { trans: Transition },
    Sparse(Box<[Transition]>),
    Dense { transitions: Box<[u32]> },
    Look { look: Side, next: u32 },
    Union { alternates: Box<[u32]> },
    Binary { alt1: u32, alt2: u32 },
    Capture { next: u32, pattern: u32, group: u32, slot: u32 },
    Fail,
    Match { pattern: u32 },
}

enum Built {
    Empty { next: u32 },
    Sparse { transitions: Vec<Transition> },
    Union { alternates: Vec<u32> },
    Start { pattern: u32, group: u32, next: u32 },
}

#[derive(Clone, Copy)]
enum Side {
    Start,
    End,
}

enum Look {
    Start = 1 << 0,
    End = 1 << 1,
    Word = 1 << 17,
}

enum Signed {
    Low = -3,
    Next,
    High = 200,
}

enum Looks {
    Look { look: Look, next: u32 },
    Many(Vec<u32>),
    More(Vec<u32>),
}

enum OneList {
    None,
    Many(Vec<u8>),
    All,
}

struct Properties {
    min: Option<usize>,
    max: Option<usize>,
    looks: u32,
    utf8: bool,
    len: Option<usize>,
    literal: bool,
}

struct Pair<T> {
    first: T,
    small: u8,
}

enum Mixed {
    A(u8, u16),
    B([u8; 3]),
    C(u64),
}

macro_rules! sizes {
    ($($t:ty),* $(,)?) => { $( println!("{} {} {}", stringify!($t), size_of::<$t>(), align_of::<$t>()); )* };
}

fn main() {
    sizes!(Look, Signed, Looks, Option<Look>, Option<Signed>);
    sizes!(State, Built, Side, OneList, Properties, Pair<u32>, Pair<Vec<u8>>, Mixed);
    sizes!(Option<Arc<str>>, Option<String>, Option<u32>, Option<bool>, Option<Option<bool>>, Option<char>);
    sizes!(Option<Side>, Option<NonZeroU32>, Option<&'static str>, Option<Box<u8>>, Option<Vec<u8>>, Option<OneList>);
    sizes!((u32, u32), (u8, u64), (u8, u16, u8), Box<Vec<u8>>, Box<[u8]>, Arc<Vec<u8>>, Arc<[u8]>, Box<str>);
    sizes!(HashMap<Arc<str>, u32>, BTreeMap<u32, u8>, Result<u8, u8>, Result<u32, u64>, [Option<u8>; 3]);
    sizes!(Option<(u32, bool)>, Option<State>, Option<Option<u32>>, Option<HashMap<u8, u8>>);
}
