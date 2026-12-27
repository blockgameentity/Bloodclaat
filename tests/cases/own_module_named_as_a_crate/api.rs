//! `wire::bag::Bag` here is a struct that holds the `wire::bag::Bag` of another crate, which it knows as `wire_1x`, as
//! aws-smithy-runtime-api has it with `http::extensions::Extensions`.
pub mod wire {
    pub mod bag {
        #[derive(Debug, Default)]
        pub struct Bag {
            theirs: wire_1x::Bag,
            count: u32,
        }

        impl Bag {
            pub fn put(&mut self, name: &str) {
                self.theirs.put(name);
                self.count += 1;
            }
            pub fn first(&self) -> Option<&str> {
                self.theirs.names.first().map(|n| n.as_str())
            }
        }

        impl From<wire_1x::Bag> for Bag {
            fn from(theirs: wire_1x::Bag) -> Self {
                let count = theirs.names.len() as u32;
                Bag { theirs, count }
            }
        }
    }
}
