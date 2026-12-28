// A trait's own method fills an array that an associated type names, piece by piece through `as_mut`, as rand_core's
// `seed_from_u64` does: the array itself is written, also where the last piece is short.
trait Seeded: Sized {
    type Seed: Default + AsMut<[u8]>;
    fn from_seed(seed: Self::Seed) -> Self;
    fn from_number(mut state: u64) -> Self {
        fn step(state: &mut u64) -> [u8; 4] {
            *state = state.wrapping_mul(6364136223846793005).wrapping_add(11634580027462260723);
            ((*state >> 27) as u32).to_le_bytes()
        }
        let mut seed = Self::Seed::default();
        let mut iter = seed.as_mut().chunks_exact_mut(4);
        for chunk in &mut iter {
            chunk.copy_from_slice(&step(&mut state));
        }
        let rem = iter.into_remainder();
        if !rem.is_empty() {
            rem.copy_from_slice(&step(&mut state)[..rem.len()]);
        }
        Self::from_seed(seed)
    }
}

struct Wide([u8; 16]);
struct Odd([u8; 7]);

impl Seeded for Wide {
    type Seed = [u8; 16];
    fn from_seed(seed: [u8; 16]) -> Self { Wide(seed) }
}
impl Seeded for Odd {
    type Seed = [u8; 7];
    fn from_seed(seed: [u8; 7]) -> Self { Odd(seed) }
}

fn main() {
    println!("{:?}", Wide::from_number(5).0);
    println!("{:?}", Odd::from_number(5).0);
}
