struct P { n: u32 }
static A: P = P { n: 1 };

fn pick(k: u32, ps: &[P]) -> u32 {
    let s;
    let mut r;
    let c;
    let raw;
    if k == 0 {
        s = "zero";
        r = &A;
        c = 'a';
        raw = std::ptr::null::<u8>();
    } else {
        s = "other";
        r = &ps[0];
        c = 'b';
        raw = std::ptr::null();
    }
    if k == 2 {
        r = &ps[1];
    }
    println!("{s} {c} {}", raw.is_null());
    r.n
}

fn main() {
    let v = vec![P { n: 5 }, P { n: 6 }];
    for k in 0..3 {
        println!("{}", pick(k, &v));
    }
    let o: Option<&str> = None;
    println!("[{}]", o.unwrap_or_default());
    let l: Option<&[u8]> = None;
    println!("{:?}", l.unwrap_or_default());
}
