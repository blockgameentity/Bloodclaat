//! A method that answers `Option<&V>` out of a list of options, as `VecMap::get` does.
struct VecMap<V> {
    v: Vec<Option<V>>,
}

#[derive(Clone)]
struct Named {
    name: String,
}

impl<V> VecMap<V> {
    fn get(&self, key: usize) -> Option<&V> {
        if key < self.v.len() {
            self.v[key].as_ref()
        } else {
            None
        }
    }
}

fn main() {
    let map = VecMap { v: vec![None, Some(Named { name: String::from("one") })] };
    for key in 0..3 {
        match map.get(key) {
            Some(n) => println!("{key} {}", n.name),
            None => println!("{key} none"),
        }
    }
    let numbers = VecMap { v: vec![Some(4u32)] };
    println!("{:?} {:?}", numbers.get(0), numbers.get(1));
}
