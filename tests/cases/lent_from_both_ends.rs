struct Bucket {
    key: String,
    value: u64,
}

impl Bucket {
    fn refs(&self) -> (&String, &u64) {
        (&self.key, &self.value)
    }
}

struct Iter<'a> {
    iter: std::slice::Iter<'a, Bucket>,
}

impl<'a> Iter<'a> {
    fn next(&mut self) -> Option<(&'a String, &'a u64)> {
        self.iter.next().map(Bucket::refs)
    }
    fn next_back(&mut self) -> Option<(&'a String, &'a u64)> {
        self.iter.next_back().map(Bucket::refs)
    }
    fn nth(&mut self, n: usize) -> Option<(&'a String, &'a u64)> {
        self.iter.nth(n).map(Bucket::refs)
    }
}

fn main() {
    let list: Vec<Bucket> = (0..8).map(|i| Bucket { key: format!("k{i}"), value: i * 10 }).collect();
    let mut it = Iter { iter: list.iter() };
    println!("{:?}", it.next());
    println!("{:?}", it.next_back());
    println!("{:?}", it.nth(1));
    println!("{:?}", it.next_back());
    println!("{:?}", it.next());
    println!("{:?}", it.next_back());
    println!("{}", it.iter.len());
    println!("{:?}", it.nth(5));
    println!("{:?}", it.next());
    println!("{:?}", it.next_back());
}
