//! A crate whose name and path a module of its user has too.
pub mod bag {
    #[derive(Clone, Debug, Default, PartialEq)]
    pub struct Bag {
        pub names: Vec<String>,
    }

    impl Bag {
        pub fn put(&mut self, name: &str) {
            self.names.push(name.to_string());
        }
    }
}

pub use bag::Bag;
