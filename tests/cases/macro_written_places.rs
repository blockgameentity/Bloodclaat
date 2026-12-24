// A `macro_rules!` leaves what it wrote at its definition and what it was given at the call, and a
// repetition gives each turn the same places.
#[derive(Debug)]
enum State { Busy(u32), Idle }

macro_rules! busy {
    ($s:ident, $n:ident, $body:block) => {
        match $s {
            State::Busy($n) => $body,
            s => { *s = State::Busy(1) }
        }
    };
}

macro_rules! then_idle {
    ($s:ident, $n:ident, $body:block) => {
        match $s {
            State::Busy($n) => {
                $body;
                *$s = State::Idle;
            }
            State::Idle => {}
        }
    };
}

macro_rules! twice {
    ($total:ident, $($row:expr),*) => {{
        $(
            let step = $row;
            let add = |n: u32| n + step;
            for i in 0..step {
                let step = add(i);
                if step > 2 { $total += step; }
            }
        )*
    }};
}

fn counted(s: &mut State) {
    busy!(s, n, {
        *n += 1;
        println!("{n}");
    });
}

fn replaced(s: &mut State) {
    busy!(s, n, {
        if *n > 2 {
            *s = State::Idle;
        }
    });
}

fn ended(s: &mut State) {
    then_idle!(s, n, {
        *n += 7;
        println!("{n}");
    });
}

fn main() {
    let mut s = State::Busy(1);
    counted(&mut s);
    replaced(&mut s);
    replaced(&mut s);
    println!("{:?}", s);
    counted(&mut s);
    replaced(&mut s);
    println!("{:?}", s);
    counted(&mut s);
    ended(&mut s);
    println!("{:?}", s);
    let mut total = 0;
    twice!(total, 2, 3);
    println!("{total}");
}
