//! A static lock over a list of hooks, each with a `&'static [u8]` in a tuple, that nothing adds to: as image's
//! `GUESS_FORMAT_HOOKS`, which every guess of a format reads first.
use std::iter;
use std::sync::RwLock;

type Hook = (&'static [u8], &'static [u8], String);
static HOOKS: RwLock<Vec<Hook>> = RwLock::new(Vec::new());

static MAGIC: [(&[u8], &[u8], &str); 3] = [(b"\x89PNG", b"", "png"), (b"RIFF\0\0\0\0WEBP", b"\xFF\xFF\xFF\xFF\0\0\0\0", "webp"), (b"GIF8", b"", "gif")];

fn guess(start: &[u8]) -> Result<Option<String>, String> {
    let hooks = HOOKS.read().unwrap();
    for &(signature, mask, ref extension) in &*hooks {
        if mask.is_empty() {
            if start.starts_with(signature) {
                return Ok(Some(extension.clone()));
            }
        } else if start.len() >= signature.len()
            && start.iter().zip(signature.iter()).zip(mask.iter().chain(iter::repeat(&0xFF))).all(|((&byte, &sig), &mask)| byte & mask == sig)
        {
            return Ok(Some(extension.clone()));
        }
    }
    if start.is_empty() {
        return Err("empty".to_string());
    }
    for &(signature, mask, name) in &MAGIC {
        if mask.is_empty() {
            if start.starts_with(signature) {
                return Ok(Some(name.to_string()));
            }
        } else if start.len() >= signature.len()
            && start.iter().zip(signature.iter()).zip(mask.iter().chain(iter::repeat(&0xFF))).all(|((&byte, &sig), &mask)| byte & mask == sig)
        {
            return Ok(Some(name.to_string()));
        }
    }
    Ok(None)
}

fn main() {
    for start in [&b"\x89PNG\r\n"[..], b"RIFF1234WEBPVP8", b"RIFF1234WAVE", b"GIF89a", b""] {
        println!("{:?}", guess(start));
    }
    println!("{}", HOOKS.read().unwrap().len());
}
