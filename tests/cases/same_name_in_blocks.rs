trait Name {
    fn name(&self) -> String;
}

fn pick(which: u32) -> String {
    match which {
        0 => {
            struct Visitor;
            impl Name for Visitor {
                fn name(&self) -> String {
                    "first".to_string()
                }
            }
            Visitor.name()
        }
        1 => {
            struct Visitor {
                at: u32,
            }
            impl Name for Visitor {
                fn name(&self) -> String {
                    format!("second {}", self.at)
                }
            }
            Visitor { at: 1 }.name()
        }
        _ => {
            struct Visitor(u32);
            impl Name for Visitor {
                fn name(&self) -> String {
                    format!("third {}", self.0)
                }
            }
            Visitor(which).name()
        }
    }
}

trait Lent<'a> {
    fn lent(&self, s: &'a str) -> String;
}

struct Outer;

// As serde's derive writes it: in a `const _`, under a trait with a lifetime.
const _: () = {
    impl<'a> Lent<'a> for Outer {
        fn lent(&self, s: &'a str) -> String {
            let one = {
                struct Field;
                impl<'b> Lent<'b> for Field {
                    fn lent(&self, s: &'b str) -> String {
                        format!("one {s}")
                    }
                }
                Field.lent(s)
            };
            let two = {
                struct Field(u32);
                impl<'b> Lent<'b> for Field {
                    fn lent(&self, s: &'b str) -> String {
                        format!("two {} {s}", self.0)
                    }
                }
                Field(2).lent(s)
            };
            one + &two
        }
    }
};

fn main() {
    for i in 0..3 {
        println!("{}", pick(i));
    }
    for s in ["a", "b"] {
        println!("{}", Outer.lent(s));
    }
}
