use std::io::Write;

mod private {
    pub trait Sealed {}
    impl<T: Sealed + ?Sized> Sealed for &mut T {}
    impl Sealed for std::io::Stdout {}
    impl Sealed for std::io::StdoutLock<'_> {}
}

/// Asked of a stream held as `&dyn`.
pub trait IsWide: private::Sealed {
    fn is_wide(&self) -> bool;
}

impl IsWide for std::io::Stdout {
    fn is_wide(&self) -> bool {
        true
    }
}

impl IsWide for std::io::StdoutLock<'_> {
    fn is_wide(&self) -> bool {
        false
    }
}

pub trait RawStream: Write + IsWide + private::Sealed {}

impl RawStream for std::io::Stdout {}
impl RawStream for std::io::StdoutLock<'_> {}

pub trait AsLocked: private::Sealed {
    type Write<'w>: RawStream + 'w
    where
        Self: 'w;

    fn as_locked(&mut self) -> Self::Write<'_>;
}

impl AsLocked for std::io::StdoutLock<'static> {
    type Write<'w> = &'w mut Self;

    fn as_locked(&mut self) -> Self::Write<'_> {
        self
    }
}

impl<T: IsWide + ?Sized> IsWide for &mut T {
    fn is_wide(&self) -> bool {
        (**self).is_wide()
    }
}

impl<T: RawStream + ?Sized> RawStream for &mut T {}

impl AsLocked for std::io::Stdout {
    type Write<'w> = std::io::StdoutLock<'w>;

    fn as_locked(&mut self) -> Self::Write<'_> {
        self.lock()
    }
}

/// Drops what stands between `<` and `>`, over several writes too.
#[derive(Default)]
pub struct Strip {
    inside: bool,
    seen: usize,
}

pub struct StripIter<'s> {
    bytes: &'s [u8],
    inside: &'s mut bool,
    seen: &'s mut usize,
}

impl Strip {
    pub fn strip_next<'s>(&'s mut self, bytes: &'s [u8]) -> StripIter<'s> {
        StripIter { bytes, inside: &mut self.inside, seen: &mut self.seen }
    }
}

impl<'s> Iterator for StripIter<'s> {
    type Item = &'s [u8];

    fn next(&mut self) -> Option<Self::Item> {
        next_bytes(&mut self.bytes, self.inside, self.seen)
    }
}

fn next_bytes<'s>(bytes: &mut &'s [u8], inside: &mut bool, seen: &mut usize) -> Option<&'s [u8]> {
    while let Some(first) = bytes.first() {
        match first {
            b'<' => *inside = true,
            b'>' => *inside = false,
            _ if !*inside => break,
            _ => *seen += 1,
        }
        *bytes = &bytes[1..];
    }
    let end = bytes.iter().position(|b| *b == b'<').unwrap_or(bytes.len());
    let (part, rest) = bytes.split_at(end);
    *bytes = rest;
    if part.is_empty() { None } else { Some(part) }
}

fn write_all(raw: &mut dyn Write, state: &mut Strip, buf: &[u8]) -> std::io::Result<()> {
    for part in state.strip_next(buf) {
        raw.write_all(part)?;
    }
    Ok(())
}

pub struct Auto<S: RawStream> {
    inner: Inner<S>,
}

enum Inner<S: RawStream> {
    Pass(S),
    Strip(S, Strip),
}

fn choice(raw: &dyn RawStream) -> bool {
    raw.is_wide()
}

impl<S: RawStream> Auto<S> {
    pub fn new(raw: S) -> Self {
        let wide = Self::choice(&raw);
        Self::with(raw, !wide)
    }

    pub fn with(raw: S, strip: bool) -> Self {
        let inner = if strip { Inner::Strip(raw, Strip::default()) } else { Inner::Pass(raw) };
        Self { inner }
    }

    pub fn choice(raw: &S) -> bool {
        choice(raw)
    }

    pub fn dropped(&self) -> Option<usize> {
        match &self.inner {
            Inner::Pass(_) => None,
            Inner::Strip(_, state) => Some(state.seen),
        }
    }
}

impl<S> Write for Auto<S>
where
    S: RawStream + AsLocked,
{
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.write_all(buf)?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match &mut self.inner {
            Inner::Pass(w) => w.as_locked().flush(),
            Inner::Strip(w, _) => w.as_locked().flush(),
        }
    }

    fn write_all(&mut self, buf: &[u8]) -> std::io::Result<()> {
        match &mut self.inner {
            Inner::Pass(w) => w.as_locked().write_all(buf),
            Inner::Strip(w, state) => write_all(&mut w.as_locked(), state, buf),
        }
    }
}
