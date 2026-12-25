//@ gap: an argument kept by a receiver that Blood cannot move out of its place
// An element of a list cannot be moved out and put back, so no copy stands in for it.
trait Keep<T> {
    fn keep(&mut self, value: T);
}

impl<T> Keep<T> for Vec<T> {
    fn keep(&mut self, value: T) {
        self.push(value);
    }
}

fn main() {
    let mut rows: Vec<Vec<u32>> = vec![Vec::new()];
    rows[0].keep(1);
    println!("{rows:?}");
}
