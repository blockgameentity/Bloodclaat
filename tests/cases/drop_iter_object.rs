struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn noisy() -> Vec<Noisy> {
    vec![Noisy(1), Noisy(2), Noisy(3), Noisy(4), Noisy(5)]
}

fn partly() {
    let v = noisy();
    let mut it = v.into_iter().map(|x| {
        println!("map {}", x.0);
        x.0 * 10
    });
    println!("first {:?}", it.next());
    println!("end of partly");
}

fn first_of(mut x: impl Iterator<Item = u32>) {
    println!("got {:?}", x.next());
    println!("end of first_of");
}

fn borrowed() {
    let v = noisy();
    let mut it = v.iter().map(|x| {
        println!("see {}", x.0);
        x.0
    });
    println!("first {:?}", it.next());
    println!("end of borrowed");
}

fn main() {
    partly();
    println!("--");
    first_of(noisy().into_iter().map(|x| {
        println!("map {}", x.0);
        x.0
    }));
    println!("--");
    borrowed();
}
