// A function whose parameter converts, handed by name to map with a narrower value.
struct Hour;

impl Hour {
    fn check(n: impl Into<i64>) -> Result<i8, String> {
        let n = n.into();
        if n < 24 { Ok(n as i8) } else { Err(format!("hour {n} is out of range")) }
    }
}

fn double(n: impl Into<i64>) -> i64 {
    n.into() * 2
}

struct Clock {
    hour: Option<i8>,
}

impl Clock {
    fn set(&mut self, hour: Option<i8>) -> Result<(), String> {
        self.hour = hour.map(Hour::check).transpose()?;
        Ok(())
    }
}

fn run() -> String {
    let mut clock = Clock { hour: None };
    let first = clock.set(Some(5));
    let shown = format!("{:?} {:?}", first, clock.hour);
    let second = clock.set(Some(30));
    let small: Option<i16> = Some(-300);
    format!("{shown}; {:?} {:?}; {:?}", second, clock.hour, small.map(double))
}

fn main() {
    println!("{}", run());
}
