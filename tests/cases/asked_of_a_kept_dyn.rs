// A trait method asked of a `&mut dyn` in a field, by the trait's impl for any `&mut T`.
trait Sink {
    fn room(&self) -> usize;
    fn put(&mut self, b: u8);
}
impl<T: Sink + ?Sized> Sink for &mut T {
    fn room(&self) -> usize {
        (**self).room()
    }
    fn put(&mut self, b: u8) {
        (**self).put(b)
    }
}
impl Sink for Vec<u8> {
    fn room(&self) -> usize {
        8 - self.len()
    }
    fn put(&mut self, b: u8) {
        self.push(b)
    }
}
struct Crc<'a> {
    buffer: &'a mut dyn Sink,
    crc: u32,
}
impl<'a> Crc<'a> {
    fn new(buffer: &'a mut dyn Sink) -> Self {
        Crc { buffer, crc: 0 }
    }
    fn finish(&mut self) {
        let c = self.crc as u8;
        self.buffer.put(c)
    }
}
impl Sink for Crc<'_> {
    fn room(&self) -> usize {
        self.buffer.room()
    }
    fn put(&mut self, b: u8) {
        self.crc += u32::from(b);
        self.buffer.put(b)
    }
}
fn main() {
    let mut out: Vec<u8> = Vec::new();
    let mut crc = Crc::new(&mut out);
    println!("{}", crc.room());
    crc.put(4);
    crc.put(5);
    println!("{}", crc.room());
    crc.finish();
    println!("{} {out:?}", out.room());
}
