struct Frame {
    bytes: Vec<u8>,
}

fn churn() -> u32 {
    let other = vec![500u32, 501, 502, 503];
    other[0] + other[3]
}

fn sum(values: &[u32]) -> u32 {
    let mut p = values.as_ptr();
    let end = unsafe { p.add(values.len()) };
    let mut total = 0;
    while p < end {
        total += unsafe { *p };
        p = unsafe { p.add(1) };
    }
    total
}

fn bump(values: &mut [u8]) {
    let p = values.as_mut_ptr();
    unsafe { *p.add(1) = 200 };
    println!("inside {}", values[1]);
}

fn owned(values: Vec<u16>, stop: bool) -> u16 {
    let p = values.as_ptr();
    println!("{}", churn());
    if stop {
        return unsafe { *p.add(2) };
    }
    unsafe { *p }
}

fn main() {
    let mut list: Vec<u32> = vec![1, 2, 3, 4];
    let p = list.as_mut_ptr();
    println!("{}", churn());
    unsafe { *p.add(2) = 30 };
    println!("{} {} {}", list[2], unsafe { *p.add(2) }, sum(&list));

    list[0] = 10;
    println!("{}", unsafe { *p });

    let mut frame = Frame { bytes: vec![7, 8, 9] };
    bump(&mut frame.bytes);
    println!("{} {}", frame.bytes[0], frame.bytes[1]);
    let q = frame.bytes.as_ptr();
    println!("{}", churn());
    println!("{}", unsafe { *q.add(1) });

    println!("{}", owned(vec![11, 22, 33], true));
    println!("{}", owned(vec![11, 22, 33], false));

    let mut total = 0;
    for i in 0..3u32 {
        let inner = vec![i, 40];
        let at = inner.as_ptr();
        if i == 1 {
            continue;
        }
        churn();
        total += unsafe { *at + *at.add(1) };
    }
    println!("{}", total);

    let mut bytes = [1u8, 2, 3, 4];
    let b = bytes.as_mut_ptr();
    println!("{}", churn());
    unsafe { *b = 50 };
    bytes[1] = 60;
    println!("{} {}", bytes[0], unsafe { *b.add(1) });
    poke(&mut bytes);
    println!("{}", bytes[3]);
    let mut copy = bytes;
    copy[0] = 1;
    println!("{} {}", unsafe { *b }, copy[0]);
    let mut block = Block { words: [5; 4] };
    let w = block.words.as_mut_ptr();
    unsafe { *w.add(2) = 8 };
    block.words[0] = 4;
    println!("{} {}", block.words[2], unsafe { *w });
}

#[allow(dead_code)]
struct Block {
    words: [u32; 4],
}

fn poke(out: &mut [u8; 4]) {
    let p = out.as_mut_ptr();
    unsafe { *p.add(3) = 9 };
}
