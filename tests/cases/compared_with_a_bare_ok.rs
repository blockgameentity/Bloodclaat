struct Refusal(u32);

impl std::fmt::Debug for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Refusal({})", self.0)
    }
}

impl PartialEq for Refusal {
    fn eq(&self, other: &Refusal) -> bool {
        self.0 == other.0
    }
}

fn limit(n: u32) -> Result<f32, Refusal> {
    if n == 0 { Err(Refusal(n)) } else { Ok(n as f32) }
}

fn main() {
    assert_eq!(limit(1), Ok(1.0));
    assert_eq!(limit(0), Err(Refusal(0)));
    let table = [(1u32, Ok(1.0f32)), (2, Ok(2.0))];
    for (n, want) in table {
        assert_eq!(limit(n), want);
    }
    println!("{:?} {}", limit(3), limit(4) == Ok(4.0));
}
