// A map of values by their type, as http's `Extensions`.
use std::any::{Any, TypeId};
use std::collections::HashMap;

#[derive(Default)]
pub struct Extensions {
    map: Option<Box<HashMap<TypeId, Box<dyn Any + Send + Sync>>>>,
}
impl Extensions {
    pub fn insert<T: Send + Sync + 'static>(&mut self, v: T) {
        self.map.get_or_insert_with(Box::default).insert(TypeId::of::<T>(), Box::new(v));
    }
    pub fn get<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.map
            .as_ref()
            .and_then(|map| map.get(&TypeId::of::<T>()))
            .and_then(|boxed| (**boxed).downcast_ref())
    }
}
