//! A closure that runs once gives what it captured away in a variant or a field.

#[derive(Debug)]
struct Refused {
    code: u32,
    name: String,
}

fn run<T>(f: impl FnOnce() -> Result<T, Refused>) -> Result<T, Refused> {
    f()
}

fn main() {
    let name = "north".to_string();
    println!("{:?}", run(move || if name.len() > 9 { Ok(name) } else { Err(Refused { code: 1, name }) }));
    let list = vec![1, 2];
    println!("{:?}", run(|| if list.len() > 1 { Ok(list) } else { Ok(vec![]) }));
    let name = Some("x".to_string());
    println!("{:?}", run(|| if let Some(name) = name { Ok(name) } else { Err(Refused { code: 2, name: "none".to_string() }) }));
}
