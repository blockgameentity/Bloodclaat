//! A stand-in for `log` with no logger set.
use std::fmt;

#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub enum Level {
    Error = 1,
    Debug = 4,
}

pub const STATIC_MAX_LEVEL: Level = Level::Debug;

pub fn max_level() -> Level {
    Level::Error
}

pub fn write(args: fmt::Arguments<'_>, level: Level) {
    if level <= max_level() {
        eprintln!("{args}");
    }
}

#[macro_export]
macro_rules! debug {
    ($($arg:tt)+) => {{
        let level = $crate::Level::Debug;
        if level <= $crate::STATIC_MAX_LEVEL && level <= $crate::max_level() {
            $crate::write(format_args!($($arg)+), level);
        }
    }};
}
