// `max` and `min` of options, and durations made from a float of seconds.
use std::time::Duration;

pub fn run() -> String {
    let some: Option<u64> = Some(3);
    let none: Option<u64> = None;
    let bigger = [some.max(none), none.max(some), some.max(Some(9)), some.max(Some(1))];
    let smaller = [some.min(none), none.min(some), some.min(Some(9)), some.min(Some(1))];
    let secs = [0.0f64, -0.0, 1.0e-12, 4.999999999e-10, 5.0e-10, 2.5e-9, 0.1, 0.999999999999, 1.5, 3.000000001, 12345.678901234, 1.0e9, 4503599627370497.0, 1.0e19];
    let made: Vec<Duration> = secs.iter().map(|s| Duration::from_secs_f64(*s)).collect();
    let small: Vec<Duration> = [0.1f32, 1.0e-9, 2.5, 16777216.0, 1.0e10].iter().map(|s| Duration::from_secs_f32(*s)).collect();
    format!("{bigger:?} {smaller:?} {made:?} {small:?}")
}
