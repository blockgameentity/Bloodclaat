// A trait whose method lends the bytes that a reader holds, handed on by a wrapper,
// and read out by methods that end early on an error.
use std::io;
use std::task::Poll;

trait Filled {
    fn fill(&mut self, budget: &mut u32) -> Poll<io::Result<&[u8]>>;
    fn consume(&mut self, n: usize);
}

struct Bytes {
    data: Vec<u8>,
    at: usize,
}

impl Filled for Bytes {
    fn fill(&mut self, budget: &mut u32) -> Poll<io::Result<&[u8]>> {
        if *budget == 0 {
            return Poll::Pending;
        }
        *budget -= 1;
        if self.at > self.data.len() {
            return Poll::Ready(Err(io::Error::new(io::ErrorKind::Other, "past the end")));
        }
        Poll::Ready(Ok(&self.data[self.at..]))
    }
    fn consume(&mut self, n: usize) {
        self.at += n;
    }
}

struct Writer<W> {
    inner: W,
    written: usize,
}

impl<W: Filled> Filled for Writer<W> {
    fn fill(&mut self, budget: &mut u32) -> Poll<io::Result<&[u8]>> {
        self.inner.fill(budget)
    }
    fn consume(&mut self, n: usize) {
        self.written += n;
        self.inner.consume(n)
    }
}

fn read<R: Filled>(r: &mut R, budget: &mut u32, out: &mut [u8]) -> Poll<io::Result<usize>> {
    let rem = match r.fill(budget) {
        Poll::Ready(t) => t?,
        Poll::Pending => return Poll::Pending,
    };
    let n = rem.len().min(out.len());
    out[..n].copy_from_slice(&rem[..n]);
    r.consume(n);
    Poll::Ready(Ok(n))
}

struct Buffered<R> {
    inner: R,
    buf: Vec<u8>,
    pos: usize,
}

impl<R: Filled> Filled for Buffered<R> {
    fn fill(&mut self, budget: &mut u32) -> Poll<io::Result<&[u8]>> {
        if self.pos >= self.buf.len() {
            let next = match self.inner.fill(budget) {
                Poll::Ready(t) => t?.to_vec(),
                Poll::Pending => return Poll::Pending,
            };
            self.inner.consume(next.len());
            self.buf = next;
            self.pos = 0;
        }
        Poll::Ready(Ok(&self.buf[self.pos..]))
    }
    fn consume(&mut self, n: usize) {
        self.pos = (self.pos + n).min(self.buf.len());
    }
}

trait Reads {
    fn poll_read(&mut self, budget: &mut u32, out: &mut [u8]) -> Poll<io::Result<usize>>;
}

impl<R: Filled> Reads for Buffered<R> {
    fn poll_read(&mut self, budget: &mut u32, out: &mut [u8]) -> Poll<io::Result<usize>> {
        let rem = match self.fill(budget) {
            Poll::Ready(t) => t?,
            Poll::Pending => return Poll::Pending,
        };
        let n = rem.len().min(out.len());
        out[..n].copy_from_slice(&rem[..n]);
        self.consume(n);
        Poll::Ready(Ok(n))
    }
}

fn show(p: Poll<io::Result<usize>>, out: &[u8]) {
    match p {
        Poll::Ready(Ok(n)) => println!("{n} {:?}", &out[..n]),
        Poll::Ready(Err(e)) => println!("{e}"),
        Poll::Pending => println!("pending"),
    }
}

fn main() {
    let mut out = [0u8; 3];
    let mut budget = 5;
    let mut left = Bytes { data: vec![1, 2, 3, 4], at: 0 };
    let mut right = Writer { inner: Bytes { data: vec![9, 8], at: 0 }, written: 0 };
    show(read(&mut left, &mut budget, &mut out), &out);
    show(read(&mut left, &mut budget, &mut out), &out);
    show(read(&mut right, &mut budget, &mut out), &out);
    println!("{} {}", right.written, right.inner.at);
    let mut buffered = Buffered { inner: Bytes { data: vec![5, 6, 7, 8], at: 0 }, buf: Vec::new(), pos: 0 };
    let mut own = 3;
    for _ in 0..4 {
        show(buffered.poll_read(&mut own, &mut out), &out);
    }
    right.consume(4);
    show(read(&mut right, &mut budget, &mut out), &out);
    show(read(&mut left, &mut budget, &mut out), &out);
    show(read(&mut left, &mut budget, &mut out), &out);
}
