//! An error that holds something open, made an `anyhow::Error` and a `Box<dyn Error>`, and asked which it was.
use anyhow::{Context, Result};
use std::fmt::Write;

fn size(status: u16) -> Result<usize> {
    if status == 1 {
        return Err(web::Refused(1).into());
    }
    let n = web::get(status)?.size()?;
    Ok(n)
}

fn boxed(status: u16) -> Result<usize, Box<dyn std::error::Error>> {
    match web::get(status) {
        Ok(r) => Ok(r.size()?),
        Err(e) => Err(Box::new(e)),
    }
}

fn deploy(status: u16) -> Result<String> {
    let current = match size(status) {
        Ok(n) => Some(n),
        Err(e) if matches!(e.downcast_ref::<web::Error>(), Some(web::Error::Status(404 | 409, _))) => None,
        Err(e) => return Err(e).with_context(|| format!("asked for {status}")),
    };
    Ok(format!("{current:?}"))
}

fn code(e: &anyhow::Error) -> u16 {
    if let Some(web::Error::Status(code, _)) = e.downcast_ref::<web::Error>() { *code } else { 0 }
}

pub fn run() -> String {
    let mut out = String::new();
    for status in [200, 404, 409, 422, 500, 0, 1] {
        match deploy(status) {
            Ok(s) => writeln!(out, "{status}: {s}").unwrap(),
            Err(e) => {
                let refused = matches!(e.downcast_ref::<web::Error>(), Some(web::Error::Status(422, _)));
                writeln!(out, "{status}: {e} | {e:#} | {e:?} | {refused} {}", code(&e)).unwrap();
                for cause in e.chain() {
                    writeln!(out, "  {cause}").unwrap();
                }
            }
        }
        match boxed(status) {
            Ok(n) => writeln!(out, "  boxed {n}").unwrap(),
            Err(e) => writeln!(out, "  boxed {e} {e:?} {e:#?} {:?}", e.source().map(|s| s.to_string())).unwrap(),
        }
    }
    // More of them than a process may have files open: each is closed.
    let mut last = 0;
    for _ in 0..3000 {
        if let Err(e) = size(503) { last = code(&e); }
    }
    writeln!(out, "{last}").unwrap();
    out
}
