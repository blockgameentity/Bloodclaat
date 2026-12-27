//! What is left of a field is cut several times through locals of one name, and the last rest is put back.
#[derive(Debug)]
struct Piece<'a> {
    mode: u32,
    name: &'a [u8],
    hash: &'a [u8],
}

struct Pieces<'a> {
    rest: &'a [u8],
    size: usize,
    failed: bool,
}

impl<'a> Pieces<'a> {
    fn piece(&mut self) -> Result<Piece<'a>, String> {
        let rest = self.rest;
        let space = rest.iter().position(|&b| b == b' ').ok_or("no space")?;
        let mode = std::str::from_utf8(&rest[..space]).map_err(|e| e.to_string())?.parse().map_err(|_| "no number".to_string())?;
        let rest = &rest[space + 1..];
        let end = rest.iter().position(|&b| b == 0).ok_or("no end")?;
        let name = &rest[..end];
        let rest = &rest[end + 1..];
        if rest.len() < self.size {
            return Err(format!("{} of {} bytes", rest.len(), self.size));
        }
        let (hash, rest) = rest.split_at(self.size);
        self.rest = rest;
        Ok(Piece { name, mode, hash })
    }
}

impl<'a> Iterator for Pieces<'a> {
    type Item = Result<Piece<'a>, String>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.failed || self.rest.is_empty() {
            return None;
        }
        let piece = self.piece();
        if piece.is_err() {
            self.failed = true;
        }
        Some(piece)
    }
}

fn pieces(body: &[u8], size: usize) -> Result<Vec<Piece<'_>>, String> {
    Pieces { rest: body, size, failed: false }.collect()
}

fn main() {
    let body = b"100 one\0abc7 two\0def55 \0ghi".to_vec();
    for p in pieces(&body, 3).unwrap() {
        println!("{} {:?} {:?}", p.mode, p.name, p.hash);
    }
    println!("{:?}", pieces(&body, 4).map(|all| all.len()));
    for size in [3, 5] {
        let mut left = Pieces { rest: &body[..], size, failed: false };
        while let Some(p) = left.next() {
            println!("{p:?} {}", left.rest.len());
        }
    }
    println!("{:?} {:?}", pieces(b"7", 1).err(), pieces(b"x y\0z", 1).err());
}
