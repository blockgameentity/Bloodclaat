//! Differences of instants, popping a path, and giving up the processor.
use std::path::PathBuf;
use std::time::{Duration, Instant};

pub fn run() -> String {
    let start = Instant::now();
    let later = start + Duration::from_secs(5);
    let mut back = later - Duration::from_secs(2);
    back -= Duration::from_secs(1);
    let mut out = format!("{:?} {:?} {:?}", later - start, back - start, start - later);
    for path in ["/a/b/c", "/a//b/./", "a", "a/b", "/", "", "../x", ".."] {
        let mut p = PathBuf::from(path);
        let first = p.pop();
        out.push_str(&format!(" {first}:{}", p.display()));
        let second = p.pop();
        out.push_str(&format!(",{second}:{}", p.display()));
    }
    std::thread::yield_now();
    // Dying cannot be compared under `timeout`, which reports the core; this only has to translate.
    if out.is_empty() {
        std::process::abort();
    }
    out
}
