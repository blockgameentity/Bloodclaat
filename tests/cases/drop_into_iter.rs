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

fn main() {
    println!("= {}", parse(args(10), 0));
    println!("= {}", parse(args(20), 1));
    println!("= {}", parse(Args(vec![Arg::Num(30), Arg::Held(Noisy(31)), Arg::Held(Noisy(32))]), 0));
}
