// A `Copy` error of any type handed on to what keeps it, and one that is a text, as ring's der::nested with KeyRejected.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rejected(&'static str);

impl Rejected {
    fn invalid() -> Self {
        Rejected("invalid")
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unspecified;

pub struct Input {
    value: Vec<u8>,
}

impl Input {
    fn read_all<R, E>(&self, incomplete: E, read: impl FnOnce(&[u8]) -> Result<(R, usize), E>) -> Result<R, E> {
        let (r, n) = read(&self.value)?;
        if n == self.value.len() { Ok(r) } else { Err(incomplete) }
    }
}

fn first(input: &Input) -> Result<Input, Unspecified> {
    if input.value.len() < 2 { Err(Unspecified) } else { Ok(Input { value: input.value[1..].to_vec() }) }
}

fn nested<F, R, E: Copy>(input: &Input, error: E, decoder: F) -> Result<R, E>
where
    F: FnOnce(&[u8]) -> Result<(R, usize), E>,
{
    let inner = first(input).map_err(|_| error)?;
    inner.read_all(error, decoder)
}

fn sum(input: &[u8], n: usize) -> (u32, usize) {
    (input[..n].iter().map(|b| u32::from(*b)).sum(), n)
}

pub fn run() -> String {
    let all = Input { value: vec![1, 2, 3, 4] };
    let one = Input { value: vec![1] };
    let a = nested(&all, Rejected::invalid(), |v| Ok(sum(v, 3)));
    let b = nested(&all, Rejected::invalid(), |v| Ok(sum(v, 2)));
    let c = nested(&one, Rejected("short"), |v| Ok(sum(v, 0)));
    let d = nested(&all, Unspecified, |v| if v[0] == 2 { Err(Unspecified) } else { Ok(sum(v, 1)) });
    let e = all.read_all(Rejected("outer"), |_| {
        let n: u32 = nested(&all, Rejected("inner"), |v| Ok(sum(v, 3)))?;
        Ok((n, 4))
    });
    format!("{a:?} {b:?} {c:?} {d:?} {e:?}")
}
