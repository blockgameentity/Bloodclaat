pub struct Rounds {
    pub(crate) keys: [u64; 3],
}

impl Rounds {
    pub fn new(seed: u64) -> Self { Rounds { keys: [seed, seed.rotate_left(9), !seed] } }

    pub(crate) fn encrypt(&self, mut data: u64) -> u64 {
        for key in &self.keys { data = data.rotate_left(7) ^ *key; }
        data
    }

    pub(crate) fn decrypt(&self, mut data: u64) -> u64 {
        for key in self.keys.iter().rev() { data = (data ^ *key).rotate_right(7); }
        data
    }
}

impl modes::Named for Rounds {
    fn name() -> &'static str { "rounds" }
}

modes::both_ways!(
    Rounds, cipher, block,
    encrypt: {
        let mut data = u64::from_be_bytes(*block);
        data = cipher.encrypt(data);
        block.copy_from_slice(&data.to_be_bytes());
    }
    decrypt: {
        let mut data = u64::from_be_bytes(*block);
        data = cipher.decrypt(data);
        block.copy_from_slice(&data.to_be_bytes());
    }
);
