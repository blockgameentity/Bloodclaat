// Structs declared inside methods of `impl` blocks, two of them by the same name, with methods.
use std::fmt;

struct V(u32);
struct W(u32);

impl fmt::Display for V {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        struct Twice<'a> {
            tag: &'a str,
            n: u32,
        }
        impl<'a> Twice<'a> {
            fn text(&self) -> String {
                format!("{}{}{}{}", self.tag, self.n, self.tag, self.n)
            }
        }
        let t = Twice { tag: "#", n: self.0 };
        f.write_str(&t.text())
    }
}

impl fmt::Display for W {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        struct Twice {
            n: u32,
        }
        impl Twice {
            fn doubled(&self) -> u32 {
                self.n * 2
            }
        }
        let t = Twice { n: self.0 };
        write!(f, "{}", t.doubled())
    }
}

fn main() {
    println!("{} {}", V(4), W(5));
}
