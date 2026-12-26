//! `from_utf8_lossy` of a list of bytes that may be missing.
enum Event<'a> {
    Symlink { name: Option<&'a [u8]> },
    Other,
}

fn said(event: &Event) -> Option<String> {
    match event {
        Event::Symlink { name, .. } => {
            let name = String::from_utf8_lossy(name.unwrap_or_default());
            Some(format!("link ({name})"))
        }
        Event::Other => None,
    }
}

pub fn run() -> String {
    let bytes = b"a\xffb".to_vec();
    format!("{:?} {:?} {:?}", said(&Event::Symlink { name: Some(&bytes) }), said(&Event::Symlink { name: None }), said(&Event::Other))
}
