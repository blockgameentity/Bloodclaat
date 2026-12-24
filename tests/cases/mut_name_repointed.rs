//@ gap: a `&mut` held in a local
//! A `&mut` name taken through a `&mut` that is then pointed elsewhere keeps its place.
struct Walk<'a> {
    cur: &'a mut [u64; 2],
}

fn step<'a>(w: &mut Walk<'a>, next: &'a mut [u64; 2]) {
    let head = &mut w.cur[0];
    *head += 1;
    w.cur = next;
    *head += 1;
}

fn main() {
    let mut one = [1u64, 2];
    let mut two = [3u64, 4];
    step(&mut Walk { cur: &mut one }, &mut two);
    println!("{:?} {:?}", one, two);
}
