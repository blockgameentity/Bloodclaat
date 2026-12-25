trait Request {
    type Buf;
    fn buf(&self) -> Self::Buf;
}

trait Connection: Request {
    fn raw(&self) -> Self::Buf;
}

#[derive(Clone)]
struct Plain;

struct Wrapped<T = Plain> {
    seen: u32,
    of: T,
}

impl<T: Clone> Request for Wrapped<T> {
    type Buf = Vec<u8>;
    fn buf(&self) -> Vec<u8> {
        vec![self.seen as u8]
    }
}

impl Connection for Wrapped {
    fn raw(&self) -> Vec<u8> {
        let mut all = self.buf();
        all.push(9);
        all
    }
}

fn main() {
    let w: Wrapped = Wrapped { seen: 4, of: Plain };
    println!("{:?} {:?}", w.raw(), w.buf());
    let _ = &w.of;
}
