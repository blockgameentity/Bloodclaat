// A `&mut` in a local that is not `mut`, changed through a closure of edition 2018, which holds the local
// itself and not what it is of, as in hmac 0.12.
struct Core {
    sum: u32,
}

struct Mac {
    inside: Core,
    outside: Core,
}

fn pad(bytes: &[u8], mut each: impl FnMut(u32)) {
    for b in bytes {
        each(*b as u32);
    }
    each(0x80);
}

impl Mac {
    fn finish(&mut self, bytes: &[u8]) -> u32 {
        let inside = &mut self.inside;
        let outside = &mut self.outside;
        pad(bytes, |b| inside.sum = inside.sum.wrapping_mul(31) + b);
        let hash = inside.sum.to_le_bytes();
        pad(&hash, |b| {
            outside.sum = outside.sum.wrapping_mul(17) + b;
        });
        outside.sum
    }
}

fn main() {
    let mut m = Mac { inside: Core { sum: 1 }, outside: Core { sum: 2 } };
    println!("{}", m.finish(&[1, 2, 3]));
    println!("{} {}", m.inside.sum, m.outside.sum);
}
