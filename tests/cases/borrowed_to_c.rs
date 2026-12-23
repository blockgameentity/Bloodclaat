use std::ffi::c_void;

#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Handle(pub u64);

#[derive(Clone, Copy)]
pub struct Code(pub i32);

pub struct Table {
    pub copy: unsafe extern "C" fn(*mut c_void, *const c_void, usize) -> *mut c_void,
}

unsafe extern "C" {
    fn memcpy(to: *mut c_void, from: *const c_void, n: usize) -> *mut c_void;
}

fn read(table: &Table, to: &mut [u64], from: &[Handle]) -> Result<Code, Code> {
    unsafe {
        (table.copy)(to.as_mut_ptr().cast(), from.as_ptr().cast(), from.len() * 8);
    }
    Ok(Code(0))
}

fn main() {
    let table = Table { copy: memcpy };
    let mut to = [0u64; 3];
    let from = vec![Handle(4), Handle(5), Handle(6)];
    let code = match read(&table, &mut to, &from) {
        Ok(c) => c.0,
        Err(c) => c.0,
    };
    println!("{code} {to:?}");
}
