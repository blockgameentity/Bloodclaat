// `f(&mut Window { buffer: &mut self.data, .. })`: a struct of `&mut` to a buffer and its two marks, made for the closure it is lent to.
struct Window<'a> {
    buffer: &'a mut [u8],
    filled: &'a mut usize,
    ready: &'a mut usize,
}

impl Window<'_> {
    fn take(&mut self, from: &[u8]) -> Result<usize, String> {
        let end = (*self.filled + 3).min(self.buffer.len());
        let n = from.len().min(end - *self.filled);
        self.buffer[*self.filled..*self.filled + n].copy_from_slice(&from[..n]);
        *self.filled += n;
        *self.ready = self.filled.saturating_sub(1);
        if n == 0 { Err("full".to_string()) } else { Ok(n) }
    }
}

struct Reader {
    data: Vec<u8>,
    filled: usize,
    ready: usize,
}

impl Reader {
    fn with_window<F, T>(&mut self, f: F) -> T
    where
        F: FnOnce(&mut Window<'_>) -> T,
    {
        f(&mut Window { buffer: &mut self.data, filled: &mut self.filled, ready: &mut self.ready })
    }
}

fn main() {
    let mut r = Reader { data: vec![0; 4], filled: 0, ready: 0 };
    println!("{:?}", r.with_window(|w| w.take(&[1, 2, 3, 4])));
    println!("{:?} {} {}", r.data, r.filled, r.ready);
    println!("{:?}", r.with_window(|w| w.take(&[5, 6])));
    println!("{:?} {}", r.with_window(|w| w.take(&[7])), r.with_window(|w| *w.ready));
    println!("{:?} {} {}", r.data, r.filled, r.ready);
}
