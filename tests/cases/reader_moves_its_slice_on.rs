//! Readers over bytes that move on by setting the slice they keep to what is left of it.

struct Reader<'a> {
    left: &'a [u8],
    count: usize,
}

impl<'a> Reader<'a> {
    fn byte(&mut self) -> Option<u8> {
        let (first, rest) = self.left.split_first()?;
        self.left = rest;
        self.count += 1;
        Some(*first)
    }

    fn last(&mut self) -> Result<u8, String> {
        let (last, rest) = self.left.split_last().ok_or_else(|| "empty".to_string())?;
        self.left = rest;
        Ok(*last)
    }

    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if n > self.left.len() {
            return None;
        }
        let (head, rest) = self.left.split_at(n);
        self.left = rest;
        self.count += head.len();
        Some(head)
    }

    fn skip(&mut self, byte: u8) -> bool {
        if let Some((first, rest)) = self.left.split_first() {
            if *first == byte {
                self.left = rest;
                return true;
            }
        }
        false
    }

    fn sum(&mut self) -> u32 {
        let mut sum = 0;
        while let Some((first, rest)) = self.left.split_first() {
            sum += u32::from(*first);
            self.left = rest;
        }
        sum
    }
}

fn main() {
    let bytes = vec![1, 2, 3, 4, 5, 6, 7];
    let mut reader = Reader { left: &bytes, count: 0 };
    println!("{:?} {:?}", reader.byte(), reader.last());
    println!("{} {}", reader.skip(9), reader.skip(2));
    let head = reader.take(2);
    println!("{head:?} {:?} {:?}", reader.take(9), reader.left);
    println!("{} {}", reader.sum(), reader.count);
    println!("{:?} {:?} {}", reader.byte(), reader.last(), bytes.len());
}
