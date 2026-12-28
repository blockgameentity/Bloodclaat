//! The address of an item, or of a part, of a slice that `from_raw_parts` makes: it is that of the memory
//! itself, as what the caller compares it with and reads and writes through it shows.
use std::fmt::Write;

#[repr(C)]
#[derive(Clone, Copy)]
struct Entry {
    begin: u32,
    end: u32,
    data: u32,
}

enum Found {
    Nothing(usize),
    At(*mut Entry, usize),
}

struct Table {
    base: usize,
    entries: *const Entry,
    count: usize,
}

/// The entry that holds `pc`, as a pointer into the table it was given.
fn lookup(tables: &[Table], pc: usize) -> Found {
    let found = tables
        .iter()
        .find(|t| pc >= t.base)
        .map(|t| (t.base, t.entries, t.count));
    let Some((base, entries, count)) = found else {
        return Found::Nothing(0);
    };
    let list = unsafe { std::slice::from_raw_parts(entries as *mut Entry, count) };
    let at = (pc - base) as u32;
    let i = list.partition_point(|e| e.begin <= at);
    if i == 0 || at >= list[i - 1].end {
        return Found::Nothing(base);
    }
    let mut e = &list[i - 1] as *const Entry as *mut Entry;
    if unsafe { (*e).data } & 1 != 0 {
        e = unsafe { e.sub(1) };
    }
    Found::At(e, base)
}

/// Where the path of `url` starts, and how long it is.
extern "C" fn path_of(url: *const u16, len: usize, out: *mut *const u16) -> usize {
    let text = unsafe { std::slice::from_raw_parts(url, len) };
    let start = text.iter().position(|&c| c == '/' as u16).unwrap_or(len);
    unsafe { *out = text[start..].as_ptr() };
    text[start..].len()
}

fn middle(p: *const u8, n: usize, from: usize) -> (*const u8, *const u8, *const u8) {
    let all = unsafe { std::slice::from_raw_parts(p, n) };
    (
        all.as_ptr(),
        all[1..n - 1][from..].as_ptr(),
        std::ptr::from_ref(&all[n - 1]),
    )
}

pub fn run() -> String {
    let mut out = String::new();
    let mut rows = vec![
        Entry {
            begin: 10,
            end: 20,
            data: 4,
        },
        Entry {
            begin: 20,
            end: 24,
            data: 8,
        },
        Entry {
            begin: 30,
            end: 40,
            data: 9,
        },
    ];
    let first = rows.as_mut_ptr();
    let tables = [Table {
        base: 100,
        entries: first,
        count: 3,
    }];
    for pc in [5, 105, 112, 123, 126, 135] {
        match lookup(&tables, pc) {
            Found::Nothing(base) => writeln!(out, "{pc}: nothing at {base}").unwrap(),
            Found::At(e, base) => unsafe {
                (*e).data += 16;
                writeln!(
                    out,
                    "{pc}: row {} of {base}, now {}",
                    e.offset_from(first),
                    (*first.add(1)).data
                )
                .unwrap();
            },
        }
    }
    let url: Vec<u16> = "host/a/b".encode_utf16().collect();
    let start = url.as_ptr();
    let mut path = [std::ptr::null()];
    let n = path_of(start, url.len(), path.as_mut_ptr());
    writeln!(
        out,
        "path at {} of {n}, {}",
        unsafe { path[0].offset_from(start) },
        unsafe { *path[0].add(1) }
    )
    .unwrap();
    let none = path_of(start, 3, path.as_mut_ptr());
    writeln!(out, "none at {} of {none}", unsafe {
        path[0].offset_from(start)
    })
    .unwrap();
    let bytes = [1u8, 2, 3, 4, 5, 6];
    let p = bytes.as_ptr();
    let (a, b, c) = middle(p, 6, 2);
    writeln!(
        out,
        "{} {} {}",
        a == p,
        unsafe { b.offset_from(p) },
        unsafe { *c }
    )
    .unwrap();
    out
}
