// A trait over `M` whose method answers a struct that holds `M`'s associated type, as icu_provider's `DataStore`.
trait Marker {
    type Data: Clone + std::fmt::Debug;
}

struct Payload<M: Marker> {
    data: M::Data,
}

trait Store<M: Marker> {
    fn get(&self, at: usize) -> Option<Payload<M>>;
}

struct Items<M: Marker> {
    values: Vec<M::Data>,
}

impl<M: Marker> Store<M> for Items<M> {
    fn get(&self, at: usize) -> Option<Payload<M>> {
        self.values.get(at).map(|v| Payload { data: v.clone() })
    }
}

struct Words;
impl Marker for Words {
    type Data = String;
}

struct Counts;
impl Marker for Counts {
    type Data = u32;
}

fn main() {
    let words: Items<Words> = Items { values: vec!["a".to_string(), "b".to_string()] };
    let counts: Items<Counts> = Items { values: vec![7] };
    println!("{:?} {}", words.get(1).map(|p| p.data), words.get(2).is_none());
    println!("{:?}", counts.get(0).map(|p| p.data));
}
