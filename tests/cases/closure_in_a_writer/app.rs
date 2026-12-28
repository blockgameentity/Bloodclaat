use rooms::{marked, Counted, Room};
use std::io::Write;

pub fn run() {
    let mut room = Room { kept: vec![], left: 12 };
    let one = write!(room, "{}-{}", 12, "ab").map_err(|e| e.to_string());
    let two = write!(room, "{}", "far too long for it").map_err(|e| e.to_string());
    let three = writeln!(room, "end").map_err(|e| e.to_string());
    println!("{one:?} {two:?} {three:?} {:?} {}", String::from_utf8_lossy(&room.kept), room.left);
    let mut counted = Counted { raw: room, calls: 0 };
    let four = counted.say(format_args!("x")).map_err(|e| e.to_string());
    let five = counted.say(format_args!("much too long")).map_err(|e| e.to_string());
    println!("{four:?} {five:?} {} {} {:?}", counted.calls, counted.raw.left, String::from_utf8_lossy(&counted.raw.kept));
    let mut last = Room { kept: vec![], left: 20 };
    let six = marked(&mut last, "> ", format_args!("text {}", 7)).map_err(|e| e.to_string());
    println!("{six:?} {:?} {}", String::from_utf8_lossy(&last.kept), last.left);
}

fn main() {
    run();
}
