struct Writer<'a> {
    buf: &'a mut [u8],
    filled: usize,
}

impl<'a> Writer<'a> {
    fn new(buf: &'a mut [u8]) -> Writer<'a> {
        Writer { buf, filled: 0 }
    }
}

fn fill(out: &mut [u8], with: u8) -> usize {
    for b in out.iter_mut() {
        *b = with;
    }
    out.len()
}

pub fn run() -> String {
    let w = Writer::new(&mut []);
    let mut some = [0u8; 3];
    let a = fill(&mut [], 1);
    let b = fill(&mut some, 7);
    format!("{} {} {a} {b} {:?}", w.buf.len(), w.filled, some)
}
