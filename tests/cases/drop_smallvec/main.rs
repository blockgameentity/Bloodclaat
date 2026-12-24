use backend::smallvec::{smallvec, SmallVec};
use backend::{Arg, Loud as Loud2, Message};

struct Loud(u64);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Holder {
    inline: SmallVec<[Loud; 4]>,
    spilled: SmallVec<[Loud; 2]>,
}

fn held() -> u64 {
    let mut h = Holder {
        inline: SmallVec::new(),
        spilled: smallvec![Loud(10), Loud(11), Loud(12)],
    };
    h.inline.push(Loud(1));
    h.inline.push(Loud(2));
    h.inline.insert(1, Loud(3));
    let gone = h.inline.remove(0);
    h.spilled.push(Loud(13));
    let last = h.spilled.pop();
    let dropped = h.spilled.remove(2);
    println!("held {} {} {}", h.inline.len(), h.spilled.len(), h.inline.inline_size());
    let popped = match &last {
        Some(l) => l.0,
        None => 0,
    };
    gone.0 + dropped.0 + popped
}

fn numbers() {
    let mut a: SmallVec<[u32; 3]> = smallvec![5, 6];
    a.push(7);
    a.push(8);
    a.extend_from_slice(&[9, 10]);
    a.extend(vec![11, 12]);
    a.retain(|x| *x % 2 == 0);
    a.swap_remove(0);
    a[0] += 100;
    let b: SmallVec<[u32; 3]> = SmallVec::from_slice(&[12, 8, 110]);
    let c: SmallVec<[u32; 3]> = a.iter().copied().collect();
    println!("{:?} {} {} {} {:?}", a, a == b, c == a, a.contains(&8), b.first());
    let v: Vec<u32> = a.clone().into_vec();
    for x in b {
        print!("{x};");
    }
    println!(" {:?} {}", v, a.iter().sum::<u32>());
}

fn request(n: u64) -> Message {
    let args = {
        let mut vec = SmallVec::new();
        vec.push(Arg::Number(7));
        vec.push(Arg::Owned(Loud2(n)));
        vec
    };
    Message { opcode: 3, args }
}

fn sent() {
    let message = request(40);
    let listed: Message = Message { opcode: 4, args: smallvec![Arg::Owned(Loud2(41)), Arg::Number(1)] };
    let numbers = |m: &Message| {
        m.args.iter().fold(0u32, |sum, a| match a {
            Arg::Number(n) => sum + n,
            Arg::Owned(_) => sum + 100,
        })
    };
    println!("sent {} {} {} {}", message.opcode, message.args.len(), numbers(&message), numbers(&listed));
}

fn parse(msg: Message) -> u32 {
    let mut rest = msg.args.into_iter();
    match msg.opcode {
        3 => {
            if let (Some(Arg::Number(n)), Some(_)) = (rest.next(), rest.next()) {
                println!("parsed {}", n);
                n
            } else {
                0
            }
        }
        _ => {
            println!("unknown");
            1
        }
    }
}

fn ignored(msg: Message) {
    let mut unused = msg.args.into_iter();
    println!("ignored {}", msg.opcode);
}

fn main() {
    ignored(request(60));
    println!("{}", parse(request(50)));
    println!("{}", parse(Message { opcode: 9, args: smallvec![Arg::Owned(Loud2(51))] }));
    sent();
    println!("{}", held());
    let mut small: SmallVec<[Loud; 2]> = SmallVec::new();
    small.push(Loud(20));
    small.push(Loud(21));
    small.push(Loud(22));
    for x in small {
        println!("item {}", x.0);
    }
    numbers();
}
