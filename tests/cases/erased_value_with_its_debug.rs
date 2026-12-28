// A value put away as `dyn Any` beside the closure that shows it and the one that copies it, each knowing the
// type, as aws-smithy-types' TypeErasedBox, in which every setting of a client lies.
use std::any::Any;
use std::fmt::{self, Debug};
use std::sync::{Arc, Mutex};

type Shown = Arc<dyn Fn(&Box<dyn Any + Send + Sync>, &mut fmt::Formatter<'_>) -> fmt::Result + Send + Sync>;
type Cloned = Arc<dyn Fn(&Box<dyn Any + Send + Sync>) -> Erased + Send + Sync>;
struct Erased { field: Box<dyn Any + Send + Sync>, debug: Shown, clone: Option<Cloned> }

impl Debug for Erased {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.clone.is_some() { "Erased[Clone]:" } else { "Erased[!Clone]:" })?;
        (self.debug)(&self.field, f)
    }
}

impl Erased {
    fn new<T: Send + Sync + Debug + 'static>(value: T) -> Self {
        let debug = |value: &Box<dyn Any + Send + Sync>, f: &mut fmt::Formatter<'_>| Debug::fmt(value.downcast_ref::<T>().expect("type-checked"), f);
        Self { field: Box::new(value), debug: Arc::new(debug), clone: None }
    }
    fn new_with_clone<T: Send + Sync + Clone + Debug + 'static>(value: T) -> Self {
        let debug = |value: &Box<dyn Any + Send + Sync>, f: &mut fmt::Formatter<'_>| Debug::fmt(value.downcast_ref::<T>().expect("type-checked"), f);
        let clone = |value: &Box<dyn Any + Send + Sync>| Erased::new_with_clone(value.downcast_ref::<T>().expect("typechecked").clone());
        Self { field: Box::new(value), debug: Arc::new(debug), clone: Some(Arc::new(clone)) }
    }
    fn try_clone(&self) -> Option<Self> { Some((self.clone.as_ref()?)(&self.field)) }
    fn downcast_ref<T: Debug + Send + Sync + 'static>(&self) -> Option<&T> { self.field.downcast_ref() }
}

#[derive(Debug, Clone, PartialEq)]
enum Value<T> { Set(T), ExplicitlyUnset(&'static str) }
#[derive(Debug, Clone)]
struct Timeout { connect: Option<u32> }
#[derive(Debug)]
struct Partition { name: String, used: Arc<Mutex<u32>> }

fn main() {
    let whole = Erased::new_with_clone(Value::Set(Timeout { connect: Some(3) }));
    println!("{whole:?}");
    let again = whole.try_clone().unwrap();
    println!("{again:?} {:?}", again.downcast_ref::<Value<Timeout>>().is_some());
    if let Some(Value::Set(t)) = again.downcast_ref::<Value<Timeout>>() { println!("{:?}", t.connect); }
    let unset = Erased::new(Value::<Timeout>::ExplicitlyUnset("timeout"));
    println!("{unset:?} {}", unset.try_clone().is_none());
    let used = Arc::new(Mutex::new(1));
    let part = Erased::new(Partition { name: "p".to_string(), used: used.clone() });
    *used.lock().unwrap() += 1;
    println!("{part:?}");
    if let Some(p) = part.downcast_ref::<Partition>() { println!("{} {}", p.name, p.used.lock().unwrap()); }
    println!("{:?} {:?}", Erased::new("text".to_string()), Erased::new(()));
}
