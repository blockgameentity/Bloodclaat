use dep::civil;

pub fn run() -> String {
    format!("{} {}", civil::datetime::DateTime::MIN.0, civil::datetime::DateTime::MAX.0)
}
