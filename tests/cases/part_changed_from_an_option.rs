// An `Option` of a `&mut` to a struct that itself holds a `&mut` buffer, handed down and taken apart in an arm.
struct Part<'a> {
    buffer: &'a mut Vec<u8>,
    filled: &'a mut usize,
}

#[derive(Clone, Copy)]
enum Kind {
    Head,
    Tail,
}

struct Sink {
    pending: Vec<u8>,
}

impl Sink {
    fn finish(&mut self, to: &mut Part<'_>) -> bool {
        let done = self.pending.is_empty();
        to.buffer.append(&mut self.pending);
        *to.filled = to.buffer.len();
        done
    }

    fn step(&mut self, kind: Kind, part: Option<&mut Part<'_>>) -> Result<usize, String> {
        match kind {
            Kind::Head => {
                self.pending.push(1);
                Ok(1)
            }
            Kind::Tail => {
                let done = match part {
                    Some(part) => self.finish(part),
                    None => {
                        self.pending.clear();
                        false
                    }
                };
                if done { Err("nothing pending".to_string()) } else { Ok(self.pending.len()) }
            }
        }
    }

    fn update(&mut self, kinds: &[Kind], mut part: Option<&mut Part<'_>>) -> Result<usize, String> {
        let mut sum = 0;
        for k in kinds {
            let part = part.as_deref_mut();
            sum += self.step(*k, part)?;
        }
        Ok(sum)
    }
}

fn main() {
    let mut s = Sink { pending: vec![] };
    let mut buffer = vec![9];
    let mut filled = 0;
    let mut part = Part { buffer: &mut buffer, filled: &mut filled };
    println!("{:?}", s.update(&[Kind::Head, Kind::Head, Kind::Tail, Kind::Head], Some(&mut part)));
    println!("{:?}", s.update(&[Kind::Tail, Kind::Tail], Some(&mut part)));
    println!("{:?}", s.update(&[Kind::Head, Kind::Tail], None));
    println!("{buffer:?} {filled}");
}
