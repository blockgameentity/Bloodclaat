pub fn run() -> String {
    let out = std::io::stdout();
    format!("{}", p::Kind::kind(&out))
}
