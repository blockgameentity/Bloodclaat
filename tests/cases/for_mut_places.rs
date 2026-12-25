struct Links {
    one: Vec<u32>,
    two: Vec<u32>,
    at: Option<Span>,
    other: Option<Span>,
}

#[derive(Debug, Clone, Copy)]
struct Span {
    offset: u64,
}

fn main() {
    let mut reads = vec![3u32, 1, 3];
    let mut writes = vec![2u32, 2];
    for v in [&mut reads, &mut writes] {
        v.sort_unstable();
        v.dedup();
    }
    println!("{reads:?} {writes:?}");

    let mut links = Links { one: Vec::new(), two: vec![9], at: Some(Span { offset: 1 }), other: None };
    for list in [&mut links.one, &mut links.two] {
        list.push(7);
        *list = list.iter().map(|x| x + 1).collect();
    }
    println!("{:?} {:?}", links.one, links.two);

    let (first, next) = (5u32, 6u32);
    let mut lo = Vec::new();
    let mut hi = Vec::new();
    let mut total = 0;
    for (slot, x) in [(&mut lo, first), (&mut hi, next)] {
        let x = x * 10;
        total += x;
        slot.push(x);
    }
    println!("{lo:?} {hi:?} {total}");

    let base = 100;
    for p in [&mut links.at, &mut links.other].into_iter().flatten() {
        p.offset += base;
    }
    println!("{:?} {:?}", links.at, links.other);

    let mut color = None;
    let mut depth = Some(Span { offset: 2 });
    for p in [&mut color, &mut depth].into_iter().flatten() {
        let p: &mut Span = p;
        p.offset += base;
    }
    println!("{color:?} {depth:?}");
}
