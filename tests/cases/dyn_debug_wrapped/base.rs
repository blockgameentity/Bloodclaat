// The shape of `tracing`'s fields: a generic wrapper made into `dyn Debug` in a generic impl.
use std::fmt::{self, Write};

pub trait Visit {
    fn record_debug(&mut self, name: &str, value: &dyn fmt::Debug);
}

pub trait Value {
    fn record(&self, name: &str, visitor: &mut dyn Visit);
}

pub struct DisplayValue<T: fmt::Display>(T);

pub struct DebugValue<T: fmt::Debug>(T);

pub fn display<T: fmt::Display>(t: T) -> DisplayValue<T> {
    DisplayValue(t)
}

pub fn debug<T: fmt::Debug>(t: T) -> DebugValue<T> {
    DebugValue(t)
}

impl<T: fmt::Display> Value for DisplayValue<T> {
    fn record(&self, name: &str, visitor: &mut dyn Visit) {
        visitor.record_debug(name, self)
    }
}

impl<T: fmt::Display> fmt::Debug for DisplayValue<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl<T: fmt::Display> fmt::Display for DisplayValue<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl<T: fmt::Debug> Value for DebugValue<T> {
    fn record(&self, name: &str, visitor: &mut dyn Visit) {
        visitor.record_debug(name, self)
    }
}

impl<T: fmt::Debug> fmt::Debug for DebugValue<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl Value for u64 {
    fn record(&self, name: &str, visitor: &mut dyn Visit) {
        visitor.record_debug(name, self)
    }
}

fn give<V: Value>(value: &V, visitor: &mut dyn Visit) {
    value.record("one", visitor);
}

pub fn one<V: Value>(value: &V) {
    let mut line = Line { text: String::new(), pretty: true };
    give(value, &mut line);
    println!("{}", line.text);
}

pub struct Line {
    pub text: String,
    pub pretty: bool,
}

impl Visit for Line {
    fn record_debug(&mut self, name: &str, value: &dyn fmt::Debug) {
        if self.pretty {
            write!(self.text, " {name}={value:#?}").unwrap();
        } else {
            write!(self.text, " {name}={value:?}").unwrap();
        }
    }
}

fn record_all(fields: &[(&str, &dyn Value)], visitor: &mut dyn Visit) {
    for (name, value) in fields {
        value.record(name, visitor);
    }
}

pub fn event(fields: &[(&str, &dyn Value)]) {
    for pretty in [false, true] {
        let mut line = Line { text: String::new(), pretty };
        record_all(fields, &mut line);
        println!("event:{}", line.text);
    }
}
