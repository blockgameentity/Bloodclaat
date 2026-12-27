// Tags of tags, asked for by another crate than the one with the decoder.
use markup::{text, Document, Fault};

fn read(doc: &str) -> Result<Vec<String>, Fault> {
    let mut d = Document::new(doc);
    let mut out = Vec::new();
    {
        let mut root = d.root_element()?;
        out.push(format!("{:?}", root.start_el()));
        while let Some(mut tag) = root.next_tag() {
            match tag.start_el().name {
                "b" | "f" => { let t = text(&mut tag); out.push(format!("{} {t}", tag.start_el().name)); }
                "d" => if let Some(inner) = tag.next_tag() { out.push(format!("in d: {}", inner.start_el().depth)); },
                "q" => return Err(Fault("quit".to_string())),
                other => out.push(format!("other {other}")),
            }
        }
    }
    let left = d.next();
    out.push(format!("{} {left:?}", d.depth));
    Ok(out)
}
fn main() {
    println!("{:?}", read("<a x > <b > one two / <c >/ <d > <e > deep / skipped / <f > last / / tail"));
    println!("{:?}", read("<a > <q > / /"));
    println!("{:?}", read("x"));
}
