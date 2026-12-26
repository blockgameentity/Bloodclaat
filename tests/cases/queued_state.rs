use std::collections::VecDeque;

trait Dispatch<I> {
    fn event(&mut self, value: u32);
}

struct Surface;
struct Seat;

struct State {
    seen: Vec<String>,
}

struct Count {
    total: u32,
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

impl Dispatch<Seat> for Count {
    fn event(&mut self, value: u32) {
        self.total += value;
        println!("count {}", self.total);
    }
}

type Callback<D> = fn(&mut D, u32);

struct Queued<D>(Callback<D>, u32);

struct Queue<D> {
    queue: VecDeque<Queued<D>>,
}

fn queue_callback<I, D: Dispatch<I>>(data: &mut D, value: u32) {
    <D as Dispatch<I>>::event(data, value);
}

impl<D> Queue<D> {
    fn new() -> Self {
        Queue { queue: VecDeque::new() }
    }

    fn enqueue<I>(&mut self, value: u32)
    where
        D: Dispatch<I>,
    {
        let func = queue_callback::<I, D>;
        self.queue.push_back(Queued(func, value));
    }

    fn dispatch(&mut self, data: &mut D) {
        while let Some(Queued(cb, value)) = self.queue.pop_front() {
            cb(data, value);
        }
    }
}

fn main() {
    let mut queue: Queue<State> = Queue::new();
    queue.enqueue::<Surface>(1);
    queue.enqueue::<Seat>(2);
    queue.enqueue::<Surface>(3);
    let mut state = State { seen: Vec::new() };
    queue.dispatch(&mut state);
    println!("{}", state.seen.len());
    let mut counts: Queue<Count> = Queue::new();
    counts.enqueue::<Seat>(4);
    counts.enqueue::<Seat>(5);
    let mut count = Count { total: 0 };
    counts.dispatch(&mut count);
    println!("{}", count.total);
}
