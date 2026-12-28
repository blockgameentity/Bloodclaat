//@ gap: a call on a `&mut dyn` in a struct by an impl for `&mut T`
// `self.to.room()` of `to: &mut dyn Sink` is the call of `impl Sink for &mut T`, which leaves `is_full` to the trait,
// as `bytes` does for `BufMut`: aws-smithy-eventstream's `CrcBufMut` asks its buffer so.
trait Sink {
    fn room(&self) -> usize;
    fn put(&mut self, byte: u8);
    fn is_full(&self) -> bool {
        self.room() == 0
    }
}

impl<T: Sink + ?Sized> Sink for &mut T {
    fn room(&self) -> usize {
        (**self).room()
    }
    fn put(&mut self, byte: u8) {
        (**self).put(byte)
    }
}

struct Fixed {
    held: Vec<u8>,
    most: usize,
}

impl Sink for Fixed {
    fn room(&self) -> usize {
        self.most - self.held.len()
    }
    fn put(&mut self, byte: u8) {
        self.held.push(byte);
    }
}

struct Sum<'a> {
    to: &'a mut dyn Sink,
    sum: u32,
}

impl Sink for Sum<'_> {
    fn room(&self) -> usize {
        self.to.room()
    }
    fn put(&mut self, byte: u8) {
        self.sum += byte as u32;
        self.to.put(byte);
    }
}

fn main() {
    let mut to = Fixed { held: Vec::new(), most: 3 };
    let mut sum = Sum { to: &mut to, sum: 0 };
    for b in [1, 2, 3] {
        sum.put(b);
    }
    println!("{} {} {}", sum.sum, sum.room(), sum.is_full());
    println!("{:?} {}", to.held, to.is_full());
}
