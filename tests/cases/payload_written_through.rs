//! A struct with a `&mut` field in an enum's payload, lent to a method that writes only through the field: beside a variant
//! that holds nothing and beside a number.
struct Params {
    at: usize,
    left: usize,
}

struct ToSlice<'a> {
    out: &'a mut [u8],
}

impl ToSlice<'_> {
    fn put(&mut self, from: &[u8], params: &mut Params) -> i32 {
        let n = from.len().min(self.out.len() - params.at);
        self.out[params.at..params.at + n].copy_from_slice(&from[..n]);
        params.at += n;
        params.left = from.len() - n;
        n as i32
    }
    fn flush(&mut self, from: &[u8], params: &mut Params) -> i32 {
        self.put(from, params) * 2
    }
}

enum Out<'a> {
    Slice(ToSlice<'a>),
    Nothing,
}

struct Sink<'a> {
    out: Out<'a>,
    size: usize,
}

impl<'a> Sink<'a> {
    fn new(out: Out<'a>) -> Self {
        Sink { out, size: 0 }
    }
    fn flush(&mut self, from: &[u8], params: &mut Params) -> i32 {
        self.size += from.len();
        match self.out {
            Out::Slice(ref mut s) => s.flush(from, params),
            Out::Nothing => -1,
        }
    }
}

enum Two<'a> {
    First(ToSlice<'a>),
    Plain(i32),
}

struct Both<'a> {
    to: Two<'a>,
    calls: usize,
}

impl<'a> Both<'a> {
    fn new(to: Two<'a>) -> Self {
        Both { to, calls: 0 }
    }
    fn flush(&mut self, from: &[u8], params: &mut Params) -> i32 {
        self.calls += 1;
        match self.to {
            Two::First(ref mut s) => s.flush(from, params),
            Two::Plain(n) => n,
        }
    }
}

fn flushed(out: &mut [u8], rest: &mut [u8], room: usize, params: &mut Params) -> i32 {
    let mut both = Both::new(if room > 0 {
        Two::First(ToSlice { out })
    } else {
        Two::Plain(8)
    });
    let out = if params.at > 99 {
        Out::Slice(ToSlice { out: rest })
    } else {
        Out::Nothing
    };
    let mut sink = Sink::new(out);
    sink.flush(&[], params) + both.flush(&[3, 4], params) + both.flush(&[5, 6], params)
}

pub fn run() -> String {
    let (mut a, mut b, mut c) = ([0u8; 4], [5u8; 2], [0u8; 3]);
    let mut params = Params { at: 0, left: 0 };
    let mut done = Vec::new();
    let mut sink = Sink::new(Out::Slice(ToSlice { out: &mut a }));
    done.push(sink.flush(&[1, 2, 3], &mut params));
    done.push(sink.flush(&[4, 5, 6], &mut params));
    let size = sink.size;
    let (mut late, mut early) = (Params { at: 1, left: 0 }, Params { at: 0, left: 0 });
    let mut first = Both::new(Two::First(ToSlice { out: &mut b }));
    done.push(first.flush(&[7], &mut late));
    done.push(first.calls as i32);
    done.push(flushed(&mut c, &mut a, 0, &mut early));
    done.push(flushed(&mut c, &mut a, 3, &mut early));
    format!(
        "{done:?} {size} {} {} {a:?} {b:?} {c:?}",
        params.at, params.left
    )
}
