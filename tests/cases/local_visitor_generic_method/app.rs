pub fn run() -> String {
    match format::read("{,1{,23},45") {
        Ok(tree) => tree.to_string(),
        Err(format::Bad(c)) => format!("bad {c}"),
    }
}
