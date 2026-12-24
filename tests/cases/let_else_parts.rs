enum Act {
    Read { n: u32 },
    Host { n: u32 },
}

fn touch(k: u32) -> Option<[Act; 2]> {
    match k {
        0 => None,
        1 => Some([Act::Read { n: 1 }, Act::Host { n: 2 }]),
        2 => Some([Act::Host { n: 3 }, Act::Host { n: 4 }]),
        _ => Some([Act::Read { n: 5 }, Act::Read { n: 6 }]),
    }
}

fn home(k: u32) -> u32 {
    let Some([Act::Read { .. }, Act::Host { .. }]) = touch(k) else {
        return 0;
    };
    1
}

fn main() {
    for k in 0..4 {
        println!("{}", home(k));
    }
}
