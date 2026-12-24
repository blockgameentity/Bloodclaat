use dep::Half;

pub fn run() -> String {
    format!("{} {} {}", dep::untouched(), 200u8.half(), 100000u32.half())
}
