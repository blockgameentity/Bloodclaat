use std::sync::Mutex;

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

impl Noisy {
    fn big(&self) -> bool {
        println!("asked {}", self.0);
        self.0 > 10
    }
}

fn make(n: u32) -> Noisy {
    println!("make {}", n);
    Noisy(n)
}

static SEEN: Mutex<u64> = Mutex::new(5);

fn right(on: bool) -> bool {
    on && make(20).big()
}

fn both(a: u32, b: u32) -> bool {
    make(a).big() || !make(b).big()
}

fn main() {
    println!("{}", right(false));
    println!("{}", right(true));
    println!("-");
    println!("{}", both(30, 1));
    println!("{}", both(2, 3));
    println!("-");
    let k = 0;
    if k == 0 && *SEEN.lock().unwrap() & 1 << 2 != 0 {
        println!("held {}", *SEEN.lock().unwrap());
    }
    let x = k == 1 || !(k == 0 && make(4).big());
    println!("{}", x);
}
