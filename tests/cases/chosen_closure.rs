//! A closure handed a `&mut` that an `if` or a `match` chooses: the writes have to reach the one
//! chosen.
fn split(load: bool, x: u32, r: &mut Vec<u32>, w: &mut Vec<u32>) {
    let regs = |v: &u32, out: &mut Vec<u32>| out.push(*v);
    regs(&x, if load { &mut *w } else { &mut *r });
}

fn local(n: u8) -> (u32, u32) {
    let mut one = 0;
    let mut two = 100;
    let add = |v: &u32, total: &mut u32| *total += *v;
    for k in 0..n {
        let v = u32::from(k) + 1;
        add(
            &v,
            match k % 2 {
                0 => &mut one,
                _ => &mut two,
            },
        );
    }
    (one, two)
}

fn main() {
    let mut r = Vec::new();
    let mut w = Vec::new();
    split(true, 1, &mut r, &mut w);
    split(false, 2, &mut r, &mut w);
    split(true, 3, &mut r, &mut w);
    println!("{:?} {:?}", r, w);
    println!("{:?}", local(5));
}
