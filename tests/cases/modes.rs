//! Which arguments are handed over and which only lent: text out of `?`, and a lent value given to a generic parameter.
fn is_number(arg: &str) -> bool {
    arg.len() > 1
}

fn tail(s: &str) -> Option<bool> {
    Some(is_number(s.strip_prefix('-')?))
}

pub struct Small {
    text: String,
}

impl Small {
    fn new<T: AsRef<str> + Clone>(text: T) -> Small {
        let _kept = text;
        Small { text: String::from("kept") }
    }
}

fn from_ref(s: &str) -> Small {
    Small::new(s)
}

pub fn run() -> String {
    let a = tail("-12").unwrap_or(false);
    let c = from_ref("hello");
    format!("{a} {}\n", c.text)
}
