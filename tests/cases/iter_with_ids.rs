//! An iterator adapter of the program's own that numbers the items with a type of the program's,
//! as regex-automata's `with_state_ids`.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Id(u8);

impl Id {
    const LIMIT: usize = 5;
    fn iter(len: usize) -> Ids {
        Ids::new(len)
    }
}

struct Range {
    rng: std::ops::Range<usize>,
}

impl Iterator for Range {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        self.rng.next().map(|n| n as u8)
    }
}

struct Ids(Range);

impl Ids {
    fn new(len: usize) -> Ids {
        assert!(len <= Id::LIMIT, "more than {:?} elements", Id::LIMIT);
        Ids(Range { rng: 0..len })
    }
}

impl Iterator for Ids {
    type Item = Id;
    fn next(&mut self) -> Option<Id> {
        self.0.next().map(Id)
    }
}

struct WithIds<I> {
    it: I,
    ids: Ids,
}

impl<I: Iterator + ExactSizeIterator> WithIds<I> {
    fn new(it: I) -> WithIds<I> {
        let ids = Id::iter(it.len());
        WithIds { it, ids }
    }
}

impl<I: Iterator + ExactSizeIterator> Iterator for WithIds<I> {
    type Item = (Id, I::Item);
    fn next(&mut self) -> Option<(Id, I::Item)> {
        let item = self.it.next()?;
        let id = self.ids.next().unwrap();
        Some((id, item))
    }
}

trait Numbered: Iterator {
    fn with_ids(self) -> WithIds<Self>
    where
        Self: Sized + ExactSizeIterator,
    {
        WithIds::new(self)
    }
}

impl<I: Iterator> Numbered for I {}

pub enum State {
    Empty { next: u32 },
    Many(Vec<u32>),
}

struct Machine {
    states: Vec<State>,
    ranges: Vec<(u32, u32)>,
}

impl Machine {
    fn show(&self, out: &mut String) {
        for (id, state) in self.states.iter().with_ids() {
            match *state {
                State::Empty { next } if next == 0 => continue,
                State::Empty { next } => out.push_str(&format!("{:?} -> {next}\n", id)),
                State::Many(ref all) => {
                    if all.is_empty() {
                        break;
                    }
                    out.push_str(&format!("{:?}: {:?}\n", id, all));
                }
            }
        }
    }

    fn shift(&mut self, by: u32) -> Result<(), String> {
        for (id, &mut (ref mut start, ref mut end)) in self.ranges.iter_mut().with_ids() {
            *end = end.checked_add(by).ok_or_else(|| format!("{id:?} is too far"))?;
            *start += by;
        }
        Ok(())
    }
}

fn longest<P: AsRef<str>>(all: &[P]) -> Option<Id> {
    let mut best = None;
    let mut len = 0;
    for (id, p) in all.iter().with_ids() {
        if p.as_ref().len() > len {
            len = p.as_ref().len();
            best = Some(id);
        }
    }
    best
}

fn beside(names: &[String], sizes: &Vec<u32>) -> String {
    let mut out = String::new();
    for ((id, name), size) in names.iter().with_ids().zip(sizes.iter()) {
        out += &format!("{id:?} {name} {size}\n");
    }
    out
}

pub fn run() -> String {
    let mut out = String::new();
    let mut m = Machine {
        states: vec![State::Empty { next: 3 }, State::Empty { next: 0 }, State::Many(vec![4, 5]), State::Many(vec![]), State::Empty { next: 9 }],
        ranges: vec![(1, 2), (3, u32::MAX - 4), (5, 6)],
    };
    m.show(&mut out);
    out += &format!("{:?} {:?}\n", m.shift(4), m.ranges);
    out += &format!("{:?} {:?}\n", m.shift(1), m.ranges);
    out += &format!("{:?} {:?}\n", longest(&["a", "ccc", "bb"]), longest::<String>(&[]));
    out += &beside(&["x".to_string(), "y".to_string(), "z".to_string()], &vec![7, 8]);
    out
}
