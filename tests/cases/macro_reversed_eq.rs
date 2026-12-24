// Both halves of a comparison a macro writes on one line, as winnow's `impl_partial_eq`: the one
// for `str` is found by its signature, its receiver having no name of its own.
#[derive(PartialEq, Eq)]
struct Name {
    text: Vec<u8>,
}

impl Name {
    fn bytes(&self) -> &[u8] {
        &self.text
    }
}

macro_rules! same {
    ($lhs:ty, $rhs:ty) => {
        impl<'a> PartialEq<$rhs> for $lhs {
            fn eq(&self, other: &$rhs) -> bool {
                let left: &[u8] = self.as_ref();
                let right: &[u8] = other.as_ref();
                left == right
            }
        }

        impl<'a> PartialEq<$lhs> for $rhs {
            fn eq(&self, other: &$lhs) -> bool {
                let left: &[u8] = self.as_ref();
                let right: &[u8] = other.as_ref();
                left == right
            }
        }
    };
}

impl AsRef<[u8]> for Name {
    fn as_ref(&self) -> &[u8] {
        &self.text
    }
}

same!(Name, str);
same!(Name, &'a str);

fn main() {
    let n = Name { text: b"ab".to_vec() };
    println!("{} {} {}", n == *"ab", "ab" == n, n == "cd");
}
