struct C { n: u32 }

fn look(a: Option<&mut String>, b: Option<&mut C>, n: Option<&mut u32>) -> u32 {
    let mut total = 0;
    if a.is_some() {
        total += 1;
    }
    if let Some(c) = b {
        total += c.n;
    }
    if let Some(k) = n {
        total += *k;
    }
    total
}

fn main() {
    let mut s = String::from("a");
    let mut c = C { n: 2 };
    let mut k = 3;
    println!("{}", look(Some(&mut s), Some(&mut c), Some(&mut k)));
    println!("{}", look(None, None, None));
}
