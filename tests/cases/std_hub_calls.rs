use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn secs(t: std::io::Result<SystemTime>) -> u64 {
    t.ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs())
}

fn rel(p: &Path, root: &Path) -> PathBuf {
    p.strip_prefix(root).unwrap_or(&p).to_path_buf()
}

fn uptime(text: &str) -> Duration {
    text.split_whitespace().next().and_then(|s| s.parse::<f64>().ok()).map_or(Duration::ZERO, Duration::from_secs_f64)
}

fn load(line: &str) -> Option<f64> {
    if let Some(Ok(one)) = line.split_whitespace().next().map(str::parse::<f64>) {
        return Some(one);
    }
    None
}

fn what(cmd: &mut Command) -> String {
    format!("{:?}", cmd.get_program())
}

fn main() {
    let md = std::fs::metadata("/proc/self/exe").unwrap();
    println!("{}", secs(md.accessed()) > 0 && secs(md.modified()) > 0);
    for (p, root) in [("/a/b/c", "/a"), ("/a/b", "/a/b/"), ("/a/b", "/x"), ("a//b/./c/", "a/b"), ("/ab", "/a")] {
        println!("{:?}", rel(Path::new(p), Path::new(root)));
    }
    let exe = std::env::current_exe().unwrap();
    println!("{}", exe.is_absolute() && exe.exists());
    let out = b"  0 \n".to_vec();
    println!("{} {:?} {:?}", out.trim_ascii() == b"0", out.trim_ascii_end(), out.trim_ascii_start());
    println!("{} {}", b" \t\n".trim_ascii().is_empty(), out.trim_ascii().len());
    println!("{:?} {:?}", uptime("12.5 3"), uptime("x"));
    println!("{:?} {:?}", load("0.75 1"), load("no"));
    let mut cmd = Command::new("git");
    cmd.arg("status");
    println!("{}", what(&mut cmd));
}
