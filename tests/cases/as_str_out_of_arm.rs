//! `as_str` of what an arm binds of a borrowed value, answered alone, in an `Option` and in a `Result`.
enum Failed {
    Bad { message: String, field: String },
    Tuple(String, u32),
    Other(String),
}
impl Failed {
    fn field(&self) -> Option<&str> {
        match self {
            Self::Bad { field, .. } => Some(field.as_str()),
            _ => None,
        }
    }
    fn plain(&self) -> Option<&str> {
        match self {
            Self::Bad { field, .. } => Some(field),
            Self::Tuple(field, _) => Some(field),
            _ => None,
        }
    }
    fn whole(&self) -> Option<&String> {
        match self {
            Self::Bad { message, .. } => Some(message),
            _ => None,
        }
    }
    fn result(&self) -> Result<&str, u32> {
        match self {
            Self::Bad { message, .. } => Ok(message.as_str()),
            Self::Tuple(_, n) => Err(*n),
            Self::Other(s) => Ok(s),
        }
    }
    fn text(&self) -> &str {
        match self {
            Self::Bad { field, .. } => field.as_str(),
            Self::Tuple(s, _) | Self::Other(s) => s,
        }
    }
}
fn main() {
    for f in [Failed::Bad { message: "m".into(), field: "f".into() }, Failed::Tuple("t".into(), 3), Failed::Other("o".into())] {
        println!("{:?} {:?} {:?} {:?} {}", f.field(), f.plain(), f.whole(), f.result(), f.text());
    }
}
