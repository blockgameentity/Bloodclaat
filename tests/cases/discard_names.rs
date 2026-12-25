use std::cell::Cell;

struct Window {
    title: String,
}

struct Loop {
    windows: Vec<Window>,
    turns: Cell<u32>,
}

enum Done {
    Frame(u32),
}

fn about_to_wait(event_loop: &Loop, event: Done) {
    let _ = (event_loop, event);
}

fn user_event(event_loop: &Loop) -> usize {
    let _ = event_loop;
    event_loop.windows.len()
}

fn main() {
    let event_loop = Loop { windows: vec![Window { title: "one".to_string() }], turns: Cell::new(0) };
    let Done::Frame(n) = Done::Frame(4);
    about_to_wait(&event_loop, Done::Frame(n));
    println!("{}", user_event(&event_loop));
    let _ = &event_loop.windows;
    event_loop.turns.set(event_loop.turns.get() + 1);
    println!("{} {}", event_loop.windows[0].title, event_loop.turns.get());
}
