//! A crate that hands the one under it on from a module of the same name, as `tracing` does `log`: the compiler
//! names `logs::Level` as `spans::logs::Level` in a crate that knows only this one.

#[doc(hidden)]
pub mod logs {
    pub use logs::*;

    pub struct Shown<'a>(pub &'a str);
}

pub fn hand_on(logger: &'static dyn logs::Log, metadata: logs::Metadata<'_>, text: &str) {
    logger.log(&metadata, logs::Shown(text).0);
}

#[macro_export]
macro_rules! event {
    ($level:ident, $text:expr) => {{
        use $crate::logs;
        let level = match stringify!($level) {
            "error" => $crate::logs::Level::Error,
            "warn" => $crate::logs::Level::Warn,
            _ => $crate::logs::Level::Info,
        };
        if level as usize <= logs::max_level() {
            let metadata = logs::Metadata::new(level, module_path!());
            let logger = logs::logger();
            if logger.enabled(&metadata) {
                $crate::hand_on(logger, metadata, $text)
            }
        }
    }};
}
