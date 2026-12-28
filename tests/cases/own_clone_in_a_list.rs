//! A list of what writes its own `Clone` and counts in it: each part is cloned by a call of that, in the order of the list.
struct Seal {
    copies: u32,
}

impl Clone for Seal {
    fn clone(&self) -> Self {
        println!("copy {}", self.copies + 1);
        Seal { copies: self.copies + 1 }
    }
}

fn main() {
    let list = vec![Seal { copies: 4 }, Seal { copies: 6 }];
    println!("{}", list.clone().iter().map(|s| s.copies).sum::<u32>());
}
