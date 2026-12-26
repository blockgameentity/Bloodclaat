// A macro writes one constant per type and takes the value as an argument, which stands where the macro is used: on the
// lines of all of them.
trait Unit {
    const COUNT: u32;
    const SHARE: f64;
    const WIDE: i64;
}

struct Hour;
struct Day;
struct Week;

macro_rules! units {
    ($($unit:ident = $count:expr, $share:expr, $wide:expr;)+) => {$(
        impl Unit for $unit {
            const COUNT: u32 = $count;
            const SHARE: f64 = $share;
            const WIDE: i64 = $wide;
        }
        impl $unit {
            const LIMIT: u64 = $count;
            fn twice() -> u32 {
                2 * <$unit as Unit>::COUNT
            }
        }
    )+};
}

units! { Week = 604_800, 604_800.5, -7; Day = 86_400, 86_400.25, 1_000; Hour = 3_600, 3_600.125, -1_000; }

fn show<U: Unit>() -> String {
    format!("{} {} {}", U::COUNT, U::SHARE, U::WIDE)
}

fn main() {
    println!("{} | {} | {}", show::<Hour>(), show::<Day>(), show::<Week>());
    println!("{} {} {}", Hour::LIMIT, Day::LIMIT, Week::LIMIT);
    println!("{} {} {}", Hour::twice(), Day::twice(), Week::twice());
}
