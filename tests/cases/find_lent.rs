// A search that answers a reference: the result outlives the loop that found it.
struct Info { name: String, n: u32 }

fn in_param(all: &[Info]) -> usize {
    let found = all.iter().find(|i| i.n > 1);
    found.map_or(0, |i| i.name.len())
}

fn lent(all: &[Info]) -> Option<&Info> {
    all.iter().find(|i| i.n > 1)
}

struct Fixed { name: &'static str, n: u32 }

static ALL: [Fixed; 2] = [Fixed { name: "two", n: 2 }, Fixed { name: "three", n: 3 }];

fn main() {
    let all = vec![Info { name: "a".into(), n: 1 }, Info { name: "bb".into(), n: 2 }];
    println!("{}", in_param(&all));
    println!("{}", lent(&all).map_or(0, |i| i.name.len()));
    let found = all.iter().find(|i| i.name == "bb");
    println!("{}", found.map_or(0, |i| i.name.len()));
    let fixed = ALL.iter().find(|i| i.name == "three");
    println!("{}", fixed.map_or("none", |i| i.name));
    let after = all.iter().filter(|i| i.n > 0).find(|i| i.n > 1);
    println!("{}", after.map_or(0, |i| i.name.len()));
    let numbered = all.iter().enumerate().find(|(_, i)| i.n > 1);
    println!("{}", numbered.map_or(0, |(k, i)| k + i.name.len()));
    let first = all.iter().filter(|i| i.n > 1).next();
    println!("{}", first.map_or(0, |i| i.name.len()));
    let fixed_after = ALL.iter().filter(|i| i.n > 2).find(|i| i.n > 0);
    println!("{}", fixed_after.map_or("none", |i| i.name));
}
