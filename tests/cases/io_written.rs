use std::io::{self, Read, Write};

struct Counting {
    out: Vec<u8>,
    calls: u32,
}

impl Write for Counting {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.calls += 1;
        let n = buf.len().min(3);
        self.out.extend_from_slice(&buf[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.calls += 100;
        Ok(())
    }
}

struct Source {
    left: u8,
}

impl Read for Source {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.left == 0 || buf.is_empty() {
            return Ok(0);
        }
        buf[0] = self.left;
        self.left -= 1;
        Ok(1)
    }
}

fn feed<W: Write>(w: &mut W, parts: &[&[u8]]) -> u32 {
    let mut taken = 0;
    for part in parts {
        let mut at = 0;
        while at < part.len() {
            at += w.write(&part[at..]).unwrap();
            taken += 1;
        }
    }
    taken
}

pub fn run() -> String {
    let mut w = Counting { out: Vec::new(), calls: 0 };
    let n = w.write(b"hello").unwrap();
    w.flush().unwrap();
    let mut s = Source { left: 3 };
    let mut buf = [0u8; 4];
    let got = s.read(&mut buf).unwrap();
    let fed = feed(&mut w, &[b"abcdefg", b"ij"]);
    format!("{n} {fed} {:?} {} {got} {:?} {}", w.out, w.calls, buf, s.left)
}
