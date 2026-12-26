// A queue behind a lock, with a `Condvar`, of values that have an end of their own.
use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

enum Control<T> {
    Elem(T),
    Unblock,
}

struct Queue<T>
where
    T: Send,
{
    queue: Mutex<VecDeque<Control<T>>>,
    condvar: Condvar,
}

impl<T> Queue<T>
where
    T: Send,
{
    fn with_capacity(capacity: usize) -> Arc<Queue<T>> {
        Arc::new(Queue { queue: Mutex::new(VecDeque::with_capacity(capacity)), condvar: Condvar::new() })
    }
    fn push(&self, value: T) {
        let mut queue = self.queue.lock().unwrap();
        queue.push_back(Control::Elem(value));
        self.condvar.notify_one();
    }
    fn unblock(&self) {
        let mut queue = self.queue.lock().unwrap();
        queue.push_back(Control::Unblock);
        self.condvar.notify_one();
    }
    fn pop(&self) -> Option<T> {
        let mut queue = self.queue.lock().unwrap();
        loop {
            match queue.pop_front() {
                Some(Control::Elem(value)) => return Some(value),
                Some(Control::Unblock) => return None,
                None => (),
            }
            queue = self.condvar.wait(queue).unwrap();
        }
    }
    fn try_pop(&self) -> Option<T> {
        let mut queue = self.queue.lock().unwrap();
        match queue.pop_front() {
            Some(Control::Elem(value)) => Some(value),
            Some(Control::Unblock) | None => None,
        }
    }
    fn pop_timeout(&self, timeout: Duration) -> Option<T> {
        let mut queue = self.queue.lock().unwrap();
        let mut duration = timeout;
        loop {
            match queue.pop_front() {
                Some(Control::Elem(value)) => return Some(value),
                Some(Control::Unblock) => return None,
                None => (),
            }
            let now = Instant::now();
            let (again, result) = self.condvar.wait_timeout(queue, timeout).unwrap();
            queue = again;
            let slept = now.elapsed();
            duration = if duration > slept { duration - slept } else { Duration::from_millis(0) };
            if result.timed_out() || duration.as_secs() == 0 && duration.subsec_nanos() < 1_000_000 {
                return None;
            }
        }
    }
}

struct Request {
    name: String,
    answered: Option<Box<dyn Fn(&str) + Send>>,
}

impl Drop for Request {
    fn drop(&mut self) {
        if let Some(f) = self.answered.take() {
            f(&self.name);
        }
    }
}

enum Message {
    Failed(String),
    New(Request),
}

fn told(m: Option<Message>) {
    match m {
        Some(Message::Failed(e)) => println!("failed {e}"),
        Some(Message::New(r)) => println!("new {}", r.name),
        None => println!("none"),
    }
}

fn request(name: &str) -> Message {
    Message::New(Request { name: name.to_string(), answered: Some(Box::new(|n| println!("dropped {n}"))) })
}

fn main() {
    let queue: Arc<Queue<Message>> = Queue::with_capacity(4);
    queue.push(request("a"));
    queue.push(Message::Failed("b".into()));
    told(queue.try_pop());
    told(queue.pop());
    told(queue.try_pop());
    told(queue.pop_timeout(Duration::from_millis(3)));
    let other = queue.clone();
    let t = std::thread::spawn(move || {
        other.push(request("c"));
        other.unblock();
    });
    told(queue.pop());
    told(queue.pop());
    t.join().unwrap();
    queue.push(request("left"));
}
