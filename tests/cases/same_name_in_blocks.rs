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

fn main() {
    for i in 0..3 {
        println!("{}", pick(i));
    }
}
