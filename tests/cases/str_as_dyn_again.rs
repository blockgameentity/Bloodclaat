// A `str` of a `String` turned into `dyn` on each turn of a loop, which the `String` outlives.

trait Value {
    fn len(&self) -> usize;
}

impl<T: Value + ?Sized> Value for &T {
    fn len(&self) -> usize {
        (**self).len()
    }
}

impl Value for str {
    fn len(&self) -> usize {
        str::len(self)
    }
}

pub fn run() -> String {
    let name = String::from("mix");
    let mut total = 0;
    for _ in 0..2 {
        let value: &dyn Value = &name.as_str();
        total += value.len();
        let values: [Option<&dyn Value>; 1] = [Some(&name.as_str())];
        total += values[0].unwrap().len();
    }
    format!("{total} {name}")
}
