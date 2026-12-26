// A trait that a type has once for each thing it can be asked for, pairs among them, as ring asks what a processor can.
#[derive(Clone, Copy, Debug)]
pub struct Aes(u32);
#[derive(Clone, Copy, Debug)]
pub struct Clmul(u32);
#[derive(Clone, Copy, Debug)]
pub struct Avx(u32);

pub struct Values(u32);
pub struct Features(u32);

impl Features {
    fn values(&self) -> Values {
        Values(self.0)
    }
}

pub trait GetFeature<T> {
    fn get_feature(&self) -> Option<T>;
}

macro_rules! features {
    ($($name:ident $bit:expr),*) => {
        $(impl GetFeature<$name> for Values {
            fn get_feature(&self) -> Option<$name> {
                if self.0 & $bit == $bit { Some($name($bit)) } else { None }
            }
        })*
    };
}
features!(Aes 1, Clmul 2, Avx 4);

impl GetFeature<()> for Values {
    fn get_feature(&self) -> Option<()> {
        Some(())
    }
}

impl<A, B> GetFeature<(A, B)> for Values
where
    Values: GetFeature<A>,
    Values: GetFeature<B>,
{
    fn get_feature(&self) -> Option<(A, B)> {
        match (self.get_feature(), self.get_feature()) {
            (Some(a), Some(b)) => Some((a, b)),
            _ => None,
        }
    }
}

impl<F> GetFeature<F> for Features
where
    Values: GetFeature<F>,
{
    fn get_feature(&self) -> Option<F> {
        self.values().get_feature()
    }
}

fn pick(cpu: &Features) -> String {
    if let Some((aes, avx)) = cpu.get_feature() {
        let (aes, avx): (Aes, Avx) = (aes, avx);
        return format!("{aes:?} {avx:?}");
    }
    let clmul: Option<Clmul> = cpu.get_feature();
    let none: Option<()> = cpu.get_feature();
    format!("{clmul:?} {none:?}")
}

pub fn run() -> String {
    (0..8).map(|n| pick(&Features(n))).collect::<Vec<_>>().join("\n")
}
