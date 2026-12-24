fn slot(all: &mut Option<Vec<[u32; 2]>>, w: usize) {
    let list = &mut all.get_or_insert_with(|| vec![[0; 2]; 3])[w];
    list[1] += 5;
}

fn main() {
    let mut all = None;
    slot(&mut all, 1);
    slot(&mut all, 1);
    slot(&mut all, 2);
    if let Some(v) = &all {
        println!("{} {} {} {}", v.len(), v[0][1], v[1][1], v[2][1]);
    }
}
