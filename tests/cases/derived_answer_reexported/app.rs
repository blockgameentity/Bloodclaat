//! An `impl` a macro wrote, whose answers the dump names by the path of the crate that names them
//! again, as clap's `ValueEnum` derive.
use made::ValueEnum;

#[derive(Clone, Copy)]
enum Console {
    SeriesX,
    SeriesS,
}

made::value_enum!(Console: SeriesX = "series-x", SeriesS = "series-s");

fn main() {
    for v in Console::value_variants() {
        if let Some(p) = v.to_possible_value() {
            println!("{}", p.name);
        }
    }
}
