struct Bucket {
    key: String,
    value: String,
}

struct Core {
    entries: Vec<Bucket>,
}

impl Core {
    fn as_entries(&self) -> &[Bucket] {
        &self.entries
    }
}

struct Map {
    core: Core,
}

impl Map {
    fn as_entries(&self) -> &[Bucket] {
        self.core.as_entries()
    }
    fn index(&self, i: usize) -> &String {
        &self.as_entries()[i].value
    }
    fn get(&self, key: &str) -> Option<&String> {
        if let Some(i) = self.as_entries().iter().position(|b| b.key == key) { Some(&self.as_entries()[i].value) } else { None }
    }
}

fn main() {
    let map = Map { core: Core { entries: (0..3).map(|i| Bucket { key: format!("k{i}"), value: format!("v{i}") }).collect() } };
    println!("{}", map.index(1));
    for key in ["k2", "no"] {
        match map.get(key) {
            Some(value) => println!("{value}"),
            None => println!("none"),
        }
    }
}
