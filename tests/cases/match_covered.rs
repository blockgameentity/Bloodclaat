#[derive(Debug)]
struct Inner(u32);

enum Fault {
    Missing(Inner),
    Other(u32),
}

fn make(n: u32) -> Result<u32, Fault> {
    match n {
        0 => Ok(5),
        1 => Err(Fault::Missing(Inner(n))),
        _ => Err(Fault::Other(n)),
    }
}

#[allow(unreachable_patterns)]
fn read(n: u32) -> u32 {
    match make(n) {
        Ok(v) => v,
        Err(Fault::Missing(i)) => i.0 + 100,
        Err(Fault::Other(e)) => e + 200,
        Err(_) => unimplemented!(),
    }
}

fn main() {
    println!("{} {} {}", read(0), read(1), read(2));
}
