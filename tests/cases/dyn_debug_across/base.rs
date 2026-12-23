use std::fmt::{Debug, Write};

pub struct Line(pub String);

impl Line {
    pub fn record(&mut self, value: &dyn Debug) {
        write!(self.0, "{value:?};").unwrap();
    }
    pub fn count(&mut self, n: u64) {
        self.record(&n);
    }
}
