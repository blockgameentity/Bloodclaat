//! `unwrap_or_default` of an `&T` read out of a `dyn Any` through another method, as clap's
//! `Command::get_styles`.

use std::any::Any;

#[derive(Clone, Default)]
struct Styles {
    header: String,
}

impl Default for &Styles {
    fn default() -> Self {
        static PLAIN: Styles = Styles { header: String::new() };
        &PLAIN
    }
}

struct Ext {
    held: Vec<Box<dyn Any>>,
}

impl Ext {
    fn get<T: Any>(&self) -> Option<&T> {
        self.held.first().map(|e| e.downcast_ref::<T>().expect("by type"))
    }
}

struct Command {
    ext: Ext,
}

impl Command {
    fn get_styles(&self) -> &Styles {
        self.ext.get().unwrap_or_default()
    }
}

pub fn run() -> String {
    let none = Command { ext: Ext { held: Vec::new() } };
    let some = Command { ext: Ext { held: vec![Box::new(Styles { header: "bold".to_string() })] } };
    format!("[{}] [{}]", none.get_styles().header, some.get_styles().header)
}
