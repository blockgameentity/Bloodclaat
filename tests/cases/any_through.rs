use std::any::{Any, TypeId};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Clone)]
struct Held {
    inner: Arc<dyn Any + Send + Sync>,
}

impl Held {
    fn new<V: Any + Clone + Send + Sync + 'static>(v: V) -> Self {
        Held { inner: Arc::new(v) }
    }
    fn downcast_ref<T: Any + Clone + Send + Sync + 'static>(&self) -> Option<&T> {
        self.inner.downcast_ref::<T>()
    }
}

struct Extensions {
    extensions: BTreeMap<TypeId, Held>,
}

impl Extensions {
    fn get<T: Any + Clone + Send + Sync + 'static>(&self) -> Option<&T> {
        let id = TypeId::of::<T>();
        self.extensions.get(&id).map(|e| e.downcast_ref::<T>().expect("tracked by type"))
    }
    fn set<T: Any + Clone + Send + Sync + 'static>(&mut self, v: T) {
        self.extensions.insert(TypeId::of::<T>(), Held::new(v));
    }
}

#[derive(Clone, Default)]
struct Styles {
    header: String,
}

pub fn run() -> String {
    let mut e = Extensions { extensions: BTreeMap::new() };
    let before = e.get::<Styles>().is_none();
    e.set(Styles { header: "bold".to_string() });
    let after = e.get::<Styles>().map(|s| s.header.len());
    let text = e.get::<Styles>().unwrap().header.clone();
    format!("{before} {after:?} {text}")
}
