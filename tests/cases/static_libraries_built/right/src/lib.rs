extern "C" {
    #[link_name = "right_2_mix"]
    fn mix(a: u32, b: u32) -> u32;
    #[link_name = "right_2_length"]
    fn length(p: *const f64, n: usize) -> f64;
}

pub fn mixed(a: u32, b: u32) -> u32 {
    unsafe { mix(a, b) }
}

pub fn length_of(of: &[f64]) -> f64 {
    unsafe { length(of.as_ptr(), of.len()) }
}
