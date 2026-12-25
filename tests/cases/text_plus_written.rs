//! `text + "\n"` given where bytes are asked for, as to `fs::write`.
pub fn run() -> String {
    let path = std::env::temp_dir().join("bloodclaat-text-plus-written");
    let lines = vec!["a".to_string(), "b".to_string()];
    std::fs::write(&path, lines.join("\n") + "\n").unwrap();
    let back = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    format!("{back:?}\n")
}
