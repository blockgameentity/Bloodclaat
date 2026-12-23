//! `&dyn Fn` and `&mut dyn FnMut` taken by a closure held in a local and by a function declared in a function.

fn twice(f: &dyn Fn(u32) -> u32, v: u32) -> u32 {
    f(f(v))
}

pub fn run() -> String {
    let words = [3u32, 8, 5, 8];
    let find = |start: usize, matches: &dyn Fn(u32) -> bool| -> Option<usize> {
        for i in start..words.len() {
            if matches(words[i]) {
                return Some(i);
            }
        }
        None
    };
    let eight = 8;
    let a = find(0, &|w| w == eight);
    let b = find(2, &|w| w == eight);
    let c = find(0, &|w| w > 100);

    fn patch(bytes: &mut Vec<u8>, at: usize, apply: &dyn Fn(u8) -> u8) -> bool {
        bytes[at] = apply(bytes[at]);
        bytes[at] != 0
    }
    let mut bytes = vec![1u8, 2, 3];
    let add = 40;
    let d = patch(&mut bytes, 1, &|x| x + add);

    fn each(n: u32, visit: &mut dyn FnMut(u32)) {
        for i in 0..n {
            visit(i);
        }
    }
    let mut seen = Vec::new();
    each(3, &mut |i| seen.push(i * 10));

    let site = |label: &str, value: u32, apply: &dyn Fn(&mut Vec<u32>)| {
        let mut out = vec![value];
        apply(&mut out);
        format!("{label}{out:?}")
    };
    let e = site("x", 1, &|o| o.push(eight));

    let inc = |v: u32| v + 1;
    let f = twice(&inc, 5);
    format!("{a:?} {b:?} {c:?} {d} {bytes:?} {seen:?} {e} {f}")
}
