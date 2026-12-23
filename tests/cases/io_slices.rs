use std::io::IoSlice;

struct Sink {
    got: Vec<u8>,
}

impl Sink {
    fn write(&mut self, buf: &[u8]) -> usize {
        self.got.extend_from_slice(buf);
        buf.len()
    }

    fn write_all_of(&mut self, bufs: &[IoSlice<'_>]) -> usize {
        let mut n = 0;
        for b in bufs {
            if !b.is_empty() {
                n += self.write(b);
            }
        }
        n
    }
}

fn lengths(tail: &[u8]) -> usize {
    let fixed = [7u8, 8];
    let one = IoSlice::new(&fixed);
    let two = IoSlice::new(&tail[1..]);
    one.len() + two.len()
}

pub fn run() -> String {
    let head = vec![1u8, 2, 3];
    let mut s = Sink { got: Vec::new() };
    let bufs = [IoSlice::new(&[]), IoSlice::new(&head), IoSlice::new(b"ab")];
    let written = s.write_all_of(&bufs);
    let total: usize = bufs.iter().map(|b| b.len()).sum();
    let first = bufs[1][0];
    format!("{written} {total} {first} {:?} {} {}", s.got, bufs[2].is_empty(), lengths(&head))
}
