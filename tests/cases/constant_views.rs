const PAIRS: [(&str, &[u8]); 2] = [("a", b"\x01\x02"), ("b", &[3, 4, 5])];
const NESTED: &[&[u32]] = &[&[1, 2], &[3]];

struct Row {
    name: &'static str,
    bytes: &'static [u8],
}

const ROWS: [Row; 2] = [Row { name: "x", bytes: b"xy" }, Row { name: "z", bytes: &[] }];

const VQ: [&[[i8; 2]]; 2] = [&[[1, 2], [3, 4]], &[[5, 6]]];
const ICDF: [&[u8]; 2] = [&[9, 8], &[7]];

fn total(b: &[u8]) -> u32 {
    b.iter().map(|&x| x as u32).sum()
}


fn main() {
    for k in 0..2 {
        let p = ICDF[k];
        let row = &VQ[k][0];
        let q = VQ[k];
        println!("{} {} {} {}", total(p), p[0], row[1], q.len());
    }
    for e in PAIRS {
        println!("{} {}", e.0, total(e.1));
    }
    for (n, b) in PAIRS.iter() {
        println!("{} {}", n, b.len());
    }
    let v: &[u8] = PAIRS[0].1;
    println!("{} {}", v[1], total(PAIRS[1].1));
    for r in NESTED {
        let s: u32 = r.iter().sum();
        println!("{s}");
    }
    for r in &ROWS {
        println!("{} {} {}", r.name, r.bytes.len(), total(r.bytes));
    }
}
