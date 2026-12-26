// A trait with provided methods for `&[u8]` and `&mut T`, as bytes' `Buf`, called on a slice, on a struct
// and through a parameter.
pub struct Rest {
    data: Vec<u8>,
    at: usize,
}

impl Rest {
    fn new(data: Vec<u8>) -> Rest {
        Rest { data, at: 0 }
    }
}

#[derive(Debug, PartialEq)]
pub struct TryGetError {
    pub requested: usize,
    pub available: usize,
}

fn panic_advance(e: &TryGetError) -> ! {
    panic!("advance out of bounds: {} of {}", e.requested, e.available)
}

macro_rules! buf_try_get {
    ($this:ident, $typ:tt::$conv:tt) => {{
        const SIZE: usize = core::mem::size_of::<$typ>();
        if $this.remaining() < SIZE {
            return Err(TryGetError { requested: SIZE, available: $this.remaining() });
        }
        if let Some(ret) = $this.chunk().get(..SIZE).map(|src| $typ::$conv(src.try_into().unwrap())) {
            $this.advance(SIZE);
            return Ok(ret);
        }
        let mut buf = [0; SIZE];
        $this.copy_to_slice(&mut buf);
        Ok($typ::$conv(buf))
    }};
}

pub trait Buf {
    fn remaining(&self) -> usize;
    fn chunk(&self) -> &[u8];
    fn advance(&mut self, cnt: usize);

    fn has_remaining(&self) -> bool {
        self.remaining() > 0
    }

    fn copy_to_slice(&mut self, dst: &mut [u8]) {
        self.try_copy_to_slice(dst).unwrap_or_else(|error| panic_advance(&error));
    }

    fn try_copy_to_slice(&mut self, mut dst: &mut [u8]) -> Result<(), TryGetError> {
        if self.remaining() < dst.len() {
            return Err(TryGetError { requested: dst.len(), available: self.remaining() });
        }
        while !dst.is_empty() {
            let src = self.chunk();
            let cnt = usize::min(src.len(), dst.len());
            dst[..cnt].copy_from_slice(&src[..cnt]);
            dst = &mut dst[cnt..];
            self.advance(cnt);
        }
        Ok(())
    }

    fn get_u8(&mut self) -> u8 {
        if self.remaining() < 1 {
            panic_advance(&TryGetError { requested: 1, available: 0 })
        }
        let ret = self.chunk()[0];
        self.advance(1);
        ret
    }

    fn try_get_u16(&mut self) -> Result<u16, TryGetError> {
        buf_try_get!(self, u16::from_be_bytes)
    }

    fn copy_to_vec(&mut self, len: usize) -> Vec<u8> {
        if self.remaining() < len {
            panic_advance(&TryGetError { requested: len, available: self.remaining() });
        }
        let mut out = vec![0; len];
        self.copy_to_slice(&mut out);
        out
    }
}

macro_rules! deref_forward_buf {
    () => {
        fn remaining(&self) -> usize {
            (**self).remaining()
        }
        fn chunk(&self) -> &[u8] {
            (**self).chunk()
        }
        fn advance(&mut self, cnt: usize) {
            (**self).advance(cnt)
        }
        fn get_u8(&mut self) -> u8 {
            (**self).get_u8()
        }
        fn try_get_u16(&mut self) -> Result<u16, TryGetError> {
            (**self).try_get_u16()
        }
        fn has_remaining(&self) -> bool {
            (**self).has_remaining()
        }
        fn copy_to_slice(&mut self, dst: &mut [u8]) {
            (**self).copy_to_slice(dst)
        }
        fn try_copy_to_slice(&mut self, dst: &mut [u8]) -> Result<(), TryGetError> {
            (**self).try_copy_to_slice(dst)
        }
        fn copy_to_vec(&mut self, len: usize) -> Vec<u8> {
            (**self).copy_to_vec(len)
        }
    };
}

impl<T: Buf + ?Sized> Buf for &mut T {
    deref_forward_buf!();
}

impl<T: Buf + ?Sized> Buf for Box<T> {
    deref_forward_buf!();
}

impl Buf for &[u8] {
    fn remaining(&self) -> usize {
        self.len()
    }
    fn chunk(&self) -> &[u8] {
        self
    }
    fn advance(&mut self, cnt: usize) {
        if self.len() < cnt {
            panic_advance(&TryGetError { requested: cnt, available: self.len() });
        }
        *self = &self[cnt..];
    }
    fn copy_to_slice(&mut self, dst: &mut [u8]) {
        if self.len() < dst.len() {
            panic_advance(&TryGetError { requested: dst.len(), available: self.len() });
        }
        dst.copy_from_slice(&self[..dst.len()]);
        self.advance(dst.len());
    }
}

impl Buf for Rest {
    fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.at)
    }
    fn chunk(&self) -> &[u8] {
        &self.data[self.data.len().min(self.at)..]
    }
    fn advance(&mut self, cnt: usize) {
        self.at += cnt;
    }
}

fn sum<B: Buf>(mut b: B) -> u32 {
    let mut all = 0;
    while b.has_remaining() {
        all = all * 7 + u32::from(b.get_u8());
    }
    all
}

pub fn run() -> String {
    let mut out = String::new();
    let mut b: &[u8] = &[1, 2, 3, 4, 5, 6, 7];
    out.push_str(&format!("{} {:?}\n", b.get_u8(), b.try_get_u16()));
    let mut two = [0u8; 2];
    b.copy_to_slice(&mut two);
    out.push_str(&format!("{two:?} {} {:?}\n", b.remaining(), b.copy_to_vec(1)));
    let mut part = [0u8; 3];
    out.push_str(&format!("{:?} {:?}\n", b.try_copy_to_slice(&mut part), b.try_get_u16()));
    out.push_str(&format!("{:?}\n", b.try_get_u16()));
    let mut c = Rest::new(vec![9u8, 8, 7, 6]);
    out.push_str(&format!("{} {:?} {:?}\n", c.get_u8(), c.try_get_u16(), c.try_get_u16()));
    let mut boxed = Box::new(Rest::new(vec![5u8, 4, 3]));
    out.push_str(&format!("{} {:?}\n", boxed.get_u8(), boxed.try_get_u16()));
    out.push_str(&format!("{}\n", sum(Rest::new(vec![1u8, 2, 3]))));
    out
}
