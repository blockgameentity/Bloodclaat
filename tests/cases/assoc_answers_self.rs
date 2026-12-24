struct Log {
    name: String,
}

trait Make<'a> {
    type Writer;
    fn make(&'a self) -> Self::Writer;
}

impl<'a> Make<'a> for Log {
    type Writer = &'a Log;
    fn make(&'a self) -> &'a Log {
        self
    }
}

fn name<'a, M: Make<'a, Writer = &'a Log>>(m: &'a M) -> usize {
    m.make().name.len()
}

fn main() {
    let log = Log { name: "abc".to_string() };
    println!("{} {}", log.make().name, name(&log));
}
