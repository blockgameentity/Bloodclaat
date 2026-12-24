// `Option::is_none` and `is_some` handed to an adapter.
pub fn run() -> String {
    let slots: Vec<Option<String>> = vec![Some("a".to_string()), None, Some("b".to_string())];
    let free = slots.iter().position(Option::is_none);
    let any = slots.iter().any(Option::is_none);
    let all = slots.iter().all(Option::is_some);
    let n: Vec<Option<u32>> = vec![Some(1), None];
    let some = n.iter().filter(|o| o.is_some()).count();
    let flags: Vec<bool> = n.iter().map(Option::is_some).collect();
    format!("{free:?} {any} {all} {some} {flags:?} {slots:?}")
}
