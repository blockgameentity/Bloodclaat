use std::collections::VecDeque;

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn queue() {
    let mut q = VecDeque::new();
    q.push_back(Noisy(3));
    q.push_front(Noisy(4));
    q.push_back(Noisy(5));
    let first = q.pop_front();
    println!("first {}", first.is_some());
}

fn lists() {
    let mut v = vec![Noisy(6)];
    v.extend(vec![Noisy(7), Noisy(8)]);
    v.extend([Noisy(10)]);
    println!("len {}", v.len());
}

fn main() {
    queue();
    println!("-");
    lists();
    println!("after");
}
