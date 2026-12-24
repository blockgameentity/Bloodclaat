struct Name(String);

impl Drop for Name {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

#[repr(C)]
struct Blob {
    refs: u32,
    data: Vec<u8>,
    name: Name,
}

fn size(this: *const Blob) -> usize {
    let blob = unsafe { &*this };
    blob.data.len()
}

fn main() {
    let made = Box::into_raw(Box::new(Blob { refs: 1, data: vec![1, 2, 3], name: Name("a".to_string()) }));
    println!("{}", std::mem::size_of::<Blob>());
    println!("{}", size(made));
    unsafe { (*made).data.push(4) };
    println!("{} {}", size(made), unsafe { &*made }.data[3]);
    println!("{}", unsafe { &(*made).name }.0);
    drop(unsafe { Box::from_raw(made) });
    println!("end");
}
