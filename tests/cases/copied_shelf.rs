// Generic types that keep their parameter behind a lock: the slab is of one type.

use std::sync::Mutex;

struct Shelf<H> {
    held: Mutex<Vec<(u32, H)>>,
}

impl<H> Default for Shelf<H> {
    fn default() -> Self {
        Shelf { held: Mutex::new(Vec::new()) }
    }
}

impl<H: Copy> Shelf<H> {
    fn keep(&self, id: u32, h: H) -> bool {
        let mut held = self.held.lock().unwrap();
        if held.len() >= 2 || held.iter().any(|(k, _)| *k == id) {
            return false;
        }
        held.push((id, h));
        true
    }

    fn find(&self, id: u32) -> Option<H> {
        let held = self.held.lock().unwrap();
        held.iter().find(|(k, _)| *k == id).map(|(_, h)| *h)
    }
}

struct State<P> {
    queued: Vec<P>,
    issued: u32,
}

struct Live<P> {
    state: Mutex<State<P>>,
    issue: fn(P) -> u32,
}

impl<P: Send + 'static> Live<P> {
    fn new(issue: fn(P) -> u32) -> Self {
        Live { state: Mutex::new(State { queued: Vec::new(), issued: 0 }), issue }
    }

    fn admit(&self, payload: P) -> usize {
        let mut st = self.state.lock().unwrap();
        st.queued.push(payload);
        st.queued.len()
    }

    fn poll(&self) -> u32 {
        let mut st = self.state.lock().unwrap();
        while let Some(p) = st.queued.pop() {
            st.issued += (self.issue)(p);
        }
        st.issued
    }
}

fn double(x: u64) -> u32 {
    x as u32 * 2
}

fn length(s: String) -> u32 {
    s.len() as u32
}

fn main() {
    let handles: Shelf<u64> = Shelf::default();
    let small: Shelf<u8> = Shelf::default();
    println!("{} {} {}", handles.keep(1, 10), handles.keep(1, 11), handles.keep(2, 12));
    println!("{} {:?} {:?}", handles.keep(3, 13), handles.find(2), handles.find(3));
    println!("{} {:?}", small.keep(7, 9), small.find(7));
    let numbers: Live<u64> = Live::new(double);
    let words: Live<String> = Live::new(length);
    println!("{} {}", numbers.admit(3), numbers.admit(4));
    println!("{} {}", words.admit(String::from("abc")), words.admit(String::from("de")));
    println!("{} {}", numbers.poll(), words.poll());
    println!("{} {}", numbers.admit(1), numbers.poll());
}
