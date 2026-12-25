// A generic default method taking `self`, where `Self` is `&mut Ser`: the caller keeps what it
// lent, as serde_json's `collect_seq` called by `Vec::serialize`.
trait Put: Sized {
    fn one(self, n: u32) -> Result<(), String>;

    fn all<T: AsRef<[u32]>>(self, items: T) -> Result<(), String> {
        let mut sum = 0;
        for &n in items.as_ref() {
            sum += n;
        }
        self.one(sum)
    }
}

struct Ser {
    out: Vec<u32>,
}

impl<'a> Put for &'a mut Ser {
    fn one(self, n: u32) -> Result<(), String> {
        self.out.push(n);
        Ok(())
    }
}

fn write<S: Put>(items: &[u32], to: S) -> Result<(), String> {
    to.all(items)
}

fn main() {
    let mut ser = Ser { out: Vec::new() };
    let first = write(&[1, 2], &mut ser);
    let second = write(&[3, 4, 5], &mut ser);
    println!("{:?} {:?} {:?}", first, second, ser.out);
}
