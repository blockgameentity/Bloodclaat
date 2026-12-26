// What a search or a filter of borrowed items answers, kept past the search: cloned, or an item of a
// type that a cursor hands out as copies.
use std::collections::HashMap;
use std::slice::Iter;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone)]
enum Command {
    Draw(Vec<u32>),
    Copy(String),
    End,
}

#[derive(Debug, Clone)]
struct Record {
    offset: u64,
    len: u64,
    name: String,
}

struct Cursor<'a> {
    rest: Iter<'a, Command>,
}

impl<'a> Cursor<'a> {
    fn step(&mut self) -> Option<&'a Command> {
        self.rest.next()
    }
}

fn is_draw(c: &Command) -> bool {
    matches!(c, Command::Draw(_))
}

fn size(c: &Command) -> usize {
    match c {
        Command::Draw(v) => v.len(),
        Command::Copy(s) => s.len(),
        Command::End => 0,
    }
}

fn last_draw(commands: &[Command]) -> Option<usize> {
    let last = commands.last().filter(|c| is_draw(c))?;
    Some(size(last))
}

fn longer(commands: &[Command], n: usize) -> usize {
    let find = |least: usize| commands.iter().find(|c| size(c) > least);
    find(n).map_or(0, size)
}

fn record(records: &[Record], at: u64) -> Result<String, String> {
    let r = records
        .iter()
        .find(|r| at >= r.offset && at < r.offset + r.len)
        .cloned()
        .ok_or_else(|| format!("{at} is in no record"))?;
    Ok(format!("{}+{}", r.name, at - r.offset))
}

#[derive(Clone, Copy)]
struct Entry {
    key: u64,
    end: u64,
}

struct Tracker {
    starts: HashMap<u64, u64>,
    by_start: HashMap<u64, Vec<Entry>>,
}

impl Tracker {
    fn entry(&self, key: u64) -> Option<&Entry> {
        self.by_start.get(self.starts.get(&key)?)?.iter().find(|e| e.key == key)
    }
}

struct Slot([AtomicU64; 2]);

struct Table {
    sets: Vec<[Slot; 2]>,
}

fn set_of(table: &Table, digest: u64) -> &[Slot; 2] {
    &table.sets[digest as usize % table.sets.len()]
}

fn known(table: &Table, digest: u64) -> bool {
    set_of(table, digest).iter().any(|slot| slot.0[0].load(Ordering::Relaxed) == digest)
}

fn main() {
    let commands = vec![Command::Copy("four".to_string()), Command::End, Command::Draw(vec![1, 2, 3, 4, 5])];
    println!("{:?} {:?} {:?}", last_draw(&commands), last_draw(&commands[..2]), last_draw(&[]));
    println!("{} {} {}", longer(&commands, 0), longer(&commands, 4), longer(&commands, 9));
    let mut cursor = Cursor { rest: commands.iter() };
    while let Some(c) = cursor.step() {
        print!("{} ", size(c));
    }
    println!();
    let records = vec![
        Record { offset: 0, len: 4, name: "head".to_string() },
        Record { offset: 4, len: 10, name: "body".to_string() },
    ];
    println!("{:?} {:?} {:?}", record(&records, 3), record(&records, 9), record(&records, 14));
    let mut tracker = Tracker { starts: HashMap::new(), by_start: HashMap::new() };
    tracker.starts.insert(7, 100);
    tracker.starts.insert(8, 100);
    tracker.starts.insert(9, 200);
    tracker.by_start.insert(100, vec![Entry { key: 7, end: 110 }, Entry { key: 8, end: 120 }]);
    let end = |k| tracker.entry(k).map(|e| e.end);
    println!("{:?} {:?} {:?} {:?}", end(7), end(8), end(9), end(10));
    let slot = |x| Slot([AtomicU64::new(x), AtomicU64::new(0)]);
    let table = Table { sets: vec![[slot(4), slot(6)], [slot(5), slot(0)]] };
    println!("{} {} {}", known(&table, 6), known(&table, 5), known(&table, 7));
}
