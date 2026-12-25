enum Inner {
    ZeroOne(Option<String>),
    Many(Vec<String>),
}

struct Iter(Inner);

impl Iter {
    fn next(&mut self) -> Option<String> {
        match &mut self.0 {
            Inner::ZeroOne(option) => option.take(),
            Inner::Many(rest) => rest.pop(),
        }
    }
}

fn main() {
    let mut one = Iter(Inner::ZeroOne(Some(String::from("z"))));
    println!("{:?} {:?}", one.next(), one.next());
    let mut many = Iter(Inner::Many(vec![String::from("a"), String::from("b")]));
    println!("{:?} {:?} {:?}", many.next(), many.next(), many.next());
}
