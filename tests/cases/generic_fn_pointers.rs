//! Function items and closures given to the `fn` pointer parameters of generic functions.

fn apply<T: Clone>(x: T, f: fn(T) -> T) -> T {
    f(f(x))
}

fn twice(x: u32) -> u32 {
    x * 2
}

struct P;
impl P {
    fn call<T>(&self, function: fn(u32) -> T) -> T {
        function(7)
    }
}

fn show(x: u32) -> String {
    x.to_string()
}

pub fn run() -> String {
    let p = P;
    format!("{} {} {}", apply(3u32, twice), apply(4u32, |v| v + 1), p.call(show))
}
