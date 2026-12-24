pub mod far {
    pub mod farther {
        pub fn total(x: impl Iterator<Item = u32>) -> u32 {
            let mut sum = 0;
            for v in x {
                sum += v;
            }
            sum
        }
    }
}
