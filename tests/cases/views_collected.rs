// References collected into a list that is handed back: the leaves of a tree, those of every part
// after one another.

struct Inst {
    name: String,
    args: Vec<Inst>,
}

fn leaves(source: &Inst) -> Vec<&Inst> {
    if source.args.is_empty() {
        return vec![source];
    }
    source.args.iter().flat_map(leaves).collect()
}

pub fn run() -> String {
    let leaf = |n: &str| Inst { name: n.to_string(), args: Vec::new() };
    let tree = Inst { name: "add".to_string(), args: vec![leaf("a"), Inst { name: "mul".to_string(), args: vec![leaf("b"), leaf("cd")] }] };
    let under: Vec<&str> = leaves(&tree).iter().map(|i| i.name.as_str()).collect();
    format!("{under:?}")
}
