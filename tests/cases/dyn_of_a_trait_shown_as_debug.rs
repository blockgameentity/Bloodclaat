use std::error::Error;
use std::fmt;
use std::fmt::Debug;

trait Visit {
    fn record_debug(&mut self, key: &str, value: &dyn Debug);
}

struct Lines(Vec<String>);

impl Visit for Lines {
    fn record_debug(&mut self, key: &str, value: &dyn Debug) {
        self.0.push(format!("{key}={value:?}"));
    }
}

trait Value {
    fn record(&self, key: &str, visitor: &mut dyn Visit);
}

struct DebugValue<T: Debug>(T);

impl<T: Debug> Value for DebugValue<T> {
    fn record(&self, key: &str, visitor: &mut dyn Visit) {
        visitor.record_debug(key, &self.0)
    }
}

trait Sign: Debug {
    fn name(&self) -> String;
}

#[derive(Debug)]
struct Plain(u8);
#[derive(Debug)]
struct Keyed {
    key: String,
}

impl Sign for Plain {
    fn name(&self) -> String {
        format!("plain {}", self.0)
    }
}
impl Sign for Keyed {
    fn name(&self) -> String {
        self.key.clone()
    }
}

#[derive(Debug)]
struct Broken(i32);
impl fmt::Display for Broken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "broken {}", self.0)
    }
}
impl Error for Broken {}

#[derive(Debug)]
struct Lost;
impl fmt::Display for Lost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("lost")
    }
}
impl Error for Lost {}

fn note_sign(sign: &dyn Sign, to: &mut dyn Visit) {
    DebugValue(sign).record(&sign.name(), to);
}

fn debug<T: Debug>(t: T) -> DebugValue<T> {
    DebugValue(t)
}

struct Holder<'a> {
    sign: &'a dyn Sign,
}

fn note_held(holder: &Holder, to: &mut dyn Visit) {
    debug(holder.sign).record("held", to);
    debug(&holder.sign).record("lent", to);
}

fn note_error(error: &(dyn Error + 'static), to: &mut dyn Visit) {
    DebugValue(error).record("error", to);
}

fn main() {
    let mut lines = Lines(Vec::new());
    note_sign(&Plain(4), &mut lines);
    note_sign(&Keyed { key: "k".to_string() }, &mut lines);
    let keyed = Keyed { key: "h".to_string() };
    note_held(&Holder { sign: &keyed }, &mut lines);
    note_error(&Broken(9), &mut lines);
    note_error(&Lost, &mut lines);
    DebugValue(17u8).record("number", &mut lines);
    for line in &lines.0 {
        println!("{line}");
    }
}
