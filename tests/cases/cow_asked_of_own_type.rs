// A `Cow` of a type of the program, whose variant is asked, keeps its flag, and what an arm binds
// `mut` of it is a local of its own.
mod big {
    use std::borrow::Cow;

    #[derive(Clone)]
    pub struct Big {
        pub data: Vec<u64>,
    }

    fn shr2(n: Cow<'_, Big>, digits: usize) -> Big {
        let mut data = match n {
            Cow::Borrowed(n) => n.data[digits..].to_vec(),
            Cow::Owned(mut n) => {
                n.data.drain(..digits);
                n.data
            }
        };
        data.push(1);
        Big { data }
    }

    pub fn shr(n: Cow<'_, Big>, shift: usize) -> Big {
        if shift > n.data.len() {
            let mut n = match n {
                Cow::Borrowed(_) => Big { data: Vec::new() },
                Cow::Owned(mut n) => {
                    n.data.clear();
                    n
                }
            };
            n.data.push(0);
            return n;
        }
        shr2(n, shift)
    }
}

fn main() {
    let a = big::Big { data: vec![1, 2, 3] };
    for s in [1, 9] {
        println!("{:?}", big::shr(std::borrow::Cow::Borrowed(&a), s).data);
        println!("{:?}", big::shr(std::borrow::Cow::Owned(a.clone()), s).data);
    }
}
