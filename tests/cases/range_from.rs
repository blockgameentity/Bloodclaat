pub fn run() -> String {
    let text = [5u16, 6, 7, 0, 9];
    let len = (0..).take_while(|&i: &usize| text[i] != 0).count();
    let first = (10u32..).find(|n| n % 7 == 0);
    let mut seen = Vec::new();
    for (i, n) in (3i32..).zip([4, 5].iter()) { seen.push(i + n); }
    format!("{len} {first:?} {seen:?}")
}
