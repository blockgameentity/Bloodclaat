// A logger behind a `static mut` of a `&'static dyn`, used through a crate that passes the logging crate on: nothing
// is written before one is set, every line after.
use spans::logs;

struct Lines {
    prefix: String,
}

impl logs::Log for Lines {
    fn enabled(&self, metadata: &logs::Metadata) -> bool {
        metadata.level() <= logs::Level::Warn
    }
    fn log(&self, metadata: &logs::Metadata, text: &str) {
        println!("{}{:?} {}: {}", self.prefix, metadata.level(), metadata.target(), text);
    }
}

fn work(n: u32) -> u32 {
    if n > 2 {
        spans::event!(warn, "more than two");
    }
    spans::event!(info, "worked");
    n + 1
}

fn main() {
    println!("{}", work(3));
    logs::set_max_level(3);
    println!("{}", work(4));
    println!("{:?}", logs::set_boxed_logger(Box::new(Lines { prefix: "> ".to_string() })));
    println!("{}", work(5));
    static LATE: Quiet = Quiet;
    println!("{:?}", logs::set_logger(&LATE));
    logs::set_max_level(1);
    println!("{}", work(6));
    spans::event!(error, "last");
}

struct Quiet;

impl logs::Log for Quiet {
    fn enabled(&self, _: &logs::Metadata) -> bool {
        true
    }
    fn log(&self, _: &logs::Metadata, _: &str) {
        println!("never");
    }
}
