//! Two shapes of a program that writes a tree back to disk: permissions set on the open file, and a
//! popped value thrown away where an empty stack is a bug, and `map(Cow::Owned)` where the program
//! asks which variant it has.

use std::borrow::Cow;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::Write;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::PermissionsExt;

struct Open {
    name: String,
    entries: Vec<String>,
}

fn close(stack: &mut Vec<Open>) {
    stack.pop().unwrap_or_else(|| unreachable!("balanced"));
}

fn made(name: Vec<u8>) -> Result<OsString, String> {
    Ok(OsString::from_vec(name))
}

fn disk_name(name: &[u8], seen: bool) -> Result<Cow<'_, OsStr>, String> {
    if !seen {
        return Ok(Cow::Borrowed(OsStr::from_bytes(name)));
    }
    let mut candidate = name.to_vec();
    candidate.extend_from_slice(b"~1");
    made(candidate).map(Cow::Owned)
}

fn main() -> std::io::Result<()> {
    for seen in [false, true] {
        let name = disk_name(b"file", seen).unwrap();
        println!("{} {}", matches!(name, Cow::Owned(_)), name.to_string_lossy());
    }
    let mut stack = vec![Open { name: "a".to_string(), entries: vec![] }, Open { name: "b".to_string(), entries: vec!["x".to_string()] }];
    close(&mut stack);
    println!("{} {} {}", stack.len(), stack[0].name, stack[0].entries.len());

    let path = std::env::temp_dir().join(format!("restore_shapes_{}", std::process::id()));
    let mut file = File::create(&path)?;
    file.write_all(b"#!/bin/sh\n")?;
    file.set_permissions(fs::Permissions::from_mode(0o750))?;
    println!("{:o}", fs::metadata(&path)?.permissions().mode() & 0o777);
    fs::remove_file(&path)?;
    Ok(())
}
