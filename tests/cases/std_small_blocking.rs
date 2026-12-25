//! Small std calls that stood alone in the way of items: `split_first_chunk`,
//! `Duration::saturating_mul`, how `StripPrefixError` prints and the `Default` of an `Arc` that
//! is counted, as of a value with drop work.
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

static ENDED: AtomicU32 = AtomicU32::new(0);

#[derive(Default)]
struct Noted {
    name: String,
}

impl Drop for Noted {
    fn drop(&mut self) {
        ENDED.fetch_add(1, Ordering::SeqCst);
    }
}

#[derive(Default)]
struct Draw {
    state: Arc<Noted>,
}

fn chunks(bytes: &[u8]) -> Option<(u32, usize)> {
    let (head, after) = bytes.split_first_chunk::<4>()?;
    Some((u32::from_le_bytes(*head), after.len()))
}

fn relative(path: &str, base: &str) -> String {
    match Path::new(path).strip_prefix(base) {
        Ok(rest) => rest.display().to_string(),
        Err(e) => format!("{e} {e:?}"),
    }
}

fn shared() -> String {
    let draw = Draw::default();
    let empty: Arc<Noted> = Arc::default();
    let other = empty.clone();
    format!("[{}{}] {}", other.name, draw.state.name, Arc::ptr_eq(&empty, &other))
}

pub fn run() -> String {
    let mut out = String::new();
    out += &named();
    out += &format!("{}{}{}{} ", folded(b"URN:uuid:", b"urn:UUID:"), folded(b"ab", b"abc"), folded(b"a@[", b"a`{"), folded(&[195, 137], &[195, 169]));
    out += &formatted();
    out += &shared();
    out += &format!(" {}\n", ENDED.load(Ordering::SeqCst));
    out += &format!("{:?} {:?}\n", chunks(&[1, 0, 0, 0, 9]), chunks(&[1, 2]));
    let base = Duration::new(3, 500_000_000);
    let most = Duration::new(u64::MAX, 1);
    out += &format!("{:?} {:?}\n", base.saturating_mul(3), most.saturating_mul(2));
    out += &format!("{}\n{}\n", relative("/a/b/c", "/a"), relative("/a/b", "/x"));
    out
}

/// `Builder::spawn_scoped`: the thread borrows, has the name and answers through `join`.
pub fn named() -> String {
    let parts = vec![1u32, 2, 3];
    let total = std::sync::Mutex::new(0u32);
    let mut out = String::new();
    std::thread::scope(|s| {
        let adder = std::thread::Builder::new()
            .name("adder".to_string())
            .spawn_scoped(s, || {
                *total.lock().unwrap() += parts.iter().sum::<u32>();
                std::thread::current().name().map(String::from)
            })
            .unwrap();
        out += &format!("{:?}", adder.join().unwrap());
        let _ = std::thread::Builder::new().spawn_scoped(s, || *total.lock().unwrap() += 10);
    });
    format!("{out} {}\n", total.lock().unwrap())
}

/// `eq_ignore_ascii_case` of byte slices, as `uuid`'s parser asks of a prefix.
pub fn folded(a: &[u8], b: &[u8]) -> bool {
    a.eq_ignore_ascii_case(b)
}

#[derive(Clone, Copy)]
struct Id([u8; 4]);

#[repr(transparent)]
#[derive(Clone, Copy)]
struct Shown(Id);

/// `&Id` as `&Shown`, as `uuid` hands out its formatters.
fn shown(id: &Id) -> &Shown {
    unsafe { std::mem::transmute::<&Id, &Shown>(id) }
}

pub fn formatted() -> String {
    let id = Id([1, 2, 3, 4]);
    let lent = shown(&id);
    format!("{:?} {}", (lent.0).0, id.0[3])
}
