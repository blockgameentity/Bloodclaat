use std::path::{Path, PathBuf};
pub struct Store { root: PathBuf, name: String }
impl Store {
    fn root(&self) -> &Path { &self.root }
    fn name(&self) -> &str { &self.name }
    fn path_for(&self, hex: &str) -> PathBuf { self.root.join(&hex[..2]).join(&hex[2..]) }
}
pub fn run() -> String {
    let s = Store { root: PathBuf::from("/r"), name: String::from("n") };
    format!("{} {} {}\n", s.path_for("abcd").display(), s.root().display(), s.name())
}
