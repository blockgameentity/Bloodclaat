// A dependency's conversion from a type that nothing names is not translated: what it alone makes, a reader
// of lent bytes in a queue behind a lock, Blood would refuse.
use server::{new_request, Plain, Queue};

pub fn run() -> String {
    let q = Queue::new();
    q.push(new_request("/cut ", std::io::Cursor::new(b"hello world".to_vec()), 5));
    q.push(Plain { body: b"whole".to_vec() }.into());
    let mut out = String::new();
    while let Some(r) = q.pop() {
        out.push_str(&r.text());
        out.push('\n');
    }
    out
}
