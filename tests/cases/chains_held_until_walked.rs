// A function that answers `impl Iterator` out of chains it names first, and a conversion named as a function.
use std::ffi::OsString;

struct Source {
    src: String,
}

struct Profile {
    files: Vec<Source>,
}

struct App {
    manifest: String,
    winget: Option<String>,
}

struct Manifest {
    files: Vec<Source>,
    profiles: Vec<Profile>,
    apps: Option<App>,
    hub: Option<String>,
}

impl Manifest {
    fn sources(&self) -> impl Iterator<Item = &str> {
        let files = self.files.iter().map(|f| f.src.as_str());
        let profiles = self.profiles.iter().flat_map(|p| p.files.iter().map(|f| f.src.as_str()));
        let apps = self.apps.iter().flat_map(|a| std::iter::once(a.manifest.as_str()).chain(a.winget.as_deref()));
        files.chain(profiles).chain(apps).chain(self.hub.as_deref())
    }

    fn loud(&self) -> impl Iterator<Item = usize> {
        let lens = self.files.iter().map(|f| {
            println!("len of {}", f.src);
            f.src.len()
        });
        lens.filter(|n| *n > 0)
    }
}

fn update(inputs: &[String]) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec!["flake".into(), "update".into()];
    args.extend(inputs.iter().map(OsString::from));
    args
}

fn source(s: &str) -> Source {
    Source { src: s.to_string() }
}

fn main() {
    let m = Manifest {
        files: vec![source("a"), source("bb")],
        profiles: vec![Profile { files: vec![source("c")] }, Profile { files: vec![] }, Profile { files: vec![source("d"), source("e")] }],
        apps: Some(App { manifest: "f".to_string(), winget: Some("g".to_string()) }),
        hub: Some("h".to_string()),
    };
    for s in m.sources() {
        print!("{s} ");
    }
    println!("{} {}", m.sources().count(), m.sources().any(|s| s == "g"));
    let bare = Manifest { files: vec![], profiles: vec![], apps: Some(App { manifest: "m".to_string(), winget: None }), hub: None };
    println!("{:?}", bare.sources().collect::<Vec<_>>());
    for n in m.loud() {
        println!("got {n}");
    }
    println!("{:?}", update(&["x".to_string(), "y".to_string()]));
}
