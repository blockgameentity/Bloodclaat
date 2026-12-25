// A generic function declared inside a method, as serde_json's `has_next_key`: rustdoc does not
// list it, so its parameters and their bounds are read off its own declaration.
trait Read {
    fn next(&mut self) -> u8;
}

struct Src(u8);

impl Read for Src {
    fn next(&mut self) -> u8 {
        self.0 += 1;
        self.0
    }
}

struct Access<R> {
    de: R,
    count: u32,
}

trait Walk {
    fn step(&mut self) -> bool;
}

impl<R: Read> Walk for Access<R> {
    fn step(&mut self) -> bool {
        fn has_next<'a, R: Read + 'a>(map: &mut Access<R>) -> bool {
            map.count += 1;
            map.de.next() < 4
        }
        has_next(self)
    }
}

fn main() {
    let mut a = Access { de: Src(0), count: 0 };
    while a.step() {
        println!("more {}", a.count);
    }
    println!("done after {} at {}", a.count, a.de.0);
}
