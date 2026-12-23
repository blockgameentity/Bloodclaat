trait Bits {
    fn bits(&self) -> u32;
}

#[derive(Clone)]
struct One(u32);

impl Bits for One {
    fn bits(&self) -> u32 {
        self.0
    }
}

struct Flag<B> {
    value: B,
}

impl<B: Bits> Flag<B> {
    fn value(&self) -> &B {
        &self.value
    }
}

fn sum<B: Bits>(flags: &[Flag<B>]) -> u32 {
    let mut total = 0;
    let mut i = 0;
    while let Some(flag) = flags.get(i) {
        total += flag.value().bits() + Bits::bits(flag.value());
        i += 1;
    }
    total
}

pub fn run() -> String {
    format!("{}", sum(&[Flag { value: One(2) }, Flag { value: One(5) }]))
}
