use std::collections::BTreeMap;

struct Held<T> {
    tile: T,
}

struct Registry<T> {
    tiles: BTreeMap<(u64, u64), Held<T>>,
}

impl<T> Registry<T> {
    fn keys_and_tiles(&self) -> Vec<((u64, u64), &T)> {
        self.tiles.iter().map(|(&k, e)| (k, &e.tile)).collect()
    }
}

fn main() {
    let shelf = listed::Shelf { items: vec![(1, "a".to_string()), (2, "b".to_string())] };
    for (n, s) in shelf.numbered() {
        println!("{n} {s}");
    }
    let mut tiles = Registry { tiles: BTreeMap::new() };
    for k in 0..4 {
        tiles.tiles.insert((k, 2), Held { tile: format!("t{k}") });
    }
    for (k, t) in tiles.keys_and_tiles() {
        println!("{k:?} {t}");
    }
}

mod listed {
    pub struct Shelf<T> {
        pub items: Vec<(u64, T)>,
    }

    impl<T> Shelf<T> {
        pub fn numbered(&self) -> Vec<(usize, &T)> {
            self.items.iter().enumerate().map(|(k, e)| (k, &e.1)).collect()
        }
    }
}
