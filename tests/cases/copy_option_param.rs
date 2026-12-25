//! A value of a `T: Copy` parameter taken out of an `Option` or an array that is passed by value,
//! in a `const fn` as `.expect()` is written out where it is not yet const.
const fn expect<T: Copy>(opt: Option<T>, msg: &str) -> T {
    match opt {
        Some(val) => val,
        None => panic!("{}", msg),
    }
}

fn first<T: Copy>(pair: (T, T)) -> T {
    let (a, _) = pair;
    a
}

#[derive(Clone, Copy)]
struct Id(u32);

pub fn run() -> String {
    let id = expect(Some(Id(7)), "no id");
    let n = expect(Some(3u64), "no number");
    let p = first((Id(2), Id(5)));
    format!("{} {} {}", id.0, n, p.0)
}
