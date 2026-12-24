//! `let Some((a, b)) = x.as_mut() else`: the writes to the parts have to reach the `Option`.
struct Buffers {
    inner: Option<(u32, Vec<u32>)>,
}

fn push(b: &mut Buffers) {
    let Some((n, list)) = b.inner.as_mut() else { return };
    *n += 1;
    list.push(*n);
}

fn main() {
    let mut b = Buffers { inner: Some((1, vec![])) };
    push(&mut b);
    push(&mut b);
    println!("{:?}", b.inner);
    let mut none = Buffers { inner: None };
    push(&mut none);
    println!("{}", none.inner.is_none());
}
