fn pick(types: &[&str]) -> Result<String, String> {
    let pick = ["image/png", "text/plain"]
        .into_iter()
        .find(|t| types.contains(t))
        .or_else(|| types.first().copied())
        .ok_or("empty")?;
    let shown = if pick == "UTF8" { "text" } else { pick };
    Ok(format!("{pick} {shown}"))
}

fn main() {
    let all: Vec<String> = vec!["a".into(), "text/plain".into()];
    let types: Vec<&str> = all.iter().map(|s| s.as_str()).collect();
    println!("{:?} {:?} {:?}", pick(&types), pick(&["z"]), pick(&[]));
}
