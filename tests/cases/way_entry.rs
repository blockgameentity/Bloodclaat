struct Flat {
    keys: Vec<String>,
    values: Vec<Vec<u64>>,
}

enum Entry<'a> {
    Vacant(VacantEntry<'a>),
    Occupied(OccupiedEntry<'a>),
}

struct VacantEntry<'a> {
    v: &'a mut Flat,
    key: String,
}

struct OccupiedEntry<'a> {
    v: &'a mut Flat,
    index: usize,
}

impl Flat {
    fn entry(&mut self, key: String) -> Entry<'_> {
        println!("entry {key}");
        for (index, existing) in self.keys.iter().enumerate() {
            if *existing == key {
                return Entry::Occupied(OccupiedEntry { v: self, index });
            }
        }
        Entry::Vacant(VacantEntry { v: self, key })
    }
}

impl<'a> Entry<'a> {
    fn or_insert(self, default: Vec<u64>) -> &'a mut Vec<u64> {
        match self {
            Entry::Occupied(entry) => &mut entry.v.values[entry.index],
            Entry::Vacant(entry) => {
                entry.v.keys.push(entry.key);
                entry.v.values.push(default);
                entry.v.values.last_mut().unwrap()
            }
        }
    }

    fn or_insert_with<F: FnOnce() -> Vec<u64>>(self, default: F) -> &'a mut Vec<u64> {
        match self {
            Entry::Occupied(entry) => &mut entry.v.values[entry.index],
            Entry::Vacant(entry) => {
                entry.v.keys.push(entry.key);
                entry.v.values.push(default());
                entry.v.values.last_mut().unwrap()
            }
        }
    }
}

struct Matcher {
    args: Flat,
    seen: u64,
}

impl Matcher {
    fn entry(&mut self, key: String) -> Entry<'_> {
        self.args.entry(key)
    }

    fn start(&mut self, id: &str, n: u64) {
        let ma = self.entry(id.to_string()).or_insert(made(n));
        ma.push(n);
        ma.push(n + 1);
        self.seen += 1;
    }
}

fn made(n: u64) -> Vec<u64> {
    println!("made {n}");
    vec![n * 10]
}

fn main() {
    let mut m = Matcher { args: Flat { keys: vec![], values: vec![] }, seen: 0 };
    m.start("a", 1);
    m.start("b", 2);
    m.start("a", 3);
    let x = m.args.entry("c".to_string()).or_insert_with(|| made(4));
    x.push(5);
    m.args.entry("c".to_string()).or_insert_with(|| made(6)).push(7);
    m.args.entry("a".to_string()).or_insert(made(8)).push(9);
    println!("{:?} {:?} {}", m.args.keys, m.args.values, m.seen);
}
