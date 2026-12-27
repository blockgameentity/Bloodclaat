// A method of what a static in a field holds, given `&mut` of the field beside it and a box it uses up, as rustls'
// `ret.suite.prf_provider.for_key_exchange(&mut ret.master_secret, kx, ..)?`.
trait Exchange {
    fn complete(self: Box<Self>, peer: &[u8]) -> Result<Vec<u8>, String>;
}

struct Pair(Vec<u8>);

impl Exchange for Pair {
    fn complete(self: Box<Self>, peer: &[u8]) -> Result<Vec<u8>, String> {
        if peer.len() != self.0.len() {
            return Err(format!("{} for {}", peer.len(), self.0.len()));
        }
        Ok(self.0.iter().zip(peer).map(|(a, b)| a ^ b).collect())
    }
}

trait Prf: Sync {
    fn derive(&self, out: &mut [u8; 4], kx: Box<dyn Exchange>, peer: &[u8], label: &[u8], seed: &[u8]) -> Result<(), String>;
}

struct Sum(u8);

impl Prf for Sum {
    fn derive(&self, out: &mut [u8; 4], kx: Box<dyn Exchange>, peer: &[u8], label: &[u8], seed: &[u8]) -> Result<(), String> {
        let secret = kx.complete(peer)?;
        for (i, o) in out.iter_mut().enumerate() {
            *o = secret[i % secret.len()].wrapping_add(self.0).wrapping_add(label[0]).wrapping_add(seed[i]);
        }
        Ok(())
    }
}

struct Suite {
    prf: &'static dyn Prf,
}

static SUITE: Suite = Suite { prf: &Sum(3) };

enum Seed {
    Ems(Vec<u8>),
    Randoms([u8; 4]),
}

impl AsRef<[u8]> for Seed {
    fn as_ref(&self) -> &[u8] {
        match self {
            Seed::Ems(v) => v,
            Seed::Randoms(r) => r,
        }
    }
}

struct Secrets {
    randoms: [u8; 4],
    suite: &'static Suite,
    master: [u8; 4],
}

impl Secrets {
    fn from_exchange(kx: Box<dyn Exchange>, peer: &[u8], ems: Option<Vec<u8>>, randoms: [u8; 4], suite: &'static Suite) -> Result<Self, String> {
        let mut ret = Self { randoms, suite, master: [0; 4] };
        let (label, seed) = match ems {
            Some(seed) => ("extended", Seed::Ems(seed)),
            None => ("master", Seed::Randoms(ret.randoms)),
        };
        ret.suite.prf.derive(&mut ret.master, kx, peer, label.as_bytes(), seed.as_ref())?;
        Ok(ret)
    }
}

impl Drop for Secrets {
    fn drop(&mut self) {
        self.master = [0; 4];
        println!("wiped");
    }
}

fn main() {
    for (peer, ems) in [(vec![1u8, 2], None), (vec![1, 2], Some(vec![9u8; 4])), (vec![1], None)] {
        match Secrets::from_exchange(Box::new(Pair(vec![5, 6])), &peer, ems, [1, 2, 3, 4], &SUITE) {
            Ok(s) => println!("{:?}", s.master),
            Err(e) => println!("{e}"),
        }
    }
}
