// Lists and maps kept by their `TypeId` and as `dyn Any`: the allocator and the hasher that only some places name do
// not make another type of them.
use std::any::{Any, TypeId};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

fn id<T: 'static>(_: &T) -> TypeId {
    TypeId::of::<T>()
}

#[derive(Default)]
struct Kept {
    all: BTreeMap<u32, Box<dyn Any>>,
    ids: HashMap<TypeId, u32>,
}

impl Kept {
    fn put<T: 'static>(&mut self, value: T) {
        let n = self.all.len() as u32;
        self.ids.insert(TypeId::of::<T>(), n);
        self.all.insert(n, Box::new(value));
    }
    fn get<T: 'static>(&self) -> Option<&T> {
        let n = self.ids.get(&TypeId::of::<T>())?;
        self.all.get(n).and_then(|b| b.downcast_ref::<T>())
    }
}

fn main() {
    let boxed: Box<dyn Any> = Box::new(vec![3u8, 4]);
    println!(
        "{:?} {}",
        boxed.downcast_ref::<Vec<u8>>(),
        boxed.is::<Vec<u16>>()
    );
    println!("{:?}", boxed.downcast::<Vec<u8>>().map(|v| v.len()).ok());
    let slice: Box<dyn Any> = Box::new(vec![1u8].into_boxed_slice());
    println!("{} {}", slice.is::<Vec<u8>>(), slice.is::<Box<[u8]>>());
    let words: &dyn Any = &vec!["a"];
    println!("{:?}", words.downcast_ref::<Vec<&str>>());
    let list = vec![1u32, 2];
    println!("{}", id(&list) == TypeId::of::<Vec<u32>>());
    println!(
        "{}",
        id(&vec![list.clone()]) == TypeId::of::<Vec<Vec<u32>>>()
    );
    println!("{}", id(&list) == TypeId::of::<Vec<u64>>());
    println!(
        "{}",
        TypeId::of::<HashMap<u8, String>>() == id(&HashMap::<u8, String>::new())
    );
    println!(
        "{}",
        TypeId::of::<HashSet<u8>>() == TypeId::of::<HashSet<u16>>()
    );
    println!(
        "{}",
        TypeId::of::<VecDeque<u8>>() == TypeId::of::<Vec<u8>>()
    );
    let mut kept = Kept::default();
    kept.put(list);
    kept.put(vec![String::from("a")]);
    kept.put(VecDeque::from([7u8]));
    kept.put(5u16);
    println!(
        "{:?} {:?}",
        kept.get::<Vec<u32>>(),
        kept.get::<Vec<String>>()
    );
    println!(
        "{:?} {:?} {:?}",
        kept.get::<VecDeque<u8>>().map(|d| d.len()),
        kept.get::<u16>(),
        kept.get::<Vec<u8>>()
    );
}
