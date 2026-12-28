//! Single shapes of what is lent and answered: past a `match` on a value there is none of, a part of what a call lends, a slice
//! that a method narrows, a text given on as `impl AsRef<[u8]>`.
enum Void {}

struct Once<T> {
    made: Vec<T>,
}

impl<T> Once<T> {
    fn get_or_try<E>(&self, f: impl FnOnce() -> Result<T, E>) -> Result<&T, E> {
        if let Some(value) = self.made.first() {
            return Ok(value);
        }
        f()?;
        Ok(&self.made[1])
    }
    fn get_or(&self, f: impl FnOnce() -> T) -> &T {
        match self.get_or_try(|| Ok::<T, Void>(f())) {
            Ok(value) => value,
            Err(void) => match void {},
        }
    }
}

struct States<T> {
    slices: T,
    ids: T,
}

fn whole(ids: &[u32]) -> &[u32] {
    ids
}

impl<T: AsRef<[u32]>> States<T> {
    fn ids(&self) -> &[u32] {
        whole(self.ids.as_ref())
    }
    fn of(&self, i: usize) -> &[u32] {
        let start = self.slices.as_ref()[i * 2] as usize;
        let len = self.slices.as_ref()[i * 2 + 1] as usize;
        &self.ids()[start..start + len]
    }
    fn from(&self, i: usize) -> &[u32] {
        &self.ids()[whole(&self.slices.as_ref()[1..])[i] as usize - 1..self.ids().len()]
    }
}

trait Take {
    fn left(&self) -> usize;
    fn copy_to(&mut self, to: &mut [u8]) -> Result<(), usize>;
    fn number(&mut self, n: usize) -> Result<u64, usize> {
        let mut buf = [0; 8];
        let at = buf.len().checked_sub(n).ok_or(n)?;
        self.copy_to(&mut buf[at..])?;
        Ok(u64::from_be_bytes(buf))
    }
}

impl Take for &[u8] {
    fn left(&self) -> usize {
        self.len()
    }
    fn copy_to(&mut self, to: &mut [u8]) -> Result<(), usize> {
        if self.len() < to.len() {
            return Err(to.len() - self.len());
        }
        to.copy_from_slice(&self[..to.len()]);
        *self = &self[to.len()..];
        Ok(())
    }
}

#[derive(Clone, Copy)]
enum Code {
    Plain,
    Turned,
}

fn decode(from: impl AsRef<[u8]>, turned: bool, to: &mut [u8]) -> Result<&[u8], usize> {
    let from = from.as_ref();
    if to.len() < from.len() {
        return Err(from.len());
    }
    let n = from.len();
    to[..n].copy_from_slice(from);
    if turned {
        to[..n].reverse();
    }
    Ok(&to[..n])
}

impl Code {
    fn decode(self, from: impl AsRef<[u8]>, to: &mut [u8]) -> Result<&[u8], usize> {
        match self {
            Self::Plain => decode(from, false, to),
            Self::Turned => decode(from, true, to),
        }
    }
}

pub fn run() -> String {
    let once = Once {
        made: vec!["one".to_string()],
    };
    let first = once.get_or(|| "two".to_string());
    let states = States {
        slices: vec![0u32, 2, 2, 1],
        ids: vec![7, 8, 9],
    };
    let bytes = [1u8, 2, 3, 4, 5];
    let mut rest = &bytes[..];
    let numbers = (
        rest.number(2),
        rest.number(1),
        rest.number(3),
        rest.number(9),
    );
    let (mut a, mut b, mut short) = ([0u8; 4], [0u8; 2], [0u8; 2]);
    format!(
        "{first} {:?} {:?} {numbers:?} {:?} {} {:?} {:?} {:?}",
        states.of(0),
        states.of(1),
        states.from(0),
        rest.left(),
        Code::Plain.decode("abc", &mut a),
        Code::Turned.decode("xy", &mut b),
        Code::Turned.decode("xyz", &mut short).is_err(),
    )
}
