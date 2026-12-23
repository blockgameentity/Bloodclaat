//! Associated types of an `impl Trait` argument, and `Copy` parameters in a written `Extend`.
pub trait Source {
    type Item;
    fn pull(&self) -> Self::Item;
}

pub struct Seven;
impl Source for Seven {
    type Item = u32;
    fn pull(&self) -> u32 {
        7
    }
}

fn twice(s: impl Source) -> u32 {
    let a = s.pull();
    let b = s.pull();
    let _ = (a, b);
    2
}

pub struct Bag<K> {
    pub items: Vec<K>,
}

impl<K: Copy> Extend<K> for Bag<K> {
    fn extend<I: IntoIterator<Item = K>>(&mut self, iter: I) {
        for k in iter {
            self.items.push(k);
        }
    }
}

pub fn run() -> String {
    let mut bag: Bag<u8> = Bag { items: Vec::new() };
    bag.extend(vec![3u8, 4]);
    bag.extend([5u8]);
    format!("{} {:?}", twice(Seven), bag.items)
}
