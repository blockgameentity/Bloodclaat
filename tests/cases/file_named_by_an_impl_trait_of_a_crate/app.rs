//! Reads lines through a trait of another crate, whose default methods take a file by an `impl AsRef<Path>`.
use lined::{Error, Flag, Item, Size, Word};

fn main() {
    let at = std::env::temp_dir().join(format!("file_named_of_a_crate_{}", std::process::id()));
    std::fs::write(&at, "alpha\nbe\n\nlast\n").unwrap();
    let mut words = Word::file_iter(&at).unwrap();
    match words.next() { Some(Ok(w)) => println!("{w:?}"), Some(Err(Error::Bad)) => println!("bad"), _ => println!("none") }
    println!("{}", words.next().is_none());
    println!("{:?}", Size::first(at.as_path()).unwrap());
    println!("{:?}", Flag::made("yes".to_string()));
    std::fs::remove_file(&at).unwrap();
    println!("{}", matches!(Word::file_iter("/nowhere/at/all"), Err(Error::Io(_))));
}
