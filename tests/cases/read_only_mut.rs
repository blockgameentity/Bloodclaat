fn pick(v: &mut Vec<u32>) -> &mut Vec<u32> {
    v.push(1);
    v
}

fn total(v: &mut Vec<u32>) -> usize {
    let all = pick(v);
    let n = all.len();
    n + all[0] as usize
}

fn main() {
    let mut v = vec![4];
    let n = total(&mut v);
    println!("{n} {v:?}");
}
