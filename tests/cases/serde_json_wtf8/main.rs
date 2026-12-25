// The generic crate's function itself stays a gap; no call reaches it.
//@ gap-beside: call to alloc::vec::set_len
fn main() {
    let mut bytes = vec![b'>'];
    for n in [0x41, 0x7FF, 0x800, 0xD800, 0xFFFF, 0x1F600, 0x10FFFF] {
        serde_json::read::push_wtf8_codepoint(n, &mut bytes);
    }
    println!("{bytes:?}");
}
