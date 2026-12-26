// Texts answered from a `Box<Path>` and a `Cow` field, and a builder that keeps a generic `AsRef<OsStr>`.
use std::borrow::Cow;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

struct TempDir {
    path: Box<Path>,
}

impl TempDir {
    fn path(&self) -> &Path {
        self.path.as_ref()
    }
}

struct Failed {
    desc: Cow<'static, str>,
}

impl Failed {
    fn description(&self) -> &str {
        &self.desc
    }
}

struct Builder<'a, 'b> {
    prefix: &'a OsStr,
    suffix: &'b OsStr,
}

impl<'a, 'b> Builder<'a, 'b> {
    fn prefix<S: AsRef<OsStr> + ?Sized>(&mut self, prefix: &'a S) -> &mut Self {
        self.prefix = prefix.as_ref();
        self
    }
    fn suffix<S: AsRef<OsStr> + ?Sized>(&mut self, suffix: &'b S) -> &mut Self {
        self.suffix = suffix.as_ref();
        self
    }
}

fn main() {
    let dir = TempDir { path: PathBuf::from("/tmp/x").into_boxed_path() };
    println!("{} {:?}", dir.path().display(), dir.path().file_name());
    println!("{} {}", Failed { desc: Cow::Borrowed("lent") }.description(), Failed { desc: Cow::Owned(format!("own {}", 1)) }.description());
    let mut b = Builder { prefix: OsStr::new("a"), suffix: OsStr::new("b") };
    b.prefix("pre").suffix("suf");
    println!("{:?} {:?}", b.prefix, b.suffix);
}
