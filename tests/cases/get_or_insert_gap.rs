//@ gap: a `&mut` into what an `Option` hands out, held in a local
fn slot(all: &mut Option<Vec<[u32; 2]>>, w: usize) {
    let list = &mut all.get_or_insert_with(|| vec![[0; 2]; 3])[w];
    list[1] += 5;
}

fn main() {
    let mut all = None;
    slot(&mut all, 1);
    println!("{}", all.is_some());
}
