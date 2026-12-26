//@ gap-beside: as_ptr: expression: RawBorrow
//@ gap-beside: : impl Arg: 
//@ gap-beside: with_c_str: address of a MaybeUninit
//@ gap-beside: : statat: 
//@ gap-beside: : fstat: 
//@ gap-beside: : _readlinkat: 
//! A folder read with rustix's `Dir`, over more than one call to the kernel, and links of it with `readlinkat`.
use rustix::fs::{AtFlags, Dir, Stat, fstat, readlinkat, statat};
use std::ffi::{CString, OsStr, OsString};
use std::fs::{self, File};

fn shown(s: Stat) -> String {
    format!("{:o} {} {} {}", s.st_mode, s.st_size, s.st_nlink, s.st_mtime_nsec < 1_000_000_000 && s.st_ino != 0 && s.__unused == [0; 3])
}

fn main() {
    let at = std::env::temp_dir().join(format!("rustix_folder_{}", std::process::id()));
    fs::create_dir(&at).unwrap();
    for i in 0..300 {
        fs::write(at.join(format!("{}{i}", "long".repeat(i % 40))), "x").unwrap();
    }
    fs::create_dir(at.join("inner")).unwrap();
    std::os::unix::fs::symlink("some/where", at.join("link")).unwrap();
    std::os::unix::fs::symlink("far/".repeat(200), at.join("long-link")).unwrap();

    let mut seen: Vec<(String, u8, bool)> = Vec::new();
    for entry in Dir::new(File::open(&at).unwrap()).unwrap() {
        let entry = entry.unwrap();
        seen.push((entry.name.to_str().unwrap().to_string(), entry.d_type, entry.d_ino != 0));
    }
    seen.sort();
    println!("{}", seen.len());
    for (name, kind, numbered) in &seen {
        println!("{name} {kind} {numbered}");
    }

    let folder = File::open(&at).unwrap();
    for name in ["link", "long-link", "inner", "gone"] {
        match readlinkat(&folder, &OsString::from(name), Vec::new()) {
            Ok(to) => println!("{name} -> {}", to.to_str().unwrap()),
            Err(e) => println!("{name}: {}", e.raw_os_error()),
        }
    }
    let file = File::open(at.join("0")).unwrap();
    let s = fstat(&file).unwrap();
    let changed = file.metadata().unwrap().modified().unwrap().duration_since(std::time::UNIX_EPOCH).unwrap();
    println!("{} {}", shown(s), changed.as_secs() == s.st_mtime as u64 && u64::from(changed.subsec_nanos()) == s.st_mtime_nsec);
    println!("{}", shown(statat(&folder, "link", AtFlags::SYMLINK_NOFOLLOW).unwrap()));
    println!("{}", shown(statat(&folder, OsStr::new("inner"), AtFlags::SYMLINK_NOFOLLOW).unwrap()));
    println!("{}", shown(statat(&folder, c"0", AtFlags::SYMLINK_NOFOLLOW).unwrap()));
    println!("{}", shown(statat(&folder, CString::new("0").unwrap(), AtFlags::SYMLINK_NOFOLLOW).unwrap()));
    for name in ["gone", "a\0b", ""] {
        println!("{:?}", statat(&folder, name, AtFlags::SYMLINK_NOFOLLOW).map(shown).map_err(|e| e.raw_os_error()));
    }
    let mut not_one = Dir::new(File::open(at.join("0")).unwrap()).unwrap();
    println!("{:?}", not_one.read().map(|e| e.map(|e| e.name).map_err(|e| e.raw_os_error())));
    println!("{}", not_one.read().is_none());
    fs::remove_dir_all(&at).unwrap();
}
