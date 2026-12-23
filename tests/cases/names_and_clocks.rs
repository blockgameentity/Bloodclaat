//! The main thread's name, how clock values and their error print, hard links and syncing.
use std::fs::File;
use std::io::Write;
use std::time::{Duration, Instant, SystemTime};

pub fn run() -> String {
    let now = Instant::now();
    let shown = format!("{now:?}");
    let mut out = format!("{} {} ", shown.starts_with("Instant { secs: "), shown.contains(", nanos: "));
    let early = SystemTime::UNIX_EPOCH + Duration::from_millis(1500);
    if let Err(e) = SystemTime::UNIX_EPOCH.duration_since(early) {
        out.push_str(&format!("{e} | {e:?} | {:?} ", e.duration()));
    }
    let dir = format!("{}/bloodclaat-link-{}", std::env::temp_dir().display(), std::process::id());
    std::fs::create_dir_all(&dir).unwrap();
    let (first, second) = (format!("{dir}/first"), format!("{dir}/second"));
    let mut file = File::create(&first).unwrap();
    file.write_all(b"linked").unwrap();
    file.sync_all().unwrap();
    file.sync_data().unwrap();
    drop(file);
    std::fs::hard_link(&first, &second).unwrap();
    out.push_str(&format!("{} ", std::fs::read_to_string(&second).unwrap()));
    out.push_str(&format!("{:?}", std::fs::hard_link(&first, &second).map_err(|e| e.kind())));
    std::fs::remove_dir_all(&dir).unwrap();
    // The test runs this on the main thread of a program.
    out
}

fn main() {
    println!("{:?}", std::thread::current().name());
    println!("{}", run());
}
