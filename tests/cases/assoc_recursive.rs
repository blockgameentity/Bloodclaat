trait Error: Clone {
    type Inner;
    fn code(&self) -> u32;
    fn into_inner(self) -> Self::Inner;
}

#[derive(Clone)]
struct Plain(u32);

impl Error for Plain {
    type Inner = Plain;
    fn code(&self) -> u32 {
        self.0
    }
    fn into_inner(self) -> Plain {
        self
    }
}

#[derive(Clone)]
struct Wrapped(Plain);

impl Error for Wrapped {
    type Inner = Plain;
    fn code(&self) -> u32 {
        1 + self.0.code()
    }
    fn into_inner(self) -> Plain {
        self.0
    }
}

fn inner_code<E: Error>(e: E) -> u32
where
    E::Inner: Error,
{
    e.into_inner().code()
}

pub fn run() -> String {
    format!("{} {}", inner_code(Plain(7)), inner_code(Wrapped(Plain(3))))
}
