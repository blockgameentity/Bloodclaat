// `if let a @ V(_) = f() { return a }`, as miniz_oxide's Action::End out of read_byte: Blood's `is`
// tests a pattern and binds no name beside it.
#[derive(Debug)]
enum Step {
    None,
    End(u32),
}

fn read(n: u32, mut seen: impl FnMut(u32) -> Step) -> Step {
    if n > 3 { Step::End(n) } else { seen(n) }
}

fn run(n: u32) -> Step {
    let mut byte = 0;
    for k in n..n + 3 {
        if let a @ Step::End(_) = read(k, |b| { byte = b; Step::None }) {
            return a;
        }
    }
    println!("{byte}");
    Step::None
}

fn main() {
    println!("{:?} {:?}", run(0), run(2));
}
