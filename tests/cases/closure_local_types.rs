fn sizes(n: u32) -> u32 {
    struct Part {
        at: u32,
    }
    let outer = Part { at: n };
    let first = |m: u32| {
        struct Part {
            from: u32,
            to: u32,
        }
        impl Part {
            fn span(&self) -> u32 {
                self.to - self.from
            }
        }
        let p = Part { from: m, to: m * 3 };
        p.span()
    };
    let second = |m: u32| {
        struct Part {
            name: &'static str,
        }
        let p = Part { name: "abc" };
        p.name.len() as u32 + m
    };
    outer.at + first(n) + second(n)
}

fn main() {
    println!("{}", sizes(4));
    println!("{}", sizes(10));
}
