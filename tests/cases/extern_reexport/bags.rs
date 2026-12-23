pub struct Noisy(pub u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

pub struct Bag(pub Vec<Noisy>);

pub struct BagIter {
    data: Bag,
}

impl Iterator for BagIter {
    type Item = Noisy;
    fn next(&mut self) -> Option<Noisy> {
        self.data.0.pop()
    }
}

impl IntoIterator for Bag {
    type Item = Noisy;
    type IntoIter = BagIter;
    fn into_iter(self) -> BagIter {
        BagIter { data: self }
    }
}
