#[derive(Clone, Copy)]
struct Class(u32);

impl Class {
    fn label(&self) -> &'static str {
        if self.0 > 0 { "some" } else { "zero" }
    }
}

fn name_of(n: u32) -> String {
    format!("number {n}")
}

fn line(class: Option<Class>, n: u32) -> String {
    format!("{:<8}|{}", class.map_or_else(|| name_of(n), |c| c.label().to_owned()), n)
}

fn main() {
    println!("{}", line(Some(Class(1)), 3));
    println!("{}", line(Some(Class(0)), 4));
    println!("{}", line(None, 5));
}
