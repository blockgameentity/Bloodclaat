//! A `&mut self -> &mut Self` that changes what an `Option` of a field holds: `HandshakeHash::add_raw` of rustls.
struct Hasher { total: u64, kept: Option<Vec<u8>> }
impl Hasher {
    fn add_raw(&mut self, buf: &[u8]) -> &mut Self {
        for b in buf { self.total += *b as u64; }
        if let Some(buffer) = &mut self.kept {
            buffer.extend_from_slice(buf);
        }
        self
    }
    fn add(&mut self, bytes: &[u8]) { self.add_raw(bytes); }
}
fn main() {
    let mut h = Hasher { total: 0, kept: Some(vec![]) };
    h.add(&[1, 2]);
    h.add_raw(&[3]).add_raw(&[4]);
    println!("{} {:?}", h.total, h.kept);
}
