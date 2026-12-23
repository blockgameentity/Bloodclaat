struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

enum Arg {
    Num(u32),
    Held(Noisy),
}

struct Args(Vec<Arg>);

struct ArgIter(Vec<Arg>);

impl Iterator for ArgIter {
    type Item = Arg;
    fn next(&mut self) -> Option<Arg> {
        if self.0.is_empty() { None } else { Some(self.0.remove(0)) }
    }
}

impl Drop for ArgIter {
    fn drop(&mut self) {
        println!("iterator ends");
        for _ in self {}
    }
}

impl IntoIterator for Args {
    type Item = Arg;
    type IntoIter = ArgIter;
    fn into_iter(self) -> ArgIter {
        let Args(held) = self;
        ArgIter(held)
    }
}

fn parse(args: Args, opcode: u32) -> u32 {
    let mut it = args.into_iter();
    match opcode {
        0 => {
            if let (Some(Arg::Num(n)), Some(Arg::Num(m))) = (it.next(), it.next()) {
                println!("got {} {}", n, m);
                n + m
            } else {
                println!("bad");
                0
            }
        }
        _ => {
            println!("unknown");
            1
        }
    }
}

fn args(base: u32) -> Args {
    Args(vec![Arg::Num(base), Arg::Num(base + 1), Arg::Held(Noisy(base + 2))])
}

// A generic iterator whose `into_iter` keeps only through a chain of generic calls.
struct Bag<T>(Vec<T>);

struct BagIter<T> {
    data: Bag<T>,
}

impl<T> Iterator for BagIter<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        self.data.0.pop()
    }
}

fn first<T>(x: T) -> T {
    x
}

fn second<T>(x: T) -> T {
    first(x)
}

fn third<T>(x: T) -> T {
    second(x)
}

impl<T> IntoIterator for Bag<T> {
    type Item = T;
    type IntoIter = BagIter<T>;
    fn into_iter(self) -> BagIter<T> {
        BagIter { data: third(self) }
    }
}

fn main() {
    println!("= {}", parse(args(10), 0));
    println!("= {}", parse(args(20), 1));
    println!("= {}", parse(Args(vec![Arg::Num(30), Arg::Held(Noisy(31)), Arg::Held(Noisy(32))]), 0));
    let mut it = Bag(vec![Noisy(41), Noisy(42)]).into_iter();
    let top = it.next();
    println!("taken {}", top.is_some());
}
