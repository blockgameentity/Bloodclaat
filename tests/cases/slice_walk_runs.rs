// A walk over a slice that hands on the run before each special byte and goes on with the rest, as
// serde_json's `format_escaped_str_contents`.
fn show(out: &mut Vec<u8>, run: &[u8]) {
    out.extend_from_slice(run);
    out.push(b'|');
}

fn split(out: &mut Vec<u8>, value: &str) {
    let mut bytes = value.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let (run, rest) = bytes.split_at(i);
        let (&byte, rest) = rest.split_first().unwrap();
        i += 1;
        if byte != b'"' {
            continue;
        }
        bytes = rest;
        i = 0;
        if !run.is_empty() {
            show(out, run);
        }
        out.push(byte);
    }
    show(out, bytes);
}

fn main() {
    let mut out = Vec::new();
    split(&mut out, "a\"bc\"\"d");
    println!("{}", String::from_utf8_lossy(&out));
}
