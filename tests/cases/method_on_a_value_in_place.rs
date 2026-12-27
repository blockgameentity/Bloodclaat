// A `&mut self` method called on a value that is made where it is called.
struct Rng(u8);

impl Rng {
    fn fill(&mut self, bytes: &mut [u8]) {
        for b in bytes {
            self.0 = self.0.wrapping_mul(5).wrapping_add(1);
            *b = self.0;
        }
    }

    fn next(&mut self) -> u8 {
        self.0 += 1;
        self.0
    }
}

struct Named {
    rng: Rng,
    name: String,
}

fn made(seed: u8) -> Rng {
    Rng(seed + 1)
}

fn main() {
    let mut b = [0u8; 4];
    Rng(5).fill(&mut b);
    println!("{b:?}");
    made(7).fill(&mut b[1..]);
    println!("{b:?} {} {}", Rng(1).next(), made(2).next() + Rng(9).next());
    let n = Named { rng: Rng(3), name: "a".to_string() }.rng.next();
    println!("{n} {}", Named { rng: Rng(3), name: "b".to_string() }.name);
    if Rng(41).next() == 42 {
        println!("yes");
    }
}
