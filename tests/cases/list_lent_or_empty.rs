// A list that one variant holds, and an empty one written out for the others, as the members of an AWS schema.
#[derive(Debug)]
struct Schema {
    name: &'static str,
    members: Members,
}

#[derive(Debug)]
enum Members {
    Struct { members: Vec<Schema> },
    Fixed(&'static [u8]),
    None,
}

impl Schema {
    fn members(&self) -> &[Schema] {
        match &self.members {
            Members::Struct { members } => members,
            _ => &[],
        }
    }
    fn count(&self) -> usize {
        1 + self.members().iter().map(|m| m.count()).sum::<usize>()
    }
}

fn main() {
    let leaf = Schema { name: "leaf", members: Members::None };
    let fixed = Schema { name: "fixed", members: Members::Fixed(b"ab") };
    let all = Schema { name: "all", members: Members::Struct { members: vec![leaf, fixed] } };
    println!("{} {}", all.count(), all.members().len());
    for m in all.members() {
        println!("{} {:?} {:?}", m.name, m.members(), m.members().first().map(|x| x.name));
    }
}
