//! A tuple out of a `match` on a reference, with `Option<&str>` parts that lend from it.
enum Checked {
    Approved,
    NotApproved,
    Failed { code: &'static str, detail: String },
}

fn save(status: &str, code: Option<&str>, detail: Option<&str>) {
    println!("{status} {code:?} {detail:?}");
}

fn finish(result: &Checked) {
    let (status, code, detail) = match result {
        Checked::Approved => ("approved", None, None),
        Checked::NotApproved => ("not_approved", None, None),
        Checked::Failed { code, detail } => ("failed", Some(*code), Some(detail.as_str())),
    };
    save(status, code, detail);
    save(detail.unwrap_or("-"), code, None);
}

fn main() {
    let failed = Checked::Failed { code: "late", detail: "the server".into() };
    finish(&Checked::Approved);
    finish(&Checked::NotApproved);
    finish(&failed);
    if let Checked::Failed { detail, .. } = failed {
        println!("{detail}");
    }
}
