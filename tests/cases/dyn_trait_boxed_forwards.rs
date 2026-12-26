//! A trait implemented for its own boxed `dyn`, forwarding, as aws-config's `ProvideRegion`.

pub mod region {
    pub trait Provide: std::fmt::Debug {
        fn region(&self) -> Option<String>;
    }

    impl Provide for Box<dyn Provide> {
        fn region(&self) -> Option<String> {
            self.as_ref().region()
        }
    }

    #[derive(Debug)]
    pub struct Fixed(pub &'static str);

    impl Provide for Fixed {
        fn region(&self) -> Option<String> {
            Some(self.0.to_string())
        }
    }

    pub fn ask(p: impl Provide) -> Option<String> {
        p.region()
    }
}

use region::{Fixed, Provide};

pub fn run() -> String {
    let b: Box<dyn Provide> = Box::new(Fixed("eu"));
    let direct = b.region();
    format!("{direct:?} {:?}", region::ask(b))
}
