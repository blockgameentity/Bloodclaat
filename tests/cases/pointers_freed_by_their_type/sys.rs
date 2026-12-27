// What a binding of a C library declares: structs of which only pointers are known, each with another name.
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct key_st {
    _unused: [u8; 0],
}
pub type KEY = key_st;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct group_st {
    _unused: [u8; 0],
}
pub type GROUP = group_st;

unsafe extern "C" {
    #[link_name = "calloc"]
    pub fn KEY_new(count: usize, size: usize) -> *mut KEY;
    #[link_name = "calloc"]
    pub fn GROUP_new(count: usize, size: usize) -> *mut GROUP;
    #[link_name = "free"]
    pub fn KEY_free(key: *mut KEY);
    #[link_name = "free"]
    pub fn GROUP_free(group: *mut GROUP);
}
