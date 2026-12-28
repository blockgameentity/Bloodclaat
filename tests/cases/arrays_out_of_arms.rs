//! Arms that answer the array each of them bound, as one slice kept in what the function gives back: a scheme's `iv`.
#[derive(Clone, Copy, Debug)]
enum Scheme<'a> {
    Short { iv: &'a [u8; 4] },
    Long { iv: &'a [u8; 8] },
    Wide { iv: &'a [u8; 8] },
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Octets<'a> {
    inner: &'a [u8],
}

impl<'a> Octets<'a> {
    fn new(inner: &'a [u8]) -> Result<Self, String> {
        if inner.len() > 7 && inner[0] == 0 {
            return Err(format!("{} bytes from 0", inner.len()));
        }
        Ok(Octets { inner })
    }
}

#[derive(Debug, PartialEq)]
struct Named<'a> {
    name: u32,
    parameters: Option<Octets<'a>>,
}

impl<'a> Scheme<'a> {
    fn name(&self) -> u32 {
        match self {
            Scheme::Short { .. } => 1,
            Scheme::Long { .. } => 2,
            Scheme::Wide { .. } => 3,
        }
    }
}

impl<'a> TryFrom<Scheme<'a>> for Named<'a> {
    type Error = String;

    fn try_from(scheme: Scheme<'a>) -> Result<Self, String> {
        let parameters = Octets::new(match scheme {
            Scheme::Short { iv } => iv,
            Scheme::Long { iv } => iv,
            Scheme::Wide { iv } => iv,
        })?;
        Ok(Named { name: scheme.name(), parameters: Some(parameters) })
    }
}

fn deep(n: u64) -> u64 {
    let filled = [n; 64];
    if n == 0 { filled[3] } else { deep(n - 1) + filled[5] }
}

fn total(scheme: Scheme) -> u64 {
    let bytes: &[u8] = match scheme {
        Scheme::Short { iv } => iv,
        Scheme::Long { iv } | Scheme::Wide { iv } => iv,
    };
    bytes.iter().map(|b| *b as u64).sum()
}

fn main() {
    let short = [9, 8, 7, 6];
    let long = [1, 2, 3, 4, 5, 6, 7, 8];
    let zero = [0u8; 8];
    for scheme in [Scheme::Short { iv: &short }, Scheme::Long { iv: &long }, Scheme::Wide { iv: &zero }, Scheme::Wide { iv: &long }] {
        let named = Named::try_from(scheme);
        let filled = deep(40);
        println!("{named:?} {filled} {}", total(scheme));
    }
}
