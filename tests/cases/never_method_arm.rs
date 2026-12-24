struct Failure(i32);

impl Failure {
    fn exit(&self) -> ! {
        println!("exit");
        std::process::exit(self.0)
    }
}

fn die(why: &str) -> ! {
    println!("{why}");
    std::process::exit(0)
}

fn read(n: u32) -> u32 {
    let r: Result<u32, Failure> = if n < 10 { Ok(n) } else { Err(Failure(0)) };
    match r {
        Ok(v) => v,
        Err(e) => e.exit(),
    }
}

fn main() {
    println!("{}", read(3));
    let n: u32 = if read(4) == 4 { 4 } else { die("never") };
    println!("{n} {}", read(11));
}
