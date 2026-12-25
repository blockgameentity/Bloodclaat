use kinds::{Held, Kind, Other};
use std::path::PathBuf;

pub fn run() -> String {
    let held = Kind::of::<Held>();
    let list = kinds::of_list::<Held>();
    format!(
        "{} {} {} {} {} {} {} {}",
        held == kinds::held(),
        Kind::of::<Other>() == held,
        Kind::of::<PathBuf>() == kinds::path(),
        Kind::of::<String>() == kinds::path(),
        Kind::of::<Box<Held>>() == kinds::boxed(),
        kinds::boxed() == held,
        list == Kind::of::<Vec<Held>>(),
        list == Kind::of::<Vec<Other>>(),
    )
}
