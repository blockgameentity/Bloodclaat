use std::collections::VecDeque;

trait Dispatch<I> {
    fn event(&mut self, value: u32);
}

struct Surface;
struct Seat;

struct State {
    seen: Vec<String>,
}

impl Dispatch<Surface> for State {
    fn event(&mut self, value: u32) {
        self.seen.push(format!("surface {value}"));
        println!("surface {value}");
    }
}

impl Dispatch<Seat> for State {
    fn event(&mut self, value: u32) {
        self.seen.push(format!("seat {value}"));
        println!("seat {value}");
    }
}

type Callback = fn(&mut State, u32);

struct Queued(Callback, u32);

struct Queue {
    queue: VecDeque<Queued>,
}

fn queue_callback<I, D: Dispatch<I>>(data: &mut D, value: u32) {
    <D as Dispatch<I>>::event(data, value);
}

impl Queue {
    fn enqueue<I>(&mut self, value: u32)
    where
        State: Dispatch<I>,
    {
        let func = queue_callback::<I, State>;
        self.queue.push_back(Queued(func, value));
    }
}

fn main() {
    let mut queue: Queue = Queue { queue: VecDeque::new() };
    queue.enqueue::<Surface>(1);
    queue.enqueue::<Seat>(2);
    queue.enqueue::<Surface>(3);
    let mut state = State { seen: Vec::new() };
    while let Some(Queued(cb, value)) = queue.queue.pop_front() {
        cb(&mut state, value);
    }
    println!("{}", state.seen.len());
}
