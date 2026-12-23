struct State {
    pos: u32,
    buf: Vec<u8>,
}

struct Stream<'a> {
    state: &'a mut State,
    seen: u32,
}

fn flush(s: &mut Stream<'_>) {
    s.state.pos += 10;
    s.seen += 1;
}

fn run(stream: &mut Stream<'_>) {
    let mut state = &mut stream.state;
    for i in 0..3u8 {
        state.buf.push(i);
        flush(stream);
        state = &mut stream.state;
        state.pos += 1;
    }
    state.buf.push(9);
}

struct Pair {
    a: State,
}

fn plain(p: &mut Pair) {
    let mut a = &mut p.a;
    a.pos += 1;
    p.a.pos *= 3;
    a = &mut p.a;
    a.pos += 1;
}

fn main() {
    let mut st = State { pos: 0, buf: Vec::new() };
    let mut s = Stream { state: &mut st, seen: 0 };
    run(&mut s);
    let seen = s.seen;
    println!("{} {:?} {}", st.pos, st.buf, seen);
    let mut p = Pair { a: State { pos: 1, buf: Vec::new() } };
    plain(&mut p);
    println!("{}", p.a.pos);
}
