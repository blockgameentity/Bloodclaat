//! Adapters over an iterator of the program's, held in a local and stepped by hand: its `next` runs when
//! Rust runs it. `Up` says when it is asked and has no end; `Few` ends, and is asked again after its end.

struct Up(u32);
impl Iterator for Up {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        self.0 += 1;
        println!("  up {}", self.0);
        if self.0 > 60 { println!("ran away"); std::process::exit(3); }
        Some(self.0)
    }
}
struct Few(u32, u32);
impl Iterator for Few {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        println!("  few {}", self.0);
        if self.0 >= self.1 { return None; }
        self.0 += 1;
        Some(self.0)
    }
}
struct Quiet(u32);
impl Iterator for Quiet {
    type Item = u32;
    fn next(&mut self) -> Option<u32> { self.0 += 1; Some(self.0) }
}
struct Refs<'a>(&'a [u32], usize);
impl<'a> Iterator for Refs<'a> {
    type Item = &'a u32;
    fn next(&mut self) -> Option<&'a u32> { println!("  ref {}", self.1); self.1 += 1; self.0.get(self.1 - 1) }
}

fn enumerate_1(list: &[u32]) {
    let mut it = Up(0).enumerate();
    println!("enumerate made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn map_2(list: &[u32]) {
    let mut it = Up(0).map(|x| { println!("map {x}"); x * 2 });
    println!("map made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn map_3(list: &[u32]) {
    let mut it = Quiet(0).map(|x| x * 2);
    println!("map made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn filter_4(list: &[u32]) {
    let mut it = Up(0).filter(|x| x % 2 == 0);
    println!("filter made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn filter_map_5(list: &[u32]) {
    let mut it = Up(0).filter_map(|x| if x % 2 == 0 { Some(x + 1) } else { None });
    println!("filter_map made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn inspect_6(list: &[u32]) {
    let mut it = Up(0).inspect(|x| println!("sees {x}"));
    println!("inspect made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn map_while_7(list: &[u32]) {
    let mut it = Up(0).map_while(|x| if x < 3 { Some(x + 1) } else { None });
    println!("map_while made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn peekable_8(list: &[u32]) {
    let mut it = Up(0).peekable();
    println!("peekable made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn skip_9(list: &[u32]) {
    let mut it = Up(0).skip(2);
    println!("skip made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn skip_while_10(list: &[u32]) {
    let mut it = Up(0).skip_while(|x| *x < 3);
    println!("skip_while made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn step_by_11(list: &[u32]) {
    let mut it = Up(0).step_by(3);
    println!("step_by made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn take_12(list: &[u32]) {
    let mut it = Up(0).take(2);
    println!("take made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn take_while_13(list: &[u32]) {
    let mut it = Up(0).take_while(|x| *x < 3);
    println!("take_while made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn fuse_14(list: &[u32]) {
    let mut it = Up(0).fuse();
    println!("fuse made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn enumerate_15(list: &[u32]) {
    let mut it = Few(0, 2).enumerate();
    println!("enumerate made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn map_16(list: &[u32]) {
    let mut it = Few(0, 2).map(|x| x + 1);
    println!("map made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn skip_17(list: &[u32]) {
    let mut it = Few(0, 2).skip(1);
    println!("skip made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn step_by_18(list: &[u32]) {
    let mut it = Few(0, 5).step_by(2);
    println!("step_by made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn enumerate_19(list: &[u32]) {
    let mut it = Few(0, 9).enumerate().skip(1).take(2);
    println!("enumerate made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn copied_20(list: &[u32]) {
    let mut it = Refs(list, 0).copied();
    println!("copied made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn cloned_21(list: &[u32]) {
    let mut it = Refs(list, 0).cloned();
    println!("cloned made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn zip_22(list: &[u32]) {
    let mut it = list.iter().zip(Up(0));
    println!("zip made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn zip_23(list: &[u32]) {
    let mut it = Few(0, 2).zip(Up(10));
    println!("zip made {}", list.len());
    let mut n = 0;
    while let Some(x) = it.next() {
        println!("got {x:?}");
        n += 1;
        if n == 3 { break; }
    }
    println!("then {:?}", it.next());
}

fn eat(it: impl Iterator<Item = (usize, u32)>) {
    for (i, x) in it { println!("eats {i} {x}"); if i == 1 { break; } }
}

fn main() {
    let list = [5u32, 6];
    enumerate_1(&list);
    map_2(&list);
    map_3(&list);
    filter_4(&list);
    filter_map_5(&list);
    inspect_6(&list);
    map_while_7(&list);
    peekable_8(&list);
    skip_9(&list);
    skip_while_10(&list);
    step_by_11(&list);
    take_12(&list);
    take_while_13(&list);
    fuse_14(&list);
    enumerate_15(&list);
    map_16(&list);
    skip_17(&list);
    step_by_18(&list);
    enumerate_19(&list);
    copied_20(&list);
    cloned_21(&list);
    zip_22(&list);
    zip_23(&list);
    for (a, b) in list.iter().zip(Few(0, 9)) { println!("beside {a} {b}"); }
    for (a, b) in Few(0, 2).zip(Few(5, 9)) { println!("both {a} {b}"); }
    for x in Few(0, 1).chain(Few(5, 6)) { println!("after {x}"); }
    eat(Up(0).enumerate());
}
