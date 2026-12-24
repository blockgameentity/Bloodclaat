//! Getters that answer what an `Option` field holds, one through another, written through.

pub struct Sink {
    bytes: Vec<u8>,
}

pub struct Writer {
    obj: Option<Sink>,
}

impl Writer {
    pub fn get_mut(&mut self) -> &mut Sink {
        self.obj.as_mut().unwrap()
    }
}

pub struct Encoder {
    inner: Writer,
}

impl Encoder {
    pub fn get_mut(&mut self) -> &mut Sink {
        self.inner.get_mut()
    }
}

pub fn run() -> String {
    let mut e = Encoder { inner: Writer { obj: Some(Sink { bytes: Vec::new() }) } };
    e.get_mut().bytes.push(1);
    e.inner.get_mut().bytes.push(2);
    e.get_mut().bytes.extend([3, 4]);
    format!("{:?}", e.inner.obj.map(|s| s.bytes))
}
