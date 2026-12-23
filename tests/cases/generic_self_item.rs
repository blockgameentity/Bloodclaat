//! A hand-written `Extend` and `FromIterator` whose items are the type itself.
#[derive(Clone, Copy)]
pub struct Flags(pub u32);

impl Extend<Self> for Flags {
    fn extend<T: IntoIterator<Item = Self>>(&mut self, iterator: T) {
        for item in iterator {
            self.0 |= item.0;
        }
    }
}

impl FromIterator<Self> for Flags {
    fn from_iter<T: IntoIterator<Item = Self>>(iterator: T) -> Self {
        let mut out = Flags(0);
        out.extend(iterator);
        out
    }
}

pub fn run() -> String {
    let mut a = Flags(1);
    a.extend(vec![Flags(2), Flags(8)]);
    let b: Flags = vec![Flags(4), Flags(16)].into_iter().collect();
    format!("{} {}", a.0, b.0)
}
