// A struct of pointers built from reference parameters, and a parameter's address handed on as a
// number, as exception dispatch does: what is written through them reaches the caller's values.
#[repr(C)]
#[derive(Clone, Copy)]
struct Record {
    code: u32,
    flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Pointers {
    record: *mut Record,
    context: *mut Record,
}

unsafe extern "C" fn handler(info: *mut Pointers) -> i32 {
    unsafe {
        (*(*info).record).flags += 1;
        (*(*info).context).code += (*(*info).record).code;
    }
    0
}

unsafe extern "C" fn bump(at: u64) {
    unsafe { (*(at as *mut Record)).flags += 10 };
}

fn vectored(record: &mut Record, context: &mut Record) -> i32 {
    let call: unsafe extern "C" fn(*mut Pointers) -> i32 = handler;
    let mut info = Pointers { record, context };
    unsafe { call(&mut info) }
}

fn numbered(record: &mut Record) {
    let call: unsafe extern "C" fn(u64) = bump;
    unsafe { call(record as *mut _ as u64) };
}

fn main() {
    let mut record = Record { code: 5, flags: 0 };
    let mut context = Record { code: 100, flags: 0 };
    let answer = vectored(&mut record, &mut context);
    numbered(&mut record);
    println!("{answer} {} {} {}", record.flags, context.code, context.flags);
}
