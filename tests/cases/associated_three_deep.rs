// A trait whose methods take a struct over what its associated type has, by a supertrait of a supertrait and
// by a type of a type: digest's CoreProxy::compose(core, buffer: Buffer<Self::Core>).
pub trait Kind {
    type Pos: Default + Clone + std::fmt::Debug;
    fn step(pos: &Self::Pos, by: u8) -> Self::Pos;
}

#[derive(Clone, Debug, Default)]
pub struct Eager;
#[derive(Clone, Debug, Default)]
pub struct Lazy;

impl Kind for Eager {
    type Pos = ();
    fn step(_pos: &(), _by: u8) {}
}

impl Kind for Lazy {
    type Pos = u8;
    fn step(pos: &u8, by: u8) -> u8 {
        pos.wrapping_add(by)
    }
}

pub struct Buffer<S, K: Kind> {
    bytes: Vec<S>,
    pos: K::Pos,
}

impl<S, K: Kind> Buffer<S, K> {
    pub fn new() -> Self {
        Buffer { bytes: Vec::new(), pos: Default::default() }
    }

    pub fn push(&mut self, s: S) {
        self.bytes.push(s);
        self.pos = K::step(&self.pos, 3);
    }
}

pub trait SizeUser {
    type Size: Clone + std::fmt::Debug;
}

pub trait SmallUser: SizeUser<Size = <Self as SmallUser>::Same> {
    type Same;
    fn small(&self) -> bool;
}

pub trait KindUser: SmallUser {
    type Kind: Kind;
}

pub type BufferOf<C> = Buffer<<C as SizeUser>::Size, <C as KindUser>::Kind>;

pub trait Proxy {
    type Core: KindUser;
    fn compose(core: Self::Core, buffer: BufferOf<Self::Core>) -> Self;
    fn decompose(self) -> (Self::Core, BufferOf<Self::Core>);
}

macro_rules! core {
    ($core:ident, $whole:ident, $size:ty, $kind:ty) => {
        #[derive(Clone, Debug)]
        pub struct $core(pub u32);
        impl SizeUser for $core {
            type Size = $size;
        }
        impl SmallUser for $core {
            type Same = $size;
            fn small(&self) -> bool {
                self.0 < 9
            }
        }
        impl KindUser for $core {
            type Kind = $kind;
        }
        pub struct $whole {
            core: $core,
            buffer: BufferOf<$core>,
        }
        impl Proxy for $whole {
            type Core = $core;
            fn compose(core: $core, buffer: BufferOf<$core>) -> Self {
                $whole { core, buffer }
            }
            fn decompose(self) -> ($core, BufferOf<$core>) {
                (self.core, self.buffer)
            }
        }
    };
}

core!(FirstCore, First, u16, Eager);
core!(SecondCore, Second, String, Lazy);

pub fn run() -> String {
    let mut a: BufferOf<FirstCore> = Buffer::new();
    a.push(7);
    let mut b: BufferOf<SecondCore> = Buffer::new();
    b.push("x".to_string());
    b.push("y".to_string());
    let (core, buffer) = First::compose(FirstCore(3), a).decompose();
    let (other, held) = Second::compose(SecondCore(12), b).decompose();
    format!("{:?} {} {:?} {:?} {:?} {} {:?} {:?}", core, core.small(), buffer.bytes, buffer.pos, other, other.small(), held.bytes, held.pos)
}
