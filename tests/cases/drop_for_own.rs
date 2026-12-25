//! A `for` over an iterator of the program's that has drop work ends it where the loop is left.

struct Dir {
    left: u32,
}

impl Drop for Dir {
    fn drop(&mut self) {
        println!("dir closed");
    }
}

impl Iterator for Dir {
    type Item = Result<u32, String>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.left == 0 {
            return None;
        }
        self.left -= 1;
        Some(if self.left == 7 { Err("seven".to_string()) } else { Ok(self.left) })
    }
}

fn read_names(n: u32) -> Result<Vec<u32>, String> {
    let entries = Dir { left: n };
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry?;
        if entry == 0 {
            continue;
        }
        names.push(entry);
    }
    println!("listed");
    Ok(names)
}

fn main() {
    println!("{:?}", read_names(3));
    println!("{:?}", read_names(9));
}
