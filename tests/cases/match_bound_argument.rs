//! What a `match` over a call binds, handed straight to a method that keeps it, as `?` written by
//! hand does in serde_json's visitors.
struct Source {
    left: u32,
}

impl Source {
    fn next(&mut self) -> Result<Option<String>, String> {
        if self.left == 9 {
            return Err("nine".to_string());
        }
        if self.left == 0 {
            return Ok(None);
        }
        self.left -= 1;
        Ok(Some(format!("item {}", self.left)))
    }
}

struct Bag {
    items: Vec<Option<String>>,
}

impl Bag {
    fn insert(&mut self, item: Option<String>) {
        self.items.push(item);
    }
}

macro_rules! tri {
    ($e:expr) => {
        match $e {
            Ok(value) => value,
            Err(err) => return Err(err),
        }
    };
}

fn fill(mut source: Source) -> Result<Vec<Option<String>>, String> {
    let mut bag = Bag { items: Vec::new() };
    bag.insert(tri!(source.next()));
    bag.insert(tri!(source.next()));
    Ok(bag.items)
}

pub fn run() -> String {
    let mut out = String::new();
    for left in [1, 3, 9] {
        out.push_str(&format!("{:?}\n", fill(Source { left })));
    }
    out
}
