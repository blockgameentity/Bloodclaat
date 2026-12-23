use std::fmt::Write;

trait Probe {
    fn name(&self) -> String;
    fn present(&self) -> bool {
        std::path::Path::new("/definitely/not/here").exists()
    }
    fn size(&self, extra: u32) -> u32;
}

struct Missing {
    path: String,
}

struct Plain(u32);

impl Probe for Missing {
    fn name(&self) -> String {
        "missing".to_string()
    }
    fn size(&self, extra: u32) -> u32 {
        if std::path::Path::new(&self.path).exists() { extra } else { extra + 1 }
    }
}

impl Probe for Plain {
    fn name(&self) -> String {
        "plain".to_string()
    }
    fn present(&self) -> bool {
        true
    }
    fn size(&self, extra: u32) -> u32 {
        self.0 + extra
    }
}

trait Check {
    fn check(n: u32) -> bool;
}

impl Check for u32 {
    fn check(n: u32) -> bool {
        n > 1 && std::path::Path::new("/").exists()
    }
}

fn outer(m: &Missing, p: &Plain) -> u32 {
    m.size(p.size(m.size(1)))
}

fn boxed() -> Vec<Box<dyn Probe>> {
    vec![Box::new(Missing { path: "/".to_string() }), Box::new(Plain(3))]
}

pub fn run() -> String {
    let mut out = String::new();
    let m = Missing { path: "/nope".to_string() };
    let p = Plain(10);
    writeln!(out, "{} {} {} {}", m.name(), m.present(), p.present(), outer(&m, &p)).unwrap();
    writeln!(out, "{} {}", <u32 as Check>::check(2), <u32 as Check>::check(0)).unwrap();
    for x in boxed() {
        writeln!(out, "{} {} {}", x.name(), x.present(), x.size(5)).unwrap();
    }
    out
}
