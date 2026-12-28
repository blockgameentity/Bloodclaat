// A value put away as `dyn Any` that has something to end: a `Drop` of its own, a lock it shares. The box ends it
// once, where it goes out of scope, is replaced or is emptied, and what is taken out of it ends where it is then.
use std::any::Any;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

static ENDED: AtomicU32 = AtomicU32::new(0);
struct Guard { name: &'static str }
impl Drop for Guard { fn drop(&mut self) { println!("end {} ({})", self.name, ENDED.fetch_add(1, Ordering::SeqCst) + 1); } }
struct Partition { name: String, used: Arc<Mutex<u32>> }
struct Setting(u32);

struct Bag { held: HashMap<&'static str, Box<dyn Any + Send + Sync>> }
impl Bag {
    fn put<T: Send + Sync + 'static>(&mut self, key: &'static str, value: T) -> bool { self.held.insert(key, Box::new(value)).is_some() }
    fn get<T: 'static>(&self, key: &str) -> Option<&T> { self.held.get(key).and_then(|v| v.downcast_ref::<T>()) }
}
fn put_named<T: Send + Sync + 'static>(bag: &mut Bag, value: T) -> bool { bag.put("named", value) }

fn boxed(n: u32) -> Box<dyn Any> {
    match n { 0 => Box::new(Guard { name: "made" }), 1 => Box::new(Setting(7)), _ => Box::new("text".to_string()) }
}

fn main() {
    let used = Arc::new(Mutex::new(1));
    let mut bag = Bag { held: HashMap::new() };
    bag.put("part", Partition { name: "p".to_string(), used: used.clone() });
    bag.put("number", Setting(3));
    *used.lock().unwrap() += 1;
    if let Some(p) = bag.get::<Partition>("part") { println!("{} {}", p.name, p.used.lock().unwrap()); }
    println!("{:?} {}", bag.get::<Setting>("number").map(|s| s.0), Arc::strong_count(&used));
    println!("{}", put_named(&mut bag, Guard { name: "first" }));
    println!("{}", put_named(&mut bag, Guard { name: "second" }));
    println!("{:?}", bag.get::<Guard>("named").map(|g| g.name));
    drop(bag);
    println!("dropped {}", Arc::strong_count(&used));
    for n in 0..3 {
        let one = boxed(n);
        println!("{n} {} {}", one.is::<Guard>(), one.is::<Setting>());
    }
    match boxed(0).downcast::<Guard>() {
        Ok(g) => println!("out {}", g.name),
        Err(_) => println!("other"),
    }
    match boxed(0).downcast::<Setting>() {
        Ok(s) => println!("out {}", s.0),
        Err(_) => println!("other"),
    }
    println!("done {}", ENDED.load(Ordering::SeqCst));
}
