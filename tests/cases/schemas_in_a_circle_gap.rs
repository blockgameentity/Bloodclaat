// Two `static`s that name each other through an enum of `&'static` references: as values neither could end.
//@ gap: a static that leads back to itself through an enum
struct Schema {
    name: &'static str,
    members: Members,
}

enum Members {
    None,
    Struct { members: &'static [&'static Schema] },
    List { member: &'static Schema },
}

static NODE: Schema = Schema { name: "node", members: Members::Struct { members: &[&LABEL, &CHILDREN] } };
static LABEL: Schema = Schema { name: "label", members: Members::None };
static CHILDREN: Schema = Schema { name: "children", members: Members::List { member: &NODE } };

fn depth(s: &Schema, left: u32) -> u32 {
    if left == 0 {
        return 0;
    }
    match &s.members {
        Members::None => 1,
        Members::Struct { members } => 1 + members.iter().map(|m| depth(m, left - 1)).max().unwrap_or(0),
        Members::List { member } => 1 + depth(member, left - 1),
    }
}

fn main() {
    println!("{} {}", NODE.name, depth(&NODE, 9));
}
