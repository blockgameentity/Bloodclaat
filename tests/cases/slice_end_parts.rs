//! The last part of a slice split by a test of its elements, as the last component of a path is read
//! off its bytes, and the first.

fn last(raw: &[u8]) -> &[u8] {
    raw.rsplit(|&b| b == b'/').next().unwrap_or_default()
}

fn main() {
    for path in [&b"a/b/.."[..], b"plain", b"ends/", b"", b"/"] {
        let tail = last(path);
        let head = path.split(|&b| b == b'/').next().unwrap_or_default();
        println!("{:?} {:?} {}", tail, head, tail == b"..");
    }
}
