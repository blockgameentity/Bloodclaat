//! A list of references kept in a variant, whose item is answered by its index, as aws-smithy-schema's members.
//! A list of references to values is written as one of values and refused, so the list here is empty.
#[derive(Debug)]
pub struct Schema {
    name: &'static str,
    members: Members,
}

#[derive(Debug)]
enum Members {
    None,
    Struct { members: &'static [&'static Schema] },
}

impl Schema {
    pub const fn new(name: &'static str) -> Self {
        Schema { name, members: Members::None }
    }
    pub const fn new_struct(name: &'static str, members: &'static [&'static Schema]) -> Self {
        Schema { name, members: Members::Struct { members } }
    }
    pub fn by_index(&self, index: usize) -> Option<&Schema> {
        match &self.members {
            Members::Struct { members } => members.get(index).copied(),
            _ => None,
        }
    }
}

pub fn run() -> String {
    let (a, all) = (Schema::new("a"), Schema::new_struct("all", &[]));
    format!("{:?} {:?} {}", all.by_index(0).map(|s| s.name), a.by_index(2).is_none(), all.name)
}
