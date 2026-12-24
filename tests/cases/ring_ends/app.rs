//! The two ends of a ring: in structs, in a list, on two threads, and dropped one before the other.

use ringbuf::traits::{Consumer, Observer, Producer, Split};

struct Source {
    cons: ringbuf::HeapCons<f32>,
    heard: f32,
    reads: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

struct Handle {
    prod: ringbuf::HeapProd<f32>,
}

impl Handle {
    fn write(&mut self, frames: &[f32]) -> usize {
        let mut offset = 0;
        offset += self.prod.push_slice(&frames[offset..]);
        offset
    }
}

fn open(cap: usize) -> (Handle, Source) {
    let (prod, cons) = ringbuf::HeapRb::<f32>::new(cap).split();
    (Handle { prod }, Source { cons, heard: 0.0, reads: Default::default() })
}

struct Mixer {
    sources: Vec<Source>,
    temp: Vec<f32>,
    mix: Vec<f32>,
}

impl Mixer {
    fn mix_into(&mut self, need: usize) -> &[f32] {
        self.mix[..need].fill(0.0);
        for s in &mut self.sources {
            let read = s.cons.pop_slice(&mut self.temp[..need]);
            let count = std::sync::Arc::clone(&s.reads);
            count.fetch_add(read, std::sync::atomic::Ordering::Relaxed);
            for i in 0..read {
                self.mix[i] += self.temp[i];
                s.heard += self.temp[i];
            }
        }
        &self.mix[..need]
    }
}

fn main() {
    let (mut a, one) = open(5);
    let (mut b, two) = open(3);
    println!("{}", a.write(&[1.0, 2.0, 3.0, 4.0]));
    println!("{}", a.write(&[5.0, 6.0]));
    println!("{}", b.write(&[10.0, 20.0, 30.0, 40.0]));
    println!("{} {}", a.prod.occupied_len(), a.prod.vacant_len());
    let mut mixer = Mixer { sources: vec![one, two], temp: vec![0.0; 4], mix: vec![0.0; 4] };
    println!("{:?}", mixer.mix_into(2));
    println!("{}", a.write(&[7.0, 8.0, 9.0]));
    println!("{:?}", mixer.mix_into(4));
    println!("{:?}", mixer.mix_into(4));
    println!("{} {}", mixer.sources[0].heard, mixer.sources[1].heard);
    println!("{}", mixer.sources[0].reads.load(std::sync::atomic::Ordering::Relaxed));
    println!("{}", b.write(&[1.0, 1.0]));
    println!("{} {}", mixer.sources[1].cons.clear(), mixer.sources[1].cons.is_empty());

    // One end outlives the other: a producer with nobody reading fills up, and so on.
    drop(mixer);
    let burst: [f32; 8] = [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0];
    println!("{}", a.write(&burst));
    println!("{}", a.write(&burst));
    drop(a);
    drop(b);

    // Many rings one after another, each on two threads.
    let mut total = 0.0;
    for round in 0..50 {
        let (mut prod, mut cons) = ringbuf::HeapRb::<f32>::new(16).split();
        let writer = std::thread::spawn(move || {
            let mut sent = 0;
            while sent < 40 {
                if prod.push_slice(&[(round + sent) as f32]) == 1 {
                    sent += 1;
                } else {
                    std::thread::yield_now();
                }
            }
        });
        let mut buf = [0.0f32; 7];
        let mut got = 0;
        while got < 40 {
            let n = cons.pop_slice(&mut buf);
            for v in &buf[..n] {
                total += v;
            }
            got += n;
            if n == 0 {
                std::thread::yield_now();
            }
        }
        writer.join().unwrap();
    }
    println!("{total}");
}
