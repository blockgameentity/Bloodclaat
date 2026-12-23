//! A closure that hands on a value it captured, which Blood's closures may only lend.

fn with<R>(f: impl FnOnce(&mut u32) -> R) -> R {
    let mut n = 3;
    f(&mut n)
}

fn size<T: Clone + IntoIterator<Item = u32>>(n: &mut u32, items: T) -> u32 {
    *n + items.into_iter().sum::<u32>()
}

fn take<T: Clone>(n: &mut u32, _value: T) -> u32 {
    *n += 1;
    *n
}

fn name(n: &mut u32, value: String) -> String {
    format!("{value}{n}")
}

fn generic<T: Clone>(value: T) -> u32 {
    with(|n| take(n, value))
}

pub fn run() -> String {
    let owned = String::from("x");
    let list = vec![1, 2];
    let kept = list.clone();
    let a = generic(vec![String::from("a")]);
    let b = with(|n| name(n, owned));
    let c = with(move |n| take(n, list));
    let d = Some(1u32).map(|x| x + with(|n| size(n, kept)));
    format!("{a} {b} {c} {d:?}")
}
