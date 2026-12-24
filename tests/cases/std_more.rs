use std::collections::{BTreeSet, HashSet};

#[derive(Clone, Debug)]
struct Item {
    key: u32,
    uses: u32,
}

fn total(items: &[Item]) -> u32 {
    items.iter().map(|i| i.uses).sum()
}

fn head(bytes: &[u8]) -> Option<(u8, usize)> {
    let (&first, rest) = bytes.split_first()?;
    let Some((&last, body)) = rest.split_last() else {
        return Some((first, 0));
    };
    Some((first + last, body.len()))
}

fn main() {
    let one = Item { key: 1, uses: 4 };
    println!("{}", total(std::slice::from_ref(&one)));
    println!("{:?} {:?} {:?}", head(&[1, 2, 3, 4]), head(&[5]), head(&[]));
    let mut set = BTreeSet::new();
    set.extend([5u32, 2, 9]);
    println!("{:?} {:?}", set.first().copied(), set.last().is_none_or(|&e| e > 8));
    let mut bar = String::new();
    bar.extend(std::iter::repeat_n('#', 3));
    bar.extend(std::iter::repeat_n('.', 2));
    println!("{bar}");
    let mut i = 0u32;
    let made: Vec<u32> = std::iter::from_fn(|| {
        i += 1;
        (i < 5).then(|| i * i)
    })
    .collect();
    println!("{made:?} {i}");
    let paths: Vec<std::path::PathBuf> = std::env::split_paths("/a:/b/c").collect();
    println!("{paths:?}");
    let mut items = vec![Item { key: 1, uses: 0 }, Item { key: 2, uses: 1 }, Item { key: 3, uses: 0 }, Item { key: 4, uses: 5 }];
    items.retain_mut(|it| {
        it.uses += 1;
        it.uses > 1
    });
    println!("{items:?}");
    let mut names = vec![(1, "a"), (1, "b"), (2, "c"), (2, "d"), (1, "e")];
    names.dedup_by(|a, b| a.0 == b.0);
    println!("{names:?}");
    let a: BTreeSet<u32> = [1, 2, 3, 4].into_iter().collect();
    let b: BTreeSet<u32> = [2, 4].into_iter().collect();
    let c: Vec<u32> = a.difference(&b).cloned().collect();
    let h: HashSet<u32> = [1, 2].into_iter().collect();
    let d: HashSet<u32> = [2].into_iter().collect();
    println!("{c:?} {} {}", a.intersection(&b).count(), h.difference(&d).count());
    let name = std::ffi::OsStr::new("x.y").to_os_string();
    println!("{}", name.to_string_lossy());
}
