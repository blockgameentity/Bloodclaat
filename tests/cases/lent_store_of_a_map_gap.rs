//@ gap: derived order or default over a lent list that a type parameter stands for
//@ gap: order of Fields, which holds a lent list that a type parameter stands for
// A struct over a store that is a lent list, as icu's `Fields(LiteMap<Key, Value, &'static [(Key, Value)]>)` without `alloc`:
// its default and its empty value lend a list out of nothing.
use std::marker::PhantomData;

trait StoreEmpty<K, V> {
    const EMPTY: Self;
}
impl<'a, K: 'a, V: 'a> StoreEmpty<K, V> for &'a [(K, V)] {
    const EMPTY: &'a [(K, V)] = &[];
}
impl<K, V> StoreEmpty<K, V> for Vec<(K, V)> {
    const EMPTY: Vec<(K, V)> = Vec::new();
}

#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
struct Lite<K, V, S> {
    values: S,
    key: PhantomData<K>,
    value: PhantomData<V>,
}

impl<K, V, S: StoreEmpty<K, V>> Lite<K, V, S> {
    const fn new() -> Self { Lite { values: S::EMPTY, key: PhantomData, value: PhantomData } }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
struct Fields(Lite<u32, u8, &'static [(u32, u8)]>);

impl Fields {
    fn new() -> Self { Fields(Lite::new()) }
}

// Its order asked for among others, as icu's `Transform::total_cmp`.
struct Transform {
    lang: u8,
    fields: Fields,
}

impl Transform {
    fn total_cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.lang, &self.fields).cmp(&(other.lang, &other.fields))
    }
}

fn main() {
    let owned: Lite<u32, u8, Vec<(u32, u8)>> = Lite::new();
    println!("{}", owned.values.len());
    println!("{} {}", Fields::new() == Fields::default(), Fields::new() <= Fields::default());
    let (a, b) = (Transform { lang: 1, fields: Fields::new() }, Transform { lang: 2, fields: Fields::new() });
    println!("{:?}", a.total_cmp(&b));
}
