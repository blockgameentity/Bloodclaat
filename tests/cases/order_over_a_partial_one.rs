// A derived PartialOrd over a field whose own is written by hand and has no answer for one value, and the Debug of a
// SystemTime: aws-types' Origin and aws-sdk-s3's presigning.
use std::cmp::Ordering;
use std::time::{Duration, SystemTime};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Origin { inner: Inner }

#[derive(Debug, Clone, Copy)]
enum Inner { Low, High(u8), Unknown }

impl PartialEq for Inner {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) { (Inner::Low, Inner::Low) => true, (Inner::High(a), Inner::High(b)) => a == b, _ => false }
    }
}
impl PartialOrd for Inner {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match (self, other) {
            (Inner::Unknown, _) | (_, Inner::Unknown) => None,
            (Inner::Low, Inner::Low) => Some(Ordering::Equal),
            (Inner::Low, _) => Some(Ordering::Less),
            (_, Inner::Low) => Some(Ordering::Greater),
            (Inner::High(a), Inner::High(b)) => a.partial_cmp(b),
        }
    }
}

#[derive(Debug, Clone)]
struct Signing { start: Option<SystemTime>, from: Origin }

pub fn run() -> String {
    let all = [Origin { inner: Inner::Low }, Origin { inner: Inner::High(3) }, Origin { inner: Inner::Unknown }];
    let at = SystemTime::UNIX_EPOCH + Duration::new(1_700_000_000, 5_000_000);
    let before = SystemTime::UNIX_EPOCH - Duration::from_millis(1500);
    format!("{:?} {:?} {:?} {:?} {:#?}", all[0] == all[0], all[2] == all[2], at, before, Signing { start: Some(at), from: all[1] })
}
