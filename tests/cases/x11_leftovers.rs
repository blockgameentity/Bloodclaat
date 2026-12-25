// What x11rb asks beside: an empty path, and a `Default` over a long array.
use std::path::PathBuf;

#[derive(Debug, Default)]
struct Keys {
    device: u8,
    keys: [u8; 32],
}

fn home(set: Option<&str>) -> PathBuf {
    let mut path = match set {
        Some(home) => PathBuf::from(home),
        None => PathBuf::new(),
    };
    path.push(".Xdefaults");
    path
}

fn main() {
    println!("{}", home(Some("/home/a")).display());
    println!("{}", home(None).display());
    let k = Keys::default();
    println!("{} {:?}", k.device, k.keys);
}
