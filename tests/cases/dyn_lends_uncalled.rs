// A trait with a method that lends what may change, as sqlx's `DatabaseError::as_error_mut`: the
// enum is written, so what holds one converts to `dyn Error`, and no call here reaches that method.
use std::error::Error;
use std::fmt;

trait Database: Error + Send + Sync {
    fn code(&self) -> u32;
    fn counter(&mut self) -> &mut u32;
}

#[derive(Debug)]
struct Postgres(u32);

impl fmt::Display for Postgres {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "postgres said {}", self.0)
    }
}

impl Error for Postgres {}

impl Database for Postgres {
    fn code(&self) -> u32 {
        self.0
    }
    fn counter(&mut self) -> &mut u32 {
        &mut self.0
    }
}

#[derive(Debug)]
enum Failure {
    Database(Box<dyn Database>),
    Closed,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Failure::Database(e) => write!(f, "database: {e}"),
            Failure::Closed => f.write_str("closed"),
        }
    }
}

impl Error for Failure {}

fn run(code: u32) -> Result<(), Box<dyn Error>> {
    if code == 0 {
        return Err(Box::new(Failure::Closed));
    }
    Err(Box::new(Failure::Database(Box::new(Postgres(code)))))
}

fn main() {
    for code in [0, 7] {
        if let Err(e) = run(code) {
            println!("{e}");
        }
    }
    let d: Box<dyn Database> = Box::new(Postgres(9));
    println!("{}", d.code());
}
