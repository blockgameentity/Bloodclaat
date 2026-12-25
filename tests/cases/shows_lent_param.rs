// A generic struct that formats what it holds by reference, as regex's error Formatter.
struct Report<'e, E> { pattern: &'e str, err: &'e E }
impl<'e, E: std::fmt::Display> std::fmt::Display for Report<'e, E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "pattern {}", self.pattern)?;
        write!(f, "error: {}", self.err)
    }
}
struct Kind(u32);
impl std::fmt::Display for Kind { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "kind {}", self.0) } }
pub fn run() -> String {
    let kind = Kind(3);
    let text = String::from("oops");
    format!("{} | {}", Report { pattern: "a(", err: &kind }, Report { pattern: "b", err: &text })
}
