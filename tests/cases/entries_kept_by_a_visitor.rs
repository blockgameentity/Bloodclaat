//! A visitor that is lent parts of a text puts them into a list, which the function around it answers.
#[derive(Clone, Copy, Debug)]
enum Event<'a> {
    Open { name: Option<&'a [u8]> },
    Close,
    File { name: Option<&'a [u8]>, body: &'a [u8] },
}

#[derive(Debug, PartialEq, Eq)]
enum Entry<'a> {
    File { path: String, body: &'a [u8] },
    Folder { path: String },
}

fn visit<'a>(text: &'a [u8], mut each: impl FnMut(Event<'a>) -> Result<(), String>) -> Result<(), String> {
    for part in text.split(|&b| b == b';') {
        match part {
            [b'(', name @ ..] => each(Event::Open { name: Some(name) })?,
            [b')'] => each(Event::Close)?,
            [] => each(Event::Open { name: None })?,
            _ => {
                let at = part.iter().position(|&b| b == b'=').ok_or_else(|| format!("no body in {part:?}"))?;
                each(Event::File { name: Some(&part[..at]), body: &part[at + 1..] })?
            }
        }
    }
    Ok(())
}

fn entries(text: &[u8]) -> Result<Vec<Entry<'_>>, String> {
    let mut all = Vec::new();
    let mut folder: Vec<String> = Vec::new();
    visit(text, |event| {
        match event {
            Event::Open { name } => {
                if let Some(name) = name {
                    folder.push(String::from_utf8_lossy(name).into_owned());
                }
            }
            Event::Close => {
                all.push(Entry::Folder { path: folder.join("/") });
                folder.pop();
            }
            Event::File { name, body } => all.push(Entry::File {
                path: format!("{}/{}", folder.join("/"), String::from_utf8_lossy(name.unwrap())),
                body,
            }),
        }
        Ok(())
    })?;
    Ok(all)
}

fn main() {
    let text = b"(a;x=12;(b;y=;);z=3=4;)".to_vec();
    let all = entries(&text).unwrap();
    let mut sum = 0;
    for e in &all {
        match e {
            Entry::File { path, body } => {
                sum += body.len();
                println!("{path} {body:?} {}", body.len());
            }
            Entry::Folder { path } => println!("{path}/"),
        }
    }
    println!("{sum} {:?} {}", all.last(), all[0] == all[1]);
    println!("{:?}", entries(b"(a;x"));
}
