// A closure whose parameter is a struct's pattern: Blood takes a name there, and the struct is taken apart inside.
use std::sync::Mutex;

#[derive(Debug, Clone, PartialEq)]
struct Global { name: u32, interface: String, version: u32 }

struct Pair(u32, String);

struct Contents { list: Mutex<Vec<Global>> }

impl Contents {
    // As wayland-client's registry does when a global goes away.
    fn remove(&self, remove: u32) -> usize {
        let mut guard = self.list.lock().unwrap();
        guard.retain(|Global { name, .. }| name != &remove);
        guard.len()
    }
}

fn main() {
    let g = |name, interface: &str, version| Global { name, interface: interface.to_string(), version };
    let c = Contents { list: Mutex::new(vec![g(1, "wl_seat", 7), g(2, "wl_shm", 1), g(3, "wl_output", 4), g(2, "again", 2)]) };
    println!("{}", c.remove(2));
    println!("{}", c.remove(9));
    println!("{:?}", c.list.lock().unwrap());
    let list = c.list.lock().unwrap().clone();
    println!("{}", list.iter().map(|Global { version, .. }| *version).sum::<u32>());
    println!("{}", list.iter().any(|Global { interface, version, .. }| interface == "wl_output" && *version > 3));
    println!("{:?}", list.iter().position(|Global { interface: i, .. }| i.ends_with("put")));
    let pairs = vec![Pair(4, "four".to_string()), Pair(5, "five".to_string())];
    println!("{:?}", pairs.iter().filter(|Pair(n, _)| *n > 4).map(|Pair(_, s)| s.len()).collect::<Vec<_>>());
    let names: Vec<String> = list.into_iter().map(|Global { interface, .. }| interface).collect();
    println!("{names:?}");
}
