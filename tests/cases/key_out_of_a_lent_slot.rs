// A small Copy struct that a map lends, put into another by its field's name, as h2's `Key { index, stream_id }`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct StreamId(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SlabIndex(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Key {
    index: SlabIndex,
    stream_id: StreamId,
}

struct Pairs<K, V> {
    list: Vec<(K, V)>,
}

impl<K: PartialEq, V> Pairs<K, V> {
    fn get(&self, key: &K) -> Option<&V> {
        self.list.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
    fn first(&self) -> Slot<'_, K, V> {
        Slot { at: &self.list[0] }
    }
}

struct Slot<'a, K, V> {
    at: &'a (K, V),
}

impl<K, V> Slot<'_, K, V> {
    fn key(&self) -> &K {
        &self.at.0
    }
    fn get(&self) -> &V {
        &self.at.1
    }
}

struct Store {
    ids: Pairs<StreamId, SlabIndex>,
}

impl Store {
    fn find(&self, id: &StreamId) -> Option<Key> {
        let index = match self.ids.get(id) {
            Some(key) => *key,
            None => return None,
        };
        Some(Key { index, stream_id: *id })
    }
}

struct Occupied<'a> {
    ids: Slot<'a, StreamId, SlabIndex>,
}

impl Occupied<'_> {
    fn key(&self) -> Key {
        let stream_id = *self.ids.key();
        let index = *self.ids.get();
        Key { index, stream_id }
    }
}

fn main() {
    let store = Store { ids: Pairs { list: vec![(StreamId(1), SlabIndex(7)), (StreamId(3), SlabIndex(9))] } };
    println!("{:?} {:?}", store.find(&StreamId(3)), store.find(&StreamId(4)));
    println!("{:?}", Occupied { ids: store.ids.first() }.key());
}
