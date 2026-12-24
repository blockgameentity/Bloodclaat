struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn noisy() -> Vec<Noisy> {
    vec![Noisy(1), Noisy(2), Noisy(3), Noisy(4)]
}

fn drained() {
    let mut due = noisy();
    let (odd, even): (Vec<_>, Vec<_>) = due.drain(..).partition(|x| x.0 % 2 == 1);
    println!("drained {} {} {}", odd.len(), even.len(), due.len());
}

fn counted() {
    let made: Vec<Noisy> = (0..4u32).filter_map(|i| if i % 2 == 0 { Some(Noisy(i)) } else { None }).collect();
    println!("counted {}", made.len());
}

fn borrowed() {
    let keys = vec![10u32, 11];
    let made: Vec<Noisy> = keys.iter().map(|&k| Noisy(k)).collect();
    println!("borrowed {} {}", made.len(), keys.len());
}

fn main() {
    drained();
    println!("--");
    counted();
    println!("--");
    borrowed();
}
