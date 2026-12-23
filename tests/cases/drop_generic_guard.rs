// A generic type with a `Drop` of its own, ended inside code generic over its argument: each type it
// is used with has its own drop.
struct Guard<K: std::fmt::Display + Clone> {
    key: K,
    done: bool,
}

impl<K: std::fmt::Display + Clone> Drop for Guard<K> {
    fn drop(&mut self) {
        println!("drop {} {}", self.key, self.done);
    }
}

impl<K: std::fmt::Display + Clone> Guard<K> {
    fn finish(mut self) {
        self.done = true;
        println!("finish {}", self.key);
    }
}

fn hold<K: std::fmt::Display + Clone>(key: &K, early: bool) {
    let held = Guard { key: key.clone(), done: false };
    if early {
        println!("early {}", held.key);
        return;
    }
    println!("late {}", held.key);
}

fn taken<K: std::fmt::Display + Clone>(g: Guard<K>) {
    println!("taken {}", g.key);
}

fn main() {
    Guard { key: 7u64, done: false }.finish();
    Guard { key: "name".to_string(), done: false }.finish();
    hold(&3u32, true);
    hold(&"text".to_string(), false);
    taken(Guard { key: true, done: false });
    println!("end");
}
