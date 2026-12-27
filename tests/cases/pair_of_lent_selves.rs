// A trait's method that answers two parts of what it is given, as zerotrie's `MaybeSplitAt`.
trait MaybeSplit<T> {
    fn split_or_all(&self, mid: usize) -> (&Self, &Self);
}

impl<T> MaybeSplit<T> for [T] {
    fn split_or_all(&self, mid: usize) -> (&Self, &Self) {
        if mid > self.len() { (self, &[]) } else { (&self[..mid], &self[mid..]) }
    }
}

fn main() {
    let all = [1u8, 2, 3, 4];
    let (a, b) = all[..].split_or_all(1);
    println!("{a:?} {b:?}");
    let (a, b) = b.split_or_all(9);
    println!("{a:?} {b:?}");
}
