pub struct Name(pub u32);

pub fn run() -> String {
    let name = Name(base::Thing(3).0);
    format!("{}", name.0)
}
