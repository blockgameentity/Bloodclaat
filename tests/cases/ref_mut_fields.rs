use std::fmt::Write;

struct Frame {
    at: u32,
}

struct Writer {
    width: u32,
    frame: Option<Frame>,
    log: Vec<u32>,
}

impl Writer {
    fn place(&mut self, x: u32) -> bool {
        if let Some(ref mut frame) = self.frame {
            if x > self.width - frame.at {
                return false;
            }
            frame.at = x;
            self.log.push(x + self.width);
            self.width += 1;
        }
        true
    }
}

pub fn run() -> String {
    let mut out = String::new();
    let mut w = Writer { width: 10, frame: Some(Frame { at: 1 }), log: Vec::new() };
    for x in [3, 20, 5] {
        writeln!(out, "{}", w.place(x)).unwrap();
    }
    let at = w.frame.as_ref().map_or(0, |f| f.at);
    writeln!(out, "{} {at} {:?}", w.width, w.log).unwrap();
    out
}
