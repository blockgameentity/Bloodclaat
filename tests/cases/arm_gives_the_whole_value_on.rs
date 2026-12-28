//! A `match` whose one arm gives the whole value on and another takes a part out of it.
#[derive(Debug, Clone)]
pub struct Tree {
    name: String,
    kids: Vec<String>,
}

pub enum Held {
    Map {
        all: Vec<Tree>,
        next: Option<String>,
    },
    Raw {
        out: Option<Tree>,
    },
}

fn finish(held: Held) -> Result<Tree, String> {
    match held {
        Held::Map { all, next } => Ok(Tree {
            name: next.unwrap_or_default(),
            kids: all.into_iter().map(|t| t.name).collect(),
        }),
        Held::Raw { .. } => Err("raw".to_string()),
    }
}

impl Held {
    fn end(self) -> Result<Tree, String> {
        match self {
            Held::Map { .. } => finish(self),
            Held::Raw { out } => Ok(out.expect("no value")),
        }
    }
}

pub fn run() -> String {
    let leaf = Tree {
        name: "leaf".to_string(),
        kids: vec![],
    };
    let map = Held::Map {
        all: vec![leaf.clone(), leaf.clone()],
        next: Some("top".to_string()),
    };
    let raw = Held::Raw { out: Some(leaf) };
    format!("{:?} {:?}", map.end(), raw.end())
}
