// `take` and `replace` of an `Option` that holds a reference to a struct.
struct Cache {
    name: String,
}

struct Held<'a> {
    cache: Option<&'a Cache>,
    left: u32,
}

impl<'a> Held<'a> {
    fn reset(&mut self) -> usize {
        if let Some(c) = self.cache.take() {
            self.left += 1;
            c.name.len()
        } else {
            0
        }
    }
    fn swap(&mut self, to: &'a Cache) -> Option<&'a Cache> {
        self.cache.replace(to)
    }
}

fn main() {
    let a = Cache { name: "first".to_string() };
    let b = Cache { name: "second one".to_string() };
    let mut h = Held { cache: Some(&a), left: 0 };
    println!("{:?}", h.swap(&b).map(|c| c.name.clone()));
    println!("{} {} {} {}", h.reset(), h.reset(), h.left, h.cache.is_none());
    println!("{:?}", h.swap(&a).is_none());
    println!("{}", h.reset());
}
