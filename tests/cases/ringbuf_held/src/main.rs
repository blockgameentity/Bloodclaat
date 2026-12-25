//! A ring's ends held in structs and given by functions, as a mixer keeps them.

use ringbuf::traits::{Consumer, Observer, Producer, Split};

struct Writer {
    prod: ringbuf::HeapProd<f32>,
    capacity: usize,
}

struct Reader {
    cons: ringbuf::HeapCons<f32>,
    dump: Option<ringbuf::HeapProd<f32>>,
}

impl Writer {
    fn free(&self) -> usize {
        self.capacity.saturating_sub(self.prod.occupied_len())
    }

    fn push(&mut self, samples: &[f32]) -> usize {
        self.prod.push_slice(samples)
    }
}

impl Reader {
    fn mix(&mut self, out: &mut [f32]) -> usize {
        let n = self.cons.pop_slice(out);
        if let Some(dump) = self.dump.as_mut() {
            dump.push_slice(&out[..n]);
        }
        n
    }
}

fn open(cap: usize) -> Option<(ringbuf::HeapProd<f32>, ringbuf::HeapCons<f32>)> {
    let (prod, cons) = ringbuf::HeapRb::<f32>::new(cap).split();
    Some((prod, cons))
}

fn main() {
    let (prod, cons) = open(8).unwrap();
    let (dumped, mut seen) = open(4).unwrap();
    let mut writer = Writer { prod, capacity: 8 };
    let mut reader = Reader { cons, dump: Some(dumped) };
    println!("{}", writer.push(&[1.0, 2.0, 3.0, 4.0, 5.0]));
    println!("{} {}", writer.free(), writer.prod.occupied_len());
    let mut out = [0.0f32; 3];
    println!("{} {:?}", reader.mix(&mut out), out);
    println!("{}", writer.push(&[6.0; 8]));
    reader.cons.clear();
    println!("{} {}", writer.free(), reader.cons.occupied_len());
    let mut back = [0.0f32; 4];
    let n = seen.pop_slice(&mut back);
    println!("{n} {:?}", back);
}
