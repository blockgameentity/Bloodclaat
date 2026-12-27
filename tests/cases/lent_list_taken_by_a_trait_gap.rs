// `list.get(a..b).or_gigo(&[])`: an `Option<&[T]>` that a trait's method takes by value, as zerotrie's
// `debug_unwrap_or`. Blood moves no value that lends a list.
//@ gap: a lent list inside what a trait's method takes
trait OrGigo<T> {
    fn or_gigo(self, gigo: T) -> T;
}

impl<T> OrGigo<T> for Option<T> {
    fn or_gigo(self, gigo: T) -> T {
        match self {
            Some(x) => x,
            None => gigo,
        }
    }
}

fn main() {
    let all = [1u8, 2, 3];
    println!("{:?} {:?}", all.get(1..3).or_gigo(&[]), all.get(2..9).or_gigo(&[]));
    println!("{}", Some(4u8).or_gigo(5) + None.or_gigo(1));
}
