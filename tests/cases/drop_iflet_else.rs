struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

enum Arg {
    Num(u32),
    Held(Noisy),
}

fn held(n: u32) -> Arg {
    Arg::Held(Noisy(n))
}

fn num(n: u32) -> Arg {
    Arg::Num(n)
}

fn one(n: u32) {
    let Arg::Num(v) = held(n) else {
        println!("else {}", n);
        return;
    };
    println!("num {}", v);
}

fn main() {
    if let Arg::Num(n) = held(1) {
        println!("num {}", n);
    } else {
        println!("else");
    }
    println!("-");
    if let Arg::Num(n) = num(2) {
        println!("num {}", n);
    } else {
        println!("else");
    }
    println!("-");
    if let (Arg::Num(n), Arg::Num(m)) = (held(3), held(4)) {
        println!("nums {} {}", n, m);
    } else {
        println!("else");
    }
    println!("-");
    if let (Arg::Num(n), _) = (num(5), held(6)) {
        println!("num {}", n);
    } else {
        println!("else");
    }
    println!("-");
    if let Arg::Num(n) = held(7) {
        println!("num {}", n);
    } else if let Arg::Num(m) = held(8) {
        println!("num {}", m);
    } else {
        println!("neither");
    }
    println!("-");
    one(9);
    let _ = held(10);
    println!("after");
}
