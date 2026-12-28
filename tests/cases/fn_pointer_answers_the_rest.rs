// A function pointer in a static that changes one argument and answers a part of another in a tuple, as
// ring's digests take the full blocks of what they are given and hand back the rest.
#[derive(Clone)]
enum State {
    Wide([u64; 2]),
    Narrow([u32; 2]),
}

struct Algorithm {
    number: u32,
    block: usize,
    order: for<'d> fn(&mut State, &'d [u8], bool) -> (usize, &'d [u8]),
    initial: State,
}

fn narrow<'d>(state: &mut State, data: &'d [u8], twice: bool) -> (usize, &'d [u8]) {
    let State::Narrow(words) = state else { unreachable!() };
    let (whole, rest) = data.split_at(data.len() / 4 * 4);
    for b in whole { words[0] = words[0].wrapping_mul(if twice { 2 } else { 3 }).wrapping_add(*b as u32) }
    words[1] += 1;
    (whole.len(), rest)
}

fn wide<'d>(state: &mut State, data: &'d [u8], _: bool) -> (usize, &'d [u8]) {
    let State::Wide(words) = state else { unreachable!() };
    let (whole, rest) = data.split_at(data.len() / 8 * 8);
    for b in whole { words[1] = words[1].wrapping_mul(5).wrapping_add(*b as u64) }
    (whole.len(), rest)
}

static NARROW: Algorithm = Algorithm { number: 1, block: 4, order: narrow, initial: State::Narrow([1, 0]) };
static WIDE: Algorithm = Algorithm { number: 2, block: 8, order: wide, initial: State::Wide([0, 7]) };

struct Context {
    state: State,
    done: u64,
    algorithm: &'static Algorithm,
}

impl Context {
    fn new(algorithm: &'static Algorithm) -> Self {
        Context { state: algorithm.initial.clone(), done: 0, algorithm }
    }

    fn update<'i>(&mut self, input: &'i [u8]) -> &'i [u8] {
        let (done, rest) = self.ordered(input, input.len() > 9);
        self.done = self.done.saturating_add(done as u64);
        rest
    }

    fn ordered<'d>(&mut self, data: &'d [u8], twice: bool) -> (usize, &'d [u8]) {
        (self.algorithm.order)(&mut self.state, data, twice)
    }
}

fn main() {
    let text = b"what is left of it";
    for algorithm in [&NARROW, &WIDE] {
        let mut context = Context::new(algorithm);
        let rest = context.update(text).len();
        let last = context.update(&text[3..14]);
        let state = match context.state { State::Wide(w) => w[1], State::Narrow(n) => n[0] as u64 + n[1] as u64 };
        println!("{} {} {rest} {last:?} {} {state}", algorithm.number, algorithm.block, context.done);
    }
}
