//! A name out of a `static`, asked of a value that is given away beside it, the trait in a module of its own.
use std::collections::BTreeMap;
pub mod http {
    use super::{Check, Crc, Md};
    use std::collections::BTreeMap;
    pub const CRC: &str = "x-crc";
    pub(crate) static MD: &str = "content-md";
    pub trait Http: Check + Send {
        fn headers(self: Box<Self>) -> BTreeMap<String, String> {
            let mut map = BTreeMap::new();
            super::put(&mut map, self.name(), self.value());
            map
        }
        fn name(&self) -> &'static str;
        fn value(self: Box<Self>) -> String {
            format!("{:?}", self.finish())
        }
    }
    impl Http for Crc {
        fn name(&self) -> &'static str {
            CRC
        }
    }
    impl Http for Md {
        fn name(&self) -> &'static str {
            MD
        }
    }
}
use http::Http;
pub fn put(map: &mut BTreeMap<String, String>, name: &'static str, value: String) {
    map.insert(name.to_string(), value);
}
pub trait Check {
    fn finish(self: Box<Self>) -> Vec<u8>;
}
pub struct Crc {
    state: u32,
    seen: Vec<u8>,
}
pub struct Md(Vec<u8>);
impl Check for Crc {
    fn finish(self: Box<Self>) -> Vec<u8> {
        let mut s = self.seen;
        s.push(self.state as u8);
        s
    }
}
impl Check for Md {
    fn finish(self: Box<Self>) -> Vec<u8> {
        self.0
    }
}
pub fn run() -> String {
    let all: Vec<Box<dyn Http>> = vec![
        Box::new(Crc {
            state: 7,
            seen: vec![1, 2],
        }),
        Box::new(Md(vec![3])),
    ];
    all.into_iter()
        .map(|c| format!("{:?};", c.headers()))
        .collect()
}
