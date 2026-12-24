use base::*;

struct Seven;

impl Source for Seven {
    type Item = u32;
    fn pull<S: Sink>(&self, into: &mut S) -> Option<u32> {
        into.put(7u8);
        Some(7)
    }
}

pub fn run() -> String {
    let mut log = Log { lines: Vec::new() };
    let mut count = Count { seen: 0 };
    twice(&mut log, 200);
    twice(&mut count, 3);
    chosen(&mut log, 1);
    chosen(&mut count, 30);
    let got = drain(&Seven, &mut log);
    let mut feeder = Feeder { sink: Count { seen: 100 } };
    feeder.feed(9u8);
    feeder.feed(10u32);
    format!("{} {} {} {}", log.lines.join(","), count.seen, got.unwrap_or(0), feeder.sink.seen)
}
