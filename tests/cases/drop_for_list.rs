struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn list(from: u32) -> Vec<Noisy> {
    vec![Noisy(from), Noisy(from + 1), Noisy(from + 2)]
}

fn keep(n: Noisy, into: &mut Vec<Noisy>) {
    into.push(n);
}

fn main() {
    let held = list(10);
    for n in held {
        println!("item {}", n.0);
    }
    println!("-");
    for _ in list(20) {
        println!("turn");
    }
    println!("-");
    for n in [Noisy(30), Noisy(31)] {
        if n.0 == 30 {
            continue;
        }
        println!("item {}", n.0);
    }
    println!("-");
    let mut kept = Vec::new();
    for n in list(40) {
        if n.0 % 2 == 0 {
            keep(n, &mut kept);
        }
        let mut k = 0;
        loop {
            k += 1;
            if k > 1 {
                break;
            }
        }
    }
    println!("kept {}", kept.len());
}
