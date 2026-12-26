// A slice that a call lends, held in a local, measured and answered, as ring's PartialBlock::input.
pub struct Overlapping<'o, T> {
    in_out: &'o mut [T],
    src: core::ops::RangeFrom<usize>,
}

impl<T> Overlapping<'_, T> {
    pub fn input(&self) -> &[T] {
        self.in_out.get(self.src.clone()).unwrap_or_else(|| {
            unreachable!()
        })
    }
}

pub struct Partial<'i, T, const N: usize> {
    in_out: Overlapping<'i, T>,
}

impl<T, const N: usize> Partial<'_, T, N> {
    pub fn input(&self) -> &[T] {
        let r = self.in_out.input();
        if r.len() >= N {
            unreachable!()
        }
        r
    }

    pub fn len(&self) -> usize {
        self.input().len()
    }
}

pub fn run() -> String {
    let mut bytes = [1u8, 2, 3, 4, 5];
    let mut wide = vec![7u32, 8, 9];
    let a: Partial<u8, 4> = Partial { in_out: Overlapping { in_out: &mut bytes, src: 2.. } };
    let b: Partial<u32, 3> = Partial { in_out: Overlapping { in_out: &mut wide, src: 1.. } };
    format!("{:?} {} {:?} {}", a.input(), a.len(), b.input(), b.len())
}
