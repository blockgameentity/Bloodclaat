//! A slice of C structs made from an address and written item by item, as vertices go to mapped memory.

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct Vertex {
    pos: [f32; 2],
    shade: u8,
    color: u32,
}

struct Quad {
    x: f32,
    y: f32,
    w: f32,
}

struct Overlay {
    at: *mut u8,
    cap: usize,
}

impl Overlay {
    fn draw(&mut self, quads: &[Quad]) -> usize {
        let count = quads.len() * 2;
        if count > self.cap {
            return 0;
        }
        let dst = unsafe { std::slice::from_raw_parts_mut(self.at.cast::<Vertex>(), count) };
        for (i, q) in quads.iter().enumerate() {
            let base = i * 2;
            dst[base] = Vertex {
                pos: [q.x, q.y],
                shade: i as u8,
                color: 1,
            };
            dst[base + 1] = Vertex {
                pos: [q.x + q.w, q.y],
                shade: 9,
                color: 2,
            };
        }
        dst.len()
    }
}

fn change(at: *mut Vertex, n: usize) -> u32 {
    let all = unsafe { std::slice::from_raw_parts_mut(at, n) };
    all[0].color = 70;
    all[1].color += 5;
    all[2].pos[1] = 0.25;
    let kept = all[3];
    all[1] = kept;
    // What was read is a value of its own.
    all[3].color = 1000;
    let mut sum = kept.color;
    for i in 0..all.len() {
        sum += all[i].color;
    }
    sum
}

fn past(at: *mut Vertex) {
    let two = unsafe { std::slice::from_raw_parts_mut(at, 2) };
    let i = two.len();
    two[i].color = 1;
}

fn main() {
    let mut memory = [0u64; 20];
    let mut o = Overlay {
        at: memory.as_mut_ptr().cast(),
        cap: 6,
    };
    let quads = [
        Quad {
            x: 1.0,
            y: 2.0,
            w: 0.5,
        },
        Quad {
            x: 3.0,
            y: 4.0,
            w: 1.5,
        },
    ];
    println!("{} {}", o.draw(&quads), o.draw(&[]));
    let first = memory.as_mut_ptr().cast::<Vertex>();
    println!("{}", change(first, 4));
    for i in 0..4 {
        println!("{:?}", unsafe { *first.add(i) });
    }
    past(first);
    println!("not reached");
}
