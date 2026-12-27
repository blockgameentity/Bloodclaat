// `List::eq(self, *other)`, where the type has an `eq` for each of several others, as zerovec's `ZeroSlice`.
#[derive(Clone)]
struct List<T> {
    items: Vec<T>,
    extra: u32,
}

impl<T: Copy + PartialEq> PartialEq<List<T>> for List<T> {
    fn eq(&self, other: &List<T>) -> bool {
        self.items == other.items && self.extra == other.extra
    }
}

impl<T: Copy + PartialEq> PartialEq<[T]> for List<T> {
    fn eq(&self, other: &[T]) -> bool {
        self.items.len() == other.len() && (0..other.len()).all(|i| self.items[i] == other[i])
    }
}

impl<T: Copy + PartialEq> PartialEq<&[T]> for List<T> {
    fn eq(&self, other: &&[T]) -> bool {
        List::eq(self, *other)
    }
}

impl<T: Copy + PartialEq, const N: usize> PartialEq<[T; N]> for List<T> {
    fn eq(&self, other: &[T; N]) -> bool {
        List::eq(self, &other[..])
    }
}

fn main() {
    let a = List { items: vec![1u32, 2, 3], extra: 1 };
    let b = List { items: vec![1u32, 2, 3], extra: 2 };
    let whole: &[u32] = &[1, 2, 3];
    println!("{} {} {}", a == b, a == a.clone(), a == *whole);
    println!("{} {}", a == whole, a == &whole[1..]);
    println!("{} {}", a == [1, 2, 3], b == [1, 2]);
}
