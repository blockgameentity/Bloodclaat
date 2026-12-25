// A borrow of a `String` in an array given where a function takes anything that yields text, as
// clap's Multicall puts the program's name back into the arguments.
use std::ffi::OsString;

struct RawArgs {
    items: Vec<OsString>,
}

impl RawArgs {
    fn insert(&mut self, at: usize, insert_items: impl IntoIterator<Item = impl AsRef<str>>) {
        self.items.splice(at..at, insert_items.into_iter().map(|s| OsString::from(format!("{}", s.as_ref()))));
    }
}

struct Cmd {
    name: String,
}

impl Cmd {
    fn matches(&mut self, raw_args: &mut RawArgs, argv0: &str) {
        if let Some(command) = argv0.split('/').next() {
            let command = command.to_owned();
            raw_args.insert(1, [&command]);
            self.name = String::new();
        }
    }
}

fn main() {
    let mut raw = RawArgs { items: vec![OsString::from("a"), OsString::from("b")] };
    let mut cmd = Cmd { name: "x".to_string() };
    cmd.matches(&mut raw, "applet/y");
    println!("{:?} {:?}", raw.items, cmd.name);
}
