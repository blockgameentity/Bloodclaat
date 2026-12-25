use std::sync::{Arc, Mutex};

pub fn run() -> String {
    let out = Arc::new(Mutex::new(0u32));
    let covered: Arc<Mutex<Vec<u32>>> = Arc::new(Mutex::new(Vec::new()));
    let worker = {
        let out = out.clone();
        let covered = covered.clone();
        std::thread::spawn(move || {
            for l in 0..3u32 {
                if let Ok(mut o) = out.lock() {
                    *o += l;
                }
                if let Ok(mut c) = covered.lock() {
                    *c = vec![l];
                }
                if let Ok(mut c) = covered.lock() {
                    c.extend([l + 1]);
                }
            }
            if let Ok(mut o) = out.lock() {
                *o += 10;
            }
        })
    };
    let _ = worker.join();
    let a = *out.lock().unwrap();
    format!("{a} {:?}", covered.lock().unwrap())
}

fn main() {
    println!("{}", run());
}
