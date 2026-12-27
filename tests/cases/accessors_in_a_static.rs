// A generic struct of two callbacks, one that reads through `&M` and one that writes through `&mut M`,
// kept as a `dyn` in a static, as the map accessors of protobuf's descriptors.
use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;
use std::sync::OnceLock;

trait Accessor: Send + Sync + 'static {
    fn kind(&self) -> &'static str;
    fn size(&self, m: &Message) -> usize;
}

#[derive(Default)]
struct Message {
    fields: HashMap<String, u32>,
    order: BTreeMap<u32, String>,
}

trait Whole: 'static {
    fn of(m: &Message) -> &Self;
}

impl Whole for Message {
    fn of(m: &Message) -> &Self { m }
}

#[allow(dead_code)]
struct Impl<M, T> {
    get: fn(&M) -> &T,
    get_mut: fn(&mut M) -> &mut T,
}

impl<M: Whole, K: Eq + Hash + 'static, V: 'static> Accessor for Impl<M, HashMap<K, V>> {
    fn kind(&self) -> &'static str { "hash" }
    fn size(&self, m: &Message) -> usize { (self.get)(M::of(m)).len() }
}

impl<M: Whole, K: Ord + 'static, V: 'static> Accessor for Impl<M, BTreeMap<K, V>> {
    fn kind(&self) -> &'static str { "tree" }
    fn size(&self, m: &Message) -> usize { (self.get)(M::of(m)).len() }
}

struct Field {
    name: &'static str,
    accessor: Box<dyn Accessor>,
}

fn make<M: 'static, T: 'static>(name: &'static str, get: fn(&M) -> &T, get_mut: fn(&mut M) -> &mut T) -> Field
where
    Impl<M, T>: Accessor,
{
    Field { name, accessor: Box::new(Impl::<M, T> { get, get_mut }) }
}

fn fields() -> &'static Vec<Field> {
    static FIELDS: OnceLock<Vec<Field>> = OnceLock::new();
    FIELDS.get_or_init(|| {
        let mut all = Vec::new();
        all.push(make::<_, HashMap<_, _>>("fields", |m: &Message| &m.fields, |m: &mut Message| &mut m.fields));
        all.push(make::<_, BTreeMap<_, _>>("order", |m: &Message| &m.order, |m: &mut Message| &mut m.order));
        all
    })
}

fn main() {
    let mut m = Message::default();
    m.fields.insert("a".to_string(), 1);
    m.fields.insert("b".to_string(), 2);
    m.order.insert(3, "c".to_string());
    for f in fields() {
        println!("{} {} {}", f.name, f.accessor.kind(), f.accessor.size(&m));
    }
    let own = Impl::<Message, HashMap<String, u32>> { get: |m| &m.fields, get_mut: |m| &mut m.fields };
    m.fields.clear();
    println!("{} {}", (own.get)(&m).len(), fields()[0].accessor.size(&m));
}
