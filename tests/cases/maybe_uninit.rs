use std::mem::MaybeUninit;

struct Stack<T> {
    items: [MaybeUninit<T>; 2],
    len: usize,
}

impl<T: Clone> Stack<T> {
    fn push(&mut self, value: T) -> bool {
        if self.len == self.items.len() {
            return false;
        }
        self.items[self.len].write(value);
        self.len += 1;
        true
    }

    fn get(&self, i: usize) -> Option<T> {
        if i >= self.len {
            return None;
        }
        Some(unsafe { self.items[i].assume_init_ref() }.clone())
    }
}

fn next(count: &mut usize) -> usize {
    *count += 1;
    println!("index {}", *count);
    *count - 1
}

fn value(v: u32) -> u32 {
    println!("value {}", v);
    v
}

fn fill(buf: &mut [MaybeUninit<u8>], from: u8) {
    let mut i = 0;
    while i < buf.len() {
        unsafe { buf.get_unchecked_mut(i) }.write(from + i as u8);
        i += 1;
    }
}

fn main() {
    let mut s: Stack<String> = Stack { items: [const { MaybeUninit::uninit() }; 2], len: 0 };
    println!("{} {} {}", s.push("a".to_string()), s.push("b".to_string()), s.push("c".to_string()));
    for i in 0..3 {
        match s.get(i) {
            Some(x) => println!("{}", x),
            None => println!("none"),
        }
    }

    let mut slot = MaybeUninit::<u32>::uninit();
    slot.write(value(7));
    slot.write(value(8));
    println!("{}", unsafe { slot.assume_init() });

    let ready = MaybeUninit::new(41u64);
    println!("{}", unsafe { ready.assume_init() } + 1);
    let zero = MaybeUninit::<i32>::zeroed();
    println!("{}", unsafe { zero.assume_init() });

    let mut list: [MaybeUninit<u32>; 4] = unsafe { MaybeUninit::uninit().assume_init() };
    let mut count = 0;
    list[next(&mut count)].write(value(10));
    list[next(&mut count)].write(value(20));
    println!("{}", unsafe { list[0].assume_init() + list[1].assume_init() });

    let mut bytes = [MaybeUninit::<u8>::uninit(); 3];
    fill(&mut bytes, 65);
    for b in bytes.iter() {
        println!("{}", unsafe { b.assume_init() });
    }
    println!("{}", std::mem::size_of::<MaybeUninit<u32>>());
}
