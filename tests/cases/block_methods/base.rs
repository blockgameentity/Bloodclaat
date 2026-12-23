/// A trait with a default generic method, and one every block writes.
pub trait Label {
    fn number(&self) -> u32;

    fn described<T: std::fmt::Display>(&self, with: T) -> String {
        format!("label {} {}", self.number(), with)
    }

    fn scaled<T: std::fmt::Display>(&self, by: T) -> String;

    /// Needs effects, so each type has it as a function.
    fn shout(&self) {
        println!("shout {}", self.number());
    }
}

pub trait Tag {
    fn shout(&self) {
        println!("tagged");
    }

    fn described<T: std::fmt::Display>(&self, with: T) -> String {
        format!("tag {}", with)
    }
}

pub struct Holder<T>(pub T);

impl Label for Holder<[u8; 0]> {
    fn number(&self) -> u32 {
        0
    }
    fn scaled<T: std::fmt::Display>(&self, by: T) -> String {
        format!("{by} once")
    }
}

impl Label for Holder<[u8; 2]> {
    fn number(&self) -> u32 {
        2
    }
    fn scaled<T: std::fmt::Display>(&self, by: T) -> String {
        format!("{by} twice")
    }
}

impl Label for Holder<u32> {
    fn number(&self) -> u32 {
        self.0
    }
    fn scaled<T: std::fmt::Display>(&self, by: T) -> String {
        format!("{by} times {}", self.0)
    }
}

/// Methods named by keywords of Blood, in names that get more joined to them.
pub trait Words {
    fn all<T: std::fmt::Display>(&self, of: T) -> String {
        format!("all {of}")
    }
}

impl Words for Holder<[u8; 0]> {}
impl Words for Holder<u32> {}

pub struct One;

impl Label for One {
    fn number(&self) -> u32 {
        1
    }
    fn scaled<T: std::fmt::Display>(&self, by: T) -> String {
        format!("{by} and one")
    }
}

impl Tag for One {}

pub mod left {
    impl super::Label for u8 {
        fn number(&self) -> u32 {
            *self as u32
        }
        fn scaled<T: std::fmt::Display>(&self, by: T) -> String {
            format!("{by} byte")
        }
    }

    impl super::Tag for u8 {}
}

pub mod right {
    impl super::Label for usize {
        fn number(&self) -> u32 {
            *self as u32
        }
        fn scaled<T: std::fmt::Display>(&self, by: T) -> String {
            format!("{by} size")
        }
    }
}
