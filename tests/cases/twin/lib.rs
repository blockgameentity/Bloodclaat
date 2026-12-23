/// The library a program of the same name is built on.
#[derive(Clone, Copy)]
pub struct Tag {
    pub id: u32,
}

pub fn tag(id: u32) -> Tag {
    Tag { id: id + 1 }
}

pub fn label() -> u32 {
    10
}
