// An extension trait implemented for every type, with methods that have type parameters.
trait Source {
    fn pull(&mut self) -> u8;
}

trait SourceExt: Source {
    fn one(&mut self) -> u8 {
        self.pull()
    }
    fn take_as<T: Copy>(&mut self, t: T) -> (T, u8) {
        (t, self.one())
    }
    fn count<P: Copy>(&mut self, n: u8, p: P) -> (P, u32) {
        let mut sum = 0;
        for _ in 0..n {
            sum += u32::from(self.pull());
        }
        (p, sum)
    }
}

impl<S: Source> SourceExt for S {}

struct Up {
    at: u8,
}

impl Source for Up {
    fn pull(&mut self) -> u8 {
        self.at += 1;
        self.at
    }
}

fn drain<S: Source>(s: &mut S) -> u32 {
    let a = s.take_as(1u32);
    a.0 + u32::from(a.1) + s.count(2, 'x').1 + u32::from(s.one())
}

fn main() {
    let mut u = Up { at: 0 };
    let a = u.take_as(true).1;
    let (c, n) = u.count(3, true);
    println!("{a} {c} {n} {}", drain(&mut u));
    println!("{} {}", u.one(), u.at);
}
