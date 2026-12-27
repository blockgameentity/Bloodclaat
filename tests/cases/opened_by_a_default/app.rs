// Built with the crate `pem`, whose trait opens a file in a default method that a blanket gives its types.
use pem::{Cert, Item, Key};
use std::path::Path;

fn load(path: &Path) -> String {
    match Cert::file_iter(path) { Ok(_) => "opened".to_string(), Err(e) => format!("{e:?}") }
}

pub fn run() -> String {
    let gone = Cert::from_line("cert a");
    let own = Key::file_iter(String::from("/no/such/dir")).is_ok();
    format!("{:?} {gone:?} {} {} {own}", Key::from_line("key one"), load(Path::new("/dev/null")), load(Path::new("/no/such/file")))
}
