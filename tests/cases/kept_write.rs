use std::fmt::{self, Write};

struct Sink<'a> {
    out: &'a mut dyn fmt::Write,
    lines: u32,
}

impl Sink<'_> {
    fn line(&mut self, n: u32) -> fmt::Result {
        self.lines += 1;
        self.out.write_str("line ")?;
        write!(self.out, "{}", n)?;
        self.out.write_char(';')
    }
}

fn fill(n: u32) -> String {
    let mut buf = String::from("start:");
    let mut sink = Sink { out: &mut buf, lines: 0 };
    let _ = sink.line(n);
    let _ = sink.line(n + 1);
    println!("{}", sink.lines);
    let filled = buf;
    filled
}

fn failing(buf: &mut String) -> fmt::Result {
    let mut sink = Sink { out: buf, lines: 0 };
    sink.line(7)?;
    write!(sink.out, "a{}b", 1)?;
    if sink.lines > 0 {
        return Err(fmt::Error);
    }
    sink.line(8)
}

fn early(buf: &mut String, stop: bool) -> u32 {
    let mut sink = Sink { out: buf, lines: 0 };
    let _ = sink.line(1);
    if stop {
        return sink.lines;
    }
    let _ = sink.line(2);
    sink.lines
}

fn main() {
    println!("{}", fill(3));
    let mut buf = String::new();
    println!("{}", failing(&mut buf).is_err());
    println!("{}", buf);
    let n = early(&mut buf, true);
    println!("{} {}", n, buf);
    let n = early(&mut buf, false);
    println!("{} {}", n, buf);
}
