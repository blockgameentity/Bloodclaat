enum Sub { On { n: u32 }, Off }
impl Sub {
    fn update(&mut self, by: u32) -> Result<(), String> {
        match self {
            Sub::On { n } => { if by > 100 { return Err("big".to_string()); } *n += by; }
            Sub::Off => {}
        }
        Ok(())
    }
}
enum Top { A { cmd: Sub, flag: bool }, B(String), C }
impl Top {
    fn update(&mut self, name: &str, by: u32) -> Result<(), String> {
        match self {
            Top::A { cmd, flag } if "a" == name => {
                *flag = true;
                Sub::update(cmd, by)?;
            }
            Top::B(s) if "b" == name => { s.push('x'); }
            s => { *s = Top::make(name)?; }
        }
        Ok(())
    }
    fn make(name: &str) -> Result<Top, String> {
        if name == "c" { Ok(Top::C) } else if name == "new" { Ok(Top::B("new".to_string())) } else { Err(format!("no {name}")) }
    }
    fn show(&self) {
        match self {
            Top::A { cmd: Sub::On { n }, flag } => println!("A {n} {flag}"),
            Top::A { flag, .. } => println!("A off {flag}"),
            Top::B(s) => println!("B {s}"),
            Top::C => println!("C"),
        }
    }
}
fn main() {
    let mut t = Top::A { cmd: Sub::On { n: 1 }, flag: false };
    println!("{:?}", t.update("a", 2)); t.show();
    println!("{:?}", t.update("a", 200)); t.show();
    println!("{:?}", t.update("z", 2)); t.show();
    println!("{:?}", t.update("new", 2)); t.show();
    println!("{:?}", t.update("b", 2)); t.show();
    println!("{:?}", t.update("c", 2)); t.show();
}
