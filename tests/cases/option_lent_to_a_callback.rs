use std::fs::File;
use std::io::Write;

struct Holder<F> {
    file: Option<F>,
}

impl<F> Holder<F> {
    fn with<C: FnMut(&mut F) -> u32>(&mut self, mut callback: C) -> u32 {
        callback(self.file.as_mut().unwrap())
    }
}

fn main() {
    let file = File::create(std::env::temp_dir().join("option_lent_to_a_callback")).unwrap();
    let mut holder = Holder { file: Some(file) };
    let a = holder.with(|f| {
        f.write_all(b"ab").unwrap();
        1
    });
    let b = holder.with(|_| 2);
    println!("{a} {b} {}", holder.file.is_some());
}
