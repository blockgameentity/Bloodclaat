// Objects answered in an `Option` or a `Result`: some are boxed and given out, the others end where Rust ends them.
struct Loud(&'static str, u32);
impl Drop for Loud {
    fn drop(&mut self) {
        println!("end {} {}", self.0, self.1);
    }
}

pub struct Session {
    part: Loud,
    names: Vec<String>,
    count: u32,
}

impl Drop for Session {
    fn drop(&mut self) {
        println!("close {} {:?}", self.count, self.names);
    }
}

fn open(count: u32) -> Option<Session> {
    if count == 0 {
        return None;
    }
    let mut made = Session { part: Loud("part", count), names: Vec::new(), count };
    made.names.push(format!("s{count}"));
    made.count += 10;
    Some(made)
}

fn checked(count: u32) -> Result<Session, String> {
    let session = open(count).ok_or("none")?;
    if session.part.1 > 5 {
        return Err(format!("too many: {}", session.count));
    }
    Ok(session)
}

fn give(count: u32) -> Result<*mut Session, String> {
    let mut session = checked(count)?;
    session.names.push(String::from("given"));
    Ok(Box::into_raw(Box::new(session)))
}

extern "C" fn note(at: *mut Session) -> u32 {
    let session = unsafe { &mut *at };
    session.count += 1;
    session.part.1 += 1;
    session.count
}

fn main() {
    println!("{} {}", open(1).is_some(), open(0).is_none());
    let _ = open(2);
    let kept = open(3);
    if let Some(session) = open(4) {
        println!("in {}", session.count);
    }
    match checked(6) {
        Ok(session) => println!("ok {}", session.count),
        Err(e) => println!("err {e}"),
    }
    println!("{:?} {:?}", give(0), give(7));
    let at = give(5).unwrap();
    println!("{} {}", note(at), note(at));
    let whole = open(8).unwrap();
    println!("{}", whole.names.join(","));
    drop(whole);
    drop(unsafe { Box::from_raw(at) });
    let mut again = open(9);
    again = None;
    println!("last {}", again.is_some());
    drop(kept);
}
