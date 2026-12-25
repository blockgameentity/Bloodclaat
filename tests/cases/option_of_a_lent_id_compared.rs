// An `Option<&Id>` a method lends, compared with `Some` of one another method lends, as clap's parser
// asks which argument values are waiting for.
#[derive(Clone, PartialEq, Debug)]
struct Id(String);

struct Matcher {
    pending: Option<(Id, u32)>,
}

struct Arg {
    id: Id,
}

impl Matcher {
    fn pending_id(&self) -> Option<&Id> {
        self.pending.as_ref().map(|p| &p.0)
    }
}

impl Arg {
    fn get_id(&self) -> &Id {
        &self.id
    }
}

pub fn run() -> String {
    let arg = Arg { id: Id(String::from("jobs")) };
    let other = Arg { id: Id(String::from("out")) };
    let matcher = Matcher { pending: Some((Id(String::from("jobs")), 1)) };
    let differs = matcher.pending_id() != Some(arg.get_id());
    let same = Some(other.get_id()) == matcher.pending_id();
    let both = Some(arg.get_id()) == Some(other.get_id());
    format!("{differs} {same} {both} {:?} {:?}", arg.get_id(), other.get_id())
}
