//! A `match` on a temporary that holds a file or an error: what an arm takes is moved, what it
//! leaves is dropped after the match, in tail position and in a `let`.

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        // What is printed is kept in the order it happens.
        log(format!("drop {}", self.0));
    }
}

fn log(line: String) {
    LOG.with(|l| l.borrow_mut().push_str(&format!("{line}\n")));
}

thread_local! { static LOG: std::cell::RefCell<String> = std::cell::RefCell::new(String::new()); }

fn make(fail: bool) -> Result<Noisy, String> {
    if fail { Err("failed".to_string()) } else { Ok(Noisy("made")) }
}

fn tail(fail: bool) -> String {
    match make(fail) {
        Ok(_) => {
            log("in ok".to_string());
            "ok".to_string()
        }
        Err(e) => e,
    }
}

fn bound(fail: bool) -> String {
    let said = match make(fail) {
        Ok(_) => "ok".to_string(),
        Err(e) => e,
    };
    log(format!("said {said}"));
    said
}

fn unused(fail: bool) -> String {
    match make(fail) {
        Ok(_f) => {
            log("unused".to_string());
            "ok".to_string()
        }
        Err(e) => e,
    }
}

fn file(path: &str) -> std::io::Result<()> {
    match std::fs::File::create(path) {
        Ok(_) => Ok(()),
        Err(e) => Err(e),
    }
}

pub fn run() -> String {
    for fail in [false, true] {
        let a = tail(fail);
        log(a);
        let b = bound(fail);
        log(b);
        let c = unused(fail);
        log(c);
    }
    let dir = std::env::temp_dir().join(format!("bc-scrutinee-{}", std::process::id()));
    log(format!("{}", file(dir.to_str().unwrap()).is_ok()));
    log(format!("{}", file("/nonexistent/x").is_err()));
    log(refused(std::path::Path::new("/nonexistent")));
    for fail in [false, true] {
        let k = kept(fail);
        log(k);
    }
    let _ = std::fs::remove_file(&dir);
    LOG.with(|l| l.borrow().clone())
}

fn refused(dir: &std::path::Path) -> String {
    match std::fs::File::create(dir.join("x")) {
        Ok(_) => "made".to_string(),
        Err(e) => format!("{:?} {e}", e.kind()),
    }
}

fn kept(fail: bool) -> String {
    let made = make(fail);
    let said = match made {
        Ok(_) => "ok".to_string(),
        Err(e) => e,
    };
    log(format!("kept {said}"));
    said
}
