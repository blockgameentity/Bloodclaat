// Impls of one trait for a type over any parameters and for the same over two of them, told apart in Rust
// by the trait's argument: ppv_lite86's vectors.
use std::marker::PhantomData;

#[derive(Clone, Copy)]
struct Yes;
#[derive(Clone, Copy)]
struct No;

#[derive(Clone, Copy)]
struct Wide<A, B>(u64, PhantomData<(A, B)>);

#[derive(Clone, Copy)]
struct Pair<W, G>([W; 2], PhantomData<G>);

struct Plain<A, B>(PhantomData<(A, B)>);
#[allow(dead_code)]
struct Fast<B>(PhantomData<B>);

trait Lanes<T> {
    fn to_lanes(self) -> T;
    fn from_lanes(lanes: T) -> Self;
}

impl<A, B> Lanes<[u32; 2]> for Wide<A, B> {
    fn to_lanes(self) -> [u32; 2] {
        [self.0 as u32, (self.0 >> 32) as u32]
    }
    fn from_lanes(lanes: [u32; 2]) -> Self {
        Wide(lanes[0] as u64 | (lanes[1] as u64) << 32, PhantomData)
    }
}

impl<W: Copy, G> Lanes<[W; 2]> for Pair<W, G> {
    fn to_lanes(self) -> [W; 2] {
        self.0
    }
    fn from_lanes(lanes: [W; 2]) -> Self {
        Pair(lanes, PhantomData)
    }
}

impl<A: Copy, B: Copy> Lanes<[u32; 4]> for Pair<Wide<A, B>, Yes> {
    fn to_lanes(self) -> [u32; 4] {
        let a = self.0[0].to_lanes();
        let b = self.0[1].to_lanes();
        [a[0], a[1], b[0], b[1]]
    }
    fn from_lanes(lanes: [u32; 4]) -> Self {
        Pair([Wide::from_lanes([lanes[0], lanes[1]]), Wide::from_lanes([lanes[2], lanes[3]])], PhantomData)
    }
}

trait Machine<M> {}
impl<A, B> Machine<Plain<A, B>> for Wide<A, B> {}
impl<B> Machine<Fast<B>> for Wide<Yes, B> {}

fn on<M, V: Machine<M> + Lanes<[u32; 2]>>(_: M, v: V) -> u32 {
    let [a, b] = v.to_lanes();
    a ^ b
}

fn main() {
    let one: Wide<Yes, No> = Wide::from_lanes([5, 9]);
    println!("{:?} {}", one.to_lanes(), one.0);
    println!("{}", on(Plain::<Yes, No>(PhantomData), one));
    let two: Pair<Wide<Yes, No>, Yes> = Pair::from_lanes([1u32, 2, 3, 4]);
    let four: [u32; 4] = two.to_lanes();
    let halves: [Wide<Yes, No>; 2] = two.to_lanes();
    println!("{four:?} {} {}", halves[0].0, halves[1].0);
    let small: Pair<u8, No> = Pair::from_lanes([7u8, 8]);
    println!("{:?}", small.to_lanes());
}
