struct Mapped<F> {
    make: F,
}

fn mapped<F: Fn(String) -> Box<str>>(make: F) -> Mapped<F> {
    Mapped { make }
}

trait Factory {
    fn made() -> Mapped<fn(String) -> Box<str>>;
}

impl Factory for Box<str> {
    fn made() -> Mapped<fn(String) -> Box<str>> {
        mapped(String::into_boxed_str)
    }
}

fn main() {
    let m = <Box<str> as Factory>::made();
    println!("{}", (m.make)("b".to_string()));
}
