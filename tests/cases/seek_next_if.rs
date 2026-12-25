//! `Seek` of a `BufReader` through a type parameter, `Peekable::next_if`, and the allocation
//! failure handler that is never reached.
use std::io::{self, BufReader, Read, Seek, SeekFrom};

fn parts<R: Read + Seek>(input: &mut R) -> io::Result<String> {
    let size = input.seek(SeekFrom::End(0))?;
    input.seek(SeekFrom::Start(0))?;
    let mut head = [0u8; 3];
    input.read_exact(&mut head)?;
    let after = input.stream_position()?;
    let skipped = input.seek(SeekFrom::Current(2))?;
    let mut two = [0u8; 2];
    input.read_exact(&mut two)?;
    let back = input.seek(SeekFrom::Current(-4))?;
    input.read_exact(&mut two)?;
    input.rewind()?;
    let mut one = [0u8; 1];
    input.read_exact(&mut one)?;
    let bad = input.seek(SeekFrom::Current(-100)).map_err(|e| e.kind());
    Ok(format!("{size} {head:?} {after} {skipped} {two:?} {back} {one:?} {bad:?}"))
}

fn file() -> io::Result<String> {
    let path = std::env::temp_dir().join(format!("bloodclaat-seek-{}", std::process::id()));
    std::fs::write(&path, b"0123456789")?;
    let mut input = BufReader::new(std::fs::File::open(&path)?);
    let out = parts(&mut input)?;
    std::fs::remove_file(&path)?;
    Ok(out)
}

fn taken(limit: u32) -> String {
    let mut held = vec![(1u32, 'a'), (4, 'b'), (7, 'c')].into_iter().peekable();
    let mut out = String::new();
    for wait in [limit, limit + 4] {
        while let Some(w) = held.next_if(|w| w.0 < wait) {
            out.push(w.1);
        }
        out.push('|');
    }
    out
}

fn made() -> u64 {
    let layout = std::alloc::Layout::new::<u64>();
    let p = unsafe { std::alloc::alloc_zeroed(layout) } as *mut u64;
    if p.is_null() {
        std::alloc::handle_alloc_error(layout);
    }
    let v = unsafe { *p };
    unsafe { std::alloc::dealloc(p as *mut u8, layout) };
    v
}

pub fn run() -> String {
    format!("{} {} {} {}", file().unwrap(), taken(2), taken(9), made())
}
