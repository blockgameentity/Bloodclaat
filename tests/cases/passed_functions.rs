use std::cmp::Ordering;

pub fn run() -> String {
    let mut v = vec![2.5f64, -1.0, 9.0, 0.0];
    v.sort_by(f64::total_cmp);
    let s = "12a 3";
    let digits = s.chars().all(|c| c.is_ascii_digit());
    let any = s.bytes().any(|b| u8::is_ascii_digit(&b));
    let some = s.chars().any(char::is_alphabetic);
    let at = s.find(char::is_whitespace);
    let head: String = s.chars().take_while(char::is_ascii_digit).collect();
    let tail = s.trim_start_matches(char::is_numeric);
    let words: Vec<&str> = s.split(char::is_whitespace).collect();
    let n = s.as_bytes().iter().filter(|b| b.is_ascii_digit()).count();
    let m = s.as_bytes().iter().all(u8::is_ascii_graphic);
    let mut pairs = vec![(2u32, 5u32), (1, 9), (2, 1)];
    pairs.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let o = 1.cmp(&2).then(Ordering::Greater);
    let p = 1.cmp(&1).then(Ordering::Greater).reverse();
    let max = v.iter().copied().max_by(f64::total_cmp);
    let low = v.iter().min_by(|a, b| a.total_cmp(b));
    format!("{v:?} {digits} {any} {some} {at:?} {head} {tail} {words:?} {n} {m} {pairs:?} {} {} {max:?} {low:?}", o == Ordering::Less, p == Ordering::Less)
}
