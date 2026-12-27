// The constant of a trait for a lent list, as litemap's `StoreConstEmpty` for `&[(K, V)]`.
trait ConstEmpty<K, V> {
    const EMPTY: Self;
}

impl<'a, K: 'a, V: 'a> ConstEmpty<K, V> for &'a [(K, V)] {
    const EMPTY: &'a [(K, V)] = &[];
}

impl<K, V> ConstEmpty<K, V> for Vec<(K, V)> {
    const EMPTY: Vec<(K, V)> = Vec::new();
}

fn main() {
    let lent = <&[(u32, u8)] as ConstEmpty<u32, u8>>::EMPTY;
    let mut own = <Vec<(u32, u8)> as ConstEmpty<u32, u8>>::EMPTY;
    own.push((1, 2));
    println!("{} {:?}", lent.len(), own);
}
