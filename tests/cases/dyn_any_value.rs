// A value kept as `Arc<dyn Any>` with the id of its type, and taken back by it, as clap's `AnyValue`.
use std::any::{Any, TypeId};
use std::sync::Arc;

#[derive(Clone)]
struct AnyValue {
    inner: Arc<dyn Any + Send + Sync + 'static>,
    id: TypeId,
}

impl AnyValue {
    fn new<V: Any + Clone + Send + Sync + 'static>(inner: V) -> Self {
        let id = TypeId::of::<V>();
        let inner = Arc::new(inner);
        Self { inner, id }
    }

    fn downcast_ref<T: Any + Clone + Send + Sync + 'static>(&self) -> Option<&T> {
        self.inner.downcast_ref::<T>()
    }

    fn downcast_into<T: Any + Clone + Send + Sync>(self) -> Result<T, Self> {
        let id = self.id;
        let value = match Arc::downcast::<T>(self.inner).map_err(|inner| Self { inner, id }) {
            Ok(value) => value,
            Err(back) => return Err(back),
        };
        let value = Arc::try_unwrap(value).unwrap_or_else(|arc| (*arc).clone());
        Ok(value)
    }
}

fn main() {
    let values = vec![AnyValue::new(7u32), AnyValue::new(String::from("seven")), AnyValue::new(true)];
    for v in &values {
        println!("{:?} {:?}", v.downcast_ref::<u32>(), v.downcast_ref::<String>());
        println!("{}", v.id == TypeId::of::<bool>());
    }
    for v in values {
        let id = v.id;
        match v.downcast_into::<String>() {
            Ok(s) => println!("string {s}"),
            Err(back) => match back.downcast_into::<u32>() {
                Ok(n) => println!("number {n}"),
                Err(other) => println!("other {}", other.id == id),
            },
        }
    }
}
