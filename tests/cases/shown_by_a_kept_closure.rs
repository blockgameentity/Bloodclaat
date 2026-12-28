// A value whose `Debug` calls a closure it keeps, over a type that ends or counts something: in a map, a list and an
// option of a derived `Debug`, and given as a `&dyn Debug`, as tracing records aws-smithy's `EndpointResolverParams`.
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::fmt::{self, Debug};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

struct Erased { field: Box<dyn Any + Send + Sync>, debug: Arc<dyn Fn(&Box<dyn Any + Send + Sync>, &mut fmt::Formatter<'_>) -> fmt::Result + Send + Sync> }
impl Debug for Erased { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str("Erased:")?; (self.debug)(&self.field, f) } }
impl Erased {
    fn new<T: Debug + Send + Sync + 'static>(value: T) -> Self {
        let debug = |value: &Box<dyn Any + Send + Sync>, f: &mut fmt::Formatter<'_>| Debug::fmt(value.downcast_ref::<T>().expect("its type"), f);
        Self { field: Box::new(value), debug: Arc::new(debug) }
    }
}

#[derive(Debug)]
struct Counted { serial: Arc<AtomicU32> }
#[derive(Debug)]
struct Count { used: Arc<Mutex<u32>> }
#[derive(Debug)]
struct Params { inner: Erased, property: HashMap<TypeId2, Erased> }
#[derive(Debug, PartialEq, Eq, Hash)]
struct TypeId2(u32);
#[derive(Debug)]
struct Choice { id: &'static str, settings: Option<Erased> }

trait Visit { fn record(&mut self, name: &str, value: &dyn Debug); }
struct Lines(Vec<String>);
impl Visit for Lines { fn record(&mut self, name: &str, value: &dyn Debug) { self.0.push(format!("{name}={value:?}")); self.0.push(format!("{value:#?}")); } }
fn show(what: &dyn Debug) { println!("{what:?}"); }
struct Shown<T>(T);
impl<T: Debug> Shown<T> { fn record(&self, visitor: &mut dyn Visit) { visitor.record("shown", &self.0) } }

fn main() {
    let used = Arc::new(Mutex::new(1));
    let mut property = HashMap::new();
    property.insert(TypeId2(4), Erased::new(Some("region")));
    let params = Params { inner: Erased::new(Count { used: used.clone() }), property };
    println!("{params:?}");
    *used.lock().unwrap() += 1;
    println!("{params:#?}");
    let choices = vec![Choice { id: "a", settings: None }, Choice { id: "b", settings: Some(Erased::new(7u8)) }];
    let serial = Counted { serial: Arc::new(AtomicU32::new(5)) };
    serial.serial.store(6, Ordering::SeqCst);
    show(&serial);
    let mut lines = Lines(vec![]);
    lines.record("params", &params);
    lines.record("choices", &choices);
    Shown(choices).record(&mut lines);
    lines.record("plain", &"text");
    for line in lines.0 { println!("{line}"); }
    println!("{}", TypeId::of::<u8>() == TypeId::of::<u8>());
}
