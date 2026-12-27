// A bare `None` in a tuple that is lent, or given, within a `Some`: what it is an `Option` of is said by nothing beside it.
fn show(of: Option<&(String, Option<String>)>) -> String {
    match of { Some((name, Some(more))) => format!("{name}:{more}"), Some((name, None)) => format!("{name} alone"), None => "none".to_string() }
}
fn given(of: Option<(u8, Option<u16>)>) -> u32 { of.map(|(a, b)| a as u32 + b.unwrap_or(7) as u32).unwrap_or(0) }
fn deep(of: Option<&(Option<u8>, (i32, Option<Vec<u8>>))>) -> usize { of.map(|x| x.0.is_none() as usize + x.1.1.as_ref().map_or(10, |v| v.len())).unwrap_or(99) }
fn main() {
    println!("{} {} {}", show(Some(&("x".into(), None))), show(Some(&("y".into(), Some("z".into())))), show(None));
    println!("{} {} {}", given(Some((1, None))), given(Some((2, Some(3)))), given(None));
    println!("{} {}", deep(Some(&(None, (4, None)))), deep(Some(&(Some(1), (4, Some(vec![1, 2]))))));
    let kept: Option<(u8, Option<u16>)> = Some((5, None));
    println!("{} {:?}", given(kept), kept);
}
