struct Memory {
    bytes: Vec<u8>,
    tag: Option<u64>,
}

enum Backing {
    Own(Memory),
    Placed { offset: u64 },
}

#[repr(C)]
struct Resource {
    refs: u32,
    backing: Backing,
    memory: Option<Memory>,
    after: u64,
}

const _: () = assert!(std::mem::offset_of!(Resource, refs) == 0);

fn show(this: *const Resource) {
    let resource = unsafe { &*this };
    match &resource.backing {
        Backing::Own(m) => println!("own {} {:?}", m.bytes.len(), m.tag),
        Backing::Placed { offset } => println!("placed {offset}"),
    }
    println!("{} {}", resource.memory.is_some(), resource.after);
}

fn main() {
    let first = Box::into_raw(Box::new(Resource {
        refs: 1,
        backing: Backing::Own(Memory { bytes: vec![1, 2], tag: Some(3) }),
        memory: None,
        after: 5,
    }));
    let second = Box::into_raw(Box::new(Resource {
        refs: 1,
        backing: Backing::Placed { offset: 40 },
        memory: Some(Memory { bytes: vec![], tag: None }),
        after: 6,
    }));
    show(first);
    show(second);
    unsafe { (*first).after += 1 };
    unsafe { (*first).memory = Some(Memory { bytes: vec![9], tag: None }) };
    show(first);
    drop(unsafe { Box::from_raw(first) });
    drop(unsafe { Box::from_raw(second) });
}
