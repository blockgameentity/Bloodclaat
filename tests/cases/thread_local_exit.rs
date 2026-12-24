// `process::exit` ends the thread-local values of the thread calling it, and nothing else.
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

thread_local! {
    static KEPT: Noisy = Noisy("thread-local");
    static OWN: Noisy = Noisy("thread's own");
}

fn main() {
    let _local = Noisy("main variable");
    KEPT.with(|k| println!("made {}", k.0));
    let worker = std::thread::spawn(|| {
        let _local = Noisy("thread variable");
        OWN.with(|k| println!("thread made {}", k.0));
        std::process::exit(3);
    });
    worker.join().unwrap_or(());
    println!("not reached");
}
