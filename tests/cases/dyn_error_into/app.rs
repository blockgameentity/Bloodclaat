use std::error::Error;

fn built() -> Result<u16, base::Error> {
    Err(base::builder("no url"))
}

fn run(n: u16) -> Result<(), Box<dyn Error>> {
    if n == 0 {
        built()?;
    }
    Err(Box::new(base::status(n)))
}

fn main() {
    for n in [0, 404] {
        if let Err(e) = run(n) {
            println!("{e} {}", e.source().is_some());
            println!("{e:?}");
        }
    }
}
