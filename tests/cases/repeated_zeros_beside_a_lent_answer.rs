// A constant array of one repeated number, lent as a slice in a function whose answer keeps a reference: ring's
// `pss_digest`.
struct Algorithm {
    name: &'static str,
}

struct Digest<'a> {
    algorithm: &'a Algorithm,
    seen: Vec<u8>,
}

struct Context<'a> {
    algorithm: &'a Algorithm,
    seen: Vec<u8>,
    total: f32,
}

impl<'a> Context<'a> {
    fn new(algorithm: &'a Algorithm) -> Self {
        Context { algorithm, seen: Vec::new(), total: 0.0 }
    }
    fn update(&mut self, data: &[u8]) {
        self.seen.extend_from_slice(data);
    }
    fn weigh(&mut self, by: &[f32]) {
        self.total += by.iter().sum::<f32>();
    }
    fn finish(mut self) -> Digest<'a> {
        self.seen.push(self.total as u8);
        Digest { algorithm: self.algorithm, seen: self.seen }
    }
}

fn pss_digest<'a>(algorithm: &'a Algorithm, salt: &[u8]) -> Digest<'a> {
    const PREFIX_ZEROS: [u8; 8] = [0u8; 8];
    const MARK: [u8; 2] = [200, 1];
    const HALVES: [f32; 4] = [0.5; 4];
    let mut ctx = Context::new(algorithm);
    ctx.update(&PREFIX_ZEROS);
    ctx.update(&MARK);
    ctx.weigh(&HALVES);
    ctx.update(salt);
    ctx.finish()
}

pub fn run() -> String {
    let sha = Algorithm { name: "sha" };
    let digest = pss_digest(&sha, &[1, 2]);
    format!("{} {:?}\n", digest.algorithm.name, digest.seen)
}
