//! What `Some(x)` of an `Option<&T>` binds, copied or cloned into what owns it, as in h2's `Store::find_mut` and
//! its table of headers.
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq)]
struct SlabIndex(u32);

#[derive(Clone, Copy, Debug)]
struct Key {
    index: SlabIndex,
    id: u32,
}

#[derive(Clone, Debug)]
enum Header {
    Field { name: String, value: String },
    Status(u16),
}

struct Store {
    ids: HashMap<u32, SlabIndex>,
    entries: Vec<Header>,
}

impl Store {
    fn find(&mut self, id: &u32) -> Option<Key> {
        let index = match self.ids.get(id) {
            Some(key) => *key,
            None => return None,
        };
        Some(Key { index, id: *id })
    }
    fn get(&self, index: usize) -> Result<Header, String> {
        match self.entries.get(index) {
            Some(e) => Ok(e.clone()),
            None => Err("no such index".to_string()),
        }
    }
}

fn main() {
    let mut store = Store {
        ids: HashMap::from([(3, SlabIndex(7))]),
        entries: vec![Header::Field { name: "a".to_string(), value: "b".to_string() }, Header::Status(200)],
    };
    println!("{:?} {:?}", store.find(&3), store.find(&4).is_none());
    let mut first = store.get(0).unwrap();
    if let Header::Field { value, .. } = &mut first {
        value.push('!');
    }
    println!("{first:?} {:?} {:?} {:?}", store.get(0), store.get(1), store.get(2));
}
