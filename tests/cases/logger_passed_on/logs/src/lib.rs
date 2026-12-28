//! What `log` is: a level, and a logger that does nothing until the program sets one.
use std::sync::atomic::{AtomicUsize, Ordering};

#[repr(usize)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Level {
    Error = 1,
    Warn,
    Info,
}

pub struct Metadata<'a> {
    level: Level,
    target: &'a str,
}

impl<'a> Metadata<'a> {
    pub fn new(level: Level, target: &'a str) -> Metadata<'a> {
        Metadata { level, target }
    }
    pub fn level(&self) -> Level {
        self.level
    }
    pub fn target(&self) -> &'a str {
        self.target
    }
}

pub trait Log: Sync + Send {
    fn enabled(&self, metadata: &Metadata) -> bool;
    fn log(&self, metadata: &Metadata, text: &str);
}

struct NopLogger;

impl Log for NopLogger {
    fn enabled(&self, _: &Metadata) -> bool {
        false
    }
    fn log(&self, _: &Metadata, _: &str) {}
}

static mut LOGGER: &dyn Log = &NopLogger;
static STATE: AtomicUsize = AtomicUsize::new(0);
static MAX_LEVEL: AtomicUsize = AtomicUsize::new(0);

pub fn set_max_level(level: usize) {
    MAX_LEVEL.store(level, Ordering::Relaxed);
}

pub fn max_level() -> usize {
    MAX_LEVEL.load(Ordering::Relaxed)
}

fn set_logger_inner<F>(make: F) -> Result<(), String>
where
    F: FnOnce() -> &'static dyn Log,
{
    match STATE.compare_exchange(0, 1, Ordering::Acquire, Ordering::Relaxed) {
        Ok(_) => {
            unsafe {
                LOGGER = make();
            }
            STATE.store(2, Ordering::Release);
            Ok(())
        }
        Err(_) => Err("a logger is set already".to_string()),
    }
}

pub fn set_boxed_logger(logger: Box<dyn Log>) -> Result<(), String> {
    set_logger_inner(|| Box::leak(logger))
}

pub fn set_logger(logger: &'static dyn Log) -> Result<(), String> {
    set_logger_inner(|| logger)
}

pub fn logger() -> &'static dyn Log {
    if STATE.load(Ordering::Acquire) != 2 {
        static NOP: NopLogger = NopLogger;
        &NOP
    } else {
        unsafe { LOGGER }
    }
}
