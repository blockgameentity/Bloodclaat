use std::ffi::{OsStr, OsString};

pub struct Raw { items: Vec<OsString> }
pub struct Cursor { cursor: usize }

impl Raw {
    pub fn new(items: Vec<OsString>) -> Raw { Raw { items } }
    pub fn cursor(&self) -> Cursor { Cursor { cursor: 0 } }
    pub fn remaining<'s>(&'s self, cursor: &mut Cursor) -> impl Iterator<Item = &'s OsStr> {
        let remaining = self.items[cursor.cursor..].iter().map(|s| s.as_os_str());
        cursor.cursor = self.items.len();
        remaining
    }
    pub fn display(&self) -> impl std::fmt::Display + '_ {
        self.items[0].to_string_lossy()
    }
}

pub struct Cmd { aliases: Vec<(String, bool)> }

impl Cmd {
    pub fn new(aliases: Vec<(String, bool)>) -> Cmd { Cmd { aliases } }
    pub fn get_all_aliases(&self) -> impl Iterator<Item = &str> + '_ {
        self.aliases.iter().map(|a| a.0.as_str())
    }
}
