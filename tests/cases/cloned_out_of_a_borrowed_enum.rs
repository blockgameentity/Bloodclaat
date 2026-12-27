// A task made of a borrowed one by cloning what an enum of references holds, and a property found by its type and cloned.
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
#[derive(Clone)]
struct Unparker {
    inner: Arc<Mutex<Vec<u32>>>,
}
#[derive(Clone)]
struct Waker {
    inner: Arc<AtomicU32>,
}
enum Task {
    Waker(Waker),
    Unparker(Unparker),
}
#[derive(Clone, Copy)]
enum TaskRef<'a> {
    Waker(&'a Waker),
    Unparker(&'a Unparker),
}
impl Task {
    fn wake(self) {
        match self {
            Task::Waker(w) => {
                w.inner.fetch_add(1, Ordering::SeqCst);
            }
            Task::Unparker(u) => u.inner.lock().unwrap().push(3),
        }
    }
}
impl TaskRef<'_> {
    fn into_task(self) -> Task {
        match self {
            Self::Waker(w) => Task::Waker(w.clone()),
            Self::Unparker(u) => Task::Unparker(u.clone()),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
enum Feature {
    Fast,
    Named(String),
}
struct Properties {
    map: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
}
impl Properties {
    fn get_property<T: Any + Send + Sync + 'static>(&self) -> Option<&T> {
        self.map
            .get(&TypeId::of::<T>())
            .and_then(|b| b.downcast_ref())
    }
}
fn main() {
    let u = Unparker {
        inner: Arc::new(Mutex::new(vec![1])),
    };
    let w = Waker {
        inner: Arc::new(AtomicU32::new(4)),
    };
    let held = [
        TaskRef::Waker(&w).into_task(),
        TaskRef::Unparker(&u).into_task(),
    ];
    u.inner.lock().unwrap().push(2);
    for t in held {
        t.wake();
    }
    println!(
        "{:?} {}",
        u.inner.lock().unwrap(),
        w.inner.load(Ordering::SeqCst)
    );
    let mut p = Properties {
        map: HashMap::new(),
    };
    p.map.insert(
        TypeId::of::<Vec<Feature>>(),
        Box::new(vec![Feature::Fast, Feature::Named("x".into())]),
    );
    p.map.insert(TypeId::of::<u32>(), Box::new(5u32));
    let mut found = p.get_property::<Vec<Feature>>().cloned();
    if let Some(f) = &mut found {
        f.push(Feature::Fast);
    }
    println!(
        "{found:?} {:?} {:?} {:?}",
        p.get_property::<u32>().cloned(),
        p.get_property::<Vec<Feature>>().map(|v| v.len()),
        p.get_property::<String>().cloned()
    );
}
