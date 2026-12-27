// `Some(&(true, _))` on what a queue of pairs lends, where only a part is tested and nothing named, as rustls'
// Quic has it for the messages it still holds.
use std::collections::VecDeque;

struct Queue {
    waiting: VecDeque<(bool, Vec<u8>)>,
    secret: Option<u8>,
}

impl Queue {
    fn write(&mut self, out: &mut Vec<u8>) -> Option<u8> {
        while let Some((_, bytes)) = self.waiting.pop_front() {
            out.extend_from_slice(&bytes);
            if let Some(&(true, _)) = self.waiting.front() {
                if self.secret.is_some() {
                    break;
                }
            }
        }
        self.secret.take()
    }

    fn next_is(&self) -> &'static str {
        match self.waiting.front() {
            Some(&(true, _)) => "changed",
            Some(&(false, _)) => "plain",
            None => "nothing",
        }
    }
}

fn main() {
    let mut q = Queue { waiting: VecDeque::new(), secret: Some(7) };
    q.waiting.push_back((false, vec![1, 2]));
    q.waiting.push_back((false, vec![3]));
    q.waiting.push_back((true, vec![4]));
    let mut out = Vec::new();
    println!("{}", q.next_is());
    let got = q.write(&mut out);
    println!("{got:?} {out:?} {}", q.next_is());
    let got = q.write(&mut out);
    println!("{got:?} {out:?} {}", q.next_is());
}
