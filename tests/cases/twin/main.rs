struct Tag {
    id: u32,
}

fn label() -> u32 {
    20
}

fn main() {
    let theirs = twin::tag(1);
    let ours = Tag { id: 7 };
    println!("{} {}", theirs.id, ours.id);
    println!("{} {}", twin::label(), label());
}
