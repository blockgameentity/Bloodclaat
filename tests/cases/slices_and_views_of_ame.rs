use std::io::{Cursor, Read};

#[derive(Debug, Clone, Copy)]
struct Rect {
    w: u32,
}

fn areas(given: Option<&[Rect]>) -> u32 {
    let full = [Rect { w: 7 }];
    let areas = given.unwrap_or(&full);
    areas.iter().map(|r| r.w).sum()
}

fn zeros() -> Vec<[f32; 4]> {
    let mut out: Vec<[f32; 4]> = Vec::new();
    out.extend_from_slice(&[[0.0; 4]; 2]);
    out
}

fn split(path: &std::path::Path) -> Option<String> {
    let s = path.to_string_lossy().into_owned();
    let i = s.find("zoneinfo/")?;
    let (dir, zone) = (&s[..i + 8], &s[i + 9..]);
    let zone = Some(String::new()).filter(|z| !z.is_empty()).unwrap_or(zone.to_string());
    Some(format!("{dir} {zone}"))
}

fn joined(args: &[String]) -> String {
    if args.is_empty() {
        return String::new();
    }
    format!("{}\n", args.join(" "))
}

fn words(bytes: &[u8]) -> std::io::Result<usize> {
    let n = drain(&mut Cursor::new(bytes))?;
    Ok(n)
}

fn drain<R: Read + std::io::Seek>(r: &mut R) -> std::io::Result<usize> {
    let size = r.seek(std::io::SeekFrom::End(0))?;
    r.rewind()?;
    let mut one = [0u8; 4];
    r.read_exact(&mut one)?;
    Ok(size as usize + one[0] as usize)
}

fn main() {
    println!("{} {}", areas(None), areas(Some(&[Rect { w: 1 }, Rect { w: 2 }])));
    println!("{:?}", zeros());
    println!("{:?}", split(std::path::Path::new("/usr/share/zoneinfo/Europe/X")));
    println!("{}", joined(&["a".to_string(), "b".to_string()]));
    println!("{:?}", words(b"abcd"));
}
