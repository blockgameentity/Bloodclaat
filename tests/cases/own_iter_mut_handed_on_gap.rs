// The same, and an item is handed to a function that writes it.
//@ gap: type std::IterMut
struct Map {
    keys: Vec<String>,
    values: Vec<u32>,
}

struct Pairs<'a> {
    keys: std::slice::IterMut<'a, String>,
    values: std::slice::IterMut<'a, u32>,
}

impl<'a> Iterator for Pairs<'a> {
    type Item = (&'a String, &'a mut u32);

    fn next(&mut self) -> Option<(&'a String, &'a mut u32)> {
        match self.keys.next() {
            Some(k) => {
                let v = self.values.next().unwrap();
                Some((k, v))
            }
            None => None,
        }
    }
}

impl Map {
    fn iter_mut(&mut self) -> Pairs<'_> {
        Pairs {
            keys: self.keys.iter_mut(),
            values: self.values.iter_mut(),
        }
    }
}

fn raise(value: &mut u32) {
    *value += 10;
}

pub fn run() -> String {
    let mut map = Map {
        keys: vec!["a".to_string(), "b".to_string()],
        values: vec![1, 2],
    };
    let mut out = String::new();
    for (name, value) in map.iter_mut() {
        raise(value);
        out.push_str(name);
    }
    out
}
