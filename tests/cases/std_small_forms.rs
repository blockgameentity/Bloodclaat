use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Default, Clone)]
struct Draw {
    state: Arc<Mutex<Vec<u32>>>,
    sent: Option<u32>,
}

struct Source {
    queue: VecDeque<(u32, u32)>,
}

impl Source {
    fn pull(&mut self, n: u32) -> Option<u32> {
        let q = self.queue.front_mut()?;
        q.0 += n;
        Some(q.0)
    }
    fn exit(&mut self) {
        if let Some(q) = self.queue.front_mut() {
            q.1 = 9;
        }
        if let Some(q) = self.queue.back_mut() {
            q.1 += 1;
        }
    }
}

fn newest(times: &[SystemTime]) -> SystemTime {
    let mut newest = UNIX_EPOCH;
    for &t in times {
        newest = newest.max(t);
    }
    newest.min(UNIX_EPOCH + Duration::from_secs(50))
}

fn main() {
    let d = Draw { state: Arc::default(), sent: None };
    d.state.lock().unwrap().push(1);
    let e = d.clone();
    let shared: Arc<Mutex<HashMap<u32, u32>>> = Arc::default();
    shared.lock().unwrap().insert(1, 2);
    println!("{} {:?} {}", e.state.lock().unwrap().len(), e.sent, shared.lock().unwrap().len());
    let t = newest(&[UNIX_EPOCH + Duration::from_secs(9), UNIX_EPOCH + Duration::from_secs(70)]);
    println!("{:?}", t.duration_since(UNIX_EPOCH).unwrap());
    let mut s = Source { queue: VecDeque::new() };
    println!("{:?}", s.pull(1));
    s.queue.push_back((1, 2));
    s.queue.push_back((3, 4));
    s.exit();
    println!("{:?} {:?}", s.pull(5), s.queue);
    let mut q: VecDeque<u32> = (0..7).collect();
    q.push_front(100);
    for step in 0..12 {
        if let Some(x) = q.front_mut() {
            *x += 1;
        }
        if let Some(x) = q.back_mut() {
            *x += 1000;
        }
        if step % 3 == 0 {
            q.pop_front();
        } else if step % 3 == 1 {
            q.pop_back();
        }
        println!("{q:?}");
    }
}
