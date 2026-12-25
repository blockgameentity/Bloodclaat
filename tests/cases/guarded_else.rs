enum Node {
    List(Vec<u64>),
    Leaf,
}

fn main() {
    let mut all = vec![Node::List(vec![1]), Node::Leaf];
    for limit in [0usize, 5] {
        for i in 0..3 {
            if let Some(Node::List(v)) = all.get_mut(i) && v.len() < limit {
                v.push(9);
            } else {
                println!("{i} {limit} else");
            }
        }
    }
    if let Some(Node::List(v)) = all.get_mut(0) && v.len() > 100 {
        v.clear();
    }
    let Node::List(v) = &all[0] else { return };
    println!("{v:?}");
}
