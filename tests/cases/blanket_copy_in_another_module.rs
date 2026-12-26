//! A generic method of a blanket, copied for a type of another module of the crate, as der's `Encode`
//! over `EncodeValue` for `Any`: Blood finds a method by `.` only where the type is declared.
mod writer {
    pub trait Writer { fn put(&mut self, byte: u8); }
    #[derive(Default)]
    pub struct Sum { pub total: u32, pub calls: u32 }
    impl Writer for Sum {
        fn put(&mut self, byte: u8) { self.total += byte as u32; self.calls += 1; }
    }
}

mod encode {
    use super::writer::Writer;
    pub trait EncodeValue {
        fn value(&self) -> Vec<u8>;
        fn encode_value(&self, to: &mut impl Writer) -> Result<(), String>;
    }
    pub trait Encode {
        fn encode(&self, to: &mut impl Writer) -> Result<usize, String>;
    }
    impl<T> Encode for T where T: EncodeValue {
        fn encode(&self, to: &mut impl Writer) -> Result<usize, String> {
            let bytes = self.value();
            if bytes.is_empty() { return Err("empty".to_string()); }
            to.put(100);
            self.encode_value(to)?;
            Ok(bytes.len())
        }
    }
}

mod any {
    use super::{encode::EncodeValue, writer::Writer};
    pub struct Any { pub bytes: Vec<u8> }
    impl EncodeValue for Any {
        fn value(&self) -> Vec<u8> { self.bytes.clone() }
        fn encode_value(&self, to: &mut impl Writer) -> Result<(), String> {
            for b in &self.bytes { to.put(*b); }
            Ok(())
        }
    }
}

struct Outer { first: any::Any, second: any::Any }

impl Outer {
    fn write(&self, to: &mut writer::Sum) -> Result<usize, String> {
        use encode::Encode;
        Ok(self.first.encode(to)? + self.second.encode(to)?)
    }
}

pub fn run() -> String {
    let mut sum = writer::Sum::default();
    let good = Outer { first: any::Any { bytes: vec![1, 2] }, second: any::Any { bytes: vec![250] } };
    let bad = Outer { first: any::Any { bytes: vec![5] }, second: any::Any { bytes: Vec::new() } };
    let (a, b) = (good.write(&mut sum), bad.write(&mut sum));
    format!("{a:?} {b:?} {} {}", sum.total, sum.calls)
}
