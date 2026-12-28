//@ gap: a call that keeps an item of a list that ends with its loop
// Pairs in a sorted list of the function's own, whose reference a call keeps: the pair is a copy, which ends with the loop.
struct Cmd { name: String, rank: usize, parts: Vec<Cmd> }
struct Walk<'c> { inner: Option<&'c Cmd>, seen: usize }
impl<'c> Walk<'c> {
    fn all(&mut self, cmd: &'c Cmd) {
        let mut v: Vec<(usize, &'c Cmd)> = cmd.parts.iter().map(|p| (p.rank, p)).collect();
        v.sort_by_key(|p| p.0);
        for (n, part) in v { self.one(part, n) }
    }
    fn one(&mut self, part: &'c Cmd, n: usize) { self.inner = Some(part); self.seen = self.seen * 10 + n; }
}
fn main() {
    let cmd = Cmd { name: "a".into(), rank: 0, parts: vec![Cmd { name: "bc".into(), rank: 2, parts: vec![] }, Cmd { name: "d".into(), rank: 1, parts: vec![] }] };
    let mut w = Walk { inner: None, seen: 0 };
    w.all(&cmd);
    println!("{} {} {}", cmd.name, w.seen, w.inner.map(|c| c.name.clone()).unwrap_or_default());
}
