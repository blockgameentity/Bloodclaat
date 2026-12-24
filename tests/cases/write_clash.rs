use std::io::Write;

/// A trait of the program whose method is named as io::Write's.
trait Push {
    fn write<E>(&mut self, bytes: &[u8]) -> Result<(), E>;
}

trait Label {
    fn flush(&self) -> u32;
}

/// Copied for each size, both its `write`s under names of their own.
struct Aligned<const N: usize> {
    bytes: Vec<u8>,
}

impl<const N: usize> Push for Aligned<N> {
    fn write<E>(&mut self, bytes: &[u8]) -> Result<(), E> {
        self.bytes.extend_from_slice(bytes);
        self.bytes.push(N as u8);
        Ok(())
    }
}

impl<const N: usize> Write for Aligned<N> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.bytes.extend_from_slice(buf);
        Ok(buf.len() + N)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// An inherent `write` beside io::Write's.
struct Log<const N: usize> {
    at: usize,
}

impl<const N: usize> Log<N> {
    fn write(&mut self, n: usize) -> usize {
        self.at += n * N;
        self.at
    }
}

impl<const N: usize> Write for Log<N> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.at += buf.len();
        Ok(self.at)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

struct Plain {
    n: u32,
}

impl Label for Plain {
    fn flush(&self) -> u32 {
        self.n + 100
    }
}

impl Write for Plain {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.n += buf.len() as u32;
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.n += 1;
        Ok(())
    }
}

fn main() {
    let mut a: Aligned<4> = Aligned { bytes: Vec::new() };
    a.bytes.push(9);
    println!("{:?}", a.bytes);

    let mut l: Log<3> = Log { at: 0 };
    let own = l.write(2);
    println!("{own} {}", l.at);

    let mut p = Plain { n: 0 };
    p.write(b"hello").unwrap();
    Write::flush(&mut p).unwrap();
    println!("{} {}", Label::flush(&p), p.n);
}
