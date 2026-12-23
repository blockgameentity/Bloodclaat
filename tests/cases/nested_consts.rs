//! Unnamed constants of one function and of two methods of one name.
struct A;
struct B;
impl A {
    fn with(n: u32) -> u32 {
        const _: () = assert!(1 < 2);
        const _: () = assert!(2 < 3);
        const STEP: u32 = 1;
        n + STEP
    }
}
impl B {
    fn with(n: u32) -> u32 {
        const _: () = assert!(3 < 4);
        const STEP: u32 = 2;
        n + STEP
    }
}
pub fn run() -> String {
    format!("{} {}\n", A::with(1), B::with(1))
}
