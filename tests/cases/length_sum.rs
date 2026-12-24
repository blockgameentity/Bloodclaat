const CODES: usize = 3;
const EXTRA: usize = 1;

struct Tree<const N: usize> {
    nodes: [u32; N],
}

struct State {
    short: Tree<{ 2 * CODES + 1 }>,
    long: [u8; CODES * CODES + EXTRA],
}

fn bump<const N: usize>(t: &mut Tree<N>, at: usize) -> usize {
    t.nodes[at] += 2;
    N
}

pub fn run() -> String {
    let mut s = State { short: Tree { nodes: [0; 7] }, long: [1; 10] };
    let n = bump(&mut s.short, 6);
    format!("{n} {} {}", s.short.nodes[6], s.long.len())
}
