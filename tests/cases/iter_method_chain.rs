// A method that answers a chain is written where it is called: its closures are expressions of its
// own body, which here is longer than the body that hands the chain on.
struct Numbers {
    v: Vec<u32>,
}

impl Numbers {
    fn raised(&self) -> impl Iterator<Item = u32> + '_ {
        self.v.iter().map(|x| x + 1).map(|x| x + 2).map(|x| x + 3).map(|x| x + 4).map(|x| x + 5)
    }
}

fn first_two(mut it: impl Iterator<Item = u32>) -> (Option<u32>, Option<u32>) {
    (it.next(), it.next())
}

fn hand_on(n: &Numbers) -> (Option<u32>, Option<u32>) {
    first_two(n.raised())
}

fn main() {
    println!("{:?}", hand_on(&Numbers { v: vec![1, 2, 3] }));
}
