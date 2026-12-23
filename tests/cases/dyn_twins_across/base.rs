use std::fmt::Write;

pub trait Visit {
    fn record_str(&mut self, value: &str);
    fn record_u64(&mut self, value: u64);
}

pub struct Line(pub String);

impl Visit for Line {
    fn record_str(&mut self, value: &str) {
        write!(self.0, "s:{value};").unwrap();
    }
    fn record_u64(&mut self, value: u64) {
        write!(self.0, "u:{value};").unwrap();
    }
}

pub trait Value {
    fn record(&self, visitor: &mut Line);
}

impl Value for str {
    fn record(&self, visitor: &mut Line) {
        visitor.record_str(self)
    }
}

impl Value for String {
    fn record(&self, visitor: &mut Line) {
        visitor.record_str(self.as_str())
    }
}

impl Value for u64 {
    fn record(&self, visitor: &mut Line) {
        visitor.record_u64(*self)
    }
}

impl Value for usize {
    fn record(&self, visitor: &mut Line) {
        visitor.record_u64(*self as u64)
    }
}

