//! The last of a list opened by `unwrap_or_else` with a closure that only panics, kept as a `&mut`
//! and written through, as a restorer's directory on top of its stack is.

struct Directory {
    entries: Vec<String>,
    count: usize,
}

struct Restorer {
    directories: Vec<Directory>,
}

impl Restorer {
    fn place(&mut self, name: &str) -> usize {
        let parent = self
            .directories
            .last_mut()
            .unwrap_or_else(|| {
                unreachable!("children only come inside directories, which this message is long enough to say")
            });
        parent.count += 1;
        parent.entries.push(name.to_string());
        parent.entries.len()
    }
}

fn main() {
    let mut restorer = Restorer { directories: vec![Directory { entries: Vec::new(), count: 0 }] };
    println!("{} {}", restorer.place("a"), restorer.place("b"));
    let top = &restorer.directories[0];
    println!("{} {:?}", top.count, top.entries);
}
