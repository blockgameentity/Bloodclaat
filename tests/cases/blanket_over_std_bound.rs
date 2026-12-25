// A trait that only a blanket over std's `fmt::Write` implements, bounding a generic function that
// calls none of its methods, as toml_write's `TomlWrite` over its values' writers.
use std::fmt::Write;

pub trait TomlWrite: Write {
    fn space(&mut self) -> std::fmt::Result {
        self.write_str(" ")
    }
}

impl<W> TomlWrite for W where W: Write {}

pub trait ToTomlValue {
    fn to_toml_value(&self) -> String;
}

impl<T> ToTomlValue for T
where
    T: WriteTomlValue + ?Sized,
{
    fn to_toml_value(&self) -> String {
        let mut result = String::new();
        let _ = self.write_toml_value(&mut result);
        result
    }
}

pub trait WriteTomlValue {
    fn write_toml_value<W: TomlWrite + ?Sized>(&self, writer: &mut W) -> std::fmt::Result;
}

impl WriteTomlValue for bool {
    fn write_toml_value<W: TomlWrite + ?Sized>(&self, writer: &mut W) -> std::fmt::Result {
        write!(writer, "{self}")
    }
}

impl WriteTomlValue for i8 {
    fn write_toml_value<W: TomlWrite + ?Sized>(&self, writer: &mut W) -> std::fmt::Result {
        write!(writer, "{self}")
    }
}

pub fn run() -> String {
    let mut spaced = String::new();
    let _ = spaced.space();
    format!("[{}{}{}]\n", true.to_toml_value(), 7i8.to_toml_value(), spaced)
}
