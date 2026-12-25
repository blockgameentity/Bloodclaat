// Byte strings of different lengths in the arms of an `if` that is used as a slice, as serde_json's
// `write_bool` and `begin_object_key`.
fn put(out: &mut Vec<u8>, s: &[u8]) {
    out.extend_from_slice(s)
}

fn main() {
    let mut out = Vec::new();
    for first in [true, false] {
        put(&mut out, if first { b"\n" } else { b",\n" });
        let s = if first { b"true" as &[u8] } else { b"false" as &[u8] };
        put(&mut out, s);
        let n = match first { true => &b"a"[..], false => b"bcd" };
        put(&mut out, n);
    }
    println!("{:?}", out);
}
