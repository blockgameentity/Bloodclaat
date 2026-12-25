//! Generic functions of the program that are never given a type. They call a generic trait method on
//! their parameter, which Blood cannot say as it stands. The one that another calls is left, a gap
//! naming that caller; the one that nothing calls is in no total, and named on a line of its own.
//@ gap: 1 own generic items nothing in the program uses
//@ gap: only named by

trait Source {
    fn read<T: Into<u64>>(&self, more: T) -> u64;
}

fn nobody_calls<S: Source>(from: &S) -> u64 {
    called(from)
}

fn called<S: Source>(from: &S) -> u64 {
    from.read(1u32)
}

fn main() {
    println!("4");
}
