// Pointers to functions in what a static or a lock keeps: in a type that only a trait object's enum
// could hold there, and in a generic struct whose pointer names its parameter.
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

trait Sink: Send + Sync {
    fn width(&self) -> u32;
}

struct Plain;
impl Sink for Plain {
    fn width(&self) -> u32 {
        1
    }
}

// Nothing makes a `dyn Sink` of this one.
struct Writer {
    make: fn() -> u32,
    extra: u32,
}

impl Sink for Writer {
    fn width(&self) -> u32 {
        (self.make)() + self.extra
    }
}

fn seven() -> u32 {
    7
}

struct Fixed {
    make: fn(u32) -> u32,
}

impl Sink for Fixed {
    fn width(&self) -> u32 {
        (self.make)(20)
    }
}

fn double(x: u32) -> u32 {
    x * 2
}

static CURRENT: Mutex<Option<Arc<dyn Sink>>> = Mutex::new(None);

struct Event<State>(fn(u32, &mut State) -> bool, u32);

struct Queue<State> {
    events: VecDeque<Event<State>>,
    taken: u32,
}

struct Handle<State> {
    inner: Arc<Mutex<Queue<State>>>,
}

impl<State> Handle<State> {
    fn new() -> Self {
        Handle { inner: Arc::new(Mutex::new(Queue { events: VecDeque::new(), taken: 0 })) }
    }
    fn send(&self, f: fn(u32, &mut State) -> bool, x: u32) {
        self.inner.lock().unwrap().events.push_back(Event(f, x));
    }
    fn next(&self) -> Option<Event<State>> {
        let mut queue = self.inner.lock().unwrap();
        queue.taken += 1;
        queue.events.pop_front()
    }
    fn run(&self, state: &mut State) -> u32 {
        let mut done = 0;
        while let Some(Event(f, x)) = self.next() {
            if f(x, state) {
                done += 1;
            }
        }
        done
    }
}

struct App {
    sum: u32,
}

fn add(x: u32, app: &mut App) -> bool {
    app.sum += x;
    true
}

fn skip(x: u32, app: &mut App) -> bool {
    app.sum > x
}

fn label(x: u32, text: &mut String) -> bool {
    text.push_str(&x.to_string());
    x > 1
}

fn main() {
    println!("{}", CURRENT.lock().unwrap().is_none());
    *CURRENT.lock().unwrap() = Some(Arc::new(Plain));
    println!("{}", CURRENT.lock().unwrap().as_ref().map_or(0, |s| s.width()));
    *CURRENT.lock().unwrap() = Some(Arc::new(Fixed { make: double }));
    println!("{}", CURRENT.lock().unwrap().as_ref().map_or(0, |s| s.width()));
    let writer = Writer { make: seven, extra: 3 };
    println!("{}", writer.width());

    let queue: Handle<App> = Handle::new();
    queue.send(add, 5);
    queue.send(skip, 9);
    queue.send(add, 6);
    let mut app = App { sum: 0 };
    println!("{} {}", queue.run(&mut app), app.sum);
    let texts: Handle<String> = Handle::new();
    texts.send(label, 1);
    texts.send(label, 2);
    let mut text = String::new();
    println!("{} {text} {}", texts.run(&mut text), texts.inner.lock().unwrap().taken);
}
