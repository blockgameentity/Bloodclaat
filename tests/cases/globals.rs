use std::sync::{LazyLock, OnceLock};
use std::cell::OnceCell;

static NAME: OnceLock<String> = OnceLock::new();
static SQUARES: LazyLock<Vec<u64>> = LazyLock::new(|| (0..5).map(|i| i * i).collect());
thread_local! {
    static SEEN: OnceCell<u32> = const { OnceCell::new() };
    static WORDS: Vec<String> = vec!["a".to_string(), "b".to_string()];
}

mod inner {
    use std::sync::LazyLock;

    pub static SHIFTED: LazyLock<Vec<u64>> = LazyLock::new(|| super::SQUARES.iter().map(|x| x + 1).collect());

    pub fn last() -> u64 {
        SHIFTED[SHIFTED.len() - 1]
    }
}

fn base() -> u64 {
    40
}

static BASE: LazyLock<u64> = LazyLock::new(base);

pub fn run() -> String {
    let before = NAME.get().cloned();
    let first = NAME.get_or_init(|| "once".to_string()).clone();
    let second = NAME.get_or_init(|| "twice".to_string()).len();
    let set = NAME.set("thrice".to_string());
    let after = NAME.get();
    let total = SQUARES.len() as u64 + SQUARES[4] + SQUARES.iter().sum::<u64>();
    let forced = LazyLock::force(&SQUARES).len();
    let cell = SEEN.with(|s| (s.set(3), s.set(4), s.get().copied()));
    let words = WORDS.with(|w| w.join("+"));
    let (last, plus) = (inner::last(), *BASE + 2);
    format!("{before:?} {first} {second} {set:?} {after:?} {total} {forced} {cell:?} {words} {last} {plus}")
}
