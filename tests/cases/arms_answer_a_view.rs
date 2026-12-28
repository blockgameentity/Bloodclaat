//! A match arm that answers with a view of what it bound: a name kept in an option, a key behind a trait object, an entry of an enum.
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
struct Bytes(Vec<u8>);

impl AsRef<[u8]> for Bytes {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

#[derive(Clone, Debug)]
struct Name(Bytes);

impl AsRef<[u8]> for Name {
    fn as_ref(&self) -> &[u8] {
        self.0.as_ref()
    }
}

struct State {
    name: Option<Name>,
    seen: u32,
}

impl State {
    fn name(&self) -> Option<&[u8]> {
        self.name.as_ref().map(AsRef::as_ref)
    }
}

trait Exchange: Send + Sync {
    fn key(&self) -> &[u8];
    fn group(&self) -> u16;
}

struct Point {
    bytes: [u8; 4],
    len: usize,
}

impl AsRef<[u8]> for Point {
    fn as_ref(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}

struct Started {
    group: u16,
    point: Point,
}

impl Exchange for Started {
    fn key(&self) -> &[u8] {
        self.point.as_ref()
    }

    fn group(&self) -> u16 {
        self.group
    }
}

trait Verifier: Send + Sync {
    fn hints(&self) -> Option<&[Name]> {
        None
    }
    fn subjects(&self) -> &[Name];
}

struct Rooted {
    subjects: Arc<[Name]>,
}

struct Nobody {
    none: Vec<Name>,
}

impl Verifier for Rooted {
    fn hints(&self) -> Option<&[Name]> {
        Some(&self.subjects)
    }
    fn subjects(&self) -> &[Name] {
        &self.subjects
    }
}

impl Verifier for Nobody {
    fn subjects(&self) -> &[Name] {
        &self.none
    }
}

#[derive(Debug)]
struct OwnedEntry {
    serial: Vec<u8>,
    when: u64,
}

#[derive(Debug)]
struct Entry<'a> {
    serial: &'a [u8],
    when: u64,
}

impl OwnedEntry {
    fn borrow(&self) -> Entry<'_> {
        Entry { serial: &self.serial, when: self.when }
    }
}

struct OwnedList {
    entries: HashMap<Vec<u8>, OwnedEntry>,
}

impl OwnedList {
    fn find(&self, serial: &[u8]) -> Result<Option<Entry<'_>>, String> {
        Ok(self.entries.get(serial).map(|e| e.borrow()))
    }
}

struct LentList<'a> {
    bytes: &'a [u8],
}

impl LentList<'_> {
    fn find(&self, serial: &[u8]) -> Result<Option<Entry<'_>>, String> {
        if serial.is_empty() {
            return Err("no serial".to_string());
        }
        for (n, part) in self.bytes.chunks(serial.len()).enumerate() {
            if part == serial {
                return Ok(Some(Entry { serial: part, when: n as u64 }));
            }
        }
        Ok(None)
    }
}

enum List<'a> {
    Owned(OwnedList),
    Lent(LentList<'a>),
}

impl List<'_> {
    fn find(&self, serial: &[u8]) -> Result<Option<Entry<'_>>, String> {
        match self {
            List::Owned(list) => list.find(serial),
            List::Lent(list) => list.find(serial),
        }
    }
}

fn main() {
    let mut state = State { name: None, seen: 1 };
    println!("{:?} {}", state.name(), state.seen);
    state.name = Some(Name(Bytes(vec![104, 50])));
    println!("{:?}", state.name());
    let started: Box<dyn Exchange> = Box::new(Started { group: 29, point: Point { bytes: [1, 2, 3, 4], len: 3 } });
    println!("{:?} {}", started.key(), started.group());
    let all: Vec<Arc<dyn Verifier>> = vec![Arc::new(Rooted { subjects: vec![Name(Bytes(vec![7]))].into() }), Arc::new(Nobody { none: Vec::new() })];
    for v in &all {
        println!("{:?} {}", v.hints().map(|h| h.len()), v.subjects().len());
    }
    let mut entries = HashMap::new();
    entries.insert(vec![1, 2], OwnedEntry { serial: vec![1, 2], when: 9 });
    let bytes = [5, 6, 7, 8];
    for list in [List::Owned(OwnedList { entries }), List::Lent(LentList { bytes: &bytes })] {
        println!("{:?} {:?} {:?}", list.find(&[1, 2]), list.find(&[7, 8]), list.find(&[]).is_err());
    }
}
