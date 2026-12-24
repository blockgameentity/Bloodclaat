use std::ops::Index;

struct Table {
    names: Vec<String>,
    values: Vec<u32>,
}

trait Key {
    fn position(&self, t: &Table) -> usize;
}

impl Key for str {
    fn position(&self, t: &Table) -> usize {
        t.names.iter().position(|n| n == self).unwrap_or(0)
    }
}

impl<I: Key + ?Sized> Index<&I> for Table {
    type Output = u32;
    fn index(&self, i: &I) -> &u32 {
        &self.values[i.position(self)]
    }
}

fn main() {
    let t = Table { names: vec![String::from("none"), String::from("name")], values: vec![0, 7] };
    println!("{} {}", t["name"], t["other"]);
}
