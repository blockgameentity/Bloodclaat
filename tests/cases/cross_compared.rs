#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Level { Error = 1, Warn, Info }
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum LevelFilter { Off, Error, Warn, Info }

impl PartialEq<LevelFilter> for Level {
    fn eq(&self, other: &LevelFilter) -> bool { *self as usize == *other as usize }
}
impl PartialOrd<LevelFilter> for Level {
    fn partial_cmp(&self, other: &LevelFilter) -> Option<std::cmp::Ordering> {
        Some((*self as usize).cmp(&(*other as usize)))
    }
}

const MAX: LevelFilter = LevelFilter::Warn;

fn max_level() -> LevelFilter { LevelFilter::Info }

fn enabled(lvl: Level) -> bool {
    lvl <= MAX && lvl <= max_level()
}

fn main() {
    println!("{} {} {}", enabled(Level::Error), enabled(Level::Info), Level::Info == max_level());
    println!("{} {}", Level::Warn > MAX, Level::Info > MAX);
}
