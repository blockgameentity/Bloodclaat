// What a thread-local holds by a count is given up when its thread ends.

use std::cell::RefCell;
use std::sync::{Arc, Weak};

trait Sink: Sync + Send {
    fn name(&self) -> String;
}

struct Named(&'static str);

impl Sink for Named {
    fn name(&self) -> String {
        self.0.to_string()
    }
}

struct Watch(Weak<dyn Sink>);

thread_local! {
    static HELD: RefCell<Option<Arc<dyn Sink>>> = const { RefCell::new(None) };
}

fn keep(sink: Arc<dyn Sink>) -> String {
    HELD.with(|held| {
        let name = sink.name();
        held.replace(Some(sink));
        name
    })
}

fn main() {
    let sink: Arc<dyn Sink> = Arc::new(Named("kept"));
    let watch = Watch(Arc::downgrade(&sink));
    let theirs = sink.clone();
    let said = std::thread::spawn(move || {
        println!("{}", keep(theirs));
    });
    said.join().unwrap();
    println!("{}", Arc::strong_count(&sink));
    drop(sink);
    println!("{}", watch.0.upgrade().is_none());
}
