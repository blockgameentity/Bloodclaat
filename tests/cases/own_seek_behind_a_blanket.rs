// A cursor of its own that reads and seeks as std's traits ask, given to a trait that everything that does so has:
// zune-core's `ZCursor` and `ZByteReaderTrait`.
use std::io::{self, BufRead, Read, Seek, SeekFrom};

struct ZCursor<T> {
    stream: T,
    position: usize,
}

impl<T: AsRef<[u8]>> ZCursor<T> {
    fn new(stream: T) -> ZCursor<T> {
        ZCursor { stream, position: 0 }
    }
    fn split(&self) -> (&[u8], &[u8]) {
        let slice = self.stream.as_ref();
        let pos = self.position.min(slice.len());
        slice.split_at(pos)
    }
}

impl<T: AsRef<[u8]>> Read for ZCursor<T> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let rest = ZCursor::split(self).1;
        let n = rest.len().min(buf.len());
        buf[..n].copy_from_slice(&rest[..n]);
        self.position += n;
        Ok(n)
    }
}

impl<T: AsRef<[u8]>> BufRead for ZCursor<T> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        Ok(ZCursor::split(self).1)
    }
    fn consume(&mut self, amount: usize) {
        self.position += amount;
    }
}

impl<T: AsRef<[u8]>> Seek for ZCursor<T> {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        let (base_pos, offset) = match pos {
            SeekFrom::Start(n) => {
                self.position = n as usize;
                return Ok(n);
            }
            SeekFrom::End(n) => (self.stream.as_ref().len(), n as isize),
            SeekFrom::Current(n) => (self.position, n as isize),
        };
        match base_pos.checked_add_signed(offset) {
            Some(n) => {
                self.position = n;
                Ok(self.position as u64)
            }
            None => Err(io::Error::other("Negative seek")),
        }
    }
}

trait ByteReader {
    fn read_byte(&mut self) -> u8;
    fn peek_bytes(&mut self, buf: &mut [u8]) -> io::Result<usize>;
    fn is_eof(&mut self) -> io::Result<bool>;
    fn place(&mut self) -> io::Result<u64>;
    fn skip_to(&mut self, to: SeekFrom) -> io::Result<u64>;
}

impl<T: BufRead + Seek> ByteReader for T {
    fn read_byte(&mut self) -> u8 {
        let mut buf = [0];
        let _ = self.read(&mut buf);
        buf[0]
    }
    fn peek_bytes(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.read(buf)?;
        self.seek(SeekFrom::Current(-(n as i64)))?;
        Ok(n)
    }
    fn is_eof(&mut self) -> io::Result<bool> {
        self.fill_buf().map(|b| b.is_empty())
    }
    fn place(&mut self) -> io::Result<u64> {
        self.stream_position()
    }
    fn skip_to(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.seek(to)
    }
}

struct Reader<R> {
    inner: R,
}

impl<R: ByteReader> Reader<R> {
    fn word(&mut self) -> u16 {
        let high = self.inner.read_byte() as u16;
        high << 8 | self.inner.read_byte() as u16
    }
    fn look(&mut self) -> io::Result<(Vec<u8>, u64)> {
        let mut buf = [0u8; 3];
        let n = self.inner.peek_bytes(&mut buf)?;
        Ok((buf[..n].to_vec(), self.inner.place()?))
    }
}

fn walk<R: ByteReader>(inner: R) {
    let mut r = Reader { inner };
    println!("{} {:?}", r.word(), r.look().unwrap());
    println!("{:?} {:?}", r.inner.skip_to(SeekFrom::End(-1)).unwrap(), r.inner.is_eof().unwrap());
    println!("{} {:?}", r.inner.read_byte(), r.inner.is_eof().unwrap());
    println!("{:?}", r.inner.skip_to(SeekFrom::Current(-100)).is_err());
}

fn main() {
    let list = vec![1u8, 2, 3, 4, 5];
    walk(ZCursor::new(list.clone()));
    walk(ZCursor::new(list));
    let mut own = ZCursor::new(vec![9u8, 8, 7]);
    println!("{:?} {:?}", own.seek(SeekFrom::Start(2)).unwrap(), own.stream_position().unwrap());
    own.rewind().unwrap();
    println!("{:?}", own.position);
}
