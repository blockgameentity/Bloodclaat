//! An iterator with a closure over a counted list of a struct that is shared, read out of its slot first, and stepped:
//! prometheus' `LocalHistogramCore::observe`.
#[derive(Debug)]
struct Core { bounds: Vec<f64>, seen: std::sync::Mutex<u32> }
#[derive(Debug, Clone)]
struct Histogram { core: std::sync::Arc<Core> }
#[derive(Debug)]
struct Local { histogram: Histogram, counts: Vec<u64> }
impl Local {
    fn observe(&mut self, v: f64) {
        let mut iter = self.histogram.core.bounds.iter().enumerate().filter(|&(_, f)| v <= *f);
        if let Some((i, _)) = iter.next() { self.counts[i] += 1; }
    }
    fn names(&self, v: f64) -> Vec<usize> {
        let mut iter = self.histogram.core.bounds.iter().enumerate().filter(|(_, f)| v <= **f);
        let mut out = vec![];
        while let Some((i, f)) = iter.next() { if *f > 0.0 { out.push(i); } }
        out
    }
}
fn main() {
    let mut c = Local { histogram: Histogram { core: std::sync::Arc::new(Core { bounds: vec![1.0, 2.5, 5.0], seen: std::sync::Mutex::new(1) }) }, counts: vec![0; 3] };
    for v in [0.5, 2.0, 2.5, 9.0] { c.observe(v); }
    *c.histogram.core.seen.lock().unwrap() += 1;
    println!("{:?} {:?}", c.counts, c.names(2.0));
}
