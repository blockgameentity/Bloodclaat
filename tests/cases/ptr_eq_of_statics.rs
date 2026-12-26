// Statics told apart by where they are, reached through a table of references.
struct Module { name: &'static str, dlls: &'static [&'static str] }
static A: Module = Module { name: "a", dlls: &["k", "l"] };
static B: Module = Module { name: "b", dlls: &["k"] };
fn registry() -> &'static [&'static Module] { static R: [&Module; 2] = [&A, &B]; &R }
fn find(m: &Module) -> Vec<&'static str> { registry().iter().filter(|o| std::ptr::eq(**o, m)).map(|o| o.name).collect() }
fn main() { println!("{:?} {:?} {}", find(&A), find(registry()[1]), A.dlls.len()); }
