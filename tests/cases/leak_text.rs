// Names made at run time and leaked as `&'static str`, kept in a `static` list and read back.
use std::sync::Mutex;

static FAMILIES: Mutex<Vec<(u16, &'static str)>> = Mutex::new(Vec::new());

struct Fam {
    prefix: &'static str,
    name: &'static str,
}

fn register(id: u16, name: &'static str) {
    let mut f = FAMILIES.lock().unwrap();
    if !f.iter().any(|(i, _)| *i == id) {
        f.push((id, name));
    }
}

impl Fam {
    fn assign(&self, id: u16) -> &'static str {
        let name: &'static str = if self.prefix.is_empty() { self.name } else { Box::leak(format!("{}{}", self.prefix, self.name).into_boxed_str()) };
        register(id, name);
        name
    }
}

fn family(of: &str) -> &'static str {
    let leaked: &'static str = Box::leak(of.to_owned().into_boxed_str());
    register(9, leaked);
    String::from(leaked).leak()
}

pub fn run() -> String {
    let a = Fam { prefix: "", name: "plain" }.assign(1);
    let b = Fam { prefix: "gpu.", name: "submit" }.assign(2);
    let c = family("hle.Sleep");
    let all: Vec<String> = FAMILIES.lock().unwrap().iter().map(|(i, n)| format!("{i}={n}")).collect();
    format!("{a} {b} {c} {all:?}")
}
