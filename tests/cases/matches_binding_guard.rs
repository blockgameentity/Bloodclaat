struct Rec {
    kind: u32,
}

impl Rec {
    fn name(&self) -> String {
        format!("draw_{}", self.kind)
    }
}

fn main() {
    let sub = vec![Rec { kind: 1 }, Rec { kind: 22 }, Rec { kind: 3 }];
    let own = [0usize, 1, 2];
    let work: Vec<usize> = own
        .iter()
        .copied()
        .filter(|i| matches!(sub[*i].name(), n if n.ends_with("1") || n.ends_with("2")))
        .collect();
    println!("{work:?}");
    for r in &sub {
        if r.kind > 1 && matches!(r.name().len(), n if n > 6) {
            println!("long {}", r.kind);
        }
    }
}
