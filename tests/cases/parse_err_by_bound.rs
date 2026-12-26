// The error a bound `T: FromStr` names, shown, and the makers of a `Duration` handed on by name.
use std::fmt;
use std::time::Duration;

trait Source {
    fn get(&self, name: &str) -> Option<String>;
}

struct Fixed(Vec<(&'static str, &'static str)>);

impl Source for Fixed {
    fn get(&self, name: &str) -> Option<String> {
        self.0.iter().find(|(k, _)| *k == name).map(|(_, v)| v.to_string())
    }
}

#[derive(Debug)]
struct Invalid {
    name: &'static str,
    reason: String,
}

fn parse_or<T>(from: &impl Source, name: &'static str, default: T) -> Result<T, Invalid>
where
    T: std::str::FromStr,
    T::Err: fmt::Display,
{
    match from.get(name) {
        None => Ok(default),
        Some(raw) if raw.trim().is_empty() => Ok(default),
        Some(raw) => raw.trim().parse::<T>().map_err(|error| Invalid { name, reason: error.to_string() }),
    }
}

fn main() {
    let from = Fixed(vec![("a", " 12 "), ("b", "x"), ("c", ""), ("d", "300"), ("e", "-1"), ("f", "1.5"), ("g", "yes")]);
    println!("{:?}", parse_or(&from, "a", 7u64));
    println!("{:?}", parse_or(&from, "b", 7u64));
    println!("{:?}", parse_or(&from, "c", 7usize));
    println!("{:?}", parse_or(&from, "d", 7u16));
    println!("{:?}", parse_or(&from, "d", 7u8));
    println!("{:?}", parse_or(&from, "e", 7i64));
    println!("{:?}", parse_or(&from, "f", 0.5f64));
    println!("{:?}", parse_or(&from, "g", 0.5f64));
    println!("{:?}", parse_or(&from, "g", true));
    println!("{:?}", parse_or(&from, "f", 'c'));
    println!("{:?}", parse_or(&from, "a", 0).map(Duration::from_secs));
    println!("{:?}", parse_or(&from, "d", 0).map(Duration::from_millis));
    println!("{:?}", parse_or(&from, "d", 0).map(Duration::from_micros).map_err(|e| e.name.len() + e.reason.len()));
    println!("{:?}", parse_or(&from, "b", 0).map(Duration::from_nanos));
}
