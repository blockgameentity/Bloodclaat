// A map of headers whose values are dropped: the runtime's map copies what it hands out.
//@ gap: Kept: a HeaderMap of values that are dropped
//@ gap: insert: expression: a call that may drop a value with drop work: http::header::map::insert
use http::HeaderMap;

struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("gone {}", self.0);
    }
}

struct Kept {
    map: HeaderMap<Loud>,
}

fn insert(kept: &mut Kept, n: u32) -> bool {
    kept.map.insert("a", Loud(n)).is_some()
}

fn main() {
    let mut kept = Kept { map: HeaderMap::default() };
    println!("{} {}", insert(&mut kept, 1), insert(&mut kept, 2));
    println!("{}", older::HeaderMap::new().len());
}
