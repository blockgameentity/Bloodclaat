//! Names that Blood reserves, inside the longer names made from them; a comment inside a format
//! argument; and two traits that give one type a constant of one name.
trait Zeroed {
    const ZERO: Self;
}

trait Neutral {
    const ZERO: Self;
}

struct Count(u32);

impl Zeroed for Count {
    const ZERO: Count = Count(0);
}

impl Neutral for Count {
    const ZERO: Count = Count(1);
}

struct Items(Vec<u32>);

impl Items {
    fn all(&self, limit: u32) -> bool {
        self.0.iter().all(|x| *x < limit)
    }

    fn view(&self, by: u32) -> u32 {
        self.0.iter().map(|x| x * by).sum()
    }
}

fn main() {
    let items = Items(vec![1, 2, 3]);
    println!("{} {}", items.all(4), items.view(2));
    println!(
        "note: {}",
        if items.all(1) {
            // Only when nothing is left.
            " (empty)"
        } else {
            ""
        }
    );
    println!("{} {}", <Count as Zeroed>::ZERO.0, <Count as Neutral>::ZERO.0);
}
