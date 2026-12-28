//! `map_err(|e| Failed::custom(e.to_string()))?` in a method of a trait, as the XML serializer of the AWS SDK writes a time.
use std::fmt;

#[derive(Debug)]
struct Failed {
    message: String,
}

impl Failed {
    fn custom(message: impl Into<String>) -> Self {
        Failed { message: message.into() }
    }
}

#[derive(Debug)]
enum Kind {
    Range(std::borrow::Cow<'static, str>),
}

#[derive(Debug)]
struct FormatError {
    kind: Kind,
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            Kind::Range(what) => write!(f, "out of range: {what}"),
        }
    }
}

struct Time(i64);

impl Time {
    fn fmt(&self, long: bool) -> Result<String, FormatError> {
        if self.0 < 0 { Err(FormatError { kind: Kind::Range("before".into()) }) } else { Ok(format!("{}{}", self.0, if long { "s" } else { "" })) }
    }
}

trait Writer {
    fn write_time(&mut self, value: &Time) -> Result<(), Failed>;
}

struct Lines {
    long: bool,
    output: String,
}

impl Lines {
    fn element(&mut self, text: &str) {
        self.output.push_str(text);
        self.output.push('\n');
    }
}

impl Writer for Lines {
    fn write_time(&mut self, value: &Time) -> Result<(), Failed> {
        let long = self.long;
        let formatted = value.fmt(long).map_err(|e| Failed::custom(e.to_string()))?;
        self.element(&formatted);
        Ok(())
    }
}

fn all(to: &mut dyn Writer) {
    for n in [3, -1, 4] {
        println!("{:?}", to.write_time(&Time(n)));
    }
}

fn main() {
    let mut lines = Lines { long: true, output: String::new() };
    all(&mut lines);
    print!("{}", lines.output);
}
