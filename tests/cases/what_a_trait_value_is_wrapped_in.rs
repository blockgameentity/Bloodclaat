// A `&dyn Debug` put into a generic wrapper for one line of text; a file lent as the writer that a
// trait's associated type says; a struct over a function bound that is asked without it.
use std::fmt;
use std::fs::File;
use std::io::Write;

struct Guard<T> {
    value: T,
    clean: bool,
}

impl<T> Guard<T> {
    fn new(value: T, clean: bool) -> Self {
        Guard { value, clean }
    }
}

impl<T: fmt::Debug> fmt::Debug for Guard<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.clean {
            write!(f, "[{:?}]", self.value)
        } else {
            self.value.fmt(f)
        }
    }
}

struct Visitor {
    out: String,
    prefix: &'static str,
}

impl Visitor {
    fn padded(&mut self, value: &impl fmt::Debug) {
        self.out.push_str(&format!("{value:?};"));
    }
}

trait Visit {
    fn record_debug(&mut self, name: &str, value: &dyn fmt::Debug);
    fn record_str(&mut self, name: &str, value: &str) {
        self.record_debug(name, &value)
    }
}

impl Visit for Visitor {
    fn record_debug(&mut self, name: &str, value: &dyn fmt::Debug) {
        let prefix = self.prefix;
        match name {
            "message" => self.padded(&format_args!("{}{:?}", prefix, Guard::new(value, true))),
            name if name.starts_with("log.") => {}
            name => self.padded(&format_args!("{}: {:?}", name, Guard::new(value, false))),
        }
    }
}

struct Meta {
    level: u8,
}

trait MakeWriter<'a> {
    type Writer: Write;
    fn make_writer(&'a self) -> Self::Writer;
    fn make_writer_for(&'a self, meta: &Meta) -> Self::Writer {
        let _ = meta.level;
        self.make_writer()
    }
}

impl<'a> MakeWriter<'a> for File {
    type Writer = &'a File;
    fn make_writer(&'a self) -> Self::Writer {
        self
    }
}

fn main() {
    let mut v = Visitor { out: String::new(), prefix: "> " };
    v.record_debug("message", &Some(3));
    v.record_debug("log.file", &"x");
    v.record_debug("size", &7u8);
    v.record_str("name", "quiet");
    println!("{}", v.out);
    let path = std::env::temp_dir().join(format!("writer_{}", std::process::id()));
    let f = File::create(&path).unwrap();
    f.make_writer().write_all(b"one ").unwrap();
    f.make_writer_for(&Meta { level: 1 }).write_all(b"two").unwrap();
    drop(f);
    println!("{}", std::fs::read_to_string(&path).unwrap());
    std::fs::remove_file(&path).unwrap();
}
