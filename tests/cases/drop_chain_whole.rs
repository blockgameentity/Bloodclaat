struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn list(from: u32) -> Vec<Noisy> {
    vec![Noisy(from), Noisy(from + 1), Noisy(from + 2)]
}

fn mapped() {
    let numbers: Vec<u32> = list(10).into_iter().map(|n| n.0).collect();
    println!("mapped {}", numbers.len());
}

fn passed() {
    let again: Vec<Noisy> = list(20).into_iter().map(|mut n| {
        n.0 += 5;
        n
    }).collect();
    println!("passed {}", again.len());
}

fn picked() {
    let odd: Vec<Noisy> = list(30).into_iter().filter_map(|n| if n.0 % 2 == 1 { Some(n) } else { None }).collect();
    println!("picked {}", odd.len());
    let big: Vec<Noisy> = list(70).into_iter().filter(|n| n.0 != 71).collect();
    println!("big {}", big.len());
    let none: Vec<Noisy> = list(80).into_iter().map(|n| n).filter(|n| n.0 > 100).collect();
    println!("none {}", none.len());
}

fn parted() {
    let (low, high): (Vec<Noisy>, Vec<Noisy>) = list(40).into_iter().partition(|n| n.0 < 41);
    println!("parted {} {}", low.len(), high.len());
}

fn each() {
    list(50).into_iter().for_each(|n| println!("each {}", n.0));
    println!("after each");
    list(60).into_iter().enumerate().for_each(|p| println!("at {} {}", p.0, p.1 .0));
    println!("after at");
}

fn main() {
    mapped();
    println!("-");
    passed();
    println!("-");
    picked();
    println!("-");
    parted();
    println!("-");
    each();
}
