//! A crate by memchr's name with the searches of its `memchr` module.

pub mod memchr {
    pub fn memchr(needle: u8, haystack: &[u8]) -> Option<usize> {
        haystack.iter().position(|&b| b == needle)
    }

    pub fn memchr2(a: u8, b: u8, haystack: &[u8]) -> Option<usize> {
        haystack.iter().position(|&x| x == a || x == b)
    }

    pub fn memchr3(a: u8, b: u8, c: u8, haystack: &[u8]) -> Option<usize> {
        haystack.iter().position(|&x| x == a || x == b || x == c)
    }

    pub fn memrchr(needle: u8, haystack: &[u8]) -> Option<usize> {
        haystack.iter().rposition(|&b| b == needle)
    }

    pub struct Memchr<'h> {
        needle: u8,
        rest: &'h [u8],
    }

    impl<'h> Iterator for Memchr<'h> {
        type Item = usize;

        // memchr counts with SIMD code of its own.
        fn count(self) -> usize {
            self.rest.iter().filter(|&&b| b == self.needle).count()
        }

        fn next(&mut self) -> Option<usize> {
            let at = memchr(self.needle, self.rest)?;
            self.rest = &self.rest[at + 1..];
            Some(at)
        }
    }

    pub fn memchr_iter(needle: u8, haystack: &[u8]) -> Memchr<'_> {
        Memchr { needle, rest: haystack }
    }
}
