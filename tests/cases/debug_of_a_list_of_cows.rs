// Shapes of refused rows: a list of references shown, `parse` of a text to a String, whose error cannot be.
use std::borrow::Cow;
use std::fmt::{self, Debug, Formatter};
struct Chain {
    providers: Vec<(Cow<'static, str>, u32)>,
}
impl Debug for Chain {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("Chain")
            .field(
                "providers",
                &self
                    .providers
                    .iter()
                    .map(|p| &p.0)
                    .collect::<Vec<&Cow<'static, str>>>(),
            )
            .finish()
    }
}
struct Conf {
    url: Option<String>,
}
impl Conf {
    fn load(&self) -> Option<Cow<'_, str>> {
        self.url.as_deref().map(Cow::Borrowed)
    }
}
struct Input {
    conf: Option<Conf>,
    url: Option<String>,
}
fn endpoint(input: &Input) -> Option<String> {
    input
        .conf
        .as_ref()
        .and_then(|c| c.load().map(|it| it.parse().unwrap()))
        .or_else(|| input.url.as_ref().map(|s| s.to_string()))
}
fn main() {
    let c = Chain {
        providers: vec![(Cow::Borrowed("a"), 1), (Cow::Owned("b".to_string()), 2)],
    };
    println!("{:?} {}", c, c.providers[1].1);
    println!(
        "{:?}",
        endpoint(&Input {
            conf: Some(Conf {
                url: Some("x".into())
            }),
            url: None
        })
    );
    println!(
        "{:?}",
        endpoint(&Input {
            conf: Some(Conf { url: None }),
            url: Some("y".into())
        })
    );
    println!(
        "{:?}",
        endpoint(&Input {
            conf: None,
            url: None
        })
    );
}
