//! The bytes of a name a struct holds, cut to a length it also holds, as the name an archive
//! writes for an entry: compared to sort, and handed on inside an `Option`.

use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt;

struct Name {
    disk: OsString,
    len: usize,
}

impl Name {
    fn part(&self) -> &[u8] {
        &self.disk.as_bytes()[..self.len]
    }
}

fn show(name: Option<&[u8]>) {
    println!("{:?}", name);
}

fn main() {
    let mut names = vec![
        Name { disk: OsString::from("beta~nix~case~hack~1"), len: 4 },
        Name { disk: OsString::from("alpha"), len: 5 },
        Name { disk: OsString::from("höhe.txt"), len: 5 },
    ];
    names.sort_unstable_by(|a, b| a.part().cmp(b.part()));
    for pair in names.windows(2) {
        println!("{}", pair[0].part() == pair[1].part());
    }
    for name in &names {
        show(Some(name.part()));
    }
}
