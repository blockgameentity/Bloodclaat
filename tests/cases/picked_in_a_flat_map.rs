// A `&mut` that a lookup in two lists picks, held in a local and written through, as clap's
// ArgMatcher adds a value to what its FlatMap holds for an argument.
struct FlatMap {
    keys: Vec<String>,
    values: Vec<Matched>,
}

struct Matched {
    vals: Vec<String>,
    indices: Vec<usize>,
}

impl FlatMap {
    fn get_mut(&mut self, k: &str) -> Option<&mut Matched> {
        for (index, existing) in self.keys.iter().enumerate() {
            if existing.as_str() == k {
                return Some(&mut self.values[index]);
            }
        }
        None
    }
}

struct Matcher {
    args: FlatMap,
}

impl Matcher {
    fn get_mut(&mut self, arg: &str) -> Option<&mut Matched> {
        self.args.get_mut(arg)
    }

    fn add_val_to(&mut self, arg: &str, val: String) {
        let ma = self.get_mut(arg).expect("internal error");
        ma.vals.push(val);
    }

    fn add_index_to(&mut self, arg: &str, idx: usize) {
        let ma = self.get_mut(arg).expect("internal error");
        ma.indices.push(idx);
    }
}

fn main() {
    let args = FlatMap {
        keys: vec!["a".to_string(), "b".to_string()],
        values: vec![
            Matched { vals: Vec::new(), indices: Vec::new() },
            Matched { vals: Vec::new(), indices: Vec::new() },
        ],
    };
    let mut m = Matcher { args };
    m.add_val_to("b", "one".to_string());
    m.add_val_to("a", "two".to_string());
    m.add_val_to("b", "three".to_string());
    m.add_index_to("b", 4);
    for v in &m.args.values {
        println!("{:?} {:?}", v.vals, v.indices);
    }
}
