//! A trait method called on a field that borrows a value of a type parameter.

#[derive(Clone, Copy)]
pub struct Optional {
    pub align: u32,
}

pub trait Headers: Copy {
    fn optional(&self) -> &Optional;
    fn kind(&self) -> u32 {
        self.optional().align + 1
    }
    fn named(self) -> u32;
}

#[derive(Clone, Copy)]
pub struct Small {
    optional: Optional,
}

impl Headers for Small {
    fn optional(&self) -> &Optional {
        &self.optional
    }
    fn named(self) -> u32 {
        self.optional.align * 2
    }
}

pub struct File<'data, T: Headers> {
    headers: &'data T,
}

impl<'data, T: Headers> File<'data, T> {
    pub fn alignment(&self) -> u64 {
        u64::from(self.headers.optional().align) + u64::from(self.headers.kind()) + u64::from(self.headers.named())
    }
}

fn kind_of<T: Headers>(headers: &T) -> u32 {
    headers.kind()
}

pub fn run() -> String {
    let small = Small { optional: Optional { align: 512 } };
    let file = File { headers: &small };
    format!("{} {}", file.alignment(), kind_of(file.headers))
}
