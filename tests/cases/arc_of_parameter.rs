use std::sync::Arc;

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn kept<T>(all: &mut Vec<Arc<T>>, one: &Arc<T>) {
    all.push(one.clone());
}

fn main() {
    let mut all = Vec::new();
    {
        let n = Arc::new(Noisy(1));
        kept(&mut all, &n);
        println!("count {}", Arc::strong_count(&n));
    }
    println!("{} {}", all.len(), all[0].0);
}
