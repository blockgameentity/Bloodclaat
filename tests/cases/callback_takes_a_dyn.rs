//! A `&dyn Fn` whose parameter is a `&mut dyn` of a trait in a module, in a method that leaves it alone too.

mod schema {
    pub mod serde {
        #[derive(Debug)]
        pub struct Failed(pub String);

        pub trait Writer {
            fn text(&mut self, value: &str) -> Result<(), Failed>;
            fn list(&mut self, each: &dyn Fn(&mut dyn Writer) -> Result<(), Failed>) -> Result<(), Failed>;
            fn map(&mut self, each: &dyn Fn(&mut dyn Writer) -> Result<(), Failed>) -> Result<(), Failed>;
        }
    }
}

use schema::serde::{Failed, Writer};

#[derive(Default)]
struct Collector {
    values: Vec<String>,
}

impl Writer for Collector {
    fn text(&mut self, value: &str) -> Result<(), Failed> {
        self.values.push(value.to_string());
        Ok(())
    }
    fn list(&mut self, each: &dyn Fn(&mut dyn Writer) -> Result<(), Failed>) -> Result<(), Failed> {
        each(self)
    }
    fn map(&mut self, _: &dyn Fn(&mut dyn Writer) -> Result<(), Failed>) -> Result<(), Failed> {
        Err(Failed("a map in a list".to_string()))
    }
}

fn main() {
    let mut all = Collector::default();
    let words = ["a", "b"];
    let done = all.list(&|to| {
        for word in words {
            to.text(word)?;
        }
        Ok(())
    });
    println!("{done:?} {:?}", all.values);
    println!("{:?} {}", all.map(&|to| to.text("never")), all.values.len());
}
