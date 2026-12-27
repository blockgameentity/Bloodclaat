// `Read` and `Write` of `&TcpStream`, `&UnixStream` and `&File`: a function hands the stream it holds to a closure by
// `&`, as mio's `IoSource::do_io`, and a method of `&self` writes to a file.
use std::fs::File;
use std::io::{self, Read, Seek, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::net::UnixStream;

struct Source<T> {
    io: T,
    calls: std::cell::Cell<u32>,
}

impl<T> Source<T> {
    fn new(io: T) -> Self {
        Source { io, calls: std::cell::Cell::new(0) }
    }
    fn do_io<F, R>(&self, f: F) -> io::Result<R>
    where
        F: FnOnce(&T) -> io::Result<R>,
    {
        self.calls.set(self.calls.get() + 1);
        f(&self.io)
    }
}

struct Stream {
    inner: Source<TcpStream>,
}

impl Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.inner.do_io(|mut inner| inner.read(buf))
    }
}

impl Write for Stream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.inner.do_io(|mut inner| inner.write(buf))
    }
    fn flush(&mut self) -> io::Result<()> {
        self.inner.do_io(|mut inner| inner.flush())
    }
}

struct Waker {
    fd: File,
}

impl Waker {
    fn wake(&self) -> io::Result<()> {
        let buf: [u8; 8] = 1u64.to_ne_bytes();
        match (&self.fd).write(&buf) {
            Ok(_) => Ok(()),
            Err(ref err) if err.kind() == io::ErrorKind::WouldBlock => self.wake(),
            Err(err) => Err(err),
        }
    }
}

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let mut client = Stream { inner: Source::new(TcpStream::connect(listener.local_addr()?)?) };
    let (mut server, _) = listener.accept()?;
    println!("{}", client.write(b"hello")?);
    client.flush()?;
    let mut five = [0u8; 5];
    server.read_exact(&mut five)?;
    println!("{:?}", std::str::from_utf8(&five).unwrap());
    server.write_all(b"back again")?;
    let mut four = [0u8; 4];
    println!("{} {:?}", client.read(&mut four)?, four);
    println!("{} {:?}", client.read(&mut four)?, four);
    println!("{}", client.inner.calls.get());

    let (a, b) = UnixStream::pair()?;
    let (a, b) = (Source::new(a), Source::new(b));
    println!("{}", a.do_io(|mut s| s.write(b"pair"))?);
    println!("{} {:?}", b.do_io(|mut s| s.read(&mut four))?, four);

    let path = std::env::temp_dir().join(format!("shared-handle-{}", std::process::id()));
    let waker = Waker { fd: File::options().read(true).write(true).create_new(true).open(&path)? };
    waker.wake()?;
    waker.wake()?;
    let mut file = &waker.fd;
    println!("{}", file.stream_position()?);
    file.rewind()?;
    let mut all = Vec::new();
    println!("{} {:?}", file.read_to_end(&mut all)?, all.iter().map(|b| *b as u32).sum::<u32>());
    std::fs::remove_file(&path)
}
