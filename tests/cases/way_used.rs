#[derive(Debug)]
struct Item {
    n: u64,
    name: String,
}

#[derive(Debug)]
struct Store {
    vals: Vec<Item>,
    other: Item,
    log: Vec<u64>,
}

impl Store {
    fn pick(&mut self, k: usize) -> &mut Item {
        if k < self.vals.len() {
            &mut self.vals[k]
        } else {
            &mut self.other
        }
    }

    fn find(&mut self, n: u64) -> Option<&mut Item> {
        let mut i = 0;
        while i < self.vals.len() {
            if self.vals[i].n == n {
                return Some(&mut self.vals[i]);
            }
            i += 1;
        }
        if n == 0 {
            Some(&mut self.other)
        } else {
            None
        }
    }
}

fn say(n: u64) -> u64 {
    println!("said {n}");
    n
}

fn grow(item: &mut Item) -> u64 {
    item.n += 100;
    item.n
}

fn main() {
    let mut s = Store {
        vals: vec![Item { n: 1, name: "a".into() }, Item { n: 2, name: "b".into() }],
        other: Item { n: 9, name: "o".into() },
        log: Vec::new(),
    };
    let mut k = 0;
    let seen = grow(s.pick(k));
    let name = s.pick(k + 1).name.clone();
    let first = s.pick(k);
    first.name.push('!');
    let once = say(first.n);
    say(once + 1);
    k += 1;
    first.n += k as u64;
    s.log.push(seen);
    println!("{seen} {name} {k} {s:?}");
    while let Some(item) = s.find(k as u64 + 1) {
        item.name.push('w');
        k += 1;
    }
    println!("{k} {s:?}");
    for n in [0, 4, 77] {
        match s.find(n) {
            Some(item) => {
                item.name.push('+');
                if item.n > 50 {
                    continue;
                }
                let n = item.n;
                s.log.push(n);
            }
            None => s.log.push(1000),
        }
    }
    s.pick(7).n += 5;
    s.pick(say(1) as usize).n += say(2);
    let noted = s.pick(0);
    say(noted.n);
    noted.n += say(3);
    s.pick(0).name = String::from("z");
    println!("{} {}", s.find(77).is_some(), s.find(77).is_none());
    println!("{s:?}");
}
