// `const SINGLETON: &'static Set` of a trait, which each block says for its own type and generic functions read, as
// icu_properties' `BinaryProperty`.
#[derive(Debug)]
struct Set {
    name: &'static str,
    from: u32,
    to: u32,
    mark: Option<Box<u8>>,
}

impl Set {
    fn has(&self, one: u32) -> bool {
        self.from <= one && one < self.to
    }
}

trait Property {
    const NAME: &'static str;
    const SINGLETON: &'static Set;
}

struct Odd;
struct Small;

impl Property for Odd {
    const NAME: &'static str = "Odd";
    const SINGLETON: &'static Set = &Set { name: "odd", from: 1, to: 9, mark: None };
}

struct Baked;

impl Baked {
    const FIRST: &'static Set = &Set { name: "first", from: 1, to: 2, mark: None };
}

impl Property for Small {
    const NAME: &'static str = "Small";
    const SINGLETON: &'static Set = Baked::FIRST;
}

fn has<P: Property>(one: u32) -> bool {
    P::SINGLETON.has(one)
}

fn name<P: Property>() -> &'static str {
    if P::SINGLETON.mark.is_some() { P::NAME } else { P::SINGLETON.name }
}

fn both<P: Property, Q: Property>(one: u32) -> bool {
    has::<P>(one) && has::<Q>(one)
}

fn main() {
    println!("{} {}", Odd::NAME, Small::NAME);
    println!("{} {}", has::<Odd>(3), has::<Small>(3));
    println!("{} {}", name::<Odd>(), name::<Small>());
    println!("{} {}", both::<Odd, Small>(1), both::<Odd, Small>(4));
    println!("{:?} {}", <Odd as Property>::SINGLETON, Small::SINGLETON.to);
}
