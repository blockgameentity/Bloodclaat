// A method that changes its struct is given a field of the same struct, as the clock of a kept date.
use std::time::{Duration, SystemTime};

struct Kept {
    text: String,
    next: SystemTime,
    seen: u32,
}

impl Kept {
    fn new() -> Self {
        let mut kept = Kept { text: String::new(), next: SystemTime::UNIX_EPOCH, seen: 4 };
        kept.update(kept.next);
        kept.add(kept.seen, 2);
        kept
    }
    fn update(&mut self, now: SystemTime) {
        self.text.push_str("updated");
        self.next = now + Duration::new(1, 0);
    }
    fn add(&mut self, by: u32, times: u32) {
        self.seen += by * times;
    }
}

fn main() {
    let k = Kept::new();
    println!("{} {:?} {}", k.text, k.next.duration_since(SystemTime::UNIX_EPOCH).unwrap(), k.seen);
}
