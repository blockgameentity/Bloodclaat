// A method that takes `&mut self` and keeps an argument that may hold a view (winnow's Accumulate).
trait Accumulate<T>: Sized {
    fn initial() -> Self;
    fn accumulate(&mut self, acc: T);
}

impl<T> Accumulate<T> for Vec<T> {
    fn initial() -> Self {
        Vec::new()
    }
    fn accumulate(&mut self, acc: T) {
        self.push(acc);
    }
}

impl<'i> Accumulate<&'i str> for usize {
    fn initial() -> Self {
        0
    }
    fn accumulate(&mut self, _acc: &'i str) {
        *self += 1;
    }
}

impl<'i> Accumulate<&'i str> for String {
    fn initial() -> Self {
        String::new()
    }
    fn accumulate(&mut self, acc: &'i str) {
        if acc.is_empty() {
            return;
        }
        self.push_str(acc);
    }
}

fn words<'a, C: Accumulate<&'a str>>(text: &'a str) -> C {
    let mut acc = C::initial();
    for word in text.split(' ') {
        acc.accumulate(word);
    }
    acc
}

fn into<'a, C: Accumulate<&'a str>>(acc: &mut C, word: &'a str) {
    acc.accumulate(word);
}

struct Bag {
    held: Vec<usize>,
}

fn fill(held: &mut Vec<usize>) {
    held.accumulate(held.len());
    held.accumulate(held.len());
}

fn main() {
    let text = String::from("to be  or not");
    let list: Vec<&str> = words(&text);
    let count: usize = words(&text);
    let joined: String = words(&text);
    println!("{list:?} {count} {joined}");

    let mut own: Vec<&str> = Vec::new();
    into(&mut own, "to");
    into(&mut own, "x");
    println!("{own:?}");

    let mut bag = Bag { held: Vec::new() };
    bag.held.accumulate(7);
    fill(&mut bag.held);
    println!("{:?}", bag.held);

    let mut long: Vec<usize> = Accumulate::initial();
    for i in 0..1_000_000 {
        long.accumulate(i);
    }
    println!("{}", long.iter().sum::<usize>());
}
