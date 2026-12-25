//! A blanket over what implements another trait, as toml_write's `ToTomlValue` over
//! `WriteTomlValue`, asked of primitives.

mod write {
    pub trait WriteValue {
        fn write_value(&self, out: &mut String);
    }
    pub trait ToValue {
        fn to_value(&self) -> String;
    }
    impl<T> ToValue for T
    where
        T: WriteValue + ?Sized,
    {
        fn to_value(&self) -> String {
            let mut result = String::new();
            self.write_value(&mut result);
            result
        }
    }
    impl WriteValue for bool {
        fn write_value(&self, out: &mut String) {
            out.push_str(if *self { "true" } else { "false" });
        }
    }
    impl WriteValue for i64 {
        fn write_value(&self, out: &mut String) {
            out.push_str(&self.to_string());
        }
    }
}

use write::ToValue;

trait Repr {
    fn repr(&self) -> String;
}

impl Repr for i64 {
    fn repr(&self) -> String {
        self.to_value()
    }
}

impl Repr for bool {
    fn repr(&self) -> String {
        self.to_value()
    }
}

fn main() {
    println!("{} {}", 7i64.repr(), true.repr());
}
