//@ gap: downcast of an anyhow::Error to web::Error, which was ended where it was made one
//! A downcast to an error that held a file, whose answer is used for more than a match on what is kept of it.
fn size(status: u16) -> anyhow::Result<usize> {
    Ok(web::get(status)?.size()?)
}

fn whole(e: &anyhow::Error) -> String {
    match e.downcast_ref::<web::Error>() {
        Some(web::Error::Status(_, response)) => format!("{response:?}"),
        _ => "another".to_string(),
    }
}

fn any(e: &anyhow::Error) -> bool {
    e.downcast_ref::<web::Error>().is_some()
}

pub fn run() -> String {
    match size(404) {
        Ok(n) => n.to_string(),
        Err(e) => format!("{} {}", whole(&e), any(&e)),
    }
}
