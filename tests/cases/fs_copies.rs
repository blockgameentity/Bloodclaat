// `std::fs::copy` copies the bytes and the permissions, and answers how many it wrote.
use std::os::unix::fs::PermissionsExt;

pub fn run() -> String {
    let dir = std::env::temp_dir().join(format!("bloodclaat_fs_copy_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let from = dir.join("from");
    let to = dir.join("to");
    std::fs::write(&from, "some bytes").unwrap();
    let new = std::fs::copy(&from, &to).unwrap();
    std::fs::write(&from, "short").unwrap();
    let over = std::fs::copy(&from, &to).unwrap();
    let text = std::fs::read_to_string(&to).unwrap();
    let missing = std::fs::copy(dir.join("none"), &to).is_err();
    let folder = std::fs::copy(&dir, &to).map_err(|e| e.kind() == std::io::ErrorKind::InvalidInput);
    let itself = std::fs::copy(&to, &to).unwrap();
    let left = std::fs::read(&to).unwrap().len();
    std::fs::remove_dir_all(&dir).unwrap();
    format!("{new} {over} {text} {missing} {folder:?} {itself} {left}")
}
