// A `&dyn Fn` in a struct's field: a function, a closure that captures nothing and one that does.
struct Kept<'a> {
    name: &'a str,
    f: &'a dyn Fn(u32) -> u32,
}

impl Kept<'_> {
    fn twice(&self, n: u32) -> String {
        format!("{} {}", self.name, (self.f)((self.f)(n)))
    }

    fn handed_on(&self, n: u32) -> u32 {
        apply(self.f, n)
    }
}

fn apply(f: &dyn Fn(u32) -> u32, n: u32) -> u32 {
    f(n) + 1
}

fn triple(n: u32) -> u32 {
    n * 3
}

fn scaled(by: u32, names: &[String]) -> String {
    Kept { name: "scaled", f: &|n| n * by + names.len() as u32 }.twice(3)
}

fn main() {
    let kept = Kept { name: "triple", f: &triple };
    println!("{} {}", kept.twice(2), kept.handed_on(5));
    println!("{}", Kept { name: "plus", f: &|n| n + 1 }.twice(2));
    println!("{}", scaled(5, &["q".to_string(), "r".to_string()]));
}
