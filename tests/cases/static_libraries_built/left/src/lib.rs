extern "C" {
    #[link_name = "left_1_mix"]
    fn mix(a: u32, b: u32) -> u32;
}

pub fn mixed(a: u32, b: u32) -> u32 {
    unsafe { mix(a, b) }
}
