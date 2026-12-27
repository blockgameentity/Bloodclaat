// Statics whose structs have a `fn` that takes what can change, as ring's PRIVATE_KEY_OPS and AES_128_GCM: the
// `fn` holds none of it, so the statics are written like any other. Used in the module, by one another and in a dyn.
use std::cell::Cell;

pub struct Meter { used: Cell<u32> }

pub struct Common { limbs: usize, seed: u32 }

pub struct Ops {
    common: &'static Common,
    spend: fn(&Meter, u32) -> u32,
    twice: fn(&[u32]) -> Vec<u32>,
}

impl Ops {
    fn run(&self, m: &Meter, list: &[u32]) -> u32 {
        let mut sum = self.common.seed;
        let doubled = (self.twice)(&list[..self.common.limbs]);
        for x in &doubled { sum += (self.spend)(m, *x); }
        sum
    }
}

fn plain(m: &Meter, n: u32) -> u32 { m.used.set(m.used.get() + n); n }
fn dear(m: &Meter, n: u32) -> u32 { m.used.set(m.used.get() + 10 * n); m.used.get() }
fn doubled(list: &[u32]) -> Vec<u32> { list.iter().map(|x| x * 2).collect() }

static COMMON: Common = Common { limbs: 2, seed: 5 };
pub static PLAIN: Ops = Ops { common: &COMMON, spend: plain, twice: doubled };
pub static DEAR: Ops = Ops { common: &Common { limbs: 3, seed: 0 }, spend: dear, twice: doubled };

struct Suite(&'static Ops);

trait Spends: Sync {
    fn spend(&self, m: &Meter) -> u32;
}

impl Spends for Suite {
    fn spend(&self, m: &Meter) -> u32 { self.0.run(m, &[1, 2, 3]) }
}

static CHEAP_SUITE: Suite = Suite(&PLAIN);
static DEAR_SUITE: Suite = Suite(&DEAR);
static SUITES: &[&dyn Spends] = &[&CHEAP_SUITE, &DEAR_SUITE];

pub fn run() -> String {
    let m = Meter { used: Cell::new(1) };
    let mut out = format!("{} ", PLAIN.run(&m, &[7, 8, 9]));
    for s in SUITES { out += &format!("{} {}; ", s.spend(&m), m.used.get()); }
    out + &format!("{}", DEAR_SUITE.spend(&m))
}
