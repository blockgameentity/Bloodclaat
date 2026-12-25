//! A field whose type is another crate's alias of a type copied by its length.
pub struct Info {
    pub offset: i32,
    pub abbreviation: names::Abbreviation,
}

pub fn info(offset: i32, name: &str) -> Info {
    Info { offset, abbreviation: names::Abbreviation::new(name) }
}

pub fn run() -> String {
    let i = info(3600, "CEST-and-more");
    format!("{} {} {}", i.offset, i.abbreviation.text(), i.abbreviation.len)
}
