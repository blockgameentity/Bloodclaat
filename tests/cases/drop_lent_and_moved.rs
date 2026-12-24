
struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}




fn moved() {
    let mut from = vec![Noisy(3), Noisy(4)];
    let mut to = vec![Noisy(5)];
    to.extend(from.drain(..));
    to.extend(Some(Noisy(6)));
    to.extend(vec![Noisy(7)].into_iter());
    println!("moved {} {}", to.len(), from.len());
}

fn main() {
    moved();
}
