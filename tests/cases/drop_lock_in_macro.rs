use std::sync::RwLock;

macro_rules! try_lock {
    ($lock:expr) => {
        try_lock!($lock, else return)
    };
    ($lock:expr, else $els:expr) => {
        if let ::core::result::Result::Ok(l) = $lock {
            l
        } else if std::thread::panicking() {
            $els
        } else {
            panic!("lock poisoned")
        }
    };
}

struct Held {
    inner: RwLock<Vec<u32>>,
}

impl Held {
    fn len(&self) -> usize {
        try_lock!(self.inner.read(), else return 0).len()
    }

    fn add(&self) {
        let mut w = try_lock!(self.inner.write());
        w.push(1);
        println!("write {}", w.len());
    }
}

fn last(l: &Held) -> u32 {
    match l.inner.read() {
        Ok(g) => g,
        Err(_) if std::thread::panicking() => return 0,
        Err(_) => panic!("lock poisoned"),
    }
    .iter()
    .sum()
}

fn main() {
    let h = Held { inner: RwLock::new(vec![]) };
    h.add();
    println!("read {}", h.len());
    h.add();
    println!("read {}", h.len());
    println!("sum {}", last(&h));
}
