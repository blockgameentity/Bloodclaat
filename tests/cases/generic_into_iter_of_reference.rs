//! A generic function walking `&Source`, whose `IntoIterator` is the program's own and answers `Chars`.

struct Wrapper<'a>(&'a str);

impl<'a, 'b> IntoIterator for &'a Wrapper<'b> {
    type Item = char;
    type IntoIter = std::str::Chars<'b>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.chars()
    }
}

fn shared<'a, 'b, A, B, X, Y>(a: &'a A, b: &'b B) -> (usize, usize, usize)
where
    &'a A: IntoIterator<Item = X>,
    &'b B: IntoIterator<Item = Y>,
    X: PartialEq<Y>,
{
    let a_len = a.into_iter().count();
    let mut flags = vec![false; b.into_iter().count()];
    let mut matches = 0;
    for (i, x) in a.into_iter().enumerate() {
        for (j, y) in b.into_iter().enumerate().take(i + 2) {
            if x == y && !flags[j] {
                flags[j] = true;
                matches += 1;
                break;
            }
        }
    }
    let mut same = 0;
    let mut others = flags.iter().zip(b);
    for (flag, x) in flags.iter().zip(a) {
        if *flag {
            if let Some((_, y)) = others.next() {
                if x == y {
                    same += 1;
                }
            }
        }
    }
    (a_len, matches, same)
}

fn main() {
    println!("{:?}", shared(&Wrapper("martha"), &Wrapper("marhta")));
    println!("{:?}", shared(&Wrapper(""), &Wrapper("x")));
}
