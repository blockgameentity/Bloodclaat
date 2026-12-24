use std::fmt::{self, Write};

struct Out<'a> {
    out: &'a mut dyn fmt::Write,
    loud: bool,
}

impl<'a> Out<'a> {
    fn new(out: &'a mut impl fmt::Write) -> Self {
        Out {
            out: out as &mut dyn fmt::Write,
            loud: false,
        }
    }

    fn loud(self, loud: bool) -> Self {
        Out { loud, ..self }
    }

    fn put(&mut self, n: u32) -> fmt::Result {
        self.out.write_str(if self.loud { "N=" } else { "n=" })?;
        write!(self.out, "{};", n)
    }
}

fn say(mut w: Out<'_>, n: u32) -> fmt::Result {
    w.put(n)
}

fn event(buf: &mut String, n: u32) {
    if say(Out::new(buf).loud(n > 1), n).is_ok() {
        println!("{}", buf);
    }
    let done = say(Out::new(buf), n + 10).is_err();
    println!("{} {}", done, buf);
    buf.clear();
}

fn main() {
    let mut buf = String::from("start ");
    event(&mut buf, 1);
    event(&mut buf, 2);
}
