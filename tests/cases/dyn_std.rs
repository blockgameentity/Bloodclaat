// Primitive and standard values seen as `dyn` of a trait of the program.
trait Value {
    fn show(&self) -> String;
    fn weight(&self) -> u64 {
        1
    }
}

impl Value for u64 {
    fn show(&self) -> String {
        format!("u64 {}", self)
    }
    fn weight(&self) -> u64 {
        *self
    }
}

macro_rules! plain {
    ($($t:ty),*) => {
        $(impl Value for $t {
            fn show(&self) -> String {
                format!("{} {}", stringify!($t), self)
            }
        })*
    };
}

plain!(u32, u8, bool, i32);

impl Value for str {
    fn show(&self) -> String {
        format!("str {}", self)
    }
    fn weight(&self) -> u64 {
        self.len() as u64
    }
}

impl<'a, T: Value + ?Sized> Value for &'a T {
    fn weight(&self) -> u64 {
        (**self).weight()
    }
    fn show(&self) -> String {
        (**self).show()
    }
}

struct Named {
    name: String,
}

impl Value for Named {
    fn show(&self) -> String {
        format!("named {}", self.name)
    }
}

fn record(values: &[&dyn Value]) {
    for v in values {
        println!("{} ({})", v.show(), v.weight());
    }
}

fn main() {
    let n = Named { name: "n".to_string() };
    let word = "word";
    let small = 9u8;
    let big = 40u64;
    record(&[&big, &7u32, &small, &true, &-3i32, &word, &n]);
    let again: &dyn Value = &n;
    println!("{}", again.show());
    let one: &dyn Value = &2u64;
    println!("{}", one.weight());
}
