use anyhow::{anyhow, bail, ensure, Context, Error, Result};
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
struct Bad {
    why: String,
}

impl fmt::Display for Bad {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bad {}", self.why)
    }
}

impl std::error::Error for Bad {}

#[derive(Debug)]
struct Wraps {
    inner: Bad,
}

impl fmt::Display for Wraps {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("wraps")
    }
}

impl std::error::Error for Wraps {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.inner)
    }
}

fn number(s: &str) -> Result<u32> {
    let n: u32 = s.parse()?;
    ensure!(n < 100, "too large: {}", n);
    Ok(n)
}

fn wraps() -> Result<()> {
    let inside: std::result::Result<(), Wraps> = Err(Wraps { inner: Bad { why: "inside".into() } });
    inside?;
    Ok(())
}

fn refused(n: u32) -> Result<u32> {
    if n == 0 {
        bail!("nothing");
    }
    if n == 1 {
        bail!(Bad { why: "one".into() });
    }
    ensure!(n != 2);
    ensure!(n != 3, Bad { why: "three".into() });
    Ok(n)
}

fn shown(e: &Error) -> String {
    format!("[{e}] [{e:#}]\n{e:?}\n--")
}

pub fn run() -> String {
    let mut all = Vec::new();
    for s in ["5", "x", "500"] {
        match number(s) {
            Ok(n) => all.push(n.to_string()),
            Err(e) => all.push(shown(&e)),
        }
    }
    let one = wraps().unwrap_err();
    all.push(shown(&one));
    let two = wraps().context("while\nreading\nlines").unwrap_err();
    all.push(shown(&two));
    let three = wraps().with_context(|| format!("layer {}", 1)).context("outer\nmore").unwrap_err();
    all.push(shown(&three));
    let none: Option<u32> = None;
    let e = none.context("no value").unwrap_err();
    all.push(shown(&e));
    let e = Some(4u32).with_context(|| "unused").unwrap();
    all.push(e.to_string());
    for n in 0..4 {
        let e = refused(n).unwrap_err();
        all.push(shown(&e));
        all.push(format!("{}", e.downcast_ref::<Bad>().map(|b| b.why.clone()).unwrap_or_default()));
    }
    for e in three.chain() {
        all.push(format!("link {e}"));
    }
    all.push(three.root_cause().to_string());
    all.push(format!("{}", three.source().is_some()));
    all.push(format!("{}", three.is::<Wraps>()));
    all.push(format!("{}", three.downcast_ref::<Bad>().is_some()));
    all.push(shown(&Error::new(Bad { why: "new".into() })));
    all.push(shown(&Error::msg("plain").context("ctx")));
    all.push(shown(&anyhow!("inline {}", all.len())));
    let k = 7;
    all.push(shown(&anyhow!("captured {k}")));
    all.push(shown(&anyhow!(Bad { why: "expr".into() }).context(Bad { why: "as context".into() })));
    all.push(shown(&anyhow!(String::from("a string"))));
    let failed: std::result::Result<(), String> = Err("low".into());
    let mapped = failed.map_err(|e| anyhow!("mapped: {e}")).context("top").unwrap_err();
    all.push(shown(&mapped));
    all.push(mapped.source().map(|s| s.to_string()).unwrap_or_default());
    all.push(format!("{mapped:>9}|{mapped:#}"));
    let alone = wraps().map_err(|_| Error::msg("Datei ünlesbar:\nspiel „Ärger“")).context("öffnen").unwrap_err();
    all.push(shown(&alone));
    all.push(shown(&alone.context("zweite\nZeile für Ümläute")));
    // An error as the message of another says what it says, with nothing under it.
    let told = Error::msg(wraps().context("above").unwrap_err());
    all.push(shown(&told));
    let kept = Kept { last: number("7") };
    all.push(format!("{}", kept.last.map(|n| n + 1).unwrap_or(0)));
    all.join("\n")
}

struct Kept {
    last: Result<u32>,
}
